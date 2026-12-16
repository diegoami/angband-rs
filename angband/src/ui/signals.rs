#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Temporarily modify whether certain signals have an effect.
///
/// \param on will, if true, disable certain signals' effects.  If false, those
/// signals' effects are restored.
///
/// The signals affected are those that are typically user-initiated, could
/// lead to denial of service (lock file left in place) or partially written
/// important data, and, if blocked or ignored still allow for normal execution
/// to proceed:  SIGINT, SIGQUIT, SIGTERM, and SIGTSTP.  Whether the signals
/// are only blocked from delivery or ignored depends on what the platform
/// allows.
/// Port of `src/ui-signals.c:signals_protect:287-337`.
pub fn signals_protect(on: bool) {
    todo!()
}
/// Prepare to handle the relevant signals
/// Port of `src/ui-signals.c:signals_init:343-431`.
pub fn signals_init(hup_disconnects: bool, tstp_default: bool) {
    todo!()
}
/// Suspend the user interface and then resume upon receiving SIGCONT.
/// Port of `src/ui-signals.c:signals_perform_deferred_suspend:460-485`.
pub fn signals_perform_deferred_suspend(terminals: &mut crate::types::state::Terminals) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
