#[path = "../common/mod.rs"]
mod common;

use angband::base::file::StdHost;
use angband::base::util::{Log, TextHooks};
use angband::data::datafile::FileParserContext;
use angband::data::grafmode::{close_graphics_modes, init_graphics_modes};
use angband::data::init::{cleanup_angband, init_angband, init_file_paths};
use angband::data::parser::{get_parser_error_limit, ParserError};
use angband::game::event::{event_add_handler, event_remove_handler};
use angband::mon::util::lookup_monster_base;
use angband::obj::tval::tval_find_idx;
use angband::types::event::{GameEventData, GameEventType};
use angband::types::misc::HostDataId;
use angband::types::state::{EventBus, GameData, GameState, Paths, Rng};
use angband::ui::prefs::{
    process_pref_file_command, reset_visuals, textui_prefs_free, textui_prefs_init,
    PreferenceVariables, VisualPreferenceContext, VisualPreferences,
};
use common::runner::{suite_main, RunOptions, TestCase, TestResult};
use std::cell::Cell;
use std::ffi::{CStr, CString};
use std::path::Path;
use std::process::ExitCode;

thread_local! {
    static PREF_ERROR: Cell<bool> = const { Cell::new(false) };
}

struct TestLog;
impl Log for TestLog {}

struct Fixture {
    data: GameData,
    state: GameState,
    paths: Paths,
    events: EventBus,
    visuals: VisualPreferences,
    host: StdHost,
    text: TextHooks,
    error_limit: i32,
    race: CString,
    class: CString,
}

impl Fixture {
    fn context(&mut self) -> VisualPreferenceContext<'_> {
        VisualPreferenceContext {
            paths: &self.paths,
            data: &mut self.data,
            quarks: &mut self.state.quarks,
            visuals: &mut self.visuals,
            messages: &mut self.state.messages,
            events: &mut self.events,
            host: &mut self.host,
            text: &self.text,
            variables: PreferenceVariables {
                // Default system suffix in src/init.c:84.
                system: c"xxx",
                race: Some(&self.race),
                class: Some(&self.class),
            },
            error_limit: self.error_limit,
            windows: None,
        }
    }
}

// src/tests/parse/graphics.c:setup_tests:18-24.
fn setup(_: &RunOptions) -> Result<Fixture, String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("repository root");
    let lib = CString::new(
        root.join("engine/angband/lib")
            .as_os_str()
            .as_encoded_bytes(),
    )
    .map_err(|error| error.to_string())?;
    let mut paths = Paths::default();
    init_file_paths(&mut paths, Some(&lib), Some(&lib), Some(&lib));
    let mut data = GameData::default();
    let mut state = GameState::default();
    let mut events = EventBus::default();
    init_angband(
        &paths,
        &mut data,
        &mut Rng::default(),
        &mut events,
        &mut state,
        &mut TestLog,
    )
    .map_err(|error| format!("init_angband: {error:?}"))?;
    let mut host = StdHost;
    let text = TextHooks::default();
    let limit = std::env::var_os("PARSE_ERROR_LIMIT")
        .and_then(|value| CString::new(value.as_encoded_bytes()).ok());
    let error_limit = get_parser_error_limit(limit.as_deref());
    let success = init_graphics_modes(
        &paths.tiles,
        &mut FileParserContext {
            user_dir: &paths.user,
            gamedata_dir: &paths.gamedata,
            host: &mut host,
            text: &text,
            log: &mut TestLog,
            error_limit,
        },
        &mut events,
        &mut data.graphics_modes,
    )
    .map_err(|error| format!("init_graphics_modes: {error:?}"))?;
    if !success {
        return Err("could not load graphics modes".into());
    }
    // The preference evaluator reads only the names chosen by the default
    // race and class commands in src/player-birth.c:player_make_simple:522-575.
    let race = data
        .player_races
        .iter()
        .find(|race| race.ridx == 0)
        .and_then(|race| race.name.clone())
        .ok_or("missing default race")?;
    let class = data
        .classes
        .records
        .iter()
        .find(|class| class.cidx == 0)
        .and_then(|class| class.name.clone())
        .ok_or("missing default class")?;
    let mut fixture = Fixture {
        data,
        state,
        paths,
        events,
        visuals: VisualPreferences::default(),
        host,
        text,
        error_limit,
        race,
        class,
    };
    textui_prefs_init(&mut fixture.context(), &mut TestLog)
        .map_err(|error| format!("textui_prefs_init: {error:?}"))?;
    Ok(fixture)
}

// src/tests/parse/graphics.c:teardown_tests:26-31.
fn teardown(f: &mut Fixture) -> Result<(), String> {
    textui_prefs_free(&mut f.visuals);
    close_graphics_modes(&mut f.data.graphics_modes);
    cleanup_angband(&mut f.paths, &mut f.data, &mut f.events, &mut f.state);
    Ok(())
}

fn record_message(_: GameEventType, data: Option<&mut GameEventData>, _: Option<HostDataId>) {
    if let Some(GameEventData::Message(message)) = data {
        eprintln!("Message: {}", message.msg.as_deref().unwrap_or_default());
    }
    PREF_ERROR.set(true);
}

// src/tests/parse/graphics.c:test_prefs:41-65.
fn prefs(f: &mut Fixture, _: &RunOptions) -> TestResult {
    PREF_ERROR.set(false);
    event_add_handler(
        &mut f.events,
        GameEventType::EVENT_MESSAGE,
        record_message,
        None,
    );
    let modes: Vec<_> = f
        .data
        .graphics_modes
        .modes
        .iter()
        .filter(|mode| mode.graf_id != 0)
        .map(|mode| (mode.graf_id, mode.menuname))
        .collect();
    require!(!modes.is_empty());
    for (id, name) in modes {
        let name = CStr::from_bytes_until_nul(&name.0).expect("graphics menu name");
        eprintln!("Testing mode '{}'.", name.to_string_lossy());
        require!(reset_visuals(&mut f.context(), id, true, &mut TestLog).is_ok());
    }
    event_remove_handler(
        &mut f.events,
        GameEventType::EVENT_MESSAGE,
        record_message,
        None,
    );
    require!(!PREF_ERROR.get());
    ok!()
}

// src/tests/parse/graphics.c:test_defaults:67-110.
fn defaults(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let base = lookup_monster_base(&f.data.monster_bases, Some(c"giant"));
    let tval = tval_find_idx(Some(c"sword"));
    require!(base.is_some() && tval >= 0);
    let result =
        process_pref_file_command(&mut f.context(), c"monster-base:giant:3:3", &mut TestLog)
            .unwrap();
    eq!(result as i32, ParserError::None as i32);
    for race in f
        .data
        .monsters
        .records
        .iter()
        .filter(|race| race.base == base)
    {
        let glyph = f.visuals.monsters[race.ridx as usize];
        eq!(glyph.attr, 3);
        eq!(glyph.ch, 3);
    }

    let result =
        process_pref_file_command(&mut f.context(), c"object:sword:*:3:3", &mut TestLog).unwrap();
    eq!(result as i32, ParserError::None as i32);
    for kind in f
        .data
        .object_kinds
        .records
        .iter()
        .filter(|kind| kind.tval == tval)
    {
        let glyph = f.visuals.objects[kind.kidx as usize];
        eq!(glyph.attr, 3);
        eq!(glyph.ch, 3);
    }

    let result =
        process_pref_file_command(&mut f.context(), c"trap:*:*:3:3", &mut TestLog).unwrap();
    eq!(result as i32, ParserError::None as i32);
    for light in &f.visuals.traps {
        eq!(light.len(), usize::from(f.data.constants.trap_max));
        for glyph in light {
            eq!(glyph.attr, 3);
        }
    }
    ok!()
}

fn main() -> ExitCode {
    suite_main(
        "parse/graphics",
        setup,
        teardown,
        &[
            TestCase {
                name: "prefs",
                function: prefs,
            },
            TestCase {
                name: "defaults",
                function: defaults,
            },
        ],
    )
}
