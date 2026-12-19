#[path = "../common/mod.rs"]
mod common;

use angband::base::bitflag::flag_on;
use angband::base::file::StdHost;
use angband::base::util::{Log, TextHooks};
use angband::data::body::{cleanup_body, finish_parse_body, init_parse_body, BodyTable};
use angband::data::datafile::FileParserContext;
use angband::data::hints::{cleanup_hints, finish_parse_hints, init_parse_hints};
use angband::data::history::{finish_parse_history, init_parse_history, HistoryTable};
use angband::data::p_race::{finish_parse_p_race, init_parse_p_race, RaceParse};
use angband::data::parser::{parser_parse, parser_priv, Parser, ParserError};
use angband::data::realm::{finish_parse_realm, init_parse_realm};
use angband::list::elements::{ELEM_COLD, ELEM_DARK, ELEM_FIRE};
use angband::list::equip_slots::{
    EQUIP_BODY_ARMOR, EQUIP_BOW, EQUIP_CLOAK, EQUIP_HAT, EQUIP_LIGHT, EQUIP_RING, EQUIP_WEAPON,
};
use angband::list::object_flags::{OF_FREE_ACT, OF_HOLD_LIFE, OF_SUST_DEX};
use angband::list::player_flags::{PF_KNOW_MUSHROOM, PF_KNOW_ZAPPER, PF_SEE_ORE};
use angband::list::stats::{STAT_INT, STAT_STR};
use angband::player::types::{
    HistoryChart, HistoryChartId, HistoryEntry, MagicRealm, MagicRealmId, PlayerRace, PlayerRaceId,
    OF_SIZE, PF_SIZE,
};
use angband::types::misc::AngbandConstants;
use common::runner::{no_setup, no_teardown, suite_main, RunOptions, TestCase, TestResult};
use std::ffi::{CStr, CString};
use std::process::ExitCode;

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
    for flag in [PF_KNOW_ZAPPER, PF_SEE_ORE, PF_KNOW_MUSHROOM] {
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
    if [hints, body, history, realms, race_suite()]
        .into_iter()
        .all(|status| status == ExitCode::SUCCESS)
    {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
