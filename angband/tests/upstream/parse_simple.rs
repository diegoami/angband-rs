#[path = "../common/mod.rs"]
mod common;

use angband::base::file::StdHost;
use angband::base::util::{Log, TextHooks};
use angband::data::constants::{cleanup_constants, finish_parse_constants, init_parse_constants};
use angband::data::datafile::{
    run_parser_with_contextual_finish, FileParseError, FileParserContext,
};
use angband::data::parser::{parser_parse, parser_priv, Parser, ParserError};
use angband::data::world::{cleanup_world, finish_parse_world, init_parse_world};
use angband::list::message::{
    MSG_HIT_GOOD, MSG_HIT_GREAT, MSG_HIT_HI_GREAT, MSG_HIT_HI_SUPERB, MSG_HIT_SUPERB,
};
use angband::types::misc::{AngbandConstants, CriticalLevel, OCriticalLevel};
use common::runner::{no_setup, no_teardown, suite_main, RunOptions, TestCase, TestResult};
use std::ffi::{CStr, CString};
use std::process::ExitCode;

#[derive(Default)]
struct TestLog(Vec<CString>);

impl Log for TestLog {
    fn plog_aux(&mut self, text: &CStr) -> bool {
        self.0.push(text.to_owned());
        true
    }
}

/// Port of `src/tests/parse/world.c:test_complete0:11-61`.
fn world_complete0(_: &mut (), _: &RunOptions) -> TestResult {
    let mut parser = init_parse_world().expect("world parser initialized");
    let mut log = TestLog::default();
    let mut context = FileParserContext {
        user_dir: c".",
        gamedata_dir: c".",
        text: &TextHooks::default(),
        host: &mut StdHost,
        log: &mut log,
        error_limit: 20,
    };
    for line in [
        c"level:0:Town:None:Test 1",
        c"level:1:Test 1:Town:Test 2",
        c"level:2:Test 2:Test 1:None",
    ] {
        let result = parser_parse(&mut parser, line, context.text, context.log);
        require!(result == Ok(ParserError::None));
    }
    let mut levels = finish_parse_world(parser, &mut context).expect("world finish succeeds");
    let found: Vec<_> = levels
        .iter()
        .map(|level| {
            (
                level.depth,
                level.name.as_c_str(),
                level.up.as_deref(),
                level.down.as_deref(),
            )
        })
        .collect();
    require!(
        found
            == [
                (0, c"Town", None, Some(c"Test 1")),
                (1, c"Test 1", Some(c"Town"), Some(c"Test 2")),
                (2, c"Test 2", Some(c"Test 1"), None),
            ]
    );
    cleanup_world(&mut levels);
    ok!()
}

fn world_reference_errors(_: &mut (), _: &RunOptions) -> TestResult {
    let expected = [
        c"Invalid up level reference, Above, for level First",
        c"Invalid down level reference, Below, for level First",
        c"Invalid down level reference, Missing, for level Second",
    ];
    for (limit, total) in [(0, 3), (1, 1), (2, 2)] {
        let mut log = TestLog::default();
        let mut context = FileParserContext {
            user_dir: c".",
            gamedata_dir: c".",
            text: &TextHooks::default(),
            host: &mut StdHost,
            log: &mut log,
            error_limit: limit,
        };
        let result = run_parser_with_contextual_finish(
            c"world",
            init_parse_world,
            |parser, context| {
                for line in [
                    c"level:0:First:Above:Below",
                    c"level:1:Second:First:Missing",
                ] {
                    let result = parser_parse(parser, line, context.text, context.log)?;
                    if result != ParserError::None {
                        return Ok(result);
                    }
                }
                Ok(ParserError::None)
            },
            &mut context,
            finish_parse_world,
        );
        require!(result == Err(FileParseError::Parse(ParserError::InvalidValue as i32)));
        let found: Vec<_> = log.0.iter().map(CString::as_c_str).collect();
        require!(found.len() == total + 1);
        require!(found[..total] == expected[..total]);
        require!(found[total] == c"Parser finish error in world: invalid value");
    }
    ok!()
}

fn world_suite() -> ExitCode {
    suite_main(
        "parse/world",
        no_setup,
        no_teardown,
        &[
            TestCase {
                name: "complete0",
                function: world_complete0,
            },
            TestCase {
                name: "reference_errors",
                function: world_reference_errors,
            },
        ],
    )
}

type ConstantsParser = Parser<AngbandConstants>;

fn parse_constants(p: &mut ConstantsParser, line: &CStr) -> ParserError {
    parser_parse(p, line, &TextHooks::default(), &mut TestLog::default()).expect("parser quit")
}

fn constants(p: &mut ConstantsParser) -> &AngbandConstants {
    parser_priv(p).expect("constants parser state")
}

// src/tests/parse/z-info.c:setup_tests:13-17.
fn setup_constants(_: &RunOptions) -> Result<ConstantsParser, String> {
    init_parse_constants().ok_or_else(|| "could not initialize constants parser".to_owned())
}

// src/tests/parse/z-info.c:teardown_tests:19-23.
fn teardown_constants(p: &mut ConstantsParser) -> Result<(), String> {
    cleanup_constants(parser_priv(p).expect("constants parser state"));
    Ok(())
}

// src/tests/parse/z-info.c:test_negative:25-47.
fn constants_negative(p: &mut ConstantsParser, _: &RunOptions) -> TestResult {
    for line in [
        c"level-max:monsters:-1",
        c"mon-gen:chance:-1",
        c"mon-play:mult-rate:-1",
        c"dun-gen:wall-max:-1",
        c"world:dungeon-hgt:-1",
        c"carry-cap:pack-size:-1",
        c"store:shuffle:-1",
        c"obj-make:great-obj:-1",
        c"player:max-sight:-1",
    ] {
        require!(parse_constants(p, line) == ParserError::InvalidValue);
    }
    ok!()
}

// src/tests/parse/z-info.c:test_baddirective:49-79.
fn constants_bad_directive(p: &mut ConstantsParser, _: &RunOptions) -> TestResult {
    for section in [
        "level-max",
        "mon-gen",
        "mon-play",
        "dun-gen",
        "world",
        "carry-cap",
        "store",
        "obj-make",
        "player",
        "melee-critical",
        "ranged-critical",
        "o-melee-critical",
        "o-ranged-critical",
    ] {
        let line = CString::new(format!("{section}:xyzzy:1")).unwrap();
        require!(parse_constants(p, &line) == ParserError::UndefinedDirective);
    }
    ok!()
}

// src/tests/parse/z-info.c:TEST_CONSTANT_WITH_MAX:93-105,114.
fn constants_life_drain(p: &mut ConstantsParser, _: &RunOptions) -> TestResult {
    for (line, value) in [
        (c"mon-play:life-drain:0", 0),
        (c"mon-play:life-drain:100", 100),
    ] {
        require!(parse_constants(p, line) == ParserError::None);
        eq!(constants(p).life_drain_percent, value);
    }
    require!(parse_constants(p, c"mon-play:life-drain:101") == ParserError::InvalidValue);
    ok!()
}

fn reject_level<T>(
    p: &mut ConstantsParser,
    head: fn(&AngbandConstants) -> &Option<Box<T>>,
    cases: &[(&CStr, ParserError)],
) -> TestResult {
    require!(head(constants(p)).is_none());
    for &(line, error) in cases {
        require!(parse_constants(p, line) == error);
        require!(head(constants(p)).is_none());
    }
    ok!()
}

fn critical_levels(head: &Option<Box<CriticalLevel>>) -> Vec<(i32, i32, i32, i32)> {
    std::iter::successors(head.as_deref(), |level| level.next.as_deref())
        .map(|level| (level.cutoff, level.mult, level.add, level.msgt))
        .collect()
}

fn o_critical_levels(head: &Option<Box<OCriticalLevel>>) -> Vec<(u32, u32, i32)> {
    std::iter::successors(head.as_deref(), |level| level.next.as_deref())
        .map(|level| (level.chance, level.added_dice, level.msgt))
        .collect()
}

// src/tests/parse/z-info.c:test_bad_m_crit_level:208-218.
fn bad_m_crit_level(p: &mut ConstantsParser, _: &RunOptions) -> TestResult {
    reject_level(
        p,
        |z| &z.m_crit_level_head,
        &[(
            c"melee-critical-level:400:2:5:XYZZY",
            ParserError::InvalidMessage,
        )],
    )
}

// src/tests/parse/z-info.c:test_m_crit_level:220-254.
fn m_crit_level(p: &mut ConstantsParser, _: &RunOptions) -> TestResult {
    require!(parse_constants(p, c"melee-critical-level:400:2:5:HIT_GOOD") == ParserError::None);
    require!(critical_levels(&constants(p).m_crit_level_head) == [(400, 2, 5, MSG_HIT_GOOD)]);
    require!(parse_constants(p, c"melee-critical-level:900:3:15:HIT_SUPERB") == ParserError::None);
    require!(
        critical_levels(&constants(p).m_crit_level_head)
            == [(400, 2, 5, MSG_HIT_GOOD), (900, 3, 15, MSG_HIT_SUPERB)]
    );
    ok!()
}

// src/tests/parse/z-info.c:test_bad_r_crit_level:256-266.
fn bad_r_crit_level(p: &mut ConstantsParser, _: &RunOptions) -> TestResult {
    reject_level(
        p,
        |z| &z.r_crit_level_head,
        &[(
            c"ranged-critical-level:500:2:5:XYZZY",
            ParserError::InvalidMessage,
        )],
    )
}

// src/tests/parse/z-info.c:test_r_crit_level:268-302.
fn r_crit_level(p: &mut ConstantsParser, _: &RunOptions) -> TestResult {
    require!(parse_constants(p, c"ranged-critical-level:500:2:5:HIT_GOOD") == ParserError::None);
    require!(critical_levels(&constants(p).r_crit_level_head) == [(500, 2, 5, MSG_HIT_GOOD)]);
    require!(parse_constants(p, c"ranged-critical-level:-1:4:20:HIT_SUPERB") == ParserError::None);
    require!(
        critical_levels(&constants(p).r_crit_level_head)
            == [(500, 2, 5, MSG_HIT_GOOD), (-1, 4, 20, MSG_HIT_SUPERB)]
    );
    ok!()
}

// src/tests/parse/z-info.c:test_bad_o_m_crit_level:304-323.
fn bad_o_m_crit_level(p: &mut ConstantsParser, _: &RunOptions) -> TestResult {
    reject_level(
        p,
        |z| &z.o_m_crit_level_head,
        &[
            (
                c"o-melee-critical-level:0:5:HIT_HI_SUPERB",
                ParserError::InvalidValue,
            ),
            (
                c"o-melee-critical-level:40:5:XYZZY",
                ParserError::InvalidMessage,
            ),
            (
                c"o-melee-critical-level:0:5:XYZZY",
                ParserError::InvalidValue,
            ),
        ],
    )
}

// src/tests/parse/z-info.c:test_o_m_crit_level:325-356.
fn o_m_crit_level(p: &mut ConstantsParser, _: &RunOptions) -> TestResult {
    require!(parse_constants(p, c"o-melee-critical-level:40:5:HIT_HI_SUPERB") == ParserError::None);
    require!(o_critical_levels(&constants(p).o_m_crit_level_head) == [(40, 5, MSG_HIT_HI_SUPERB)]);
    require!(parse_constants(p, c"o-melee-critical-level:12:4:HIT_HI_GREAT") == ParserError::None);
    require!(
        o_critical_levels(&constants(p).o_m_crit_level_head)
            == [(40, 5, MSG_HIT_HI_SUPERB), (12, 4, MSG_HIT_HI_GREAT)]
    );
    ok!()
}

// src/tests/parse/z-info.c:test_bad_o_r_crit_level:358-377.
fn bad_o_r_crit_level(p: &mut ConstantsParser, _: &RunOptions) -> TestResult {
    reject_level(
        p,
        |z| &z.o_r_crit_level_head,
        &[
            (
                c"o-ranged-critical-level:0:3:HIT_SUPERB",
                ParserError::InvalidValue,
            ),
            (
                c"o-ranged-critical-level:50:3:XYZZY",
                ParserError::InvalidMessage,
            ),
            (
                c"o-ranged-critical-level:0:3:XYZZY",
                ParserError::InvalidValue,
            ),
        ],
    )
}

// src/tests/parse/z-info.c:test_o_r_crit_level:379-410.
fn o_r_crit_level(p: &mut ConstantsParser, _: &RunOptions) -> TestResult {
    require!(parse_constants(p, c"o-ranged-critical-level:50:3:HIT_SUPERB") == ParserError::None);
    require!(o_critical_levels(&constants(p).o_r_crit_level_head) == [(50, 3, MSG_HIT_SUPERB)]);
    require!(parse_constants(p, c"o-ranged-critical-level:10:2:HIT_GREAT") == ParserError::None);
    require!(
        o_critical_levels(&constants(p).o_r_crit_level_head)
            == [(50, 3, MSG_HIT_SUPERB), (10, 2, MSG_HIT_GREAT)]
    );
    ok!()
}

fn constants_finish_cutoffs(_: &mut ConstantsParser, _: &RunOptions) -> TestResult {
    let mut p = init_parse_constants().unwrap();
    for line in [
        c"melee-critical-level:2:1:0:HIT_GOOD",
        c"melee-critical-level:-1:1:0:HIT_GOOD",
    ] {
        require!(parse_constants(&mut p, line) == ParserError::None);
    }
    let mut log = TestLog::default();
    require!(finish_parse_constants(p, &mut log).is_ok());
    require!(log.0.is_empty());

    let mut p = init_parse_constants().unwrap();
    for section in ["melee-critical-level", "ranged-critical-level"] {
        for cutoff in [3, 2, -1] {
            let line = CString::new(format!("{section}:{cutoff}:1:0:HIT_GOOD")).unwrap();
            require!(parse_constants(&mut p, &line) == ParserError::None);
        }
    }
    require!(finish_parse_constants(p, &mut log) == Err(ParserError::NonSequentialRecords as i32));
    let found: Vec<_> = log.0.iter().map(CString::as_c_str).collect();
    require!(
        found
            == [
                c"The cutoffs for melee criticals in constants.txt are not strictly increasing.",
                c"The cutoffs for ranged criticals in constants.txt are not strictly increasing.",
            ]
    );
    ok!()
}

// src/tests/parse/z-info.c:TEST_CONSTANT:81-91. The value is the upstream macro's
// invocation line, which distinguishes fields that share a directive format.
macro_rules! constant_case {
    ($name:literal, $section:literal, $label:literal, $field:ident, $value:literal) => {
        TestCase {
            name: $name,
            function: |p, _| {
                let line = CString::new(concat!($section, ":", $label, ":", $value)).unwrap();
                require!(parse_constants(p, &line) == ParserError::None);
                eq!(constants(p).$field, $value);
                ok!()
            },
        }
    };
}

// src/tests/parse/z-info.c:tests:418-515.
fn constants_suite() -> ExitCode {
    suite_main(
        "parse/z-info",
        setup_constants,
        teardown_constants,
        &[
            TestCase {
                name: "negative",
                function: constants_negative,
            },
            TestCase {
                name: "baddirective",
                function: constants_bad_directive,
            },
            TestCase {
                name: "bad_m_crit_level",
                function: bad_m_crit_level,
            },
            TestCase {
                name: "bad_r_crit_level",
                function: bad_r_crit_level,
            },
            TestCase {
                name: "bad_o_m_crit_level",
                function: bad_o_m_crit_level,
            },
            TestCase {
                name: "bad_o_r_crit_level",
                function: bad_o_r_crit_level,
            },
            constant_case!(
                "monsters_max",
                "level-max",
                "monsters",
                level_monster_max,
                109
            ),
            constant_case!("mon_chance", "mon-gen", "chance", alloc_monster_chance, 111),
            constant_case!(
                "monsters_min",
                "mon-gen",
                "level-min",
                level_monster_min,
                112
            ),
            constant_case!("town_day", "mon-gen", "town-day", town_monsters_day, 113),
            constant_case!(
                "town_night",
                "mon-gen",
                "town-night",
                town_monsters_night,
                114
            ),
            constant_case!("repro_max", "mon-gen", "repro-max", repro_monster_max, 115),
            constant_case!(
                "ood_chance",
                "mon-gen",
                "ood-chance",
                ood_monster_chance,
                116
            ),
            constant_case!(
                "ood_amount",
                "mon-gen",
                "ood-amount",
                ood_monster_amount,
                117
            ),
            constant_case!("group_max", "mon-gen", "group-max", monster_group_max, 118),
            constant_case!(
                "group_dist",
                "mon-gen",
                "group-dist",
                monster_group_dist,
                119
            ),
            constant_case!(
                "break_glyph",
                "mon-play",
                "break-glyph",
                glyph_hardness,
                121
            ),
            constant_case!(
                "mult_rate",
                "mon-play",
                "mult-rate",
                repro_monster_rate,
                122
            ),
            TestCase {
                name: "life_drain",
                function: constants_life_drain,
            },
            constant_case!("flee_range", "mon-play", "flee-range", flee_range, 124),
            constant_case!("turn_range", "mon-play", "turn-range", turn_range, 125),
            constant_case!("cent_max", "dun-gen", "cent-max", level_room_max, 127),
            constant_case!("door_max", "dun-gen", "door-max", level_door_max, 128),
            constant_case!("wall_max", "dun-gen", "wall-max", wall_pierce_max, 129),
            constant_case!("tunn_max", "dun-gen", "tunn-max", tunn_grid_max, 130),
            constant_case!("amt_room", "dun-gen", "amt-room", room_item_av, 131),
            constant_case!("amt_item", "dun-gen", "amt-item", both_item_av, 132),
            constant_case!("amt_gold", "dun-gen", "amt-gold", both_gold_av, 133),
            constant_case!("pit_max", "dun-gen", "pit-max", level_pit_max, 134),
            constant_case!("max_depth", "world", "max-depth", max_depth, 136),
            constant_case!("day_length", "world", "day-length", day_length, 137),
            constant_case!("dungeon_hgt", "world", "dungeon-hgt", dungeon_hgt, 138),
            constant_case!("dungeon_wid", "world", "dungeon-wid", dungeon_wid, 139),
            constant_case!("town_hgt", "world", "town-hgt", town_hgt, 140),
            constant_case!("town_wid", "world", "town-wid", town_wid, 141),
            constant_case!(
                "feeling_total",
                "world",
                "feeling-total",
                feeling_total,
                142
            ),
            constant_case!("feeling_need", "world", "feeling-need", feeling_need, 143),
            constant_case!("stair_skip", "world", "stair-skip", stair_skip, 144),
            constant_case!("move_energy", "world", "move-energy", move_energy, 145),
            constant_case!("pack_size", "carry-cap", "pack-size", pack_size, 147),
            constant_case!("quiver_size", "carry-cap", "quiver-size", quiver_size, 148),
            constant_case!(
                "quiver_slot_size",
                "carry-cap",
                "quiver-slot-size",
                quiver_slot_size,
                149
            ),
            constant_case!(
                "thrown_quiver_mult",
                "carry-cap",
                "thrown-quiver-mult",
                thrown_quiver_mult,
                150
            ),
            constant_case!("floor_size", "carry-cap", "floor-size", floor_size, 151),
            constant_case!("inven_max", "store", "inven-max", store_inven_max, 153),
            constant_case!("turns", "store", "turns", store_turns, 154),
            constant_case!("shuffle", "store", "shuffle", store_shuffle, 155),
            constant_case!(
                "magic-level",
                "store",
                "magic-level",
                store_magic_level,
                156
            ),
            constant_case!("max_obj_depth", "obj-make", "max-depth", max_obj_depth, 158),
            constant_case!("great_obj", "obj-make", "great-obj", great_obj, 159),
            constant_case!("great_ego", "obj-make", "great-ego", great_ego, 160),
            constant_case!("fuel_torch", "obj-make", "fuel-torch", fuel_torch, 161),
            constant_case!("fuel_lamp", "obj-make", "fuel-lamp", fuel_lamp, 162),
            constant_case!(
                "default_lamp",
                "obj-make",
                "default-lamp",
                default_lamp,
                163
            ),
            constant_case!("max_sight", "player", "max-sight", max_sight, 165),
            constant_case!("max_range", "player", "max-range", max_range, 166),
            constant_case!("start_gold", "player", "start-gold", start_gold, 167),
            constant_case!("food_value", "player", "food-value", food_value, 168),
            constant_case!(
                "m_crit_debuff_toh",
                "melee-critical",
                "debuff-toh",
                m_crit_debuff_toh,
                171
            ),
            constant_case!(
                "m_crit_chance_weight_scl",
                "melee-critical",
                "chance-weight-scale",
                m_crit_chance_weight_scl,
                172
            ),
            constant_case!(
                "m_crit_chance_toh_scl",
                "melee-critical",
                "chance-toh-scale",
                m_crit_chance_toh_scl,
                173
            ),
            constant_case!(
                "m_crit_chance_level_scl",
                "melee-critical",
                "chance-level-scale",
                m_crit_chance_level_scl,
                174
            ),
            constant_case!(
                "m_crit_chance_toh_skill_scl",
                "melee-critical",
                "chance-toh-skill-scale",
                m_crit_chance_toh_skill_scl,
                175
            ),
            constant_case!(
                "m_crit_chance_offset",
                "melee-critical",
                "chance-offset",
                m_crit_chance_offset,
                176
            ),
            constant_case!(
                "m_crit_chance_range",
                "melee-critical",
                "chance-range",
                m_crit_chance_range,
                177
            ),
            constant_case!(
                "m_crit_power_weight_scl",
                "melee-critical",
                "power-weight-scale",
                m_crit_power_weight_scl,
                178
            ),
            constant_case!(
                "m_crit_power_random",
                "melee-critical",
                "power-random",
                m_crit_power_random,
                179
            ),
            TestCase {
                name: "m_crit_level",
                function: m_crit_level,
            },
            constant_case!(
                "r_crit_debuff_toh",
                "ranged-critical",
                "debuff-toh",
                r_crit_debuff_toh,
                181
            ),
            constant_case!(
                "r_crit_chance_weight_scl",
                "ranged-critical",
                "chance-weight-scale",
                r_crit_chance_weight_scl,
                182
            ),
            constant_case!(
                "r_crit_chance_toh_scl",
                "ranged-critical",
                "chance-toh-scale",
                r_crit_chance_toh_scl,
                183
            ),
            constant_case!(
                "r_crit_chance_level_scl",
                "ranged-critical",
                "chance-level-scale",
                r_crit_chance_level_scl,
                184
            ),
            constant_case!(
                "r_crit_chance_launched_toh_skill_scl",
                "ranged-critical",
                "chance-launched-toh-skill-scale",
                r_crit_chance_launched_toh_skill_scl,
                185
            ),
            constant_case!(
                "r_crit_chance_thrown_toh_skill_scl",
                "ranged-critical",
                "chance-thrown-toh-skill-scale",
                r_crit_chance_thrown_toh_skill_scl,
                186
            ),
            constant_case!(
                "r_crit_chance_offset",
                "ranged-critical",
                "chance-offset",
                r_crit_chance_offset,
                187
            ),
            constant_case!(
                "r_crit_chance_range",
                "ranged-critical",
                "chance-range",
                r_crit_chance_range,
                188
            ),
            constant_case!(
                "r_crit_power_weight_scl",
                "ranged-critical",
                "power-weight-scale",
                r_crit_power_weight_scl,
                189
            ),
            constant_case!(
                "r_crit_power_random",
                "ranged-critical",
                "power-random",
                r_crit_power_random,
                190
            ),
            TestCase {
                name: "r_crit_level",
                function: r_crit_level,
            },
            constant_case!(
                "o_m_crit_debuff_toh",
                "o-melee-critical",
                "debuff-toh",
                o_m_crit_debuff_toh,
                192
            ),
            constant_case!(
                "o_m_crit_power_toh_scl_num",
                "o-melee-critical",
                "power-toh-scale-numerator",
                o_m_crit_power_toh_scl_num,
                193
            ),
            constant_case!(
                "o_m_crit_power_toh_scl_den",
                "o-melee-critical",
                "power-toh-scale-denominator",
                o_m_crit_power_toh_scl_den,
                194
            ),
            constant_case!(
                "o_m_crit_chance_power_scl_den",
                "o-melee-critical",
                "chance-power-scale-numerator",
                o_m_crit_chance_power_scl_num,
                195
            ),
            constant_case!(
                "o_m_crit_chance_power_scl_num",
                "o-melee-critical",
                "chance-power-scale-denominator",
                o_m_crit_chance_power_scl_den,
                196
            ),
            constant_case!(
                "o_m_crit_chance_add_den",
                "o-melee-critical",
                "chance-add-denominator",
                o_m_crit_chance_add_den,
                197
            ),
            TestCase {
                name: "o_m_crit_level",
                function: o_m_crit_level,
            },
            constant_case!(
                "o_r_crit_debuff_toh",
                "o-ranged-critical",
                "debuff-toh",
                o_r_crit_debuff_toh,
                199
            ),
            constant_case!(
                "o_r_crit_power_launched_toh_scl_num",
                "o-ranged-critical",
                "power-launched-toh-scale-numerator",
                o_r_crit_power_launched_toh_scl_num,
                200
            ),
            constant_case!(
                "o_r_crit_power_launched_toh_scl_den",
                "o-ranged-critical",
                "power-launched-toh-scale-denominator",
                o_r_crit_power_launched_toh_scl_den,
                201
            ),
            constant_case!(
                "o_r_crit_power_thrown_toh_scl_num",
                "o-ranged-critical",
                "power-thrown-toh-scale-numerator",
                o_r_crit_power_thrown_toh_scl_num,
                202
            ),
            constant_case!(
                "o_r_crit_power_thrown_toh_scl_den",
                "o-ranged-critical",
                "power-thrown-toh-scale-denominator",
                o_r_crit_power_thrown_toh_scl_den,
                203
            ),
            constant_case!(
                "o_r_crit_chance_power_scl_den",
                "o-ranged-critical",
                "chance-power-scale-numerator",
                o_r_crit_chance_power_scl_num,
                204
            ),
            constant_case!(
                "o_r_crit_chance_power_scl_num",
                "o-ranged-critical",
                "chance-power-scale-denominator",
                o_r_crit_chance_power_scl_den,
                205
            ),
            constant_case!(
                "o_r_crit_chance_add_den",
                "o-ranged-critical",
                "chance-add-denominator",
                o_r_crit_chance_add_den,
                206
            ),
            TestCase {
                name: "o_r_crit_level",
                function: o_r_crit_level,
            },
            constant_case!(
                "lore_cast_threshold",
                "player",
                "lore-cast-threshold",
                lore_cast_threshold,
                169
            ),
            TestCase {
                name: "finish_cutoffs",
                function: constants_finish_cutoffs,
            },
        ],
    )
}

fn main() -> ExitCode {
    let world = world_suite();
    let constants = constants_suite();
    if world == ExitCode::SUCCESS && constants == ExitCode::SUCCESS {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
