#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Allocate and initialize a new expression object. Returns NULL if it was
/// unable to be created.
/// Port of `src/z-expression.c:expression_new:140-159`.
pub fn expression_new<'a>() -> Option<&'a mut crate::types::state::OpaqueExpressionT> {
    todo!()
}
/// Deallocate an expression object.
/// Port of `src/z-expression.c:expression_free:164-175`.
pub fn expression_free(expression: Option<&mut crate::types::state::OpaqueExpressionT>) {
    todo!()
}
/// Return a deep copy of the given expression.
/// Port of `src/z-expression.c:expression_copy:180-211`.
pub fn expression_copy(
    source: Option<&crate::types::state::OpaqueExpressionT>,
) -> Option<&mut crate::types::state::OpaqueExpressionT> {
    todo!()
}
/// Set the base value function that the operations operate on.
/// Port of `src/z-expression.c:expression_set_base_value:216-220`.
pub fn expression_set_base_value(
    expression: Option<&mut crate::types::state::OpaqueExpressionT>,
    function: Option<&dyn Fn() -> i32>,
) {
    todo!()
}
/// Evaluate the given expression. If the base value function is NULL,
/// expression is evaluated from zero.
/// Port of `src/z-expression.c:expression_evaluate:226-257`.
pub fn expression_evaluate(expression: Option<&crate::types::state::OpaqueExpressionT>) -> i32 {
    todo!()
}
/// Parse a string and add operations and operands to an expression.
///
/// The string must be in prefix notation and must start with an operator.
/// Basic operators (add, subtract, multiply, and divide) can have multiple
/// operands after the operator. Unary operators (negation) must be followed
/// by another operator. Parsing is done using a state table which is
/// contained in the function.
///
/// \param expression is an initialized expression object.
/// \param string is the string to be parsed.
/// \return The number of operations added to the expression or an error (expression_err_e).
/// Port of `src/z-expression.c:expression_add_operations_string:287-397`.
pub fn expression_add_operations_string(
    game_state: &mut crate::types::state::GameState,
    expression: Option<&mut crate::types::state::OpaqueExpressionT>,
    string: Option<&std::ffi::CStr>,
) -> i16 {
    todo!()
}
/// Test to make sure that the deep copy from expression_copy() is equal in value
/// Port of `src/z-expression.c:expression_test_copy:402-425`.
pub fn expression_test_copy(
    a: Option<&crate::types::state::OpaqueExpressionT>,
    b: Option<&crate::types::state::OpaqueExpressionT>,
) -> bool {
    todo!()
}
// END GENERATED SIGNATURE STUBS
