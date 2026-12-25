#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]
//! Represent more complex dice than `random_value` (`z-dice.c`, `z-dice.h`).
//!
//! A `Dice` is the C's `dice_t`: a base, a number of dice, a number of sides and a
//! bonus, each either a number or the index of a variable whose expression is
//! evaluated when the dice are rolled.

use crate::base::expression::{expression_copy, expression_evaluate_with, Expression};
use crate::base::rand::{damroll, randcalc};
use crate::base::util::my_stricmp;
use crate::types::misc::{Aspect, RandomValue};
use crate::types::state::Rng;
use std::ffi::{CStr, CString};

/// Hard limit on the number of variables/expressions. Shouldn't need more than the
/// possible values (`z-dice.c:DICE_MAX_EXPRESSIONS:79`).
pub const DICE_MAX_EXPRESSIONS: usize = 4;

/// Max size for a token/number to be parsed. Longer strings will be truncated
/// (`z-dice.c:DICE_TOKEN_SIZE:84`).
pub const DICE_TOKEN_SIZE: usize = 16;

/// `dice_expression_entry_t` (`z-dice.c:25-28`): a variable name and the expression
/// bound to it. Both belong to the dice object.
#[derive(Clone, Debug, Default)]
pub struct DiceExpressionEntry {
    pub name: Option<CString>,
    pub expression: Option<Expression>,
}

/// `struct dice_s` / `dice_t` (`z-dice.c:30-34`). A component with its `ex_` flag set
/// holds the index of its variable in `expressions` instead of a number.
/// `expressions` is the C's table pointer: `None` is NULL, until a variable is added.
#[derive(Clone, Debug, Default)]
pub struct Dice {
    pub b: i32,
    pub x: i32,
    pub y: i32,
    pub m: i32,
    pub ex_b: bool,
    pub ex_x: bool,
    pub ex_y: bool,
    pub ex_m: bool,
    pub expressions: Option<[DiceExpressionEntry; DICE_MAX_EXPRESSIONS]>,
}

// String parser states (`z-dice.c:dice_state_e:39-53`).
const DICE_STATE_START: usize = 0;
const DICE_STATE_BASE_DIGIT: usize = 1;
const DICE_STATE_FLUSH_BASE: usize = 2;
const DICE_STATE_DICE_DIGIT: usize = 3;
const DICE_STATE_FLUSH_DICE: usize = 4;
const DICE_STATE_SIDE_DIGIT: usize = 5;
const DICE_STATE_FLUSH_SIDE: usize = 6;
const DICE_STATE_BONUS: usize = 7;
const DICE_STATE_BONUS_DIGIT: usize = 8;
const DICE_STATE_FLUSH_BONUS: usize = 9;
const DICE_STATE_VAR: usize = 10;
const DICE_STATE_VAR_CHAR: usize = 11;
const DICE_STATE_FLUSH_ALL: usize = 12;
const DICE_STATE_MAX: usize = 13;

// Input types for the parser state table (`z-dice.c:dice_input_e:58-68`).
const DICE_INPUT_AMP: usize = 0;
const DICE_INPUT_MINUS: usize = 1;
const DICE_INPUT_BASE: usize = 2;
const DICE_INPUT_DICE: usize = 3;
const DICE_INPUT_BONUS: usize = 4;
const DICE_INPUT_VAR: usize = 5;
const DICE_INPUT_DIGIT: usize = 6;
const DICE_INPUT_UPPER: usize = 7;
const DICE_INPUT_NULL: usize = 8;
const DICE_INPUT_MAX: usize = 9;

/// Return the appropriate input type based on the given character
/// (`z-dice.c:dice_input_for_char:90-118`). `isdigit` and `isupper` are the C
/// locale's: ASCII only.
fn dice_input_for_char(c: u8) -> usize {
    // Catch specific characters before checking bigger char categories.
    match c {
        b'&' => return DICE_INPUT_AMP,
        b'-' => return DICE_INPUT_MINUS,
        b'+' => return DICE_INPUT_BASE,
        b'd' => return DICE_INPUT_DICE,
        b'M' | b'm' => return DICE_INPUT_BONUS,
        b'$' => return DICE_INPUT_VAR,
        0 => return DICE_INPUT_NULL,
        _ => {}
    }

    if c.is_ascii_digit() {
        return DICE_INPUT_DIGIT;
    }

    if c.is_ascii_uppercase() {
        return DICE_INPUT_UPPER;
    }

    DICE_INPUT_MAX
}

/// Perform a state transition for the given state and input
/// (`z-dice.c:dice_parse_state_transition:130-162`): the state table is in the C's
/// compact character form, `.` an invalid transition.
///
/// \return The next state for the input, Or DICE_STATE_MAX for an invalid transition.
fn dice_parse_state_transition(state: usize, input: usize) -> usize {
    // Input:                     '&', '-', '+', 'd', 'm', '$', 'D', 'U', '0'
    const STATE_TABLE: [[u8; DICE_INPUT_MAX]; DICE_STATE_MAX] = [
        *b".B.EHKB..", // A DICE_STATE_START
        *b"..CE..B.C", // B DICE_STATE_BASE_DIGIT
        *b"...EHKD..", // C DICE_STATE_FLUSH_BASE
        *b"...E..D..", // D DICE_STATE_DICE_DIGIT
        *b".....KF..", // E DICE_STATE_FLUSH_DICE
        *b"G...H.F.G", // F DICE_STATE_SIDE_DIGIT
        *b"....H....", // G DICE_STATE_FLUSH_SIDE
        *b".....KI..", // H DICE_STATE_BONUS
        *b"......I.J", // I DICE_STATE_BONUS_DIGIT
        *b".........", // J DICE_STATE_FLUSH_BONUS
        *b".......L.", // K DICE_STATE_VAR
        *b"G.CEH..LM", // L DICE_STATE_VAR_CHAR
        *b".........", // M DICE_STATE_FLUSH_ALL
    ];

    if state == DICE_STATE_MAX || input == DICE_INPUT_MAX {
        return DICE_STATE_MAX;
    }

    if STATE_TABLE[state][input] == b'.' {
        return DICE_STATE_MAX;
    }

    usize::from(STATE_TABLE[state][input] - b'A')
}

/// Zero out the internal state of the dice object. This will only deallocate
/// entries in the expressions table; it will not deallocate the table itself
/// (`z-dice.c:dice_reset:168-196`).
fn dice_reset(dice: &mut Dice) {
    dice.b = 0;
    dice.x = 0;
    dice.y = 0;
    dice.m = 0;

    dice.ex_b = false;
    dice.ex_x = false;
    dice.ex_y = false;
    dice.ex_m = false;

    let Some(expressions) = dice.expressions.as_mut() else {
        return;
    };

    for entry in expressions.iter_mut() {
        entry.name = None;
        entry.expression = None;
    }
}

/// Allocate and initialize a new dice object. Returns NULL if it was unable to
/// be created (the Rust allocation does not fail that way).
/// Port of `src/z-dice.c:dice_new:195-205`.
pub fn dice_new() -> Dice {
    let mut dice = Dice::default();

    dice_reset(&mut dice);

    dice
}

/// Deallocate a dice object (it is dropped, with its names and expressions; `None`
/// is the C's NULL, ignored).
/// Port of `src/z-dice.c:dice_free:210-224`.
pub fn dice_free(dice: Option<Dice>) {
    drop(dice);
}

/// Add an entry to the dice object's symbol list.
///
/// \param dice is the object the variable is being added to.
/// \param name is the name of the variable.
/// \return The index of the variable name (if added or already found), or -1 for error.
/// (The C's static `dice_add_variable`, `src/z-dice.c` lines 233-257.)
fn dice_add_variable(dice: &mut Dice, name: &CStr) -> i32 {
    let expressions = dice
        .expressions
        .get_or_insert_with(<[DiceExpressionEntry; DICE_MAX_EXPRESSIONS]>::default);

    for (i, entry) in expressions.iter_mut().enumerate() {
        match &entry.name {
            None => {
                // Add the variable to an empty slot.
                entry.name = Some(name.to_owned());
                return i as i32;
            }
            Some(existing) if my_stricmp(existing, name) == 0 => {
                // We already have the variable and will use this expression.
                return i as i32;
            }
            Some(_) => {}
        }
    }

    // No space left for variables.
    -1
}

/// Bind an expression to a variable name.
///
/// This function creates a deep copy of the expression that the dice object owns
///
/// \param dice is the object that will use the expression..
/// \param name is the variable that the expression should be bound to.
/// \param expression is the expression to bind.
/// \return The index of the expression or -1 for error.
/// Port of `src/z-dice.c:dice_bind_expression:268-292`.
pub fn dice_bind_expression(dice: &mut Dice, name: &CStr, expression: &Expression) -> i32 {
    let Some(expressions) = dice.expressions.as_mut() else {
        return -1;
    };

    for (i, entry) in expressions.iter_mut().enumerate() {
        let Some(variable) = &entry.name else {
            continue;
        };

        if my_stricmp(name, variable) == 0 {
            // A previously bound expression is replaced (the C leaks it).
            entry.expression = Some(expression_copy(expression));

            return i as i32;
        }
    }

    // Couldn't find variable name to bind to.
    -1
}

/// `isspace` of the C locale: space, form feed, newline, return, tab, vertical tab.
fn c_isspace(c: u8) -> bool {
    matches!(c, b' ' | 0x0c | b'\n' | b'\r' | b'\t' | 0x0b)
}

/// `strtol(token, NULL, 0)` of a token of digits with an optional leading minus: the
/// base follows the prefix (`0` is octal), digits that do not fit the base end the
/// number, no digits is zero, and an overflow saturates.
fn strtol_base_0(token: &[u8]) -> i64 {
    let mut rest = token;
    let negative = match rest.first() {
        Some(b'-') => {
            rest = &rest[1..];
            true
        }
        Some(b'+') => {
            rest = &rest[1..];
            false
        }
        _ => false,
    };
    let (base, digits) = if rest.len() > 2
        && rest[0] == b'0'
        && (rest[1] == b'x' || rest[1] == b'X')
        && rest[2].is_ascii_hexdigit()
    {
        (16u32, &rest[2..])
    } else if rest.first() == Some(&b'0') {
        (8, rest)
    } else {
        (10, rest)
    };
    let mut magnitude: u64 = 0;
    let mut overflow = false;
    for &c in digits {
        let Some(digit) = (c as char).to_digit(base) else {
            break;
        };
        match magnitude
            .checked_mul(u64::from(base))
            .and_then(|m| m.checked_add(u64::from(digit)))
        {
            Some(next) if next <= i64::MAX as u64 + 1 => magnitude = next,
            _ => overflow = true,
        }
    }
    if negative {
        if overflow || magnitude > i64::MAX as u64 {
            i64::MIN
        } else {
            -(magnitude as i64)
        }
    } else if overflow || magnitude > i64::MAX as u64 {
        i64::MAX
    } else {
        magnitude as i64
    }
}

/// `strlen` of the parser's token buffer.
fn token_len(token: &[u8; DICE_TOKEN_SIZE + 1]) -> usize {
    token.iter().position(|&b| b == 0).unwrap_or(token.len())
}

/// Parse a formatted string for values and variables to represent a dice roll.
///
/// This function can parse a number of formats in the general style of "1+2d3M4"
/// (base, dice, sides, and bonus). Varibles (to which expressions can be bound)
/// can be subsitituted for numeric values by using an all-uppercase name
/// starting with $.
/// Spaces are ignored, concatenating the strings on either side of the space
/// character. Tokens (numbers and variable names) longer than the maximum will
/// be truncated. The unit test demonstrates the variety of valid strings.
///
/// \param dice is the dice object to parse the string into.
/// \param string is the string to be parsed.
/// \return true if parsing was successful, false if not.
/// Port of `src/z-dice.c:dice_parse_string:309-498`.
pub fn dice_parse_string(dice: Option<&mut Dice>, string: Option<&CStr>) -> bool {
    let mut token = [0u8; DICE_TOKEN_SIZE + 1];
    let mut token_end = 0usize;
    let mut state = 0usize;

    // We need to keep track of the last thing we saw, since the parser isn't complex.
    const DICE_SEEN_NONE: u8 = 0;
    const DICE_SEEN_BASE: u8 = 1;
    const DICE_SEEN_DICE: u8 = 2;
    const DICE_SEEN_SIDE: u8 = 3;
    const DICE_SEEN_BONUS: u8 = 4;
    let mut last_seen = DICE_SEEN_NONE;

    let (Some(dice), Some(string)) = (dice, string) else {
        return false;
    };

    // Reset all internal state, since this object might be reused.
    dice_reset(dice);

    // Note that we are including the string terminator as part of the parse.
    let characters = string.to_bytes_with_nul();
    for &c in characters {
        // Skip spaces; this will concatenate digits and variable names.
        if c_isspace(c) {
            continue;
        }

        let input_type = dice_input_for_char(c);

        // Get the next state, based on the type of input char. If it's a possible
        // number or varible name, we'll store the character in the token buffer.
        match input_type {
            DICE_INPUT_AMP | DICE_INPUT_BASE | DICE_INPUT_DICE | DICE_INPUT_VAR
            | DICE_INPUT_NULL => {
                state = dice_parse_state_transition(state, input_type);
            }
            DICE_INPUT_MINUS | DICE_INPUT_DIGIT | DICE_INPUT_UPPER => {
                // Truncate tokens if they are too long to fit.
                if token_end < DICE_TOKEN_SIZE {
                    token[token_end] = c;
                    token_end += 1;
                }

                state = dice_parse_state_transition(state, input_type);
            }
            _ => {}
        }

        // Allow 'M' to be used as the bonus marker and to be used in variable names.
        // Ideally, 'm' should be the only marker and this could go away by adding a
        // case to the switch above for DICE_INPUT_BONUS (underneath DICE_INPUT_NULL).
        if c == b'M' {
            if state == DICE_STATE_VAR || state == DICE_STATE_VAR_CHAR {
                if token_end < DICE_TOKEN_SIZE {
                    token[token_end] = c;
                    token_end += 1;
                }

                state = dice_parse_state_transition(state, DICE_INPUT_UPPER);
            } else {
                state = dice_parse_state_transition(state, DICE_INPUT_BONUS);
            }
        } else if c == b'm' {
            state = dice_parse_state_transition(state, DICE_INPUT_BONUS);
        }

        // Illegal transition.
        if state >= DICE_STATE_MAX {
            return false;
        }

        // Default flushing to true, since there are more states that don't need to
        // be flushed. For some states, we need to do a bit of extra work, since the
        // parser isn't that complex. A more complex parser would have more explicit
        // states for variable names.
        let mut flush = true;

        match state {
            DICE_STATE_FLUSH_BASE => {
                last_seen = DICE_SEEN_BASE;
            }
            DICE_STATE_FLUSH_DICE => {
                last_seen = DICE_SEEN_DICE;
                // If we see a 'd' without a number before it, we assume it to be one die.
                if token_len(&token) == 0 {
                    token[0] = b'1';
                    token[1] = 0;
                }
            }
            DICE_STATE_FLUSH_SIDE => {
                last_seen = DICE_SEEN_SIDE;
            }
            DICE_STATE_FLUSH_BONUS => {
                last_seen = DICE_SEEN_BONUS;
            }
            DICE_STATE_FLUSH_ALL => {
                // Flushing all means that we are flushing whatever comes after it was
                // that we last saw.
                if last_seen < DICE_SEEN_BONUS {
                    last_seen += 1;
                }
            }
            DICE_STATE_BONUS => {
                // The bonus state is weird, so if we last saw dice, we're now seeing sides.
                if last_seen == DICE_SEEN_DICE {
                    last_seen = DICE_SEEN_SIDE;
                } else {
                    last_seen = DICE_SEEN_BONUS;
                }
            }
            _ => {
                // We're in a state that shouldn't flush anything.
                flush = false;
            }
        }

        // If we have a token that we need to flush, put it where it needs to go in
        // the dice object. If the token is an uppercase letter, it's a variable and
        // needs to go in the expression table. Otherwise, we try to parse it as a
        // number, where it is set directly as a value.
        let length = token_len(&token);
        if flush && length > 0 {
            let (value, is_variable) = if token[0].is_ascii_uppercase() {
                let name = CStr::from_bytes_with_nul(&token[..=length])
                    .expect("a token holds no interior NUL");
                (dice_add_variable(dice, name), true)
            } else {
                // `(int) strtol(token, NULL, 0)`
                (strtol_base_0(&token[..length]) as i32, false)
            };

            match last_seen {
                DICE_SEEN_BASE => {
                    dice.b = value;
                    dice.ex_b = is_variable;
                }
                DICE_SEEN_DICE => {
                    dice.x = value;
                    dice.ex_x = is_variable;
                }
                DICE_SEEN_SIDE => {
                    dice.y = value;
                    dice.ex_y = is_variable;
                }
                DICE_SEEN_BONUS => {
                    dice.m = value;
                    dice.ex_m = is_variable;
                }
                _ => {}
            }

            token = [0; DICE_TOKEN_SIZE + 1];
            token_end = 0;
        }
    }

    true
}

/// One component of `dice_random_value`: the number, or the value of the bound
/// expression (0 when none is bound). The C indexes the table with the stored value
/// whatever it is; an index outside it is that undefined read, a panic here.
fn component(
    dice: &Dice,
    expressed: bool,
    value: i32,
    resolve: &mut impl FnMut(&CStr) -> i32,
) -> i32 {
    if expressed {
        match &dice.expressions {
            Some(expressions) => {
                match &expressions[usize::try_from(value).expect("a variable index")].expression {
                    Some(expression) => expression_evaluate_with(expression, resolve),
                    None => 0,
                }
            }
            None => 0,
        }
    } else {
        value
    }
}

/// Extract a random_value by evaluating any bound expressions.
///
/// \param dice is the object to get the random_value from.
/// \param v is the random_value to place the values into.
/// Port of `src/z-dice.c:dice_random_value:506-546`.
pub fn dice_random_value(dice: &Dice, v: Option<&mut RandomValue>) {
    let Some(v) = v else {
        return;
    };

    *v = dice_random_value_with(dice, |name| {
        panic!("a resolver is required for named expression base {name:?}")
    });
}

/// Resolve named components from the caller's context in dice-field order.
pub(crate) fn dice_random_value_with(
    dice: &Dice,
    mut resolve: impl FnMut(&CStr) -> i32,
) -> RandomValue {
    RandomValue {
        base: component(dice, dice.ex_b, dice.b, &mut resolve),
        dice: component(dice, dice.ex_x, dice.x, &mut resolve),
        sides: component(dice, dice.ex_y, dice.y, &mut resolve),
        m_bonus: component(dice, dice.ex_m, dice.m, &mut resolve),
    }
}

/// Fully evaluates the dice object, using randcalc(). The random_value used is
/// returned if desired.
///
/// \param dice is the dice object to evaluate.
/// \param level is the level value that is passed to randcalc().
/// \param asp is the aspect that is passed to randcalc().
/// \param v is a pointer used to return the random_value used.
/// Port of `src/z-dice.c:dice_evaluate:557-570`.
pub fn dice_evaluate(
    rng: &mut Rng,
    dice: &Dice,
    level: i32,
    asp: Aspect,
    v: Option<&mut RandomValue>,
) -> i32 {
    let mut rv = RandomValue::default();
    dice_random_value(dice, Some(&mut rv));

    if let Some(v) = v {
        *v = rv;
    }

    randcalc(rng, rv, level, asp)
}

/// Evaluates the dice object, using damroll() (base + XdY). The random_value
/// used is returned if desired.
///
/// \param dice is the dice object to evaluate.
/// \param v is a pointer used to return the random_value used.
/// Port of `src/z-dice.c:dice_roll:579-592`.
pub fn dice_roll(rng: &mut Rng, dice: &Dice, v: Option<&mut RandomValue>) -> i32 {
    let mut rv = RandomValue::default();
    dice_random_value(dice, Some(&mut rv));

    if let Some(v) = v {
        *v = rv;
    }

    rv.base.wrapping_add(damroll(rng, rv.dice, rv.sides))
}

/// Test the dice object against the given values.
/// Port of `src/z-dice.c:dice_test_values:597-606`.
pub fn dice_test_values(dice: &Dice, base: i32, dice_count: i32, sides: i32, bonus: i32) -> bool {
    let mut success = true;
    success &= dice.b == base;
    success &= dice.x == dice_count;
    success &= dice.y == sides;
    success &= dice.m == bonus;
    success
}

/// Check that the dice object has the given variables for the component.
/// Port of `src/z-dice.c:dice_test_variables:611-640`.
pub fn dice_test_variables(
    dice: &Dice,
    base: Option<&CStr>,
    dice_name: Option<&CStr>,
    sides: Option<&CStr>,
    bonus: Option<&CStr>,
) -> bool {
    let mut success = true;

    let Some(expressions) = dice.expressions.as_ref() else {
        return false;
    };

    // the component's variable is `expected`, by case-insensitive name
    let has = |expressed: bool, value: i32, expected: Option<&CStr>| match expected {
        None => !expressed,
        Some(name) => {
            expressed
                && value >= 0
                && my_stricmp(
                    expressions[value as usize]
                        .name
                        .as_deref()
                        .expect("a bound variable has a name"),
                    name,
                ) == 0
        }
    };
    success &= has(dice.ex_b, dice.b, base);
    success &= has(dice.ex_x, dice.x, dice_name);
    success &= has(dice.ex_y, dice.y, sides);
    success &= has(dice.ex_m, dice.m, bonus);

    success
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::base::expression::{
        expression_add_operations_string, expression_new, expression_set_base_value,
    };

    fn parsed(text: &str) -> (Dice, bool) {
        let mut dice = dice_new();
        let c = CString::new(text).unwrap();
        let ok = dice_parse_string(Some(&mut dice), Some(&c));
        (dice, ok)
    }

    #[test]
    fn numbers_are_read_by_strtol_with_base_zero() {
        // a leading zero is octal; a digit past the base ends the number
        for (text, base) in [
            ("010", 8),
            ("0", 0),
            ("08", 0),
            ("007", 7),
            ("-010", -8),
            ("-0", 0),
            ("9", 9),
        ] {
            let (dice, ok) = parsed(text);
            assert!(ok, "{text}");
            assert_eq!(dice.b, base, "{text}");
        }
        // a sign with nothing after it converts nothing
        let (dice, ok) = parsed("-");
        assert!(ok && dice.b == 0);
        // sixteen digits is the longest token; a longer one is clipped to sixteen
        let (dice, ok) = parsed("12345678901234567890");
        assert!(ok);
        assert_eq!(dice.b, 1234567890123456_i64 as i32);
        // a huge value saturates in the long and is then cut to an int
        assert_eq!(strtol_base_0(b"99999999999999999999"), i64::MAX);
        assert_eq!(strtol_base_0(b"-99999999999999999999"), i64::MIN);
    }

    #[test]
    fn the_parser_ignores_characters_it_has_no_input_for() {
        // 'x' and '.' are not inputs: the state is unchanged and the parse goes on
        let (dice, ok) = parsed("1x+2.d3");
        assert!(ok);
        assert!(dice_test_values(&dice, 1, 2, 3, 0));
        // whitespace of every kind is skipped
        let (dice, ok) = parsed("1\t+\n2\x0bd\x0c3\r");
        assert!(ok);
        assert!(dice_test_values(&dice, 1, 2, 3, 0));
    }

    #[test]
    fn a_reused_object_forgets_the_last_parse() {
        let mut dice = dice_new();
        assert!(dice_parse_string(Some(&mut dice), Some(c"$A+2d3")));
        assert!(dice_test_variables(&dice, Some(c"a"), None, None, None));
        assert!(dice_parse_string(Some(&mut dice), Some(c"5")));
        assert!(dice_test_values(&dice, 5, 0, 0, 0));
        assert!(!dice.ex_b);
        // a failed parse leaves what it reset: nothing from the first parse
        assert!(!dice_parse_string(Some(&mut dice), Some(c"+")));
        assert!(dice_test_values(&dice, 0, 0, 0, 0));
        // NULL arguments are refused before anything is reset
        assert!(!dice_parse_string(None, Some(c"1")));
        assert!(!dice_parse_string(Some(&mut dice), None));
    }

    #[test]
    fn variable_names_are_case_insensitive_and_shared() {
        let mut dice = dice_new();
        assert!(dice_parse_string(Some(&mut dice), Some(c"$X+$Xd$X")));
        // one slot for the three uses
        assert!(dice.ex_b && dice.ex_x && dice.ex_y);
        assert_eq!((dice.b, dice.x, dice.y), (0, 0, 0));
        assert!(dice_test_variables(
            &dice,
            Some(c"x"),
            Some(c"X"),
            Some(c"x"),
            None
        ));
        assert!(!dice_test_variables(
            &dice,
            Some(c"Y"),
            Some(c"X"),
            Some(c"X"),
            None
        ));
        // a dice object without variables fails the variable test
        let (plain, _) = parsed("1+2d3");
        assert!(!dice_test_variables(&plain, None, None, None, None));
    }

    #[test]
    fn a_name_is_clipped_to_the_token_size() {
        let (dice, ok) = parsed("$ABCDEFGHIJKLMNOPQRSTUVWXYZ");
        assert!(ok);
        let name = dice.expressions.as_ref().unwrap()[0].name.as_ref().unwrap();
        assert_eq!(name.to_bytes(), b"ABCDEFGHIJKLMNOP");
    }

    #[test]
    fn binding_needs_a_known_name_and_copies_the_expression() {
        let mut expression = expression_new();
        expression_set_base_value(&mut expression, Some(|| 7));
        expression_add_operations_string(Some(&mut expression), Some("+ 1"));
        let mut dice = dice_new();
        // no variables yet: the table does not exist
        assert_eq!(dice_bind_expression(&mut dice, c"A", &expression), -1);
        assert!(dice_parse_string(Some(&mut dice), Some(c"$A+$Bd3")));
        assert_eq!(dice_bind_expression(&mut dice, c"b", &expression), 1);
        assert_eq!(dice_bind_expression(&mut dice, c"C", &expression), -1);
        let mut v = RandomValue::default();
        dice_random_value(&dice, Some(&mut v));
        // A is unbound: 0; B is bound: 7 + 1
        assert_eq!(
            v,
            RandomValue {
                base: 0,
                dice: 8,
                sides: 3,
                m_bonus: 0
            }
        );
        dice_random_value(&dice, None);
        dice_free(Some(dice));
        dice_free(None);
    }

    #[test]
    fn the_table_holds_four_variables() {
        // five distinct names do not fit, and the fifth takes the index -1
        let mut dice = dice_new();
        for (i, name) in [c"A", c"B", c"C", c"D"].iter().enumerate() {
            assert_eq!(dice_add_variable(&mut dice, name), i as i32);
        }
        assert_eq!(dice_add_variable(&mut dice, c"E"), -1);
        assert_eq!(dice_add_variable(&mut dice, c"d"), 3);
    }

    #[test]
    fn rolling_draws_the_dice_after_reading_the_components() {
        // base + damroll(dice, sides): the same draws as damroll on the same stream
        let (dice, ok) = parsed("5+3d6");
        assert!(ok);
        let mut a = Rng::default();
        a.rand_quick = true;
        a.rand_value = 77;
        let mut b = Rng::default();
        b.rand_quick = true;
        b.rand_value = 77;
        let mut v = RandomValue::default();
        assert_eq!(
            dice_roll(&mut a, &dice, Some(&mut v)),
            5 + damroll(&mut b, 3, 6)
        );
        assert_eq!(
            v,
            RandomValue {
                base: 5,
                dice: 3,
                sides: 6,
                m_bonus: 0
            }
        );
        assert_eq!(a.rand_value, b.rand_value);
    }
}
