#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::activation::load_activation;
use super::artifact::{load_artifacts, ArtifactLookups};
use super::blow_effects::load_blow_effects;
use super::blow_methods::load_blow_methods;
use super::body::{finish_parse_body, init_parse_body, run_parse_body};
use super::brand::{finish_parse_brand, init_parse_brand, run_parse_brand};
use super::chest_trap::load_chest_trap;
use super::class::{load_classes, ClassLookups};
use super::constants::{
    cleanup_constants, finish_parse_constants, init_parse_constants, run_parse_constants,
};
use super::curse::load_curse;
use super::datafile::{
    grab_name, run_parser_with_contextual_finish, FileParseError, FileParserContext,
};
use super::ego_item::{load_ego_items, EgoLookups};
use super::flavor::load_flavors;
use super::gamedata::{GameData, GameState};
use super::hints::{finish_parse_hints, init_parse_hints, run_parse_hints};
use super::history::load_history;
use super::lore::{load_lore, LoreTable};
use super::monster::{load_monsters, MonsterLookups};
use super::monster_base::{finish_parse_mon_base, init_parse_mon_base, run_parse_mon_base};
use super::monster_spell::load_monster_spells;
use super::names::{finish_parse_names, init_parse_names, run_parse_names};
use super::object::{load_object_kinds, ItemPropertyLookups, ObjectKindLookups};
use super::object_base::load_object_bases;
use super::object_property::load_object_property;
use super::option::{clean_options, init_options};
use super::p_race::load_p_race;
use super::pain::{finish_parse_pain, init_parse_pain, run_parse_pain};
use super::parser::{parser_getint, parser_getsym, parser_hasval, Parser, ParserError};
use super::pit::load_pits;
use super::player_property::load_player_property;
use super::player_timed::load_player_timed;
use super::projection::{finish_parse_projection, init_parse_projection, run_parse_projection};
use super::quest::load_quest;
use super::realm::{finish_parse_realm, init_parse_realm, run_parse_realm};
use super::shape::load_shape;
use super::slay::load_slay;
use super::store::StoreLookups;
use super::summon::load_summons;
use super::terrain::load_terrain;
use super::trap::load_trap;
use super::world::load_world;
use crate::base::color::Colors;
use crate::base::file::{path_build, StdHost};
use crate::base::quark::{quarks_free, quarks_init};
use crate::base::rand::rand_init;
use crate::base::util::TextHooks;
use crate::base::util::{quit, Log, Quit};
use crate::game::event::event_signal_message;
use crate::game::event::{event_remove_all_handlers, event_signal};
use crate::game::message::{messages_free, messages_init};
use crate::gen::generate::{cleanup_template_parser, run_template_parser, TemplateTables};
use crate::list::effects::EF_COUNT;
use crate::mon::list::monster_list_init;
use crate::mon::make::{cleanup_race_allocations, init_race_allocations};
use crate::obj::ignore::{cleanup_ignore, init_ignore};
use crate::obj::knowledge::init_rune;
use crate::obj::list::object_list_init;
use crate::obj::make::{
    cleanup_ego_allocations, cleanup_kind_allocations, init_ego_allocations, init_kind_allocations,
};
use crate::obj::types::Effect;
use crate::rules::effects::{effect_subtype, EffectLookupContext};
use crate::rules::store::store_init;
use crate::types::event::GameEventType;
use crate::types::misc::AngbandConstants;
use crate::types::state::EventBus;
use crate::types::state::{Paths, Rng};
use std::ffi::CStr;
use std::ffi::CString;

/// Effect names from the table at `src/init.c:135-141`.
pub(crate) const EFFECT_NAMES: [&CStr; EF_COUNT + 2] = {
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
    paths: &mut Paths,
    configpath: Option<&CStr>,
    libpath: Option<&CStr>,
    datapath: Option<&CStr>,
) {
    fn directory(base: Option<&CStr>, name: &CStr) -> CString {
        let mut buffer = [0; 1024];
        path_build(&StdHost, &mut buffer, 1024, base, Some(name));
        CStr::from_bytes_until_nul(&buffer)
            .expect("path buffer")
            .to_owned()
    }

    let user = directory(datapath, c"user");
    let archive = directory(Some(&user), c"archive");
    *paths = Paths {
        gamedata: directory(configpath, c"gamedata"),
        customize: directory(configpath, c"customize"),
        help: directory(libpath, c"help"),
        screens: directory(libpath, c"screens"),
        fonts: directory(libpath, c"fonts"),
        tiles: directory(libpath, c"tiles"),
        sounds: directory(libpath, c"sounds"),
        icons: directory(libpath, c"icons"),
        user,
        save: directory(datapath, c"save"),
        panic: directory(datapath, c"panic"),
        scores: directory(datapath, c"scores"),
        archive,
    };
}

/// Create any missing directories. We create only those dirs which may be
/// empty (user/, save/, scores/, info/, help/). The others are assumed
/// to contain required files and therefore must exist at startup
/// (edit/, pref/, file/, xtra/).
///
/// ToDo: Only create the directories when actually writing files.
/// Port of `src/init.c:create_needed_dirs:411-429`.
pub fn create_needed_dirs(paths: &Paths, log: &mut dyn Log) -> Result<(), Quit> {
    for directory in [
        &paths.user,
        &paths.save,
        &paths.panic,
        &paths.scores,
        &paths.archive,
    ] {
        let mut path = [0; 512];
        path_build(&StdHost, &mut path, 512, Some(directory), Some(c""));
        let directory = CStr::from_bytes_until_nul(&path).expect("directory path");
        if !crate::base::file::dir_create(directory) {
            let mut buffer = crate::base::form::FormatBuffer::default();
            let message = crate::base::form::format(
                &mut buffer,
                Some(c"Cannot create '%s'"),
                &[crate::types::state::VariadicArg::Text(directory.to_owned())],
            );
            return Err(quit(log, Some(message)));
        }
    }
    Ok(())
}

/// Initialize just the internal arrays.
/// This should be callable by the test suite, without relying on input, or
/// anything to do with a user or savefiles.
///
/// Assumption: Paths are set up correctly before calling this function.
/// Port of `src/init.c:init_arrays:4472-4483`.
pub fn init_arrays(
    event_bus: &mut EventBus,
    game_data: &mut GameData,
    game_state: &mut GameState,
    context: &mut FileParserContext<'_>,
) -> Result<(), FileParseError> {
    let colors = Colors::default();
    let data = game_data;
    let constants = &mut data.constants;
    let messages = &mut game_state.messages;

    macro_rules! read_table {
        ($name:literal, $reader:expr) => {{
            event_signal_message(
                event_bus,
                GameEventType::EVENT_INITSTATUS,
                0,
                Some(concat!("Initializing ", $name, "...")),
            );
            match $reader {
                Ok(table) => table,
                Err(FileParseError::Parse(_)) => {
                    let message = CStr::from_bytes_with_nul(
                        concat!("Cannot initialize ", $name, ".\0").as_bytes(),
                    )
                    .expect("array initialization message");
                    return Err(FileParseError::Quit(quit(context.log, Some(message))));
                }
                Err(error) => return Err(error),
            }
        }};
    }

    macro_rules! effects {
        ($shapes:expr) => {
            EffectLookupContext {
                shapes: $shapes,
                summons: &data.summons.records,
                messages,
                event_bus,
            }
        };
    }

    // src/init.c:pl:4427-4465. The UI parsers run in M10.
    data.world = read_table!("world", load_world(context));
    data.projections = read_table!(
        "projections",
        run_parser_with_contextual_finish(
            c"projection",
            || init_parse_projection(&colors),
            run_parse_projection,
            context,
            |p, context| finish_parse_projection(p, constants, context.log),
        )
    );
    data.player_properties = read_table!(
        "player properties",
        load_player_property(&data.projections, context)
    );
    data.features = read_table!("features", load_terrain(&colors, constants, context));
    data.object_bases = Vec::from(read_table!(
        "object bases",
        load_object_bases(&colors, context)
    ));
    data.slays = read_table!("slays", load_slay(&data.monster_bases, constants, context));
    data.brands = read_table!(
        "brands",
        run_parser_with_contextual_finish(
            c"brand",
            init_parse_brand,
            run_parse_brand,
            context,
            |p, context| finish_parse_brand(p, constants, context.log),
        )
    );
    data.monster_pain = read_table!(
        "monster pain messages",
        run_parser_with_contextual_finish(
            c"pain messages",
            init_parse_pain,
            run_parse_pain,
            context,
            |p, _| finish_parse_pain(p, constants),
        )
    );
    data.monster_bases = read_table!(
        "monster bases",
        run_parser_with_contextual_finish(
            c"monster_base",
            || init_parse_mon_base(constants),
            run_parse_mon_base,
            context,
            |p, _| finish_parse_mon_base(p),
        )
    );
    data.summons = read_table!("summons", load_summons(&data.monster_bases, context));
    data.curses = read_table!("curses", load_curse(effects!(&[]), constants, context));
    data.shapes = read_table!(
        "player shapes",
        load_shape(effects!(&[]), constants, context)
    );
    let properties = ItemPropertyLookups {
        brands: &data.brands,
        slays: &data.slays,
        curses: &data.curses.records,
    };
    data.object_kinds = read_table!(
        "objects",
        load_object_kinds(
            ObjectKindLookups {
                object_bases: &mut data.object_bases,
                colors: &colors,
                properties
            },
            effects!(&data.shapes.records),
            constants,
            context,
        )
    );
    data.activations = read_table!(
        "activations",
        load_activation(effects!(&data.shapes.records), constants, context)
    );
    data.egos = read_table!(
        "ego-items",
        load_ego_items(
            EgoLookups {
                object_kinds: &data.object_kinds.records,
                activations: &data.activations.records,
                properties
            },
            constants,
            context,
        )
    );
    data.histories = read_table!("history charts", load_history(context));
    data.bodies = read_table!(
        "bodies",
        run_parser_with_contextual_finish(
            c"body",
            init_parse_body,
            run_parse_body,
            context,
            |p, _| finish_parse_body(p, constants),
        )
    );
    data.player_races = read_table!("player races", load_p_race(&data.histories, context));
    data.realms = read_table!(
        "magic realms",
        run_parser_with_contextual_finish(
            c"realm",
            init_parse_realm,
            run_parse_realm,
            context,
            |p, _| finish_parse_realm(p),
        )
    );
    data.classes = read_table!(
        "player classes",
        load_classes(
            ClassLookups {
                constants,
                object_bases: &mut data.object_bases,
                object_kinds: &mut data.object_kinds.records,
                realms: &data.realms,
                colors: &colors,
            },
            effects!(&data.shapes.records),
            context,
        )
    );
    data.artifacts = read_table!(
        "artifacts",
        load_artifacts(
            ArtifactLookups {
                constants,
                object_bases: &mut data.object_bases,
                object_kinds: &mut data.object_kinds.records,
                activations: &data.activations.records,
                brands: &data.brands,
                slays: &data.slays,
                curses: &mut data.curses,
                colors: &colors,
                messages,
                event_bus,
            },
            context,
        )
    );
    game_state.artifact_upkeep = std::mem::take(&mut data.artifacts.upkeep);
    data.object_properties = read_table!(
        "object properties",
        load_object_property(constants, context)
    );
    data.timed_effects = read_table!(
        "timed effects",
        load_player_timed(
            &data.brands,
            &data.slays,
            constants.food_value,
            &colors,
            effects!(&data.shapes.records),
            context,
        )
    );
    data.blow_methods = read_table!("blow methods", load_blow_methods(constants, context));
    data.blow_effects = read_table!(
        "blow effects",
        load_blow_effects(&colors, constants, context)
    );
    data.monster_spells = read_table!(
        "monster spells",
        load_monster_spells(&colors, effects!(&data.shapes.records), context,)
    );

    macro_rules! monster_inputs {
        () => {
            MonsterLookups {
                bases: &data.monster_bases,
                kinds: &data.object_kinds.records,
                methods: &data.blow_methods.records,
                effects: &data.blow_effects,
                colors: &colors,
                messages,
                event_bus,
            }
        };
    }
    data.monsters = read_table!(
        "monsters",
        load_monsters(monster_inputs!(), constants, context)
    );
    data.pit_profiles = read_table!(
        "monster pits",
        load_pits(
            &colors,
            &data.monster_bases,
            &data.monsters.records,
            constants,
            context,
        )
    );
    game_state.lore = read_table!(
        "monster lore",
        load_lore(
            &data.monsters.records,
            std::mem::take(&mut data.monsters.lore),
            monster_inputs!(),
            constants,
            context,
        )
    );
    data.traps = read_table!(
        "traps",
        load_trap(&colors, effects!(&data.shapes.records), constants, context)
    );
    data.chest_traps = read_table!(
        "chest_traps",
        load_chest_trap(effects!(&data.shapes.records), context)
    );
    data.quests = read_table!(
        "quests",
        load_quest(&data.monsters.records, constants, context)
    );
    data.flavors = read_table!(
        "flavours",
        load_flavors(&data.object_kinds.records, &colors, context)
    );
    data.hints = read_table!(
        "hints",
        run_parser_with_contextual_finish(
            c"hints",
            init_parse_hints,
            run_parse_hints,
            context,
            |p, _| finish_parse_hints(p),
        )
    );
    data.names = read_table!(
        "random names",
        run_parser_with_contextual_finish(
            c"names",
            init_parse_names,
            run_parse_names,
            context,
            |p, _| finish_parse_names(p),
        )
    );
    Ok(())
}

/// Free all the internal arrays
/// Port of `src/init.c:cleanup_arrays:4488-4496`.
pub fn cleanup_arrays(game_data: &mut GameData, game_state: &mut GameState) {
    *game_data = GameData {
        constants: std::mem::take(&mut game_data.constants),
        cave_profiles: std::mem::take(&mut game_data.cave_profiles),
        room_templates: std::mem::take(&mut game_data.room_templates),
        vaults: std::mem::take(&mut game_data.vaults),
        option_pages: std::mem::take(&mut game_data.option_pages),
        graphics_modes: std::mem::take(&mut game_data.graphics_modes),
        ..GameData::default()
    };
    game_state.lore = LoreTable::default();
    game_state.artifact_upkeep.clear();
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
    paths: &Paths,
    game_data: &mut GameData,
    rng: &mut Rng,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    log: &mut dyn Log,
) -> Result<(), FileParseError> {
    event_signal(event_bus, GameEventType::EVENT_ENTER_INIT);
    let error_limit = std::env::var_os("PARSE_ERROR_LIMIT")
        .and_then(|value| CString::new(value.as_encoded_bytes()).ok());
    let mut context = FileParserContext {
        user_dir: &paths.user,
        gamedata_dir: &paths.gamedata,
        text: &TextHooks::default(),
        host: &mut StdHost,
        log,
        error_limit: super::parser::get_parser_error_limit(error_limit.as_deref()),
    };
    let mut loaded = GameData {
        constants: init_game_constants(event_bus, &mut context).map_err(FileParseError::Quit)?,
        ..GameData::default()
    };
    let mut state = GameState {
        seed_flavor: game_state.seed_flavor,
        seed_randart: game_state.seed_randart,
        ..GameState::default()
    };
    quarks_init(&mut state.quarks);
    messages_init(&mut state.messages);
    init_arrays(event_bus, &mut loaded, &mut state, &mut context)?;
    let templates = run_template_parser(&mut loaded.constants, event_bus, &mut context)
        .map_err(FileParseError::Quit)?;
    loaded.cave_profiles = templates.profiles;
    loaded.room_templates = templates.rooms;
    loaded.vaults = templates.vaults;
    state.runes = init_rune(&loaded);
    init_kind_allocations(&loaded, &mut state);
    init_ego_allocations(&loaded, &mut state);
    init_ignore(&loaded, &mut state);
    init_race_allocations(&loaded, &mut state, context.log).map_err(FileParseError::Quit)?;
    state.stores = store_init(
        &loaded.constants,
        StoreLookups {
            features: &loaded.features,
            bases: &loaded.object_bases,
            kinds: &loaded.object_kinds.records,
            classes: &loaded.classes.records,
            messages: &mut state.messages,
            event_bus,
        },
        &mut context,
    )
    .map_err(FileParseError::Quit)?;
    loaded.option_pages = init_options();

    event_signal_message(
        event_bus,
        GameEventType::EVENT_INITSTATUS,
        0,
        Some("Initializing other stuff..."),
    );
    monster_list_init(&mut state);
    object_list_init(&mut state);
    event_signal_message(
        event_bus,
        GameEventType::EVENT_INITSTATUS,
        0,
        Some("Getting the dice rolling..."),
    );
    rand_init(rng);
    loaded.graphics_modes = std::mem::take(&mut game_data.graphics_modes);
    *game_data = loaded;
    *game_state = state;
    Ok(())
}

/// Free all the stuff initialised in init_angband()
/// Port of `src/init.c:cleanup_angband:4580-4631`.
pub fn cleanup_angband(
    paths: &mut crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
) {
    quarks_free(&mut game_state.quarks);
    messages_free(&mut game_state.messages);
    cleanup_arrays(game_data, game_state);
    cleanup_template_parser(&mut TemplateTables {
        profiles: std::mem::take(&mut game_data.cave_profiles),
        rooms: std::mem::take(&mut game_data.room_templates),
        vaults: std::mem::take(&mut game_data.vaults),
    });
    // The rune module releases its table (`obj-knowledge.c:cleanup_rune:214-217`).
    game_state.runes = Vec::new();
    cleanup_ego_allocations(game_state);
    cleanup_kind_allocations(game_state);
    cleanup_ignore(game_state);
    cleanup_race_allocations(game_state);
    game_state.stores.clear();
    clean_options(&mut game_data.option_pages);
    event_remove_all_handlers(event_bus);
    game_state.monster_list_subwindow = None;
    game_state.object_list_subwindow = None;
    cleanup_game_constants(std::mem::take(&mut game_data.constants));
    *paths = Paths::default();
}

#[test]
fn init_file_paths_uses_the_oracle_build_layout() {
    let mut paths = Paths::default();
    init_file_paths(&mut paths, Some(c"config"), Some(c"lib"), Some(c"data"));
    assert_eq!(paths.gamedata.as_c_str(), c"config/gamedata");
    assert_eq!(paths.customize.as_c_str(), c"config/customize");
    assert_eq!(paths.tiles.as_c_str(), c"lib/tiles");
    assert_eq!(paths.user.as_c_str(), c"data/user");
    assert_eq!(paths.archive.as_c_str(), c"data/user/archive");
    assert_eq!(paths.save.as_c_str(), c"data/save");
}
