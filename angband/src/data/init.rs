#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::constants::{
    cleanup_constants, finish_parse_constants, init_parse_constants, run_parse_constants,
};
use super::datafile::{
    grab_name, run_parser_with_contextual_finish, FileParseError, FileParserContext,
};
use super::parser::{parser_getint, parser_getsym, parser_hasval, Parser, ParserError};
use crate::base::util::{quit, Log, Quit};
use crate::game::event::event_signal_message;
use crate::list::effects::EF_COUNT;
use crate::obj::types::Effect;
use crate::rules::effects::{effect_subtype, EffectLookupContext};
use crate::types::event::GameEventType;
use crate::types::misc::AngbandConstants;
use crate::types::state::EventBus;
use std::ffi::CStr;

/// Effect names from the table at `src/init.c:135-141`.
const EFFECT_NAMES: [&CStr; EF_COUNT + 2] = {
    let mut names = [c"MAX"; EF_COUNT + 2];
    names[0] = c"NONE";
    let mut index = 1;
    macro_rules! add_name {
        ($name:ident, $($metadata:tt)*) => {
            names[index] =
                match CStr::from_bytes_with_nul(concat!(stringify!($name), "\0").as_bytes()) {
                    Ok(name) => name,
                    Err(_) => panic!("effect name has an invalid terminator"),
                };
            index += 1;
        };
    }
    crate::list_effects_entries!(add_name);
    assert!(index == EF_COUNT + 1);
    names
};

/// Port of `src/init.c:grab_effect_data:175-206`.
pub fn grab_effect_data<T>(
    p: &Parser<T>,
    effect: &mut Effect,
    context: &mut EffectLookupContext<'_>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let name = parser_getsym(p, log, c"eff")?;
    let mut index = 0;
    let result = grab_name(
        context.messages,
        context.event_bus,
        c"effect",
        name,
        &EFFECT_NAMES,
        EFFECT_NAMES.len() as i32,
        &mut index,
    );
    if result != ParserError::None {
        return Ok(ParserError::InvalidEffect);
    }
    effect.index = u16::try_from(index).expect("effect kind fits in the effect record");

    if parser_hasval(p, c"type") {
        let subtype = effect_subtype(index, Some(parser_getsym(p, log, c"type")?), context);
        if subtype < 0 {
            return Ok(ParserError::InvalidValue);
        }
        effect.subtype = subtype;
    }
    if parser_hasval(p, c"radius") {
        effect.radius = parser_getint(p, log, c"radius")?;
    }
    if parser_hasval(p, c"other") {
        effect.other = parser_getint(p, log, c"other")?;
    }
    Ok(ParserError::None)
}

#[test]
fn shared_effect_parser_keeps_field_values_and_first_error() {
    use crate::base::util::TextHooks;
    use crate::data::parser::{ignored, parser_new, parser_parse, parser_reg};
    use crate::game::message::{message_str, messages_init};
    use crate::list::effects::{EF_CURE, EF_SPOT};
    use crate::list::projections::PROJ_LIGHT_WEAK;
    use crate::types::state::{EventBus, Messages};

    struct TestLog;
    impl Log for TestLog {}

    let mut messages = Messages::default();
    messages_init(&mut messages);
    let mut event_bus = EventBus::default();
    let mut context = EffectLookupContext {
        shapes: &[],
        summons: &[],
        messages: &mut messages,
        event_bus: &mut event_bus,
    };
    let mut p = parser_new::<()>();
    assert_eq!(
        parser_reg(
            &mut p,
            c"effect sym eff ?sym type ?int radius ?int other",
            ignored
        ),
        0
    );
    let mut log = TestLog;
    let text = TextHooks::default();

    assert_eq!(
        parser_parse(&mut p, c"effect:SPOT:LIGHT_WEAK:2:10", &text, &mut log).unwrap(),
        ParserError::None
    );
    let mut effect = Effect::default();
    assert_eq!(
        grab_effect_data(&p, &mut effect, &mut context, &mut log).unwrap(),
        ParserError::None
    );
    assert_eq!(
        (
            i32::from(effect.index),
            effect.subtype,
            effect.radius,
            effect.other
        ),
        (EF_SPOT, PROJ_LIGHT_WEAK, 2, 10)
    );

    assert_eq!(
        parser_parse(&mut p, c"effect:CURE:XYZZY:8", &text, &mut log).unwrap(),
        ParserError::None
    );
    let mut effect = Effect::default();
    assert_eq!(
        grab_effect_data(&p, &mut effect, &mut context, &mut log).unwrap(),
        ParserError::InvalidValue
    );
    assert_eq!((i32::from(effect.index), effect.radius), (EF_CURE, 0));

    assert_eq!(
        parser_parse(&mut p, c"effect:XYZZY", &text, &mut log).unwrap(),
        ParserError::None
    );
    assert_eq!(
        grab_effect_data(&p, &mut effect, &mut context, &mut log).unwrap(),
        ParserError::InvalidEffect
    );
    assert_eq!(message_str(context.messages, 0), c"Unknown effect 'XYZZY'.");
}

/// Initialize game constants before loading the other data files.
/// Port of `src/init.c:init_game_constants:1076-1081`.
pub fn init_game_constants(
    event_bus: &mut EventBus,
    context: &mut FileParserContext<'_>,
) -> Result<AngbandConstants, Quit> {
    event_signal_message(
        event_bus,
        GameEventType::EVENT_INITSTATUS,
        0,
        Some("Initializing constants"),
    );
    match run_parser_with_contextual_finish(
        c"constants",
        init_parse_constants,
        run_parse_constants,
        context,
        |p, context| finish_parse_constants(p, context.log),
    ) {
        Ok(constants) => Ok(constants),
        Err(FileParseError::Parse(_)) => {
            Err(quit(context.log, Some(c"Cannot initialize constants.")))
        }
        Err(FileParseError::Quit(request)) => Err(request),
    }
}

/// Release the loaded constants (`src/init.c:cleanup_game_constants:1086-1089`).
pub fn cleanup_game_constants(data: AngbandConstants) {
    let mut constants = data;
    cleanup_constants(&mut constants);
}

// BEGIN GENERATED SIGNATURE STUBS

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
/// Initialize just the internal arrays.
/// This should be callable by the test suite, without relying on input, or
/// anything to do with a user or savefiles.
///
/// Assumption: Paths are set up correctly before calling this function.
/// Rust ownership signature.
/// Port of `src/init.c:init_arrays:4472-4483`.
pub fn init_arrays(
    event_bus: &mut crate::types::state::EventBus,
    game_data: &mut crate::types::state::GameData,
    game_state: &mut crate::types::state::GameState,
    context: &mut FileParserContext<'_>,
) -> Result<(), crate::data::datafile::FileParseError> {
    todo!()
}
/// Free all the internal arrays
/// Rust ownership signature.
/// Port of `src/init.c:cleanup_arrays:4488-4496`.
pub fn cleanup_arrays(
    game_data: &mut crate::types::state::GameData,
    game_state: &mut crate::types::state::GameState,
) {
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
/// Rust ownership signature.
/// Port of `src/init.c:init_angband:4550-4575`.
pub fn init_angband(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    rng: &mut crate::types::state::Rng,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
) -> Result<(), crate::data::datafile::FileParseError> {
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
