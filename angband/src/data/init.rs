#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Port of `src/init.c:grab_effect_data:175-206`.
pub fn grab_effect_data(
    game_data: &crate::types::state::GameData,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
    effect: Option<&mut crate::obj::types::Effect>,
) -> crate::types::misc::Errr {
    todo!()
}
/// Find the default paths to all of our important sub-directories.
///
/// All of the sub-directories should, for a single-user install, be
/// located inside the main directory, whose location is very system-dependent.
/// For shared installations, typically on Unix or Linux systems, the
/// directories may be scattered - see config.h for more info.
///
/// This function takes buffers, holding the paths to the "config", "lib",
/// and "data" directories (for example, those could be "/etc/angband/",
/// "/usr/share/angband", and "/var/games/angband").  Some system-dependent
/// expansion/substitution may be done when copying those base paths to the
/// paths Angband uses:  see path_process() in z-file.c for details (Unix
/// implementations, for instance, try to replace a leading ~ or ~username with
/// the path to a home directory).
///
/// Various command line options may allow some of the important
/// directories to be changed to user-specified directories, most
/// importantly, the "scores" and "user" and "save" directories,
/// but this is done after this function, see "main.c".
///
/// In general, the initial path should end in the appropriate "PATH_SEP"
/// string.  All of the "sub-directory" paths (created below or supplied
/// by the user) will NOT end in the "PATH_SEP" string, see the special
/// "path_build()" function in "util.c" for more information.
///
/// First we free all the strings, since this is known
/// to succeed even if the strings have not been allocated yet,
/// as long as the variables start out as "NULL".  This allows
/// this function to be called multiple times, for example, to
/// try several base "path" values until a good one is found.
/// Port of `src/init.c:init_file_paths:311-400`.
pub fn init_file_paths(
    paths: &mut crate::types::state::Paths,
    configpath: Option<&std::ffi::CStr>,
    libpath: Option<&std::ffi::CStr>,
    datapath: Option<&std::ffi::CStr>,
) {
    todo!()
}
/// Create any missing directories. We create only those dirs which may be
/// empty (user/, save/, scores/, info/, help/). The others are assumed
/// to contain required files and therefore must exist at startup
/// (edit/, pref/, file/, xtra/).
///
/// ToDo: Only create the directories when actually writing files.
/// Port of `src/init.c:create_needed_dirs:411-429`.
pub fn create_needed_dirs(
    paths: &crate::types::state::Paths,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
) {
    todo!()
}
/// Initialize game constants.
///
/// Assumption: Paths are set up correctly before calling this function.
/// Port of `src/init.c:init_game_constants:1076-1081`.
pub fn init_game_constants(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
) {
    todo!()
}
/// Initialize just the internal arrays.
/// This should be callable by the test suite, without relying on input, or
/// anything to do with a user or savefiles.
///
/// Assumption: Paths are set up correctly before calling this function.
/// Port of `src/init.c:init_arrays:4472-4483`.
pub fn init_arrays(
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
) {
    todo!()
}
/// Free all the internal arrays
/// Port of `src/init.c:cleanup_arrays:4488-4496`.
pub fn cleanup_arrays() {
    todo!()
}
/// Initialise Angband's data stores and allocate memory for structures,
/// etc, so that the game can get started.
///
/// The only input/output in this file should be via event_signal_string().
/// We cannot rely on any particular UI as this part should be UI-agnostic.
/// We also cannot rely on anything else having being initialised into any
/// particular state.  Which is why you'd be calling this function in the
/// first place.
///
/// Old comment, not sure if still accurate:
/// Note that the "graf-xxx.prf" file must be loaded separately,
/// if needed, in the first (?) pass through "TERM_XTRA_REACT".
/// Port of `src/init.c:init_angband:4550-4575`.
pub fn init_angband(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    rng: &mut crate::types::state::Rng,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
) -> bool {
    todo!()
}
/// Free all the stuff initialised in init_angband()
/// Port of `src/init.c:cleanup_angband:4580-4631`.
pub fn cleanup_angband(
    paths: &mut crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    chunk_list: &mut crate::types::state::ChunkList,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
