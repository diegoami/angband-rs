#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

//! The expression evaluator of `z-expression.c`: a prefix-notation list of integer
//! operations applied to an optional base value (`+ 1 2 3`, `n / 3`), parsed by a
//! small state table. It uses `i32` values and `i16` operands. Rust wraps
//! signed arithmetic overflow explicitly. The C evaluator has no defined
//! result when the exact result exceeds the signed 32-bit range.
//!
//! The C hides the type (`expression_t *`, allocated by `expression_new`); here
//! [`Expression`] is an owned value, `expression_free` consumes it and the "may be
//! NULL" cases of the C are `Option`. Callers can supply a plain
//! `int32_t (*)(void)` callback or retain a named base to resolve with game state.

use std::ffi::CStr;

/// `EXPRESSION_ALLOC_SIZE` (`z-expression.c:EXPRESSION_ALLOC_SIZE:71`): the block by which
/// the C's operations array grows; `operations_size` mirrors it because
/// `expression_test_copy` compares it.
const EXPRESSION_ALLOC_SIZE: usize = 5;
/// `EXPRESSION_MAX_OPERATIONS` (`z-expression.c:EXPRESSION_MAX_OPERATIONS:82`).
const EXPRESSION_MAX_OPERATIONS: usize = 50;

/// `enum expression_err_e` (`z-expression.h:expression_err_e:24-31`).
pub const EXPRESSION_ERR_GENERIC: i16 = -1;
pub const EXPRESSION_ERR_INVALID_OPERATOR: i16 = -2;
pub const EXPRESSION_ERR_EXPECTED_OPERATOR: i16 = -3;
pub const EXPRESSION_ERR_EXPECTED_OPERAND: i16 = -4;
pub const EXPRESSION_ERR_DIVIDE_BY_ZERO: i16 = -5;
pub const EXPRESSION_ERR_OPERAND_OUT_OF_BOUNDS: i16 = -6;

/// `expression_base_value_f` (`z-expression.h:expression_base_value_f:35`).
pub type ExpressionBaseValue = fn() -> i32;

#[derive(Clone, Copy, Debug)]
enum BaseValue {
    Callback(ExpressionBaseValue),
    Named(&'static CStr),
}

/// `enum expression_operator_e` (`z-expression.c:expression_operator_e:38-45`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
enum Operator {
    #[default]
    None,
    Add,
    Sub,
    Mul,
    Div,
    Neg,
}

/// `struct expression_operation_s` (`z-expression.c:expression_operation_s:23-26`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Operation {
    operator: Operator,
    operand: i16,
}

/// `struct expression_s` (`z-expression.c:expression_s:28-33`). `operation_count` is
/// `operations.len()`. `expression_test_copy` compares callback addresses as in the
/// C and compares named bases by their canonical names.
#[derive(Clone, Debug)]
pub struct Expression {
    base_value: Option<BaseValue>,
    operations_size: usize,
    operations: Vec<Operation>,
}

impl Expression {
    /// The allocated operation slots recorded by the data oracle.
    pub fn operations_size(&self) -> usize {
        self.operations_size
    }

    /// The original operator codes and operands in evaluation order.
    pub fn operations(&self) -> impl ExactSizeIterator<Item = (u8, i16)> + '_ {
        self.operations
            .iter()
            .map(|operation| (operation.operator as u8, operation.operand))
    }
}

// States and inputs of the parser's table (`z-expression.c:expression_state_e:50-55`
// and `expression_input_e:60-66`).
const STATE_START: i32 = 0;
const STATE_OPERATOR: i32 = 1;
const STATE_OPERAND: i32 = 2;
const INPUT_INVALID: usize = 0;
const INPUT_NEEDS_OPERANDS: usize = 1;
const INPUT_UNARY_OPERATOR: usize = 2;
const INPUT_VALUE: usize = 3;

// Return an operator type based on the input token
// (`src/z-expression.c:expression_operator_from_token:87-114`, static).
fn expression_operator_from_token(token: &[u8]) -> Operator {
    let result = match token.first() {
        Some(b'+') => Operator::Add,
        Some(b'-') => Operator::Sub,
        Some(b'*') => Operator::Mul,
        Some(b'/') => Operator::Div,
        Some(b'n') | Some(b'N') => Operator::Neg,
        _ => return Operator::None,
    };
    // Reject if there's additional junk in the token after the operator.
    if token.len() > 1 {
        Operator::None
    } else {
        result
    }
}

// Return the state table input type for a given operator type
// (`src/z-expression.c:expression_input_for_operator:119-134`, static).
fn expression_input_for_operator(operator: Operator) -> usize {
    match operator {
        Operator::None => INPUT_INVALID,
        Operator::Add | Operator::Sub | Operator::Mul | Operator::Div => INPUT_NEEDS_OPERANDS,
        Operator::Neg => INPUT_UNARY_OPERATOR,
    }
}

/// `strtol(token, &end, 0)` for the C locale on LP64: the value, saturated at the
/// limits of `long`, and whether any digit was consumed (`end != token`).
fn strtol_base0(token: &[u8]) -> (i64, bool) {
    let mut at = 0;
    while at < token.len() && matches!(token[at], b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r') {
        at += 1;
    }
    let mut negative = false;
    if at < token.len() && (token[at] == b'+' || token[at] == b'-') {
        negative = token[at] == b'-';
        at += 1;
    }
    let mut base = 10u32;
    if at < token.len() && token[at] == b'0' {
        let hex_prefix = at + 2 < token.len()
            && matches!(token[at + 1], b'x' | b'X')
            && token[at + 2].is_ascii_hexdigit();
        if hex_prefix {
            base = 16;
            at += 2;
        } else {
            base = 8;
        }
    }
    let mut value: i128 = 0;
    let mut digits = 0;
    while at < token.len() {
        let Some(digit) = (token[at] as char).to_digit(base) else {
            break;
        };
        value = (value * i128::from(base) + i128::from(digit)).min(1i128 << 70);
        digits += 1;
        at += 1;
    }
    if digits == 0 {
        return (0, false);
    }
    let signed = if negative { -value } else { value };
    (
        signed.clamp(i128::from(i64::MIN), i128::from(i64::MAX)) as i64,
        true,
    )
}

/// Allocate and initialize a new expression object.
/// Port of `src/z-expression.c:expression_new:140-159`.
pub fn expression_new() -> Expression {
    Expression {
        base_value: None,
        operations_size: EXPRESSION_ALLOC_SIZE,
        operations: Vec::with_capacity(EXPRESSION_ALLOC_SIZE),
    }
}

/// Deallocate an expression object (it is dropped; `None` is the C's NULL, ignored).
/// Port of `src/z-expression.c:expression_free:164-175`.
pub fn expression_free(expression: Option<Expression>) {
    drop(expression);
}

/// Return a deep copy of the given expression.
/// Port of `src/z-expression.c:expression_copy:180-211`.
pub fn expression_copy(source: &Expression) -> Expression {
    Expression {
        base_value: source.base_value,
        operations_size: source.operations_size,
        operations: source.operations.clone(),
    }
}

/// Set the base value function that the operations operate on.
/// Port of `src/z-expression.c:expression_set_base_value:216-220`.
pub fn expression_set_base_value(
    expression: &mut Expression,
    function: Option<ExpressionBaseValue>,
) {
    expression.base_value = function.map(BaseValue::Callback);
}

/// Store the canonical name of a base that a caller resolves using game state.
pub fn expression_set_named_base_value(expression: &mut Expression, name: Option<&'static CStr>) {
    expression.base_value = name.map(BaseValue::Named);
}

/// The canonical base name recorded by the data loader.
pub fn expression_named_base_value(expression: &Expression) -> Option<&'static CStr> {
    match expression.base_value {
        Some(BaseValue::Named(name)) => Some(name),
        _ => None,
    }
}

/// Evaluate the given expression. If the base value function is NULL, expression is
/// evaluated from zero.
/// Port of `src/z-expression.c:expression_evaluate:226-257`.
pub fn expression_evaluate(expression: &Expression) -> i32 {
    expression_evaluate_with(expression, |name| {
        panic!("a resolver is required for named expression base {name:?}")
    })
}

/// Evaluate an expression, resolving a named base from the caller's context.
pub fn expression_evaluate_with(
    expression: &Expression,
    resolve: impl FnOnce(&CStr) -> i32,
) -> i32 {
    let mut value = match expression.base_value {
        Some(BaseValue::Callback(function)) => function(),
        Some(BaseValue::Named(name)) => resolve(name),
        None => 0,
    };
    for operation in &expression.operations {
        let operand = i32::from(operation.operand);
        match operation.operator {
            Operator::Add => value = value.wrapping_add(operand),
            Operator::Sub => value = value.wrapping_sub(operand),
            Operator::Mul => value = value.wrapping_mul(operand),
            Operator::Div => value = value.wrapping_div(operand),
            Operator::Neg => value = value.wrapping_neg(),
            Operator::None => {}
        }
    }
    value
}

// Add an operation to an expression, allocating more memory as needed
// (`src/z-expression.c:expression_add_operation:262-272`, static).
fn expression_add_operation(expression: &mut Expression, operation: Operation) {
    if expression.operations.len() >= expression.operations_size {
        expression.operations_size += EXPRESSION_ALLOC_SIZE;
    }
    expression.operations.push(operation);
}

/// Parse a string and add operations and operands to an expression.
///
/// The string must be in prefix notation and must start with an operator. Basic
/// operators (add, subtract, multiply, and divide) can have multiple operands after
/// the operator. Unary operators (negation) must be followed by another operator.
/// Parsing is done using a state table which is contained in the function.
///
/// Returns the number of operations added to the expression or an error
/// (`EXPRESSION_ERR_*`). A missing expression or string (the C's NULL) is
/// `EXPRESSION_ERR_GENERIC`; the string's tokens end at an embedded NUL as `strtok`'s do.
/// Port of `src/z-expression.c:expression_add_operations_string:287-397`.
pub fn expression_add_operations_string(
    expression: Option<&mut Expression>,
    string: Option<&str>,
) -> i16 {
    expression_add_operations_bytes(expression, string.map(str::as_bytes))
}

/// Add operations from the original C string bytes supplied by a data reader.
pub fn expression_add_operations_cstr(
    expression: Option<&mut Expression>,
    string: Option<&CStr>,
) -> i16 {
    expression_add_operations_bytes(expression, string.map(CStr::to_bytes))
}

fn expression_add_operations_bytes(
    expression: Option<&mut Expression>,
    string: Option<&[u8]>,
) -> i16 {
    let (Some(expression), Some(string)) = (expression, string) else {
        return EXPRESSION_ERR_GENERIC;
    };
    // Empty string is an identity operation.
    if string.is_empty() {
        return 0;
    }
    // static int state_table[EXPRESSION_STATE_MAX][EXPRESSION_INPUT_MAX]
    const STATE_TABLE: [[i32; 4]; 3] = [
        [
            EXPRESSION_ERR_INVALID_OPERATOR as i32,
            STATE_OPERATOR,
            STATE_START,
            EXPRESSION_ERR_EXPECTED_OPERATOR as i32,
        ],
        // found operator
        [
            EXPRESSION_ERR_INVALID_OPERATOR as i32,
            EXPRESSION_ERR_EXPECTED_OPERAND as i32,
            EXPRESSION_ERR_EXPECTED_OPERAND as i32,
            STATE_OPERAND,
        ],
        // found one operand
        [
            EXPRESSION_ERR_INVALID_OPERATOR as i32,
            STATE_OPERATOR,
            STATE_START,
            STATE_OPERAND,
        ],
    ];
    let mut operations = [Operation::default(); EXPRESSION_MAX_OPERATIONS];
    let mut count: usize = 0;
    let mut parsed_operator = Operator::None;
    let mut current_operator = Operator::None;
    let mut state = STATE_START;

    // strtok(parse_string, " "): runs of the delimiter are skipped, and the C string ends
    // at an embedded NUL
    let parse_string = string.split(|&byte| byte == 0).next().unwrap_or_default();
    for token in parse_string
        .split(|&byte| byte == b' ')
        .filter(|token| !token.is_empty())
    {
        let (value, parsed) = strtol_base0(token);
        if !parsed {
            parsed_operator = expression_operator_from_token(token);
            let current_input = expression_input_for_operator(parsed_operator);
            state = STATE_TABLE[state as usize][current_input];
        } else {
            state = STATE_TABLE[state as usize][INPUT_VALUE];
        }

        // Perform actions based on the new state.
        if state < STATE_START {
            // An error occurred, according to the state table.
            return state as i16;
        } else if state == STATE_START {
            // Flush the operation, since we are restarting or using a unary operator.
            operations[count] = Operation {
                operator: parsed_operator,
                operand: 0,
            };
            count += 1;
        } else if state == STATE_OPERATOR {
            // Remember the operator, since we found an operator which needs operands.
            current_operator = parsed_operator;
        } else if state == STATE_OPERAND {
            if !(-32768..=32767).contains(&value) {
                return EXPRESSION_ERR_OPERAND_OUT_OF_BOUNDS;
            }
            // Try to catch divide by zero.
            if current_operator == Operator::Div && value == 0 {
                return EXPRESSION_ERR_DIVIDE_BY_ZERO;
            }
            // Flush the operator and operand pair.
            operations[count] = Operation {
                operator: current_operator,
                operand: value as i16,
            };
            count += 1;
        }

        // Limit the number of expressions, saving what we have.
        if count >= EXPRESSION_MAX_OPERATIONS {
            break;
        }
    }

    for operation in &operations[..count] {
        expression_add_operation(expression, *operation);
    }
    count as i16
}

/// Test to make sure that the deep copy from expression_copy() is equal in value
/// Port of `src/z-expression.c:expression_test_copy:402-425`.
pub fn expression_test_copy(a: Option<&Expression>, b: Option<&Expression>) -> bool {
    let (Some(a), Some(b)) = (a, b) else {
        return false;
    };
    let mut success = true;
    // distinct objects with distinct operation arrays
    success &= !std::ptr::eq(a, b);
    success &= match (a.base_value, b.base_value) {
        (None, None) => true,
        (Some(BaseValue::Callback(left)), Some(BaseValue::Callback(right))) => {
            std::ptr::fn_addr_eq(left, right)
        }
        (Some(BaseValue::Named(left)), Some(BaseValue::Named(right))) => left == right,
        _ => false,
    };
    success &= a.operations.len() == b.operations.len();
    success &= a.operations_size == b.operations_size;
    if a.operations.len() != b.operations.len() {
        return false;
    }
    for (left, right) in a.operations.iter().zip(&b.operations) {
        success &= left.operand == right.operand;
        success &= left.operator == right.operator;
    }
    success
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cstr_operands_match_strtol_with_raw_suffix_bytes() {
        let mut expression = expression_new();
        assert_eq!(
            expression_add_operations_cstr(Some(&mut expression), Some(c"+ 5\xFF")),
            1
        );
        assert_eq!(expression_evaluate(&expression), 5);
        assert_eq!(
            expression_add_operations_cstr(Some(&mut expression), Some(c"+\xFF 5")),
            EXPRESSION_ERR_INVALID_OPERATOR
        );
        assert_eq!(expression_evaluate(&expression), 5);
    }

    #[test]
    fn named_expression_base_survives_copy_and_resolves_in_context() {
        let mut expression = expression_new();
        expression_set_named_base_value(&mut expression, Some(c"PLAYER_HP"));
        assert_eq!(
            expression_add_operations_string(Some(&mut expression), Some("/ 4 + 2")),
            2
        );

        let copy = expression_copy(&expression);
        assert!(expression_test_copy(Some(&expression), Some(&copy)));
        assert_eq!(expression_named_base_value(&copy), Some(c"PLAYER_HP"));
        assert_eq!(
            expression_evaluate_with(&copy, |name| {
                assert_eq!(name, c"PLAYER_HP");
                24
            }),
            8
        );

        expression_set_base_value(&mut expression, Some(|| 20));
        assert_eq!(expression_named_base_value(&expression), None);
        assert_eq!(expression_evaluate(&expression), 7);
        assert!(!expression_test_copy(Some(&expression), Some(&copy)));
    }

    /// The values of glibc's `strtol(s, &end, 0)`, recorded for the same tokens.
    #[test]
    fn strtol_base0_matches_the_c_library() {
        let cases: [(&[u8], i64, bool); 24] = [
            (b"5", 5, true),
            (b"-5", -5, true),
            (b"+7", 7, true),
            (b"0x1f", 31, true),
            (b"0X1F", 31, true),
            (b"010", 8, true),
            (b"08", 0, true),
            (b"0x", 0, true),
            (b"0xg", 0, true),
            (b"5abc", 5, true),
            (b"-", 0, false),
            (b"+", 0, false),
            (b"abc", 0, false),
            (b"0", 0, true),
            (b"-0", 0, true),
            (b"99999999999999999999", i64::MAX, true),
            (b"-99999999999999999999", i64::MIN, true),
            (b"\t7", 7, true),
            (b"0x7fffffffffffffff", i64::MAX, true),
            (b"0x8000000000000000", i64::MAX, true),
            (b"1e3", 1, true),
            (b"0+", 0, true),
            (b"-0x10", -16, true),
            (b"  3", 3, true),
        ];
        for (token, value, parsed) in cases {
            assert_eq!(
                strtol_base0(token),
                (value, parsed),
                "{:?}",
                String::from_utf8_lossy(token)
            );
        }
    }

    #[test]
    fn an_operand_outside_sixteen_bits_and_a_hex_operand_follow_the_c() {
        let mut expression = expression_new();
        assert_eq!(
            expression_add_operations_string(Some(&mut expression), Some("+ 32768")),
            EXPRESSION_ERR_OPERAND_OUT_OF_BOUNDS
        );
        assert_eq!(
            expression_add_operations_string(Some(&mut expression), Some("+ -32769")),
            EXPRESSION_ERR_OPERAND_OUT_OF_BOUNDS
        );
        assert_eq!(
            expression_add_operations_string(Some(&mut expression), Some("+ 0x7fff 010")),
            2
        );
        assert_eq!(expression_evaluate(&expression), 0x7fff + 8);
        // an error adds nothing, not even the operations parsed before it
        let before = expression.operations.len();
        assert_eq!(
            expression_add_operations_string(Some(&mut expression), Some("+ 1 2 % 3")),
            EXPRESSION_ERR_INVALID_OPERATOR
        );
        assert_eq!(expression.operations.len(), before);
    }

    #[test]
    fn the_operations_array_grows_by_the_c_block_and_a_copy_keeps_its_size() {
        let mut expression = expression_new();
        assert_eq!(expression.operations_size, 5);
        assert_eq!(
            expression_add_operations_string(Some(&mut expression), Some("+ 1 2 3 4 5 6")),
            6
        );
        assert_eq!(expression.operations_size, 10);
        let copy = expression_copy(&expression);
        assert!(expression_test_copy(Some(&expression), Some(&copy)));
        assert!(!expression_test_copy(Some(&expression), Some(&expression)));
        assert!(!expression_test_copy(None, Some(&copy)));
        assert!(!expression_test_copy(Some(&expression), None));
    }
}
