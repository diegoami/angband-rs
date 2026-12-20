#[path = "../common/mod.rs"]
mod common;

use angband::base::bitflag::{flag_count, flag_has};
use angband::base::color::{Colors, COLOUR_L_GREEN, COLOUR_RED, COLOUR_SLATE};
use angband::base::dice::dice_test_values;
use angband::base::util::{Log, TextHooks};
use angband::data::parser::{parser_parse, parser_priv, Parser, ParserError};
use angband::data::trap::{cleanup_trap, finish_parse_trap, init_parse_trap, TrapParse};
use angband::game::message::messages_init;
use angband::list::effects::{
    EF_DAMAGE, EF_DRAIN_STAT, EF_SPHERE, EF_SPOT, EF_TIMED_INC, EF_TIMED_INC_NO_RES, EF_WAKE,
};
use angband::list::object_flags::{OF_FEATHER, OF_FREE_ACT, OF_HOLD_LIFE};
use angband::list::player_timed::TMD_SLOW;
use angband::list::projections::{PROJ_ACID, PROJ_FIRE, PROJ_LIGHT_WEAK};
use angband::list::stats::STAT_STR;
use angband::list::trap_flags::{TRF_FLOOR, TRF_SAVE_ARMOR, TRF_TRAP, TRF_VISIBLE};
use angband::obj::types::Effect;
use angband::rules::effects::{EffectLookupContext, EffectStore};
use angband::types::misc::{
    AngbandConstants, EffectId, RandomValue, TrapKindId, OF_SIZE, TRF_SIZE,
};
use angband::types::state::{EventBus, Messages};
use angband::types::trap::TrapKind;
use common::runner::{suite_main, RunOptions, TestCase, TestFunction, TestResult};
use std::ffi::CStr;
use std::process::ExitCode;

#[derive(Default)]
struct Fixture {
    colors: Colors,
    messages: Messages,
    events: EventBus,
}

impl Fixture {
    fn parser(&mut self) -> Parser<TrapParse<'_>> {
        init_parse_trap(
            &self.colors,
            EffectLookupContext {
                shapes: &[],
                summons: &[],
                messages: &mut self.messages,
                event_bus: &mut self.events,
            },
        )
        .expect("trap parser initializes")
    }

    fn record_parser(&mut self) -> Parser<TrapParse<'_>> {
        let mut p = self.parser();
        assert_eq!(
            parse(&mut p, c"name:test trap:test trap 1"),
            ParserError::None
        );
        p
    }
}

struct TestLog;
impl Log for TestLog {}

fn parse(p: &mut Parser<TrapParse<'_>>, line: &CStr) -> ParserError {
    parser_parse(p, line, &TextHooks::default(), &mut TestLog).expect("parser quit")
}

fn state<'p, 'a>(p: &'p mut Parser<TrapParse<'a>>) -> &'p TrapParse<'a> {
    parser_priv(p).expect("trap parser state")
}

fn record<'p>(p: &'p mut Parser<TrapParse<'_>>) -> &'p TrapKind {
    state(p).table.records.last().expect("trap record")
}

fn last_effect<'p>(
    p: &'p mut Parser<TrapParse<'_>>,
    first: impl FnOnce(&TrapKind) -> Option<EffectId>,
) -> (&'p Effect, &'p EffectStore) {
    let table = &state(p).table;
    let mut effect = table
        .effects
        .effect(first(table.records.last().unwrap()).unwrap())
        .unwrap();
    while let Some(next) = effect.next {
        effect = table.effects.effect(next).expect("trap effect link");
    }
    (effect, &table.effects)
}

// src/tests/parse/partrap.c:test_missing_header_record0:35-78.
fn missing_header_record0(fixture: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.parser();
    require!(state(&mut p).table.records.is_empty());
    for line in [
        c"graphics:;:G",
        c"appear:2:20:1",
        c"visibility:70",
        c"flags:TRAP | FLOOR | PIT",
        c"effect:DAMAGE",
        c"effect-yx:11:22",
        c"dice:4d$S",
        c"expr:S:DUNGEON_LEVEL:/ 2",
        c"effect-xtra:TIMED_INC:CUT",
        c"effect-yx-xtra:13:25",
        c"dice-xtra:8d$S",
        c"expr-xtra:S:DUNGEON_LEVEL:/ 25 + 3",
        c"save:FEATHER",
        c"desc:description",
        c"msg:message",
        c"msg-good:good",
        c"msg-bad:bad",
        c"msg-xtra:extra",
    ] {
        require!(parse(&mut p, line) == ParserError::MissingRecordHeader);
    }
    ok!()
}

fn name0(fixture: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    let expected = TrapKind {
        name: Some(c"test trap".to_owned()),
        desc: Some(c"test trap 1".to_owned()),
        ..TrapKind::default()
    };
    require!(record(&mut p) == &expected);
    ok!()
}

fn graphics0(fixture: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    for (line, glyph, attr) in [
        (c"graphics:^:Red", '^', COLOUR_RED),
        (c"graphics:%:light green", '%', COLOUR_L_GREEN),
        (c"graphics:_:s", '_', COLOUR_SLATE),
    ] {
        require!(parse(&mut p, line) == ParserError::None);
        let trap = record(&mut p);
        require!(trap.d_char == glyph as i32);
        require!(trap.d_attr == attr);
    }
    ok!()
}

fn appear0(fixture: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(parse(&mut p, c"appear:2:20:1") == ParserError::None);
    let trap = record(&mut p);
    require!((trap.rarity, trap.min_depth, trap.max_num) == (2, 20, 1));
    ok!()
}

fn visibility0(fixture: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(parse(&mut p, c"visibility:5+2d10M50") == ParserError::None);
    require!(
        record(&mut p).power
            == RandomValue {
                base: 5,
                dice: 2,
                sides: 10,
                m_bonus: 50
            }
    );
    ok!()
}

macro_rules! parse_case {
    ($name:ident, $($line:literal => $error:ident),+ $(,)?) => {
        fn $name(fixture: &mut Fixture, _: &RunOptions) -> TestResult {
            let mut p = fixture.record_parser();
            $(require!(parse(&mut p, $line) == ParserError::$error);)+
            ok!()
        }
    };
}

parse_case!(visibility_bad0, c"visibility:1d6+1d10" => NotRandom);
parse_case!(flags_bad0, c"flags:XYZZY" => InvalidFlag);
parse_case!(save_bad0, c"save:XYZZY" => InvalidFlag);

fn flags0(fixture: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(parse(&mut p, c"flags:") == ParserError::None);
    require!(flag_count(&record(&mut p).flags, TRF_SIZE) == 0);
    require!(parse(&mut p, c"flags:TRAP") == ParserError::None);
    require!(parse(&mut p, c"flags:FLOOR | VISIBLE") == ParserError::None);
    let flags = &record(&mut p).flags;
    require!(flag_count(flags, TRF_SIZE) == 3);
    for flag in [TRF_TRAP, TRF_FLOOR, TRF_VISIBLE] {
        require!(flag_has(flags, TRF_SIZE, flag));
    }
    ok!()
}

fn save0(fixture: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(parse(&mut p, c"save:FEATHER") == ParserError::None);
    require!(parse(&mut p, c"save:FREE_ACT | HOLD_LIFE") == ParserError::None);
    let flags = &record(&mut p).save_flags;
    require!(flag_count(flags, OF_SIZE) == 3);
    for flag in [OF_FEATHER, OF_FREE_ACT, OF_HOLD_LIFE] {
        require!(flag_has(flags, OF_SIZE, flag));
    }
    ok!()
}

macro_rules! missing_effect_case {
    ($name:ident, $field:ident, $($line:literal),+ $(,)?) => {
        fn $name(fixture: &mut Fixture, _: &RunOptions) -> TestResult {
            let mut p = fixture.record_parser();
            require!(record(&mut p).$field.is_none());
            $(require!(parse(&mut p, $line) == ParserError::None);)+
            require!(record(&mut p).$field.is_none());
            ok!()
        }
    };
}

missing_effect_case!(
    missing_effect0,
    effect,
    c"effect-yx:11:23",
    c"dice:4+5d$S",
    c"expr:S:DUNGEON_LEVEL:/ 10 + 2"
);
missing_effect_case!(
    missing_effect_xtra0,
    effect_xtra,
    c"effect-yx-xtra:7:15",
    c"dice-xtra:$B+5d4",
    c"expr-xtra:B:DUNGEON_LEVEL:/ 10 + 8"
);

macro_rules! effect_case {
    ($name:ident, $field:ident, $cases:expr) => {
        fn $name(fixture: &mut Fixture, _: &RunOptions) -> TestResult {
            let mut p = fixture.record_parser();
            for (line, index, subtype, radius, other) in $cases {
                require!(parse(&mut p, line) == ParserError::None);
                let (effect, _) = last_effect(&mut p, |trap| trap.$field);
                require!(
                    effect
                        == &Effect {
                            index: index as u16,
                            subtype,
                            radius,
                            other,
                            ..Effect::default()
                        }
                );
            }
            ok!()
        }
    };
}

effect_case!(
    effect0,
    effect,
    [
        (c"effect:DAMAGE", EF_DAMAGE, 0, 0, 0),
        (c"effect:TIMED_INC:SLOW", EF_TIMED_INC, TMD_SLOW, 0, 0),
        (c"effect:SPOT:FIRE:1", EF_SPOT, PROJ_FIRE, 1, 0),
        (
            c"effect:SPOT:LIGHT_WEAK:2:10",
            EF_SPOT,
            PROJ_LIGHT_WEAK,
            2,
            10
        ),
    ]
);
effect_case!(
    effect_xtra0,
    effect_xtra,
    [
        (c"effect-xtra:WAKE", EF_WAKE, 0, 0, 0),
        (c"effect-xtra:DRAIN_STAT:STR", EF_DRAIN_STAT, STAT_STR, 0, 0),
        (c"effect-xtra:SPOT:ACID:1", EF_SPOT, PROJ_ACID, 1, 0),
        (c"effect-xtra:SPHERE:FIRE:4:5", EF_SPHERE, PROJ_FIRE, 4, 5),
    ]
);
parse_case!(effect_bad0, c"effect:XYZZY" => InvalidEffect, c"effect:TIMED_INC:XYZZY" => InvalidValue);
parse_case!(effect_xtra_bad0, c"effect-xtra:XYZZY" => InvalidEffect, c"effect-xtra:BOLT:XYZZY" => InvalidValue);

macro_rules! coordinates_case {
    ($name:ident, $field:ident, $effect:literal, $coordinates:literal, $expected:expr) => {
        fn $name(fixture: &mut Fixture, _: &RunOptions) -> TestResult {
            let mut p = fixture.record_parser();
            require!(parse(&mut p, $effect) == ParserError::None);
            require!(parse(&mut p, $coordinates) == ParserError::None);
            let (effect, _) = last_effect(&mut p, |trap| trap.$field);
            require!((effect.y, effect.x) == $expected);
            ok!()
        }
    };
}

coordinates_case!(
    effect_yx0,
    effect,
    c"effect:DAMAGE",
    c"effect-yx:11:23",
    (11, 23)
);
coordinates_case!(
    effect_yx_xtra0,
    effect_xtra,
    c"effect-xtra:DAMAGE",
    c"effect-yx-xtra:13:27",
    (13, 27)
);

macro_rules! dice_case {
    ($name:ident, $field:ident, $effect:literal, $dice:literal, $base:literal, $count:literal, $sides:literal, $bonus:literal) => {
        fn $name(fixture: &mut Fixture, _: &RunOptions) -> TestResult {
            let mut p = fixture.record_parser();
            require!(parse(&mut p, $effect) == ParserError::None);
            require!(parse(&mut p, $dice) == ParserError::None);
            let (effect, store) = last_effect(&mut p, |trap| trap.$field);
            let dice = store
                .dice(effect.dice.expect("trap dice"))
                .expect("trap dice link");
            require!(dice_test_values(dice, $base, $count, $sides, $bonus));
            ok!()
        }
    };
}

dice_case!(
    dice0,
    effect,
    c"effect:DAMAGE",
    c"dice:5+2d8M30",
    5,
    2,
    8,
    30
);
dice_case!(
    dice_xtra0,
    effect_xtra,
    c"effect-xtra:DAMAGE",
    c"dice-xtra:10+5d6",
    10,
    5,
    6,
    0
);
parse_case!(dice_bad0, c"effect:DAMAGE" => None, c"dice:1d8+7" => InvalidDice);
parse_case!(dice_xtra_bad0, c"effect-xtra:DAMAGE" => None, c"dice-xtra:1d6+1d8+1d12" => InvalidDice);

macro_rules! missing_dice_case {
    ($name:ident, $field:ident, $effect:literal, $expression:literal) => {
        fn $name(fixture: &mut Fixture, _: &RunOptions) -> TestResult {
            let mut p = fixture.record_parser();
            require!(parse(&mut p, $effect) == ParserError::None);
            require!(parse(&mut p, $expression) == ParserError::None);
            let (effect, _) = last_effect(&mut p, |trap| trap.$field);
            require!(effect.dice.is_none());
            ok!()
        }
    };
}

missing_dice_case!(
    missing_dice0,
    effect,
    c"effect:DAMAGE",
    c"expr:S:DUNGEON_LEVEL:/ 5 + 2"
);
missing_dice_case!(
    missing_dice_xtra0,
    effect_xtra,
    c"effect-xtra:DAMAGE",
    c"expr-xtra:B:DUNGEON_LEVEL:* 2"
);
parse_case!(expr0, c"effect:DAMAGE" => None, c"dice:$B+5d$S" => None, c"expr:B:DUNGEON_LEVEL:/ 10 + 8" => None);
parse_case!(expr_xtra0, c"effect-xtra:DAMAGE" => None, c"dice-xtra:$B+5d$S" => None, c"expr-xtra:S:DUNGEON_LEVEL:/ 20 + 4" => None);
parse_case!(expr_bad0, c"effect:DAMAGE" => None, c"dice:$B+10d$S" => None, c"expr:S:DUNGEON_LEVEL:^ 2" => BadExpressionString, c"expr:M:DUNGEON_LEVEL:/ 8 + 1" => UnboundExpression);
parse_case!(expr_xtra_bad0, c"effect-xtra:DAMAGE" => None, c"dice-xtra:$B+4d$S" => None, c"expr-xtra:B:DUNGEON_LEVEL:% 9" => BadExpressionString, c"expr-xtra:T:DUNGEON_LEVEL:+ 1" => UnboundExpression);

macro_rules! append_case {
    ($name:ident, $field:ident, $first:literal, $second:literal) => {
        fn $name(fixture: &mut Fixture, _: &RunOptions) -> TestResult {
            let mut p = fixture.record_parser();
            require!(parse(&mut p, $first) == ParserError::None);
            require!(record(&mut p).$field.as_deref() == Some(c"First line."));
            require!(parse(&mut p, $second) == ParserError::None);
            require!(record(&mut p).$field.as_deref() == Some(c"First line.  Continued."));
            ok!()
        }
    };
}

append_case!(desc0, text, c"desc:First line.", c"desc:  Continued.");
append_case!(msg0, msg, c"msg:First line.", c"msg:  Continued.");
append_case!(
    msg_good0,
    msg_good,
    c"msg-good:First line.",
    c"msg-good:  Continued."
);
append_case!(
    msg_bad0,
    msg_bad,
    c"msg-bad:First line.",
    c"msg-bad:  Continued."
);
append_case!(
    msg_xtra0,
    msg_xtra,
    c"msg-xtra:First line.",
    c"msg-xtra:  Continued."
);

// src/tests/parse/partrap.c:test_complete0:764-840.
fn complete0(fixture: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    for line in [
        c"name:second:example",
        c"graphics:^:r",
        c"appear:1:2:0",
        c"visibility:M50",
        c"flags:TRAP | FLOOR | SAVE_ARMOR",
        c"effect:DAMAGE",
        c"dice:1d4",
        c"effect:TIMED_INC_NO_RES:SLOW",
        c"dice:20+1d20",
        c"desc:Complete description",
        c"msg-good:Success",
        c"msg-bad:Failure",
    ] {
        require!(parse(&mut p, line) == ParserError::None);
    }
    let table = &state(&mut p).table;
    let trap = table.records.last().unwrap();
    require!(trap.name.as_deref() == Some(c"second"));
    require!(trap.desc.as_deref() == Some(c"example"));
    require!(trap.text.as_deref() == Some(c"Complete description"));
    require!(trap.msg.is_none());
    require!(trap.msg_good.as_deref() == Some(c"Success"));
    require!(trap.msg_bad.as_deref() == Some(c"Failure"));
    require!(trap.msg_xtra.is_none());
    require!(trap.d_attr == COLOUR_RED);
    require!(trap.d_char == '^' as i32);
    require!((trap.rarity, trap.min_depth, trap.max_num) == (1, 2, 0));
    require!(
        trap.power
            == RandomValue {
                m_bonus: 50,
                ..RandomValue::default()
            }
    );
    require!(flag_count(&trap.flags, TRF_SIZE) == 3);
    for flag in [TRF_TRAP, TRF_FLOOR, TRF_SAVE_ARMOR] {
        require!(flag_has(&trap.flags, TRF_SIZE, flag));
    }
    require!(flag_count(&trap.save_flags, OF_SIZE) == 0);
    require!(trap.effect_xtra.is_none());
    let first = table.effects.effect(trap.effect.unwrap()).unwrap();
    let second = table.effects.effect(first.next.unwrap()).unwrap();
    require!(
        first
            == &Effect {
                index: EF_DAMAGE as u16,
                dice: first.dice,
                next: first.next,
                ..Effect::default()
            }
    );
    require!(
        second
            == &Effect {
                index: EF_TIMED_INC_NO_RES as u16,
                subtype: TMD_SLOW,
                dice: second.dice,
                ..Effect::default()
            }
    );
    require!(dice_test_values(
        table.effects.dice(first.dice.unwrap()).unwrap(),
        0,
        1,
        4,
        0
    ));
    require!(dice_test_values(
        table.effects.dice(second.dice.unwrap()).unwrap(),
        20,
        1,
        20,
        0
    ));

    let mut constants = AngbandConstants::default();
    let mut table = finish_parse_trap(p, &mut constants).expect("finish traps");
    require!(constants.trap_max == 2);
    require!(table.records.len() == 3);
    require!(table.records[0].next == Some(TrapKindId(1)));
    require!(table.records[1].next.is_none());
    require!(table.records[1].tidx == 1);
    require!(table.records[2] == TrapKind::default());
    cleanup_trap(&mut table);
    require!(table.records.is_empty());
    ok!()
}

fn main() -> ExitCode {
    let cases: [(&str, TestFunction<Fixture>); 34] = [
        ("missing_header_record0", missing_header_record0),
        ("name0", name0),
        ("graphics0", graphics0),
        ("appear0", appear0),
        ("visibility0", visibility0),
        ("visibility_bad0", visibility_bad0),
        ("flags0", flags0),
        ("flags_bad0", flags_bad0),
        ("missing_effect0", missing_effect0),
        ("effect0", effect0),
        ("effect_bad0", effect_bad0),
        ("effect_yx0", effect_yx0),
        ("dice0", dice0),
        ("dice_bad0", dice_bad0),
        ("missing_dice0", missing_dice0),
        ("expr0", expr0),
        ("expr_bad0", expr_bad0),
        ("missing_effect_xtra0", missing_effect_xtra0),
        ("effect_xtra0", effect_xtra0),
        ("effect_xtra_bad0", effect_xtra_bad0),
        ("effect_yx_xtra0", effect_yx_xtra0),
        ("dice_xtra0", dice_xtra0),
        ("dice_xtra_bad0", dice_xtra_bad0),
        ("missing_dice_xtra0", missing_dice_xtra0),
        ("expr_xtra0", expr_xtra0),
        ("expr_xtra_bad0", expr_xtra_bad0),
        ("save0", save0),
        ("save_bad0", save_bad0),
        ("desc0", desc0),
        ("msg0", msg0),
        ("msg_good0", msg_good0),
        ("msg_bad0", msg_bad0),
        ("msg_xtra0", msg_xtra0),
        ("complete0", complete0),
    ];
    suite_main(
        "parse/partrap",
        |_| {
            let mut fixture = Fixture::default();
            messages_init(&mut fixture.messages);
            Ok(fixture)
        },
        |_| Ok(()),
        &cases.map(|(name, function)| TestCase { name, function }),
    )
}
