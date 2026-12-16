#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Output some text.
///
/// Amongst other things, this should use the message package so that ports can
/// display e.g. a debugging window, or send the output to file.
/// Port of `src/debug.c:debug:42-55`.
pub fn debug(
    game_state: &crate::types::state::GameState,
    fmt: Option<&std::ffi::CStr>,
    args: &[crate::types::state::VariadicArg],
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
