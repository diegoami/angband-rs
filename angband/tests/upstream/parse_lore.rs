#[path = "../common/mod.rs"]
mod common;

use angband::base::color::Colors;
use angband::base::file::StdHost;
use angband::base::util::{Log, TextHooks};
use angband::data::datafile::{parse_file, FileParserContext};
use angband::data::gamedata::GameData;
use angband::data::init::{cleanup_angband, init_angband, init_file_paths};
use angband::data::lore::init_parse_lore;
use angband::data::monster::MonsterLookups;
use angband::data::parser::{parser_destroy, ParserError};
use angband::types::state::{EventBus, GameState, Paths, Rng};
use common::runner::{suite_main, RunOptions, TestCase, TestResult};
use std::ffi::CString;
use std::path::Path;
use std::process::ExitCode;

struct TestLog;
impl Log for TestLog {}

struct Fixture {
    data: GameData,
    state: GameState,
    paths: Paths,
    events: EventBus,
}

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
    Ok(Fixture {
        data,
        state,
        paths,
        events,
    })
}

fn teardown(f: &mut Fixture) -> Result<(), String> {
    cleanup_angband(&mut f.paths, &mut f.data, &mut f.events, &mut f.state);
    Ok(())
}

// src/tests/parse/lore.c:test_lore_parse_monster_text:30-41.
fn lore_parse_monster_text(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let colors = Colors::default();
    let mut p = init_parse_lore(
        &f.data.monsters.records,
        std::mem::take(&mut f.state.lore.records),
        MonsterLookups {
            bases: &f.data.monster_bases,
            kinds: &f.data.object_kinds.records,
            methods: &f.data.blow_methods.records,
            effects: &f.data.blow_effects,
            colors: &colors,
            messages: &mut f.state.messages,
            event_bus: &mut f.events,
        },
        f.data.constants.mon_blows_max,
    )
    .expect("lore parser");
    let mut context = FileParserContext {
        gamedata_dir: &f.paths.gamedata,
        user_dir: &f.paths.user,
        host: &mut StdHost,
        text: &TextHooks::default(),
        log: &mut TestLog,
        error_limit: 20,
    };
    require!(parse_file(&mut p, &mut context, c"monster").unwrap() == ParserError::None);
    parser_destroy(p);
    ok!()
}

fn main() -> ExitCode {
    suite_main(
        "parse/lore",
        setup,
        teardown,
        &[TestCase {
            name: "lore_parse_monster_text",
            function: lore_parse_monster_text,
        }],
    )
}
