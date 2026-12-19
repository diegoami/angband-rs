#[path = "../common/mod.rs"]
mod common;

use angband::base::bitflag::flag_on;
use angband::base::dice::dice_test_values;
use angband::base::file::StdHost;
use angband::base::util::{Log, TextHooks};
use angband::data::body::{cleanup_body, finish_parse_body, init_parse_body, BodyTable};
use angband::data::datafile::FileParserContext;
use angband::data::hints::{cleanup_hints, finish_parse_hints, init_parse_hints};
use angband::data::history::{finish_parse_history, init_parse_history, HistoryTable};
use angband::data::p_race::{finish_parse_p_race, init_parse_p_race, RaceParse};
use angband::data::parser::{parser_parse, parser_priv, Parser, ParserError};
use angband::data::player_property::{
    cleanup_player_prop, finish_parse_player_prop, init_parse_player_prop, PlayerPropertyParse,
};
use angband::data::realm::{finish_parse_realm, init_parse_realm};
use angband::data::shape::{
    cleanup_shape, finish_parse_shape, init_parse_shape, ShapeParse, ShapeTable,
};
use angband::list::effects::{EF_CURE, EF_DAMAGE, EF_SPOT, EF_TIMED_INC};
use angband::list::elements::{ELEM_COLD, ELEM_DARK, ELEM_FIRE, ELEM_POIS};
use angband::list::equip_slots::{
    EQUIP_BODY_ARMOR, EQUIP_BOW, EQUIP_CLOAK, EQUIP_HAT, EQUIP_LIGHT, EQUIP_RING, EQUIP_WEAPON,
};
use angband::list::object_flags::{
    OF_FEATHER, OF_FREE_ACT, OF_HOLD_LIFE, OF_REGEN, OF_SUST_DEX, OF_SUST_STR,
};
use angband::list::object_modifiers::{OBJ_MOD_STEALTH, OBJ_MOD_STR};
use angband::list::player_flags::{
    PF_KNOW_MUSHROOM, PF_KNOW_ZAPPER, PF_ROCK, PF_SEE_ORE, PF_STEAL, PF_ZERO_FAIL,
};
use angband::list::player_timed::{TMD_POISONED, TMD_SHERO};
use angband::list::projections::PROJ_LIGHT_WEAK;
use angband::list::stats::{STAT_INT, STAT_STR};
use angband::obj::types::{Effect, ElementInfo};
use angband::player::types::{
    HistoryChart, HistoryChartId, HistoryEntry, MagicRealm, MagicRealmId, PlayerAbilityId,
    PlayerRace, PlayerRaceId, PlayerShape, OF_SIZE, PF_SIZE,
};
use angband::rules::effects::EffectLookupContext;
use angband::types::misc::AngbandConstants;
use angband::types::projection::Projection;
use angband::types::state::{EventBus, Messages};
use common::runner::{no_setup, no_teardown, suite_main, RunOptions, TestCase, TestResult};
use std::ffi::{CStr, CString};
use std::process::ExitCode;
use std::sync::OnceLock;

#[derive(Default)]
struct TestLog(Vec<CString>);

impl Log for TestLog {
    fn plog_aux(&mut self, message: &CStr) -> bool {
        self.0.push(message.to_owned());
        true
    }
}

fn parse<T>(parser: &mut Parser<T>, line: &CStr) -> ParserError {
    parser_parse(parser, line, &TextHooks::default(), &mut TestLog::default()).expect("parser quit")
}

// src/tests/parse/hints.c:test_complete0:11-40.
fn hints_complete(_: &mut (), _: &RunOptions) -> TestResult {
    let mut p = init_parse_hints().unwrap();
    for line in [c"H:first hint", c"H:second hint", c"H:last hint\xFF"] {
        require!(parse(&mut p, line) == ParserError::None);
    }
    let mut hints = finish_parse_hints(p).unwrap();
    let found: Vec<_> = std::iter::successors(hints.as_deref(), |record| record.next.as_deref())
        .map(|record| record.hint.as_deref().unwrap())
        .collect();
    require!(found == [c"last hint\xFF", c"second hint", c"first hint"]);
    cleanup_hints(&mut hints);
    require!(hints.is_none());
    ok!()
}

fn setup_body(_: &RunOptions) -> Result<Parser<BodyTable>, String> {
    init_parse_body().ok_or_else(|| "could not initialize body parser".to_owned())
}

fn teardown_body(p: &mut Parser<BodyTable>) -> Result<(), String> {
    cleanup_body(parser_priv(p).unwrap());
    Ok(())
}

// src/tests/parse/body.c:test_missing_record_header0:28-36.
fn body_missing_header(p: &mut Parser<BodyTable>, _: &RunOptions) -> TestResult {
    require!(parser_priv(p).unwrap().head.is_none());
    require!(parse(p, c"slot:WEAPON:tool") == ParserError::MissingRecordHeader);
    ok!()
}

// src/tests/parse/body.c:test_body0:38-51.
fn body_name(p: &mut Parser<BodyTable>, _: &RunOptions) -> TestResult {
    require!(parse(p, c"body:Example body") == ParserError::None);
    let table = parser_priv(p).unwrap();
    let body = &table.bodies[table.head.unwrap().0];
    require!(body.name.as_deref() == Some(c"Example body"));
    require!(body.count == 0 && body.slots.is_none());
    ok!()
}

// src/tests/parse/body.c:test_slot0:53-88.
fn body_slot(p: &mut Parser<BodyTable>, _: &RunOptions) -> TestResult {
    let start = parser_priv(p).unwrap().bodies.last().unwrap().count;
    for (offset, line, kind, expected) in [
        (1, c"slot:WEAPON:tool", EQUIP_WEAPON, c"tool"),
        (2, c"slot:BOW:shooting", EQUIP_BOW, c"shooting"),
    ] {
        require!(parse(p, line) == ParserError::None);
        let table = parser_priv(p).unwrap();
        let body = table.bodies.last().unwrap();
        require!(body.count == start + offset);
        let mut slot = &table.slots[body.slots.unwrap().0];
        while let Some(next) = slot.next {
            slot = &table.slots[next.0];
        }
        require!(i32::from(slot.r#type) == kind);
        require!(slot.name.as_deref() == Some(expected) && slot.obj.is_none());
    }
    ok!()
}

// src/tests/parse/body.c:test_slot_bad0:90-97.
fn body_bad_slot(p: &mut Parser<BodyTable>, _: &RunOptions) -> TestResult {
    require!(parse(p, c"slot:XYZZY:unknown") == ParserError::InvalidFlag);
    ok!()
}

// src/tests/parse/body.c:test_complete0:99-168.
fn body_complete(p: &mut Parser<BodyTable>, _: &RunOptions) -> TestResult {
    require!(parse(p, c"body:Second body") == ParserError::None);
    let slots = [
        (c"slot:WEAPON:tool", EQUIP_WEAPON, c"tool"),
        (c"slot:RING:right", EQUIP_RING, c"right"),
        (c"slot:RING:left", EQUIP_RING, c"left"),
        (c"slot:LIGHT:light", EQUIP_LIGHT, c"light"),
        (c"slot:BODY_ARMOR:body", EQUIP_BODY_ARMOR, c"body"),
        (c"slot:CLOAK:back", EQUIP_CLOAK, c"back"),
        (c"slot:HAT:head", EQUIP_HAT, c"head"),
    ];
    for (line, _, _) in slots {
        require!(parse(p, line) == ParserError::None);
    }
    let table = parser_priv(p).unwrap();
    let body = table.bodies.last().unwrap();
    require!(body.name.as_deref() == Some(c"Second body"));
    let mut next = body.slots;
    for (_, kind, name) in slots {
        let slot = &table.slots[next.expect("equipment slot").0];
        require!(i32::from(slot.r#type) == kind);
        require!(slot.name.as_deref() == Some(name) && slot.obj.is_none());
        next = slot.next;
    }
    require!(next.is_none());
    ok!()
}

fn body_finish_padding(_: &mut Parser<BodyTable>, _: &RunOptions) -> TestResult {
    let mut p = init_parse_body().unwrap();
    for line in [
        c"body:First\xFF",
        c"slot:WEAPON:one\xFE",
        c"body:Second",
        c"slot:RING:one",
        c"slot:RING:two",
    ] {
        require!(parse(&mut p, line) == ParserError::None);
    }
    let mut constants = AngbandConstants::default();
    let table = finish_parse_body(p, &mut constants).unwrap();
    require!(constants.equip_slots_max == 2 && table.slots.len() == 4);
    let second = &table.bodies[table.head.unwrap().0];
    let first = &table.bodies[second.next.unwrap().0];
    require!(first.name.as_deref() == Some(c"First\xFF"));
    let slot = first.slots.unwrap().0;
    require!(table.slots[slot].name.as_deref() == Some(c"one\xFE"));
    require!(table.slots[slot].next.is_none() && table.slots[slot + 1].name.is_none());
    require!(table.slots[second.slots.unwrap().0].next.is_some());
    ok!()
}

fn setup_history(_: &RunOptions) -> Result<Parser<HistoryTable>, String> {
    init_parse_history().ok_or_else(|| "could not initialize history parser".to_owned())
}

fn teardown_history(_: &mut Parser<HistoryTable>) -> Result<(), String> {
    Ok(())
}

fn history_entry(p: &mut Parser<HistoryTable>) -> &HistoryEntry {
    let table = parser_priv(p).unwrap();
    let chart = &table.charts[table.head.unwrap().0 as usize];
    &table.entries[chart.entries.unwrap().0]
}

// src/tests/parse/h-info.c:test_missing_record_header0:25-34.
fn history_missing_header(p: &mut Parser<HistoryTable>, _: &RunOptions) -> TestResult {
    require!(parser_priv(p).unwrap().head.is_none());
    require!(parse(p, c"phrase:example") == ParserError::MissingRecordHeader);
    ok!()
}

// src/tests/parse/h-info.c:test_chart0:36-52.
fn history_chart(p: &mut Parser<HistoryTable>, _: &RunOptions) -> TestResult {
    require!(parse(p, c"chart:1:3:5") == ParserError::None);
    let table = parser_priv(p).unwrap();
    require!(table.charts[table.head.unwrap().0 as usize].idx == 1);
    let entry = history_entry(p);
    require!(entry.next.is_none() && (entry.isucc, entry.roll) == (3, 5));
    ok!()
}

// src/tests/parse/h-info.c:test_phrase0:54-72.
fn history_phrase(p: &mut Parser<HistoryTable>, _: &RunOptions) -> TestResult {
    require!(parse(p, c"phrase:example ") == ParserError::None);
    require!(parse(p, c"phrase:phrase") == ParserError::None);
    require!(history_entry(p).text.as_deref() == Some(c"example phrase"));
    ok!()
}

fn history_finish(_: &mut Parser<HistoryTable>, _: &RunOptions) -> TestResult {
    let mut p = init_parse_history().unwrap();
    for line in [
        c"chart:1:2:5",
        c"phrase:first\xFF",
        c"chart:1:0:7",
        c"chart:2:0:8",
        c"chart:1:0:9",
        c"phrase:head chart",
    ] {
        require!(parse(&mut p, line) == ParserError::None);
    }
    let mut log = TestLog::default();
    let mut context = FileParserContext {
        user_dir: c".",
        gamedata_dir: c".",
        text: &TextHooks::default(),
        host: &mut StdHost,
        log: &mut log,
        error_limit: 1,
    };
    let table = finish_parse_history(p, &mut context).unwrap();
    let head = table.head.unwrap();
    let second = &table.charts[head.0 as usize];
    let first = &table.charts[second.next.unwrap().0 as usize];
    require!(table.entries[second.entries.unwrap().0].text.as_deref() == Some(c"head chart"));
    let entry = &table.entries[first.entries.unwrap().0];
    require!(entry.text.as_deref() == Some(c"first\xFF") && entry.succ == Some(head));
    let rolls: Vec<_> = std::iter::successors(first.entries, |id| table.entries[id.0].next)
        .map(|id| table.entries[id.0].roll)
        .collect();
    require!(rolls == [5, 7, 9]);
    require!(log.0.is_empty());
    ok!()
}

fn history_unresolved_successor_order(_: &mut Parser<HistoryTable>, _: &RunOptions) -> TestResult {
    let mut p = init_parse_history().unwrap();
    for line in [
        c"chart:1:91:5",
        c"phrase:first chart",
        c"chart:1:92:7",
        c"chart:2:93:8",
        c"phrase:second chart",
        c"chart:2:94:9",
    ] {
        require!(parse(&mut p, line) == ParserError::None);
    }
    let mut log = TestLog::default();
    let mut context = FileParserContext {
        user_dir: c".",
        gamedata_dir: c".",
        text: &TextHooks::default(),
        host: &mut StdHost,
        log: &mut log,
        error_limit: 1,
    };
    require!(
        matches!(finish_parse_history(p, &mut context), Err(code) if code == ParserError::InvalidValue as i32)
    );
    let found: Vec<_> = log.0.iter().map(CString::as_c_str).collect();
    require!(
        found
            == [
                c"No successor found for history entry, 'second chart': requested successor is 93",
                c"No successor found for history entry, 'first chart': requested successor is 91",
            ]
    );
    ok!()
}

fn setup_realm(_: &RunOptions) -> Result<Parser<Vec<MagicRealm>>, String> {
    init_parse_realm().ok_or_else(|| "could not initialize realm parser".to_owned())
}

fn teardown_realm(_: &mut Parser<Vec<MagicRealm>>) -> Result<(), String> {
    Ok(())
}

fn realm(p: &mut Parser<Vec<MagicRealm>>) -> &MagicRealm {
    parser_priv(p).unwrap().last().unwrap()
}

// src/tests/parse/realm.c:test_missing_record_header0:24-39.
fn realm_missing_header(p: &mut Parser<Vec<MagicRealm>>, _: &RunOptions) -> TestResult {
    for line in [
        c"stat:STR",
        c"verb:act",
        c"spell-noun:action",
        c"book-noun:guide",
    ] {
        require!(parse(p, line) == ParserError::MissingRecordHeader);
    }
    ok!()
}

// src/tests/parse/realm.c:test_name0:41-56.
fn realm_name(p: &mut Parser<Vec<MagicRealm>>, _: &RunOptions) -> TestResult {
    require!(parse(p, c"name:example\xFF") == ParserError::None);
    require!(
        *realm(p)
            == MagicRealm {
                name: Some(c"example\xFF".to_owned()),
                ..MagicRealm::default()
            }
    );
    ok!()
}

// src/tests/parse/realm.c:test_stat0:58-68.
fn realm_stat(p: &mut Parser<Vec<MagicRealm>>, _: &RunOptions) -> TestResult {
    require!(parse(p, c"stat:STR") == ParserError::None);
    require!(realm(p).stat == STAT_STR);
    ok!()
}

// src/tests/parse/realm.c:test_stat_bad0:70-77.
fn realm_bad_stat(p: &mut Parser<Vec<MagicRealm>>, _: &RunOptions) -> TestResult {
    require!(parse(p, c"stat:XYZZY") == ParserError::InvalidSpellStat);
    ok!()
}

// src/tests/parse/realm.c:test_verb0:79-100, test_spell_noun0:102-123, and test_book_noun0:125-146.
macro_rules! repeat_realm_field {
    ($name:literal,$field:ident,$initial:literal,$replacement:literal,$first_line:literal,$second_line:literal) => {
        TestCase {
            name: $name,
            function: |p, _| {
                require!(parse(p, $first_line) == ParserError::None);
                require!(realm(p).$field.as_deref() == Some($initial));
                require!(parse(p, $second_line) == ParserError::None);
                require!(realm(p).$field.as_deref() == Some($replacement));
                ok!()
            },
        }
    };
}

// src/tests/parse/realm.c:test_complete0:148-177.
fn realm_complete(_: &mut Parser<Vec<MagicRealm>>, _: &RunOptions) -> TestResult {
    let mut p = init_parse_realm().unwrap();
    for line in [
        c"name:first",
        c"name:second",
        c"stat:INT",
        c"verb:read",
        c"spell-noun:entry",
        c"book-noun:guide",
    ] {
        require!(parse(&mut p, line) == ParserError::None);
    }
    let realms = finish_parse_realm(p).unwrap();
    let record = &realms[0];
    require!(record.name.as_deref() == Some(c"second") && record.stat == STAT_INT);
    require!(record.verb.as_deref() == Some(c"read"));
    require!(record.spell_noun.as_deref() == Some(c"entry"));
    require!(record.book_noun.as_deref() == Some(c"guide"));
    require!(record.next == Some(MagicRealmId(1)) && realms[1].name.as_deref() == Some(c"first"));
    ok!()
}

fn setup_race(_: &RunOptions) -> Result<Parser<RaceParse<'static>>, String> {
    static HISTORY: HistoryTable = HistoryTable {
        head: None,
        charts: Vec::new(),
        entries: Vec::new(),
    };
    init_parse_p_race(&HISTORY).ok_or_else(|| "could not initialize race parser".into())
}

fn teardown_race(_: &mut Parser<RaceParse<'_>>) -> Result<(), String> {
    Ok(())
}

fn race<'p>(p: &'p mut Parser<RaceParse<'_>>) -> &'p mut PlayerRace {
    parser_priv(p).unwrap().records.last_mut().unwrap()
}

// src/tests/parse/p-info.c:test_missing_record_header0:25-75.
fn race_missing_header(p: &mut Parser<RaceParse<'_>>, _: &RunOptions) -> TestResult {
    require!(parser_priv(p).unwrap().records.is_empty());
    for line in [
        c"stats:0:1:-1:1:-1",
        c"skill-disarm-phys:2",
        c"skill-disarm-magic:2",
        c"skill-device:3",
        c"skill-save:3",
        c"skill-stealth:1",
        c"skill-search:3",
        c"skill-melee:-1",
        c"skill-shoot:5",
        c"skill-throw:5",
        c"skill-dig:0",
        c"hitdie:10",
        c"exp:120",
        c"infravision:2",
        c"history:4",
        c"age:24:16",
        c"height:71:8",
        c"weight:115:25",
        c"obj-flags:SUST_DEX",
        c"player-flags:KNOW_MUSHROOM",
        c"values:RES_LIGHT[1]",
    ] {
        require!(parse(p, line) == ParserError::MissingRecordHeader);
    }
    ok!()
}

// src/tests/parse/p-info.c:test_obj_flags0:278-308.
fn race_object_flags(p: &mut Parser<RaceParse<'_>>, _: &RunOptions) -> TestResult {
    let mut want = [0; OF_SIZE];
    race(p).flags = want;
    require!(parse(p, c"obj-flags:") == ParserError::None);
    require!(race(p).flags == want);
    require!(parse(p, c"obj-flags:SUST_DEX") == ParserError::None);
    require!(parse(p, c"obj-flags:HOLD_LIFE | FREE_ACT") == ParserError::None);
    for flag in [OF_SUST_DEX, OF_HOLD_LIFE, OF_FREE_ACT] {
        flag_on(&mut want, OF_SIZE, flag);
    }
    require!(race(p).flags == want);
    ok!()
}

// src/tests/parse/p-info.c:test_play_flags0:319-349.
fn race_player_flags(p: &mut Parser<RaceParse<'_>>, _: &RunOptions) -> TestResult {
    let mut want = [0; PF_SIZE];
    race(p).flags[..PF_SIZE].fill(0);
    require!(parse(p, c"player-flags:") == ParserError::None);
    require!(race(p).pflags == want);
    require!(parse(p, c"player-flags:KNOW_ZAPPER") == ParserError::None);
    require!(parse(p, c"player-flags:SEE_ORE | KNOW_MUSHROOM") == ParserError::None);
    for flag in [PF_KNOW_ZAPPER, PF_SEE_ORE, PF_ZERO_FAIL, PF_KNOW_MUSHROOM] {
        flag_on(&mut want, PF_SIZE, flag);
    }
    require!(race(p).pflags == want);
    ok!()
}

// src/tests/parse/p-info.c:test_values0:360-391.
fn race_values(p: &mut Parser<RaceParse<'_>>, _: &RunOptions) -> TestResult {
    for element in &mut race(p).el_info {
        element.res_level = 0;
    }
    require!(parse(p, c"values:RES_DARK[1]") == ParserError::None);
    require!(parse(p, c"values:RES_FIRE[1] | RES_COLD[-1]") == ParserError::None);
    for (index, element) in race(p).el_info.iter().enumerate() {
        let expected = match index as i32 {
            ELEM_DARK | ELEM_FIRE => 1,
            ELEM_COLD => -1,
            _ => 0,
        };
        require!(element.res_level == expected);
    }
    ok!()
}

fn race_finish(_: &mut Parser<RaceParse<'_>>, _: &RunOptions) -> TestResult {
    let graph = HistoryTable {
        head: Some(HistoryChartId(0)),
        charts: vec![HistoryChart {
            idx: 9,
            ..HistoryChart::default()
        }],
        entries: Vec::new(),
    };
    let mut p = init_parse_p_race(&graph).unwrap();
    require!(parse(&mut p, c"name:first\xFF") == ParserError::None);
    require!(parse(&mut p, c"history:9") == ParserError::None);
    require!(parse(&mut p, c"name:second") == ParserError::None);
    require!(parse(&mut p, c"history:10") == ParserError::None);
    let records = finish_parse_p_race(p);
    require!(records.is_ok());
    let records = records.unwrap();
    require!(records.len() == 2);
    require!(records[0].name.as_deref() == Some(c"second"));
    require!(records[0].history.is_none() && records[0].ridx == 1);
    require!(records[0].next == Some(PlayerRaceId(1)));
    require!(records[1].name.as_deref() == Some(c"first\xFF"));
    require!(records[1].history == Some(HistoryChartId(0)));
    require!(records[1].ridx == 0 && records[1].body == 0 && records[1].next.is_none());
    ok!()
}

macro_rules! race_case {
    ($name:literal, $line:expr, $check:expr) => {
        TestCase {
            name: $name,
            function: |p, _| {
                require!(parse(p, $line) == ParserError::None);
                require!($check(race(p)));
                ok!()
            },
        }
    };
}

// Cases are kept in the stateful order of src/tests/parse/p-info.c:414-441.
fn race_suite() -> ExitCode {
    suite_main(
        "parse/p-info",
        setup_race,
        teardown_race,
        &[
            TestCase {
                name: "missing_record_header0",
                function: race_missing_header,
            },
            race_case!("name0", c"name:Half-Elf", |r: &PlayerRace| r
                .name
                .as_deref()
                == Some(c"Half-Elf")),
            race_case!("stats0", c"stats:1:-1:2:-2:3", |r: &PlayerRace| r.r_adj
                == [1, -1, 2, -2, 3]),
            race_case!(
                "skill_disarm0",
                c"skill-disarm-magic:1",
                |r: &PlayerRace| r.r_skills[1] == 1
            ),
            race_case!("skill_device0", c"skill-device:3", |r: &PlayerRace| r
                .r_skills[2]
                == 3),
            race_case!("skill_save0", c"skill-save:5", |r: &PlayerRace| r.r_skills
                [3]
                == 5),
            race_case!("skill_stealth0", c"skill-stealth:7", |r: &PlayerRace| r
                .r_skills[5]
                == 7),
            race_case!("skill_search0", c"skill-search:9", |r: &PlayerRace| r
                .r_skills[4]
                == 9),
            race_case!("skill_melee0", c"skill-melee:4", |r: &PlayerRace| r
                .r_skills[6]
                == 4),
            race_case!("skill_shoot0", c"skill-shoot:6", |r: &PlayerRace| r
                .r_skills[7]
                == 6),
            race_case!("skill_throw0", c"skill-throw:8", |r: &PlayerRace| r
                .r_skills[8]
                == 8),
            race_case!("skill_dig0", c"skill-dig:10", |r: &PlayerRace| r.r_skills
                [9]
                == 10),
            race_case!("hitdie0", c"hitdie:10", |r: &PlayerRace| r.r_mhp == 10),
            race_case!("exp0", c"exp:20", |r: &PlayerRace| r.r_exp == 20),
            race_case!("infravision0", c"infravision:80", |r: &PlayerRace| r.infra
                == 80),
            race_case!("history0", c"history:0", |r: &PlayerRace| r
                .history
                .is_none()),
            race_case!("age0", c"age:10:3", |r: &PlayerRace| (r.b_age, r.m_age)
                == (10, 3)),
            race_case!("height0", c"height:10:2", |r: &PlayerRace| (
                r.base_hgt, r.mod_hgt
            ) == (10, 2)),
            race_case!("weight0", c"weight:80:10", |r: &PlayerRace| (
                r.base_wgt, r.mod_wgt
            ) == (80, 10)),
            TestCase {
                name: "object_flags0",
                function: race_object_flags,
            },
            TestCase {
                name: "object_flags_bad0",
                function: |p, _| {
                    require!(parse(p, c"obj-flags:XYZZY") == ParserError::InvalidFlag);
                    ok!()
                },
            },
            TestCase {
                name: "player_flags0",
                function: race_player_flags,
            },
            TestCase {
                name: "player_flags_bad0",
                function: |p, _| {
                    require!(parse(p, c"player-flags:XYZZY") == ParserError::InvalidFlag);
                    ok!()
                },
            },
            TestCase {
                name: "values0",
                function: race_values,
            },
            TestCase {
                name: "values_bad0",
                function: |p, _| {
                    require!(parse(p, c"values:XYZZY[2]") == ParserError::InvalidValue);
                    require!(parse(p, c"values:RES_XYZZY[3]") == ParserError::InvalidValue);
                    ok!()
                },
            },
            TestCase {
                name: "finish_order_history_and_raw_name",
                function: race_finish,
            },
        ],
    )
}

fn property_projections() -> &'static [Projection] {
    static PROJECTIONS: OnceLock<Vec<Projection>> = OnceLock::new();
    PROJECTIONS.get_or_init(|| {
        let mut elements = Vec::new();
        macro_rules! projection {
            ($name:ident) => {
                elements.push(Projection {
                    name: Some(CString::new(stringify!($name).to_ascii_lowercase()).unwrap()),
                    ..Projection::default()
                });
            };
        }
        angband::list_elements_entries!(projection);
        elements
    })
}

fn setup_property(_: &RunOptions) -> Result<Parser<PlayerPropertyParse<'static>>, String> {
    init_parse_player_prop(property_projections())
        .ok_or_else(|| "could not initialize player property parser".into())
}

// src/tests/parse/pprop.c:teardown_tests:34-197.
fn teardown_property(p: &mut Parser<PlayerPropertyParse<'static>>) -> Result<(), String> {
    let p = std::mem::replace(p, init_parse_player_prop(property_projections()).unwrap());
    let mut table = finish_parse_player_prop(p)
        .map_err(|code| format!("player property finish error {code}"))?;
    let first = &table.records[0];
    let second = &table.records[1];
    if first.r#type.as_deref() != Some(c"player")
        || first.index != PF_ZERO_FAIL as u16
        || first.name.as_deref() != Some(c"Full Spellcaster")
        || first.desc.as_deref() != Some(c"You may obtain a perfect success rate with magic.")
        || first.value != 0
        || second.r#type.as_deref() != Some(c"object")
        || second.index != OF_SUST_STR as u16
        || second.name.as_deref() != Some(c"Sustain Strength")
        || second.desc.as_deref() != Some(c"Your strength is sustained")
        || second.value != 0
    {
        return Err("player or object property differs after finalization".into());
    }
    for (index, projection) in property_projections().iter().enumerate() {
        let record = &table.records[index + 2];
        let lower_name = projection.name.as_deref().unwrap().to_str().unwrap();
        let upper_name = lower_name[..1].to_ascii_uppercase() + &lower_name[1..];
        if record.r#type.as_deref() != Some(c"element")
            || record.index != index as u16
            || record.name.as_deref().unwrap().to_bytes()
                != format!("{upper_name} Vulnerability").as_bytes()
            || record.desc.as_deref().unwrap().to_bytes()
                != format!("You are vulnerable to {lower_name}.").as_bytes()
            || record.value != -1
        {
            return Err(format!(
                "element property {index} differs after finalization"
            ));
        }
    }
    cleanup_player_prop(&mut table);
    Ok(())
}

// src/tests/parse/pprop.c:test_missing_record_header0:199-216.
fn property_missing(p: &mut Parser<PlayerPropertyParse<'_>>, _: &RunOptions) -> TestResult {
    require!(parser_priv(p).unwrap().prototypes.is_empty());
    for line in [
        c"code:ZERO_FAIL",
        c"desc:You are made of rock.",
        c"name:Rock",
        c"value:3",
        c"bindui:test_ui:0:1",
    ] {
        require!(parse(p, line) == ParserError::MissingRecordHeader);
    }
    ok!()
}

macro_rules! property_lines {
    ($name:literal, $($line:expr),+ $(,)?) => {
        TestCase {
            name: $name,
            function: |p, _| {
                $(require!(parse(p, $line) == ParserError::None);)+
                ok!()
            },
        }
    };
}

// src/tests/parse/pprop.c:test_code_bad0:289-311.
fn property_bad_code(p: &mut Parser<PlayerPropertyParse<'_>>, _: &RunOptions) -> TestResult {
    for (kind, code) in [
        (c"type:player", c"code:XYZZY"),
        (c"type:object", c"code:XYZZY"),
        (c"type:xyzzy", c"code:SUST_STR"),
    ] {
        require!(parse(p, kind) == ParserError::None);
        require!(parse(p, code) == ParserError::InvalidPlayPropCode);
    }
    ok!()
}

// src/tests/parse/pprop.c:test_bindui_bad0:313-331.
fn property_bad_binding(p: &mut Parser<PlayerPropertyParse<'_>>, _: &RunOptions) -> TestResult {
    require!(parse(p, c"type:player") == ParserError::None);
    require!(parse(p, c"bindui:test_ui:0:xyzzy") == ParserError::NotNumber);
    require!(parse(p, c"bindui:test_ui:1:18446744073709551615") == ParserError::InvalidValue);
    require!(parse(p, c"bindui:test_ui:1:-18446744073709551615") == ParserError::InvalidValue);
    ok!()
}

fn property_bindings(_: &mut Parser<PlayerPropertyParse<'_>>, _: &RunOptions) -> TestResult {
    let mut p = init_parse_player_prop(property_projections()).unwrap();
    for line in [
        c"type:player",
        c"code:ZERO_FAIL",
        c"value:7",
        c"name:Raw\xFF",
        c"desc:Text\xFE",
        c"bindui:one:0:3",
        c"bindui:two:1:special",
        c"type:element",
        c"value:-1",
        c"name:Weakness",
        c"desc:Weak to",
        c"bindui:three:0:-1",
    ] {
        require!(parse(&mut p, line) == ParserError::None);
    }
    let table = finish_parse_player_prop(p);
    require!(table.is_ok());
    let table = table.unwrap();
    require!(table.records[0].value == 0 && table.records[0].name.as_deref() == Some(c"Raw\xFF"));
    require!(table.records[0].desc.as_deref() == Some(c"Text\xFE"));
    require!(table.records[0].next == Some(PlayerAbilityId(1)));
    let (id, binding) = &table.bindings[0];
    require!(*id == PlayerAbilityId(0) && binding.name.as_c_str() == c"two");
    require!(binding.is_special && binding.is_aux && binding.value == 0);
    let (id, binding) = &table.bindings[1];
    require!(*id == PlayerAbilityId(0) && binding.name.as_c_str() == c"one");
    require!(!binding.is_special && !binding.is_aux && binding.value == 3);
    let (id, binding) = &table.bindings[2];
    require!(*id == PlayerAbilityId(1) && binding.name.as_c_str() == c"three<ACID>");
    require!(!binding.is_special && !binding.is_aux && binding.value == -1);
    ok!()
}

fn property_suite() -> ExitCode {
    suite_main(
        "parse/pprop",
        setup_property,
        teardown_property,
        &[
            TestCase {
                name: "missing_record_header0",
                function: property_missing,
            },
            // src/tests/parse/pprop.c:test_complete_player0:218-235.
            property_lines!(
                "complete_player0",
                c"type:player",
                c"code:ZERO_FAIL",
                c"name:Full Spellcaster",
                c"desc:You may obtain a perfect ",
                c"desc:success rate with magic."
            ),
            // src/tests/parse/pprop.c:test_complete_object0:237-254.
            property_lines!(
                "complete_object0",
                c"type:object",
                c"code:SUST_STR",
                c"bindui:test_ui:1:special",
                c"name:Sustain Strength",
                c"desc:Your strength is sustained"
            ),
            // src/tests/parse/pprop.c:test_complete_element0:256-273.
            property_lines!(
                "complete_element0",
                c"type:element",
                c"bindui:test_ui:0:-1",
                c"name:Vulnerability",
                c"desc:You are vulnerable to",
                c"value:-1"
            ),
            // src/tests/parse/pprop.c:test_name_memleak0:275-287.
            property_lines!(
                "name_memleak0",
                c"type:player",
                c"name:First Name",
                c"name:Second Name"
            ),
            TestCase {
                name: "code_bad0",
                function: property_bad_code,
            },
            TestCase {
                name: "bindui_bad0",
                function: property_bad_binding,
            },
            TestCase {
                name: "binding_requests_and_raw_text",
                function: property_bindings,
            },
        ],
    )
}

fn with_shape_parser<T>(
    table: &mut ShapeTable,
    run: impl FnOnce(&mut Parser<ShapeParse<'_>>) -> T,
) -> T {
    let mut messages = Messages::default();
    let mut events = EventBus::default();
    let mut p = init_parse_shape(EffectLookupContext {
        shapes: &[],
        summons: &[],
        messages: &mut messages,
        event_bus: &mut events,
    })
    .unwrap();
    parser_priv(&mut p).unwrap().table = std::mem::take(table);
    let result = run(&mut p);
    *table = std::mem::take(&mut parser_priv(&mut p).unwrap().table);
    result
}

fn setup_shape(_: &RunOptions) -> Result<ShapeTable, String> {
    Ok(ShapeTable::default())
}

fn teardown_shape(table: &mut ShapeTable) -> Result<(), String> {
    let mut messages = Messages::default();
    let mut events = EventBus::default();
    let mut p = init_parse_shape(EffectLookupContext {
        shapes: &[],
        summons: &[],
        messages: &mut messages,
        event_bus: &mut events,
    })
    .unwrap();
    parser_priv(&mut p).unwrap().table = std::mem::take(table);
    let mut constants = AngbandConstants::default();
    let mut result = finish_parse_shape(p, &mut constants)
        .map_err(|code| format!("shape finish error {code}"))?;
    if usize::from(constants.shape_max) != result.records.len() {
        return Err("shape count differs after finalization".into());
    }
    cleanup_shape(&mut result);
    Ok(())
}

fn shape<'p>(p: &'p mut Parser<ShapeParse<'_>>) -> &'p mut PlayerShape {
    parser_priv(p).unwrap().table.records.last_mut().unwrap()
}

fn shape_last_effect(table: &ShapeTable) -> &Effect {
    let mut effect = table
        .effects
        .effect(table.records.last().unwrap().effect.unwrap())
        .unwrap();
    while let Some(next) = effect.next {
        effect = table.effects.effect(next).unwrap();
    }
    effect
}

macro_rules! shape_case {
    ($name:literal, |$p:ident| $body:block) => {
        TestCase {
            name: $name,
            function: |table, _| with_shape_parser(table, |$p| $body),
        }
    };
}

macro_rules! shape_scalar_check {
    ($name:literal, $line:expr, $index:expr, $val:expr) => {
        shape_case!($name, |p| {
            require!(parse(p, $line) == ParserError::None);
            require!(shape(p).skills[$index] == $val);
            ok!()
        })
    };
}

// src/tests/parse/shape.c:32-631.
fn shape_suite() -> ExitCode {
    suite_main(
        "parser/shape",
        setup_shape,
        teardown_shape,
        &[
            shape_case!("missing_record_header0", |p| {
                require!(parser_priv(p).unwrap().table.records.is_empty());
                for line in [
                    c"combat:-3:-4:2",
                    c"skill-disarm-phys:-5",
                    c"skill-disarm-magic:-10",
                    c"skill-save:20",
                    c"skill-stealth:13",
                    c"skill-search:5",
                    c"skill-melee:10",
                    c"skill-throw:-5",
                    c"skill-dig:25",
                    c"obj-flags:FEATHER | FREE_ACT",
                    c"player-flags:STEAL",
                    c"values:SPEED[3] | STEALTH[3] | INFRA[5]",
                    c"effect:DAMAGE",
                    c"effect-yx:11:23",
                    c"dice:1d$S",
                    c"expr:S:PLAYER_LEVEL:+ 0",
                    c"effect-msg:turning into a bat",
                    c"blow:bite",
                ] {
                    require!(parse(p, line) == ParserError::MissingRecordHeader);
                }
                ok!()
            }),
            shape_case!("name0", |p| {
                let index = i32::from(parser_priv(p).unwrap().table.shape_max);
                require!(parse(p, c"name:fox") == ParserError::None);
                require!(
                    *shape(p)
                        == PlayerShape {
                            name: Some(c"fox".to_owned()),
                            sidx: index,
                            ..PlayerShape::default()
                        }
                );
                ok!()
            }),
            shape_case!("combat0", |p| {
                require!(parse(p, c"combat:5:2:-2") == ParserError::None);
                let shape = shape(p);
                require!((shape.to_a, shape.to_h, shape.to_d) == (-2, 5, 2));
                ok!()
            }),
            shape_scalar_check!("disarm_phys0", c"skill-disarm-phys:-5", 0, -5),
            shape_scalar_check!("disarm_magic0", c"skill-disarm-magic:-10", 1, -10),
            shape_scalar_check!("save0", c"skill-save:20", 3, 20),
            shape_scalar_check!("stealth0", c"skill-stealth:-7", 5, -7),
            shape_scalar_check!("search0", c"skill-search:12", 4, 12),
            shape_scalar_check!("melee0", c"skill-melee:9", 6, 9),
            shape_scalar_check!("throw0", c"skill-throw:3", 8, 3),
            shape_scalar_check!("dig0", c"skill-dig:8", 9, 8),
            shape_case!("obj_flags0", |p| {
                let mut want = [0; OF_SIZE];
                shape(p).flags = want;
                require!(parse(p, c"obj-flags:") == ParserError::None);
                require!(shape(p).flags == want);
                require!(parse(p, c"obj-flags:FEATHER") == ParserError::None);
                require!(parse(p, c"obj-flags:FREE_ACT | REGEN") == ParserError::None);
                for flag in [OF_FEATHER, OF_FREE_ACT, OF_REGEN] {
                    flag_on(&mut want, OF_SIZE, flag);
                }
                require!(shape(p).flags == want);
                ok!()
            }),
            shape_case!("obj_flags_bad0", |p| {
                require!(parse(p, c"obj-flags:XYZZY") == ParserError::InvalidFlag);
                ok!()
            }),
            shape_case!("player_flags0", |p| {
                let mut want = [0; PF_SIZE];
                shape(p).pflags = want;
                require!(parse(p, c"player-flags:") == ParserError::None);
                require!(shape(p).pflags == want);
                require!(parse(p, c"player-flags:STEAL") == ParserError::None);
                require!(parse(p, c"player-flags:SEE_ORE | ROCK") == ParserError::None);
                for flag in [PF_STEAL, PF_SEE_ORE, PF_ROCK] {
                    flag_on(&mut want, PF_SIZE, flag);
                }
                require!(shape(p).pflags == want);
                ok!()
            }),
            shape_case!("player_flags_bad0", |p| {
                require!(parse(p, c"player-flags:XYZZY") == ParserError::InvalidFlag);
                ok!()
            }),
            shape_case!("values0", |p| {
                shape(p).modifiers.fill(0);
                shape(p).el_info.fill(ElementInfo::default());
                require!(parse(p, c"values:STR[-2]") == ParserError::None);
                require!(parse(p, c"values:RES_POIS[3] | STEALTH[4]") == ParserError::None);
                let shape = shape(p);
                for (index, value) in shape.modifiers.iter().enumerate() {
                    let expected = match index as i32 {
                        OBJ_MOD_STR => -2,
                        OBJ_MOD_STEALTH => 4,
                        _ => 0,
                    };
                    require!(*value == expected);
                }
                for (index, element) in shape.el_info.iter().enumerate() {
                    require!(element.res_level == if index == ELEM_POIS as usize { 3 } else { 0 });
                    require!(element.flags == 0);
                }
                ok!()
            }),
            shape_case!("values_bad0", |p| {
                require!(parse(p, c"values:XYZZY[5]") == ParserError::InvalidValue);
                require!(parse(p, c"values:RES_XYZZY[1]") == ParserError::InvalidValue);
                ok!()
            }),
            shape_case!("missing_effect0", |p| {
                require!(shape(p).effect.is_none());
                for line in [
                    c"effect-yx:7:15",
                    c"dice:7+2d$S",
                    c"expr:S:PLAYER_LEVEL:* 2",
                    c"effect-msg:turning into a vampire",
                ] {
                    require!(parse(p, line) == ParserError::None);
                    require!(shape(p).effect.is_none());
                }
                ok!()
            }),
            shape_case!("effect0", |p| {
                for (line, kind, subtype, radius, other) in [
                    (c"effect:DAMAGE", EF_DAMAGE, 0, 0, 0),
                    (c"effect:CURE:POISONED", EF_CURE, TMD_POISONED, 0, 0),
                    (c"effect:SPOT:LIGHT_WEAK:2", EF_SPOT, PROJ_LIGHT_WEAK, 2, 0),
                    (c"effect:TIMED_INC:SHERO:0:5", EF_TIMED_INC, TMD_SHERO, 0, 5),
                ] {
                    require!(parse(p, line) == ParserError::None);
                    let effect = shape_last_effect(&parser_priv(p).unwrap().table);
                    require!(effect.index == kind as u16 && effect.subtype == subtype);
                    require!(
                        (effect.y, effect.x, effect.radius, effect.other) == (0, 0, radius, other)
                    );
                    require!(effect.dice.is_none() && effect.msg.is_none());
                }
                ok!()
            }),
            shape_case!("effect_yx0", |p| {
                require!(parse(p, c"effect:DAMAGE") == ParserError::None);
                require!(parse(p, c"effect-yx:7:15") == ParserError::None);
                let effect = shape_last_effect(&parser_priv(p).unwrap().table);
                require!((effect.y, effect.x) == (7, 15));
                ok!()
            }),
            shape_case!("dice0", |p| {
                require!(parse(p, c"effect:DAMAGE") == ParserError::None);
                require!(parse(p, c"dice:5+6d7") == ParserError::None);
                let table = &parser_priv(p).unwrap().table;
                let effect = shape_last_effect(table);
                require!(effect.dice.is_some_and(|id| table
                    .effects
                    .dice(id)
                    .is_some_and(|dice| dice_test_values(dice, 5, 6, 7, 0))));
                ok!()
            }),
            shape_case!("dice_bad0", |p| {
                require!(parse(p, c"effect:DAMAGE") == ParserError::None);
                require!(parse(p, c"dice:2d8+2d10-3") == ParserError::InvalidDice);
                ok!()
            }),
            shape_case!("missing_dice0", |p| {
                require!(parse(p, c"effect:DAMAGE") == ParserError::None);
                require!(parse(p, c"expr:S:PLAYER_LEVEL:/ 5 + 2") == ParserError::None);
                require!(shape_last_effect(&parser_priv(p).unwrap().table)
                    .dice
                    .is_none());
                ok!()
            }),
            shape_case!("expr0", |p| {
                require!(parse(p, c"effect:DAMAGE") == ParserError::None);
                require!(parse(p, c"dice:$B+4d$S") == ParserError::None);
                require!(parse(p, c"expr:B:PLAYER_LEVEL:* 2") == ParserError::None);
                ok!()
            }),
            shape_case!("expr_bad0", |p| {
                require!(parse(p, c"effect:DAMAGE") == ParserError::None);
                require!(parse(p, c"dice:$B+4d$S") == ParserError::None);
                require!(parse(p, c"expr:B:PLAYER_LEVEL:% 5") == ParserError::BadExpressionString);
                require!(
                    parse(p, c"expr:N:PLAYER_LEVEL:/ 5 + 1") == ParserError::UnboundExpression
                );
                ok!()
            }),
            shape_case!("effect_msg0", |p| {
                require!(parse(p, c"effect:DAMAGE") == ParserError::None);
                require!(parse(p, c"effect-msg:turning into") == ParserError::None);
                require!(
                    shape_last_effect(&parser_priv(p).unwrap().table)
                        .msg
                        .as_deref()
                        == Some(c"turning into")
                );
                require!(parse(p, c"effect-msg: a bat") == ParserError::None);
                require!(
                    shape_last_effect(&parser_priv(p).unwrap().table)
                        .msg
                        .as_deref()
                        == Some(c"turning into a bat")
                );
                ok!()
            }),
            shape_case!("blow0", |p| {
                let old_count = shape(p).num_blows;
                require!(old_count >= 0);
                for line in [c"blow:bite", c"blow:bite", c"blow:sting"] {
                    require!(parse(p, line) == ParserError::None);
                }
                require!(shape(p).num_blows == old_count + 3);
                let mut link = shape(p).blows;
                let table = &parser_priv(p).unwrap().table;
                for name in [c"sting", c"bite", c"bite"] {
                    require!(link.is_some());
                    let blow = &table.blows[link.unwrap().0];
                    require!(blow.name.as_deref() == Some(name));
                    link = blow.next;
                }
                for _ in 0..old_count {
                    require!(link.is_some());
                    link = table.blows[link.unwrap().0].next;
                }
                require!(link.is_none());
                ok!()
            }),
        ],
    )
}

fn main() -> ExitCode {
    let hints = suite_main(
        "parse/hints",
        no_setup,
        no_teardown,
        &[TestCase {
            name: "complete0",
            function: hints_complete,
        }],
    );
    let body = suite_main(
        "parse/body",
        setup_body,
        teardown_body,
        &[
            TestCase {
                name: "missing_record_header0",
                function: body_missing_header,
            },
            TestCase {
                name: "body0",
                function: body_name,
            },
            TestCase {
                name: "slot0",
                function: body_slot,
            },
            TestCase {
                name: "slot_bad0",
                function: body_bad_slot,
            },
            TestCase {
                name: "complete0",
                function: body_complete,
            },
            TestCase {
                name: "finish_padding",
                function: body_finish_padding,
            },
        ],
    );
    let history = suite_main(
        "parse/h-info",
        setup_history,
        teardown_history,
        &[
            TestCase {
                name: "missing_record_header0",
                function: history_missing_header,
            },
            TestCase {
                name: "chart0",
                function: history_chart,
            },
            TestCase {
                name: "phrase0",
                function: history_phrase,
            },
            TestCase {
                name: "finish_order_and_successor",
                function: history_finish,
            },
            TestCase {
                name: "unresolved_successor_order",
                function: history_unresolved_successor_order,
            },
        ],
    );
    let realms = suite_main(
        "parse/realm",
        setup_realm,
        teardown_realm,
        &[
            TestCase {
                name: "missing_record_header0",
                function: realm_missing_header,
            },
            TestCase {
                name: "name0",
                function: realm_name,
            },
            TestCase {
                name: "stat0",
                function: realm_stat,
            },
            TestCase {
                name: "stat_bad0",
                function: realm_bad_stat,
            },
            repeat_realm_field!("verb0", verb, c"act", c"read", c"verb:act", c"verb:read"),
            repeat_realm_field!(
                "spell_noun0",
                spell_noun,
                c"action",
                c"entry",
                c"spell-noun:action",
                c"spell-noun:entry"
            ),
            repeat_realm_field!(
                "book_noun0",
                book_noun,
                c"guide",
                c"book",
                c"book-noun:guide",
                c"book-noun:book"
            ),
            TestCase {
                name: "complete0",
                function: realm_complete,
            },
        ],
    );
    if [
        hints,
        body,
        history,
        realms,
        race_suite(),
        property_suite(),
        shape_suite(),
    ]
    .into_iter()
    .all(|status| status == ExitCode::SUCCESS)
    {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
