#[path = "../common/mod.rs"]
mod common;

use angband::base::color::{
    Colors, COLOUR_GREEN, COLOUR_L_GREEN, COLOUR_L_RED, COLOUR_ORANGE, COLOUR_PURPLE, COLOUR_RED,
    COLOUR_YELLOW,
};
use angband::base::dice::dice_test_values;
use angband::base::util::{Log, TextHooks};
use angband::data::parser::{parser_parse, parser_priv, Parser, ParserError};
use angband::data::player_timed::{
    cleanup_player_timed, finish_parse_player_timed, init_parse_player_timed, TimedParse,
    TimedTable,
};
use angband::list::effects::{EF_BALL, EF_CURE, EF_DAMAGE, EF_SPOT};
use angband::list::elements::{ELEM_COLD, ELEM_FIRE, ELEM_POIS};
use angband::list::message::MSG_HUNGRY;
use angband::list::object_flags::{OF_FREE_ACT, OF_NONE, OF_SUST_STR, OF_TELEPATHY};
use angband::list::player_flags::PF_NO_MANA;
use angband::list::player_timed::{TMD_BLIND, TMD_FOOD, TMD_SLOW};
use angband::list::projections::{PROJ_COLD, PROJ_LIGHT_WEAK};
use angband::obj::types::{Brand, Effect, Slay};
use angband::player::timed::player_timed_grade_eq;
use angband::player::types::{Player, TimedEffectData, TimedEffectDataId, TimedEffectParseState};
use angband::rules::effects::EffectLookupContext;
use angband::types::misc::EffectId;
use angband::types::state::{EventBus, Messages};
use common::runner::{suite_main, RunOptions, TestCase, TestResult};
use std::ffi::CStr;
use std::process::ExitCode;

struct Suite {
    records: Option<TimedTable>,
    cursor: TimedEffectParseState,
    colors: Colors,
    brands: Vec<Brand>,
    slays: Vec<Slay>,
    messages: Messages,
    events: EventBus,
}

// src/tests/parse/ptimed.c:setup_tests:23-62.
fn setup(_: &RunOptions) -> Result<Suite, String> {
    let mut brands = vec![Brand::default()];
    brands.extend([c"ACID_3", c"ELEC_2", c"POIS_2"].map(|code| Brand {
        code: Some(code.to_owned()),
        ..Brand::default()
    }));
    let mut slays = vec![Slay::default()];
    slays.extend(
        [c"ANIMAL_2", c"ORC_3", c"GIANT_3", c"UNDEAD_3"].map(|code| Slay {
            code: Some(code.to_owned()),
            ..Slay::default()
        }),
    );
    Ok(Suite {
        records: None,
        cursor: TimedEffectParseState::default(),
        colors: Colors::default(),
        brands,
        slays,
        messages: Messages::default(),
        events: EventBus::default(),
    })
}

fn with_parser(
    suite: &mut Suite,
    run: impl FnOnce(&mut Parser<TimedParse<'_>>) -> TestResult,
) -> TestResult {
    let mut p = init_parse_player_timed(
        &suite.brands,
        &suite.slays,
        100,
        &suite.colors,
        EffectLookupContext {
            shapes: &[],
            summons: &[],
            messages: &mut suite.messages,
            event_bus: &mut suite.events,
        },
    )
    .expect("timed effect parser");
    let parse = parser_priv(&mut p).unwrap();
    if let Some(table) = suite.records.take() {
        parse.table = table;
    }
    parse.cursor = std::mem::take(&mut suite.cursor);
    let result = run(&mut p);
    suite.cursor = std::mem::take(&mut parser_priv(&mut p).unwrap().cursor);
    let table = finish_parse_player_timed(p);
    require!(table.is_ok());
    suite.records = Some(table.unwrap());
    result
}

fn teardown(suite: &mut Suite) -> Result<(), String> {
    cleanup_player_timed(suite.records.as_mut().expect("timed records"));
    Ok(())
}

struct TestLog;
impl Log for TestLog {}

fn parse(p: &mut Parser<TimedParse<'_>>, line: &CStr) -> ParserError {
    parser_parse(p, line, &TextHooks::default(), &mut TestLog).expect("timed parser quit")
}

fn record<'p>(p: &'p mut Parser<TimedParse<'_>>) -> &'p mut TimedEffectData {
    let state = parser_priv(p).unwrap();
    &mut state.table.records[state.cursor.t.unwrap().0]
}

fn effect<'p>(p: &'p mut Parser<TimedParse<'_>>) -> &'p Effect {
    let state = parser_priv(p).unwrap();
    state.table.effects.effect(state.cursor.e.unwrap()).unwrap()
}

fn tail(table: &TimedTable, mut id: EffectId) -> EffectId {
    while let Some(next) = table.effects.effect(id).unwrap().next {
        id = next;
    }
    id
}

macro_rules! case {
    ($name:literal, |$p:ident| $body:block) => {
        TestCase {
            name: $name,
            function: |suite, _| with_parser(suite, |$p| $body),
        }
    };
}

macro_rules! expect_parse {
    ($name:literal, $($line:expr => $expected:ident),+ $(,)?) => {
        case!($name, |p| {
            $(require!(parse(p, $line) == ParserError::$expected);)+
            ok!()
        })
    };
}

macro_rules! append_text {
    ($name:literal, $field:ident, $first:expr, $second:expr, $before:expr, $after:expr) => {
        case!($name, |p| {
            require!(parse(p, $first) == ParserError::None);
            require!(record(p).$field.as_deref() == Some($before));
            require!(parse(p, $second) == ParserError::None);
            require!(record(p).$field.as_deref() == Some($after));
            ok!()
        })
    };
}

// src/tests/parse/ptimed.c:test_grade0:339-520. Exercise both color forms and
// both ways to omit the optional down message using a fixed order.
fn grade(p: &mut Parser<TimedParse<'_>>) -> TestResult {
    let inputs = [
        (
            c"grade:R:1:Starving: :You are starving!!",
            COLOUR_L_RED,
            1,
            Some(c"Starving"),
            None,
            Some(c"You are starving!!"),
        ),
        (
            c"grade:red:4:Faint:You are still faint.:You are getting faint from hunger!",
            COLOUR_RED,
            4,
            Some(c"Faint"),
            Some(c"You are still faint."),
            Some(c"You are getting faint from hunger!"),
        ),
        (
            c"grade:ORANGE:8:Weak:You are still weak.:You are getting weak from hunger!",
            COLOUR_ORANGE,
            8,
            Some(c"Weak"),
            Some(c"You are still weak."),
            Some(c"You are getting weak from hunger!"),
        ),
        (
            c"grade:y:15:Hungry:You are still hungry.:You are getting hungry.",
            COLOUR_YELLOW,
            15,
            Some(c"Hungry"),
            Some(c"You are still hungry."),
            Some(c"You are getting hungry."),
        ),
        (
            c"grade:Light Green:90:Fed:You are no longer hungry.:You are no longer full.",
            COLOUR_L_GREEN,
            90,
            Some(c"Fed"),
            Some(c"You are no longer hungry."),
            Some(c"You are no longer full."),
        ),
        (
            c"grade:g:100:Full:You are full!:",
            COLOUR_GREEN,
            100,
            Some(c"Full"),
            Some(c"You are full!"),
            None,
        ),
        (
            c"grade:purple:200: : ",
            COLOUR_PURPLE,
            200,
            None,
            None,
            None,
        ),
    ];
    record(p).grade = None;
    for (line, ..) in inputs {
        require!(parse(p, line) == ParserError::None);
    }
    let head = record(p).grade;
    require!(head.is_some());
    let table = &parser_priv(p).unwrap().table;
    let mut id = table.grades[head.unwrap().0].next;
    for (index, (_, color, max, name, up, down)) in inputs.into_iter().enumerate() {
        require!(id.is_some());
        let grade = &table.grades[id.unwrap().0];
        require!(grade.grade == index as i32 + 1 && grade.color == color && grade.max == max * 100);
        require!(
            grade.name.as_deref() == name
                && grade.up_msg.as_deref() == up
                && grade.down_msg.as_deref() == down
        );
        id = grade.next;
    }
    require!(id.is_none());
    let food = &table.food;
    require!(
        [
            food.starve,
            food.faint,
            food.weak,
            food.hungry,
            food.full,
            food.max
        ] == [100, 400, 800, 1500, 9000, 10000]
    );
    ok!()
}

// src/tests/parse/ptimed.c:test_begineffect0:662-743 and test_endeffect0:758-839.
fn transition(p: &mut Parser<TimedParse<'_>>, begin: bool, lines: [&CStr; 4]) -> TestResult {
    for (line, (index, subtype, radius, other)) in lines.into_iter().zip([
        (EF_DAMAGE, 0, 0, 0),
        (EF_CURE, TMD_BLIND, 0, 0),
        (EF_BALL, PROJ_COLD, 3, 0),
        (EF_SPOT, PROJ_LIGHT_WEAK, 2, 10),
    ]) {
        require!(parse(p, line) == ParserError::None);
        let record = record(p);
        let head = if begin {
            record.on_begin_effect
        } else {
            record.on_end_effect
        };
        require!(head.is_some());
        let parse = parser_priv(p).unwrap();
        require!(Some(tail(&parse.table, head.unwrap())) == parse.cursor.e);
        let effect = effect(p);
        require!(effect.index == index as u16 && effect.subtype == subtype);
        require!((effect.y, effect.x, effect.radius, effect.other) == (0, 0, radius, other));
        require!(effect.dice.is_none() && effect.msg.is_none());
    }
    ok!()
}

fn main() -> ExitCode {
    suite_main(
        "parse/ptimed",
        setup,
        teardown,
        &[
            case!("missing_record_header0", |p| {
                require!(parser_priv(p).unwrap().cursor.t.is_none());
                for line in [
                    c"desc:haste",
                    c"on-end:You feel yourself slow down.",
                    c"on-increase:You are more confused!",
                    c"on-decrease:You feel a little less confused.",
                    c"msgt:SPEED",
                    c"fail:1:FREE_ACT",
                    c"grade:G:10000:Haste:You feel yourself moving faster!",
                    c"resist:ACID",
                    c"brand:ACID_3",
                    c"slay:ANIMAL_2",
                    c"flag-synonym:PROT_FEAR:0",
                    c"on-begin-effect:SCRAMBLE_STATS",
                    c"on-end-effect:UNSCRAMBLE_STATS",
                    c"effect-yx:10:20",
                    c"effect-dice:2d20",
                    c"effect-expr:B:PLAYER_HP:/ 4",
                    c"effect-msg:despair",
                    c"flags:NONSTACKING",
                    c"lower-bound:1",
                ] {
                    require!(parse(p, line) == ParserError::MissingRecordHeader);
                }
                ok!()
            }),
            case!("name0", |p| {
                require!(parse(p, c"name:FOOD") == ParserError::None);
                require!(
                    parser_priv(p).unwrap().cursor.t == Some(TimedEffectDataId(TMD_FOOD as usize))
                );
                let record = record(p);
                require!(record.name.as_deref() == Some("FOOD"));
                require!(
                    record.desc.is_none()
                        && record.on_end.is_none()
                        && record.on_increase.is_none()
                        && record.on_decrease.is_none()
                );
                require!(record.msgt == 0 && record.flags == 0 && record.lower_bound == 0);
                require!(
                    record.fail.is_none()
                        && record.on_begin_effect.is_none()
                        && record.on_end_effect.is_none()
                );
                require!(record.oflag_dup == OF_NONE && !record.oflag_syn);
                require!([record.temp_resist, record.temp_brand, record.temp_slay] == [-1, -1, -1]);
                ok!()
            }),
            expect_parse!("badname0", c"name:XYZZY" => InvalidSpellName),
            append_text!(
                "desc0",
                desc,
                c"desc:nourishment",
                c"desc: (i.e. food)",
                c"nourishment",
                c"nourishment (i.e. food)"
            ),
            append_text!(
                "endmsg0",
                on_end,
                c"on-end:You no longer feel safe from evil!",
                c"on-end:  They'll be after you soon.",
                c"You no longer feel safe from evil!",
                c"You no longer feel safe from evil!  They'll be after you soon."
            ),
            append_text!(
                "incmsg0",
                on_increase,
                c"on-increase:You feel even safer from evil!",
                c"on-increase:  And the shadows seem to lighten and shrink.",
                c"You feel even safer from evil!",
                c"You feel even safer from evil!  And the shadows seem to lighten and shrink."
            ),
            append_text!(
                "decmsg0",
                on_decrease,
                c"on-decrease:You feel less safe from evil!",
                c"on-decrease:  And the shadows seem to lengthen and darken.",
                c"You feel less safe from evil!",
                c"You feel less safe from evil!  And the shadows seem to lengthen and darken."
            ),
            case!("msgt0", |p| {
                require!(parse(p, c"msgt:HUNGRY") == ParserError::None);
                require!(record(p).msgt == MSG_HUNGRY);
                ok!()
            }),
            expect_parse!("badmsgt0", c"msgt:XYZZY" => InvalidMessage),
            case!("fail0", |p| {
                for line in [
                    c"fail:1:FREE_ACT",
                    c"fail:2:FIRE",
                    c"fail:3:POIS",
                    c"fail:4:NO_MANA",
                    c"fail:5:SLOW",
                ] {
                    require!(parse(p, line) == ParserError::None);
                }
                let mut id = record(p).fail;
                let table = &parser_priv(p).unwrap().table;
                for (code, index) in [
                    (5, TMD_SLOW),
                    (4, PF_NO_MANA),
                    (3, ELEM_POIS),
                    (2, ELEM_FIRE),
                    (1, OF_FREE_ACT),
                ] {
                    require!(id.is_some());
                    let failure = &table.failures[id.unwrap().0];
                    require!((failure.code, failure.idx) == (code, index));
                    id = failure.next;
                }
                ok!()
            }),
            expect_parse!("badfail0", c"fail:1:XYZZY" => InvalidFlag, c"fail:2:XYZZY" => InvalidFlag,
            c"fail:3:XYZZY" => InvalidFlag, c"fail:4:XYZZY" => InvalidFlag, c"fail:5:XYZZY" => InvalidFlag,
            c"fail:6:FIRE" => InvalidFlag, c"fail:10:FIRE" => InvalidFlag),
            case!("grade0", |p| { grade(p) }),
            expect_parse!("badgrade0", c"name:FAST" => None, c"grade:G:-1:Haste:Grade maximum below zero" => InvalidValue,
            c"grade:G:32768:Haste:Grade maximum too large" => InvalidValue, c"grade:G:50:Haste:Valid grade" => None,
            c"grade:R:25:Haste:Grade out of order" => InvalidValue),
            case!("resist0", |p| {
                require!(parse(p, c"resist:COLD") == ParserError::None);
                require!(record(p).temp_resist == ELEM_COLD);
                ok!()
            }),
            expect_parse!("badresist0", c"resist:XYZZY" => InvalidValue),
            case!("brand0", |p| {
                for (line, expected) in [
                    (c"brand:POIS_2", c"POIS_2"),
                    (c"brand:ELEC_2", c"ELEC_2"),
                    (c"brand:ACID_3", c"ACID_3"),
                ] {
                    require!(parse(p, line) == ParserError::None);
                    let index = record(p).temp_brand as usize;
                    require!(
                        parser_priv(p).unwrap().brands[index].code.as_deref() == Some(expected)
                    );
                }
                ok!()
            }),
            expect_parse!("badbrand0", c"brand:XYZZY" => UnrecognisedBrand),
            case!("slay0", |p| {
                for (line, expected) in [
                    (c"slay:UNDEAD_3", c"UNDEAD_3"),
                    (c"slay:GIANT_3", c"GIANT_3"),
                    (c"slay:ORC_3", c"ORC_3"),
                    (c"slay:ANIMAL_2", c"ANIMAL_2"),
                ] {
                    require!(parse(p, line) == ParserError::None);
                    let index = record(p).temp_slay as usize;
                    require!(
                        parser_priv(p).unwrap().slays[index].code.as_deref() == Some(expected)
                    );
                }
                ok!()
            }),
            expect_parse!("badslay0", c"slay:XYZZY" => UnrecognisedSlay),
            case!("flagsyn0", |p| {
                require!(parse(p, c"flag-synonym:SUST_STR:0") == ParserError::None);
                require!(record(p).oflag_dup == OF_SUST_STR && !record(p).oflag_syn);
                require!(parse(p, c"flag-synonym:TELEPATHY:1") == ParserError::None);
                require!(record(p).oflag_dup == OF_TELEPATHY && record(p).oflag_syn);
                ok!()
            }),
            expect_parse!("badflagsyn0", c"flag-synonym:XYZZY:0" => InvalidObjPropCode),
            case!("missing_effect0", |p| {
                require!(parser_priv(p).unwrap().cursor.e.is_none());
                for line in [
                    c"effect-yx:10:20",
                    c"effect-dice:2d20",
                    c"effect-expr:B:PLAYER_HP:/ 4",
                    c"effect-msg:despair",
                ] {
                    require!(parse(p, line) == ParserError::MissingRecordHeader);
                }
                ok!()
            }),
            case!("begineffect0", |p| {
                transition(
                    p,
                    true,
                    [
                        c"on-begin-effect:DAMAGE",
                        c"on-begin-effect:CURE:BLIND",
                        c"on-begin-effect:BALL:COLD:3",
                        c"on-begin-effect:SPOT:LIGHT_WEAK:2:10",
                    ],
                )
            }),
            expect_parse!("badbegineffect0", c"on-begin-effect:XYZZY" => InvalidEffect, c"on-begin-effect:CURE:XYZZY" => InvalidValue),
            case!("endeffect0", |p| {
                transition(
                    p,
                    false,
                    [
                        c"on-end-effect:DAMAGE",
                        c"on-end-effect:CURE:BLIND",
                        c"on-end-effect:BALL:COLD:3",
                        c"on-end-effect:SPOT:LIGHT_WEAK:2:10",
                    ],
                )
            }),
            expect_parse!("badendeffect0", c"on-end-effect:XYZZY" => InvalidEffect, c"on-end-effect:CURE:XYZZY" => InvalidValue),
            case!("effectyx0", |p| {
                require!(parse(p, c"on-begin-effect:DAMAGE") == ParserError::None);
                require!(parse(p, c"effect-yx:10:20") == ParserError::None);
                require!((effect(p).y, effect(p).x) == (10, 20));
                ok!()
            }),
            case!("effectdice0", |p| {
                require!(parse(p, c"on-end-effect:DAMAGE") == ParserError::None);
                for (line, base, count, sides) in [
                    (c"effect-dice:5+2d20", 5, 2, 20),
                    (c"effect-dice:3+4d5", 3, 4, 5),
                ] {
                    require!(parse(p, line) == ParserError::None);
                    let id = effect(p).dice;
                    require!(id.is_some());
                    let table = &parser_priv(p).unwrap().table;
                    require!(dice_test_values(
                        table.effects.dice(id.unwrap()).unwrap(),
                        base,
                        count,
                        sides,
                        0
                    ));
                }
                ok!()
            }),
            expect_parse!("badeffectdice0", c"on-begin-effect:DAMAGE" => None, c"effect-dice:2+1d3+1d4" => InvalidDice),
            expect_parse!("effectexpr0", c"on-begin-effect:DAMAGE" => None, c"effect-dice:4d$S" => None, c"effect-expr:S:DUNGEON_LEVEL:+ 19 / 20" => None),
            expect_parse!("badeffectexpr0", c"on-end-effect:DAMAGE" => None, c"effect-dice:$B+d$S" => None,
            c"effect-expr:B:PLAYER_LEVEL:^ 2" => BadExpressionString, c"effect-expr:N:PLAYER_LEVEL:/ 5 + 1" => UnboundExpression),
            case!("effectmsg0", |p| {
                require!(parse(p, c"on-begin-effect:DAMAGE") == ParserError::None);
                require!(parse(p, c"effect-msg:despair") == ParserError::None);
                require!(effect(p).msg.as_deref() == Some(c"despair"));
                require!(parse(p, c"effect-msg: and loneliness") == ParserError::None);
                require!(effect(p).msg.as_deref() == Some(c"despair and loneliness"));
                ok!()
            }),
            case!("flags0", |p| {
                record(p).flags = 0;
                for (line, flags) in [
                    (c"flags:", 0),
                    (c"flags:NONSTACKING", 2),
                    (c"flags:COMPLETE_REST", 3),
                    (c"flags:COMPLETE_REST | NONSTACKING", 3),
                ] {
                    require!(parse(p, line) == ParserError::None);
                    require!(record(p).flags == flags);
                }
                ok!()
            }),
            expect_parse!("badflags0", c"flags:XYZZY" => InvalidFlag),
            case!("lowerbound0", |p| {
                require!(parse(p, c"lower-bound:10") == ParserError::None);
                require!(record(p).lower_bound == 10);
                ok!()
            }),
            expect_parse!("badlowerbound0", c"lower-bound:-1" => InvalidValue, c"lower-bound:-10" => InvalidValue,
            c"lower-bound:32768" => InvalidValue, c"lower-bound:65535" => InvalidValue),
            case!("grade_matching", |p| {
                let table = &parser_priv(p).unwrap().table;
                let mut player = Player {
                    timed: vec![0; TMD_FOOD as usize + 1],
                    ..Player::default()
                };
                require!(!player_timed_grade_eq(
                    table,
                    &player,
                    TMD_FOOD,
                    Some(c"Starving")
                ));
                player.timed[TMD_FOOD as usize] = 100;
                require!(player_timed_grade_eq(
                    table,
                    &player,
                    TMD_FOOD,
                    Some(c"Starving")
                ));
                player.timed[TMD_FOOD as usize] = 101;
                require!(player_timed_grade_eq(
                    table,
                    &player,
                    TMD_FOOD,
                    Some(c"Faint")
                ));
                require!(!player_timed_grade_eq(
                    table,
                    &player,
                    TMD_FOOD,
                    Some(c"faint")
                ));
                ok!()
            }),
        ],
    )
}
