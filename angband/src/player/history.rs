#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Clear any existing history.
/// Port of `src/player-history.c:history_clear:56-67`.
pub fn history_clear(p: Option<&mut crate::player::types::Player>) {
    todo!()
}
/// Add an entry with text `text` to the history list, with type `type`
/// ("HIST_xxx" in player-history.h), and artifact number `id` (0 for
/// everything else).
///
/// Return true on success.
/// Port of `src/player-history.c:history_add_full:76-105`.
pub fn history_add_full(
    p: Option<&mut crate::player::types::Player>,
    r#type: Option<&mut crate::types::misc::Bitflag>,
    aidx: i32,
    dlev: i32,
    clev: i32,
    turnno: i32,
    text: Option<&std::ffi::CStr>,
) -> bool {
    todo!()
}
/// Adds an entry to the history ledger.
/// Port of `src/player-history.c:history_add:127-134`.
pub fn history_add(
    p: Option<&mut crate::player::types::Player>,
    text: Option<&std::ffi::CStr>,
    r#type: i32,
) -> bool {
    todo!()
}
/// Returns true if the artifact is KNOWN in the history log.
/// Port of `src/player-history.c:history_is_artifact_known:139-153`.
pub fn history_is_artifact_known(
    p: Option<&mut crate::player::types::Player>,
    artifact: Option<&crate::obj::types::Artifact>,
) -> bool {
    todo!()
}
/// Add an artifact to the history log.
///
/// Call this to add an artifact to the history list or make the history
/// entry visible.
/// Port of `src/player-history.c:history_find_artifact:223-241`.
pub fn history_find_artifact(
    game_data: &mut crate::types::state::GameData,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
    artifact: Option<&crate::obj::types::Artifact>,
) {
    todo!()
}
/// Mark artifact number `id` as lost forever.
/// Port of `src/player-history.c:history_lose_artifact:246-266`.
pub fn history_lose_artifact(
    game_data: &mut crate::types::state::GameData,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
    artifact: Option<&crate::obj::types::Artifact>,
) {
    todo!()
}
/// Convert all ARTIFACT_UNKNOWN history items to HIST_ARTIFACT_KNOWN.
/// Use only after player retirement/death for the final character dump.
/// Port of `src/player-history.c:history_unmask_unknown:272-283`.
pub fn history_unmask_unknown(p: Option<&mut crate::player::types::Player>) {
    todo!()
}
/// Present a copy of the history fot UI use
/// Port of `src/player-history.c:history_get_list:288-294`.
pub fn history_get_list(
    p: Option<&mut crate::player::types::Player>,
    list: Option<&mut Option<&mut crate::player::types::HistoryInfo>>,
) -> usize {
    todo!()
}
/// Expand a user-supplied note in the history.
///
/// \param note is the text of the note.
/// \param p points to the player who made the note.
/// \param buf is the buffer to hold the expanded note.  May be NULL, in which
/// case a static buffer will be used.
/// \param len is the length of buf.  It is ignored if buf is NULL.  For a note
/// which is at most n (currently 80 for struct history_info's event field)
/// character long, a buffer with at least PLAYER_NAME_LEN + 6 + n characters
/// including the terminating NULL will hold the expanded note without
/// truncation.
/// \param use_prefix will, if true, prepend the expanded note with "-- ".
/// \return to the pointer to the beginning of the expanded note.
///
/// Notes that begin with "/say " will have that replaced by 'x says: "' where
/// x is p->full_name and will have a double quote appended to the end of the
/// note.  Notes that begin with "/me" will have that replaced by p->full_name.
/// All others will have the text of the note prepended with "Note: ".
/// Port of `src/player-history.c:history_expand_user_input:316-335`.
pub fn history_expand_user_input<'a>(
    game_state: &'a mut crate::types::state::GameState,
    note: Option<&'a std::ffi::CStr>,
    p: Option<&'a crate::player::types::Player>,
    buf: Option<&'a mut std::ffi::CStr>,
    len: usize,
    use_prefix: bool,
) -> Option<&'a std::ffi::CStr> {
    todo!()
}
// END GENERATED SIGNATURE STUBS
