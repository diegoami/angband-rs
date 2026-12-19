#[path = "../common/mod.rs"]
mod common;

use angband::base::bitflag::flag_has;
use angband::base::util::{Log, TextHooks};
use angband::data::dungeon_profile::{finish_parse_profile, init_parse_profile};
use angband::data::parser::{parser_parse, parser_priv, Parser, ParserError};
use angband::data::room_template::{finish_parse_room, init_parse_room};
use angband::data::vault::{cleanup_vault, finish_parse_vault, init_parse_vault, VaultParse};
use angband::list::room_flags::ROOMF_FEW_ENTRANCES;
use angband::list::tvals::TV_CHEST;
use angband::types::misc::{
    AngbandConstants, CaveBuilder, CaveProfileId, RoomBuilder, RoomProfileId, Vault, ROOMF_SIZE,
};
use common::runner::{no_setup, no_teardown, suite_main, RunOptions, TestCase, TestResult};
use std::ffi::CStr;
use std::process::ExitCode;

type VaultParser = Parser<VaultParse>;

struct TestLog;
impl Log for TestLog {}

fn parse<T>(parser: &mut Parser<T>, line: &CStr) -> ParserError {
    parser_parse(parser, line, &TextHooks::default(), &mut TestLog).expect("parser quit")
}

fn setup_vault(_: &RunOptions) -> Result<VaultParser, String> {
    let constants = AngbandConstants {
        max_depth: 64,
        ..AngbandConstants::default()
    };
    init_parse_vault(&constants).ok_or_else(|| "could not initialize vault parser".to_owned())
}

fn teardown_vault(parser: &mut VaultParser) -> Result<(), String> {
    cleanup_vault(&mut parser_priv(parser).expect("vault parser state").vaults);
    Ok(())
}

fn current(parser: &mut VaultParser) -> &Vault {
    parser_priv(parser)
        .expect("vault parser state")
        .vaults
        .as_deref()
        .expect("vault record")
}

// src/tests/parse/v-info.c:test_name0:25-34.
fn vault_name(p: &mut VaultParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"name:example") == ParserError::None);
    require!(current(p).name.as_deref() == Some(c"example"));
    ok!()
}

// src/tests/parse/v-info.c:test_typ0:36-45.
fn vault_type(p: &mut VaultParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"type:Lesser vault") == ParserError::None);
    require!(current(p).typ.as_deref() == Some(c"Lesser vault"));
    ok!()
}

// src/tests/parse/v-info.c:test_rat0:47-56, test_hgt0:58-67, test_wid0:69-78,
// test_min_lev0:80-89, and test_max_lev0:91-100.
macro_rules! vault_number {
    ($name:literal, $line:literal, $field:ident, $expected:literal) => {
        TestCase {
            name: $name,
            function: |p, _| {
                let line = std::ffi::CString::new($line).unwrap();
                require!(parse(p, &line) == ParserError::None);
                require!(current(p).$field == $expected);
                ok!()
            },
        }
    };
}

// src/tests/parse/v-info.c:test_d0:102-113.
fn vault_desc(p: &mut VaultParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"D:  xy  ") == ParserError::None);
    require!(parse(p, c"D: x  y ") == ParserError::None);
    require!(current(p).text.as_deref() == Some(c"  xy   x  y "));
    ok!()
}

fn vault_finish_bytes_and_limits(_: &mut VaultParser, options: &RunOptions) -> TestResult {
    let mut p = setup_vault(options).expect("vault parser initialized");
    for line in [
        c"name:first\xFF",
        c"type:Lesser vault",
        c"rows:12",
        c"columns:2",
        c"max-depth:0",
        c"D:x\xFE",
    ] {
        require!(parse(&mut p, line) == ParserError::None);
    }
    require!(parse(&mut p, c"D:too long") == ParserError::VaultDescWrongLength);
    require!(parse(&mut p, c"rows:23") == ParserError::VaultTooBig);
    require!(current(&mut p).hgt == 23);
    require!(parse(&mut p, c"name:second") == ParserError::None);
    let mut vaults = finish_parse_vault(p).expect("vault finish succeeds");
    let second = vaults.as_deref().expect("second vault");
    require!(second.name.as_deref() == Some(c"second"));
    let first = second.next.as_deref().expect("first vault");
    require!(first.name.as_deref() == Some(c"first\xFF"));
    require!(first.text.as_deref() == Some(c"x\xFE"));
    require!(first.max_lev == 64);
    cleanup_vault(&mut vaults);
    require!(vaults.is_none());
    ok!()
}

fn vault_suite() -> ExitCode {
    suite_main(
        "parse/v-info",
        setup_vault,
        teardown_vault,
        &[
            TestCase {
                name: "name0",
                function: vault_name,
            },
            TestCase {
                name: "typ0",
                function: vault_type,
            },
            vault_number!("rat0", "rating:5", rat, 5),
            vault_number!("hgt0", "rows:12", hgt, 12),
            vault_number!("wid0", "columns:6", wid, 6),
            vault_number!("min_lev0", "min-depth:15", min_lev, 15),
            vault_number!("max_lev0", "max-depth:25", max_lev, 25),
            TestCase {
                name: "d0",
                function: vault_desc,
            },
            TestCase {
                name: "finish_bytes_and_limits",
                function: vault_finish_bytes_and_limits,
            },
        ],
    )
}

fn room_template(_: &mut (), _: &RunOptions) -> TestResult {
    let mut p = init_parse_room().expect("room template parser initialized");
    require!(parse(&mut p, c"columns:1") == ParserError::MissingRecordHeader);
    for line in [
        c"name:template\xFF",
        c"type:258",
        c"rating:-1",
        c"rows:11",
        c"columns:1",
        c"doors:1",
        c"tval:1",
        c"flags:FEW_ENTRANCES",
        c"D:empty\xFE",
    ] {
        require!(parse(&mut p, line) == ParserError::None);
    }
    require!(parse(&mut p, c"tval:unknown") == ParserError::UnrecognisedTval);
    let room = finish_parse_room(p).unwrap().unwrap();
    require!(room.name.as_deref() == Some(c"template\xFF"));
    require!(room.text.as_deref() == Some(c"empty\xFE"));
    require!((room.typ, room.rat, room.hgt, room.wid, room.dor) == (2, 255, 11, 1, 1));
    require!(i32::from(room.tval) == TV_CHEST);
    require!(flag_has(&room.flags, ROOMF_SIZE, ROOMF_FEW_ENTRANCES));
    ok!()
}

fn profile_order(_: &mut (), _: &RunOptions) -> TestResult {
    let mut p = init_parse_profile().expect("dungeon profile parser initialized");
    require!(parse(&mut p, c"name:unknown") == ParserError::NoBuilderFound);
    for line in [
        c"name:town",
        c"params:2:3:4:5",
        c"tunnel:6:7:8:9:10",
        c"streamer:11:12:13:14:15:16",
        c"room:simple room:1:2:3:4:1:5:6",
        c"room:large room:7:8:9:10:2:11:12",
        c"name:classic",
    ] {
        require!(parse(&mut p, line) == ParserError::None);
    }
    let mut constants = AngbandConstants::default();
    let profiles = finish_parse_profile(p, &mut constants).unwrap();
    require!(profiles.len() == 2 && constants.profile_max == 2);
    require!(profiles[0].builder == Some(CaveBuilder::Town));
    require!(profiles[0].next == Some(CaveProfileId(1)));
    require!(profiles[1].builder == Some(CaveBuilder::Classic));
    require!(profiles[1].next.is_none());
    let rooms = &profiles[0].room_profiles;
    require!(rooms.len() == 2 && profiles[0].n_room_profiles == 2);
    require!(rooms[0].builder == Some(RoomBuilder::Simple) && rooms[0].pit);
    require!(rooms[0].next == Some(RoomProfileId(1)));
    require!(rooms[1].builder == Some(RoomBuilder::Large) && !rooms[1].pit);
    require!(rooms[1].next.is_none());
    ok!()
}

fn main() -> ExitCode {
    let vaults = vault_suite();
    let templates = suite_main(
        "parse/dungeon-templates",
        no_setup,
        no_teardown,
        &[
            TestCase {
                name: "room_template",
                function: room_template,
            },
            TestCase {
                name: "profile_order",
                function: profile_order,
            },
        ],
    );
    if vaults == ExitCode::SUCCESS && templates == ExitCode::SUCCESS {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
