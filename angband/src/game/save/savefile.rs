#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Tell the UI something about loading the game.
/// Port of `src/savefile.c:note:180-183`.
pub fn note(event_bus: &mut crate::types::state::EventBus, message: Option<&std::ffi::CStr>) {
    todo!()
}
/// ------------------------------------------------------------------------
/// Accessor functions
/// ------------------------------------------------------------------------
/// Port of `src/savefile.c:wr_byte:224-227`.
pub fn wr_byte(save_writer: &mut crate::types::savefile::SaveWriter, v: u8) {
    todo!()
}
/// Port of `src/savefile.c:wr_u16b:229-233`.
pub fn wr_u16b(save_writer: &mut crate::types::savefile::SaveWriter, v: u16) {
    todo!()
}
/// Port of `src/savefile.c:wr_s16b:235-238`.
pub fn wr_s16b(save_writer: &mut crate::types::savefile::SaveWriter, v: i16) {
    todo!()
}
/// Port of `src/savefile.c:wr_u32b:240-246`.
pub fn wr_u32b(save_writer: &mut crate::types::savefile::SaveWriter, v: u32) {
    todo!()
}
/// Port of `src/savefile.c:wr_s32b:248-251`.
pub fn wr_s32b(save_writer: &mut crate::types::savefile::SaveWriter, v: i32) {
    todo!()
}
/// Port of `src/savefile.c:wr_string:253-261`.
pub fn wr_string(
    save_writer: &mut crate::types::savefile::SaveWriter,
    str: Option<&std::ffi::CStr>,
) {
    todo!()
}
/// Reading bits
/// Port of `src/savefile.c:rd_byte:264-267`.
pub fn rd_byte(
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
    ip: Option<&mut u8>,
) {
    todo!()
}
/// Port of `src/savefile.c:rd_u16b:269-273`.
pub fn rd_u16b(
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
    ip: Option<&mut u16>,
) {
    todo!()
}
/// Port of `src/savefile.c:rd_s16b:275-278`.
pub fn rd_s16b(
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
    ip: Option<&mut i16>,
) {
    todo!()
}
/// Port of `src/savefile.c:rd_u32b:280-286`.
pub fn rd_u32b(
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
    ip: Option<&mut u32>,
) {
    todo!()
}
/// Port of `src/savefile.c:rd_s32b:288-291`.
pub fn rd_s32b(
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
    ip: Option<&mut i32>,
) {
    todo!()
}
/// Port of `src/savefile.c:rd_string:293-306`.
pub fn rd_string(
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
    str: Option<&mut std::ffi::CStr>,
    max: i32,
) {
    todo!()
}
/// Port of `src/savefile.c:strip_bytes:308-312`.
pub fn strip_bytes(
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
    n: i32,
) {
    todo!()
}
/// Port of `src/savefile.c:pad_bytes:314-317`.
pub fn pad_bytes(save_writer: &mut crate::types::savefile::SaveWriter, n: i32) {
    todo!()
}
/// Attempt to save the player in a savefile
/// Port of `src/savefile.c:savefile_save:385-449`.
pub fn savefile_save(
    paths: &crate::types::state::Paths,
    player: &crate::player::types::Player,
    rng: &mut crate::types::state::Rng,
    game_state: &mut crate::types::state::GameState,
    save_writer: &mut crate::types::savefile::SaveWriter,
    path: Option<&std::ffi::CStr>,
) -> bool {
    todo!()
}
/// Try to get the 'description' block from a savefile.  Fail gracefully.
/// Port of `src/savefile.c:savefile_get_description:599-626`.
pub fn savefile_get_description<'a>(
    save_reader: &'a mut crate::types::savefile::SaveReader,
    path: Option<&'a std::ffi::CStr>,
) -> Option<&'a std::ffi::CStr> {
    todo!()
}
/// Load a savefile.
/// Port of `src/savefile.c:savefile_load:632-680`.
pub fn savefile_load(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
    path: Option<&std::ffi::CStr>,
    cheat_death: bool,
) -> bool {
    todo!()
}
/// Fill the given buffer with the panic save equivalent for a savefile.
///
/// \param buf Is the buffer to fill.  The result wil be an empty string if
/// the result can't fit in the given buffer or the savefile name or panic
/// save directory are invalid.
/// \param len Is the maximum number of characters that the buffer can hold.
/// \param path Is the name of the savefile to use.  The storage for that must
/// not overlap buffer.
/// Port of `src/savefile.c:savefile_get_panic_name:693-702`.
pub fn savefile_get_panic_name(
    paths: &crate::types::state::Paths,
    buf: Option<&mut std::ffi::CStr>,
    len: usize,
    path: Option<&std::ffi::CStr>,
) {
    todo!()
}
/// Port of `src/savefile.h:rd_monster_groups:104-104`.
pub fn rd_monster_groups() -> i32 {
    todo!()
}
/// Port of `src/savefile.h:wr_randarts:123-123`.
pub fn wr_randarts() {
    todo!()
}
/// Port of `src/savefile.h:wr_monster_groups:130-130`.
pub fn wr_monster_groups() {
    todo!()
}
/// Port of `src/savefile.h:wr_ghost:131-131`.
pub fn wr_ghost() {
    todo!()
}
// END GENERATED SIGNATURE STUBS
