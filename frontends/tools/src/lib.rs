//! Generated C signature frame; see docs/STUBS.md.
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]
#![allow(dead_code, unused_variables)]

pub mod state;

// BEGIN GENERATED SIGNATURE STUBS

/// Usage:
///
/// angband -mspoil -- [-a fname] [-m fname] [-M fname] [-o fname] \
/// [-p] [-r fname] [-s seed]
///
/// -a fname  Write artifact spoilers to a file named fname.  If neither -p,
/// -r, nor -s are used, the artifacts will be the standard set.
/// -m fname  Write brief monster spoilers to a file named fname.
/// -M fname  Write extended monster spoilers to a file named fname.
/// -o fname  Write object spoilers to a file named fname.
/// -p        Use the artifacts associated with savefile set by main.c.
/// -r fname  Use the randart file, fname, as the source of the artifacts.
/// Overrides -p or -s.
/// -s seed   Use the given randart seed, a hexadecimal value without the
/// leading 0x, to generate the artifacts.  Causes the randart file
/// and log to be generated as well.  Overrides -p.
///
/// Bugs:
/// Would be nice to accept "-" as the file name and write the spoilers to
/// standard output in that case.  Given the current implementation in
/// wiz-spoil.c, that would require writing to a temporary file and then
/// copying the contents of that file to standard output.  Don't have temporary
/// file support in z-file.c so punting on that for now.
///
/// The functions in wiz-spoil.c don't provide any feedback about whether the
/// operation failed so the exit code will always indicate success even if there
/// was a problem.
/// Port of `src/main-spoil.c:init_spoil:169-372`.
pub fn init_spoil(
    paths: &mut crate::state::Paths,
    game_data: &mut crate::state::GameData,
    player: &mut angband::player::types::Player,
    chunk: &mut angband::types::cave::Chunk<
        angband::obj::types::Object,
        angband::mon::types::Monster,
    >,
    chunk_list: &mut crate::state::ChunkList,
    stores: &mut crate::state::Stores,
    lore: &mut crate::state::Lore,
    artifact_upkeep: &mut crate::state::ArtifactUpkeep,
    rng: &mut crate::state::Rng,
    messages: &mut crate::state::Messages,
    command_queue: &mut crate::state::CommandQueue,
    event_bus: &mut crate::state::EventBus,
    target: &mut angband::types::target::Target,
    game_state: &mut crate::state::GameState,
    save_reader: &mut angband::types::savefile::SaveReader,
    ui: &mut dyn crate::state::Ui,
    log: &mut dyn crate::state::Log,
    argc: i32,
    argv: Option<&mut Option<&mut std::ffi::CStr>>,
) -> angband::types::misc::Errr {
    todo!()
}
// END GENERATED SIGNATURE STUBS
