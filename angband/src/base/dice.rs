#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Allocate and initialize a new dice object. Returns NULL if it was unable to
/// be created.
/// Port of `src/z-dice.c:dice_new:195-205`.
pub fn dice_new<'a>() -> Option<&'a mut crate::types::state::OpaqueDiceT> {
    todo!()
}
/// Deallocate a dice object.
/// Port of `src/z-dice.c:dice_free:210-224`.
pub fn dice_free(dice: Option<&mut crate::types::state::OpaqueDiceT>) {
    todo!()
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
pub fn dice_bind_expression(
    dice: Option<&mut crate::types::state::OpaqueDiceT>,
    name: Option<&std::ffi::CStr>,
    expression: Option<&crate::types::state::OpaqueExpressionT>,
) -> i32 {
    todo!()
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
pub fn dice_parse_string(
    game_state: &mut crate::types::state::GameState,
    dice: Option<&mut crate::types::state::OpaqueDiceT>,
    string: Option<&std::ffi::CStr>,
) -> bool {
    todo!()
}
/// Extract a random_value by evaluating any bound expressions.
///
/// \param dice is the object to get the random_value from.
/// \param v is the random_value to place the values into.
/// Port of `src/z-dice.c:dice_random_value:506-546`.
pub fn dice_random_value(
    dice: Option<&crate::types::state::OpaqueDiceT>,
    v: Option<&mut crate::types::misc::RandomValue>,
) {
    todo!()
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
    rng: &mut crate::types::state::Rng,
    dice: Option<&crate::types::state::OpaqueDiceT>,
    level: i32,
    asp: crate::types::state::OpaqueAspect,
    v: Option<&mut crate::types::misc::RandomValue>,
) -> i32 {
    todo!()
}
/// Evaluates the dice object, using damroll() (base + XdY). The random_value
/// used is returned if desired.
///
/// \param dice is the dice object to evaluate.
/// \param v is a pointer used to return the random_value used.
/// Port of `src/z-dice.c:dice_roll:579-592`.
pub fn dice_roll(
    rng: &mut crate::types::state::Rng,
    dice: Option<&crate::types::state::OpaqueDiceT>,
    v: Option<&mut crate::types::misc::RandomValue>,
) -> i32 {
    todo!()
}
/// Test the dice object against the given values.
/// Port of `src/z-dice.c:dice_test_values:597-606`.
pub fn dice_test_values(
    dice: Option<&crate::types::state::OpaqueDiceT>,
    base: i32,
    dice_count: i32,
    sides: i32,
    bonus: i32,
) -> bool {
    todo!()
}
/// Check that the dice object has the given variables for the component.
/// Port of `src/z-dice.c:dice_test_variables:611-640`.
pub fn dice_test_variables(
    dice: Option<&crate::types::state::OpaqueDiceT>,
    base: Option<&std::ffi::CStr>,
    dice_name: Option<&std::ffi::CStr>,
    sides: Option<&std::ffi::CStr>,
    bonus: Option<&std::ffi::CStr>,
) -> bool {
    todo!()
}
// END GENERATED SIGNATURE STUBS
