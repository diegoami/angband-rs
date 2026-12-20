#[path = "../common/mod.rs"]
mod common;

use angband::base::bitflag::{flag_count, flag_has};
use angband::base::dice::dice_test_values;
use angband::base::util::{Log, TextHooks};
use angband::data::curse::{finish_parse_curse, init_parse_curse, CurseParse, CurseTable};
use angband::data::parser::{parser_parse, parser_priv, Parser, ParserError};
use angband::game::message::messages_init;
use angband::list::effects::{
    EF_CURE, EF_DAMAGE, EF_DRAIN_MANA, EF_RESTORE_STAT, EF_SPOT, EF_TIMED_DEC, EF_TIMED_INC,
};
use angband::list::elements::{ELEM_ACID, ELEM_ELEC, ELEM_FIRE};
use angband::list::object_flags::{
    OF_AFRAID, OF_AGGRAVATE, OF_NO_TELEPORT, OF_PROT_FEAR, OF_SUST_CON, OF_SUST_STR,
};
use angband::list::object_modifiers::{OBJ_MOD_SPEED, OBJ_MOD_STEALTH};
use angband::list::player_timed::{TMD_CONFUSED, TMD_CUT, TMD_POISONED};
use angband::list::projections::{PROJ_DARK_WEAK, PROJ_FIRE};
use angband::list::stats::{STAT_CON, STAT_STR};
use angband::list::tvals::{TV_CLOAK, TV_HELM};
use angband::obj::types::{Curse, Effect, Object, EL_INFO_HATES, EL_INFO_IGNORE, TV_MAX};
use angband::rules::effects::{EffectLookupContext, EffectStore};
use angband::types::misc::{AngbandConstants, RandomValue, OF_SIZE};
use angband::types::state::{EventBus, Messages};
use common::runner::{suite_main, RunOptions, TestCase, TestFunction, TestResult};
use std::ffi::{CStr, CString};
use std::process::ExitCode;

#[derive(Default)]
struct Fixture {
    messages: Messages,
    events: EventBus,
}

impl Fixture {
    fn parser(&mut self) -> Parser<CurseParse<'_>> {
        init_parse_curse(EffectLookupContext {
            shapes: &[],
            summons: &[],
            messages: &mut self.messages,
            event_bus: &mut self.events,
        })
        .expect("curse parser initialized")
    }

    fn record_parser(&mut self) -> Parser<CurseParse<'_>> {
        let mut p = self.parser();
        assert_eq!(parse(&mut p, c"name:test curse"), ParserError::None);
        p
    }
}

#[derive(Default)]
struct TestLog(Vec<CString>);
impl Log for TestLog {
    fn plog_aux(&mut self, text: &CStr) -> bool {
        self.0.push(text.to_owned());
        true
    }
}

fn parse(p: &mut Parser<CurseParse<'_>>, line: &CStr) -> ParserError {
    parser_parse(p, line, &TextHooks::default(), &mut TestLog::default()).expect("parser quit")
}

fn table<'p>(p: &'p mut Parser<CurseParse<'_>>) -> &'p CurseTable {
    &parser_priv(p).expect("curse parser state").table
}

fn record<'p>(p: &'p mut Parser<CurseParse<'_>>) -> (&'p Curse, &'p Object) {
    let table = table(p);
    let curse = table.records.last().expect("curse record");
    (
        curse,
        &table.objects[curse.obj.expect("curse object").0 as usize],
    )
}

fn last_effect<'p>(p: &'p mut Parser<CurseParse<'_>>) -> (&'p Effect, &'p EffectStore) {
    let table = table(p);
    let mut id = table.objects.last().unwrap().effect.unwrap();
    loop {
        let effect = table.effects.effect(id).expect("curse effect link");
        match effect.next {
            Some(next) => id = next,
            None => return (effect, &table.effects),
        }
    }
}

// src/tests/parse/curse.c:test_missing_record_header0:34-69.
fn missing_record_header0(fixture: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.parser();
    require!(table(&mut p).records.is_empty());
    for line in [
        c"type:cloak",
        c"weight:19",
        c"combat:-5:-8:-15",
        c"effect:TELEPORT",
        c"effect-yx:7:9",
        c"dice:$B+1d10",
        c"expr:B:WEAPON_DAMAGE:+ 0",
        c"msg:example",
        c"time:50+1d50",
        c"flags:AGGRAVATE | NO_TELEPORT",
        c"values:SPEED[2] | STEALTH[-10]",
        c"desc:example",
        c"conflict:anti-teleportation",
        c"conflict-flags:NO_TELEPORT",
    ] {
        require!(parse(&mut p, line) == ParserError::MissingRecordHeader);
    }
    ok!()
}

fn name0(fixture: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.parser();
    require!(parse(&mut p, c"name:dullness") == ParserError::None);
    let (curse, object) = record(&mut p);
    require!(curse.name.as_deref() == Some(c"dullness"));
    require!(curse.poss == [false; TV_MAX]);
    require!(object == &Object::default());
    require!(curse.conflict.is_none());
    require!(flag_count(&curse.conflict_flags, OF_SIZE) == 0);
    require!(curse.desc.is_none());
    ok!()
}

fn type0(fixture: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(parse(&mut p, c"type:cloak") == ParserError::None);
    require!(record(&mut p).0.poss[TV_CLOAK as usize]);
    ok!()
}

fn weight0(fixture: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(parse(&mut p, c"weight:-42") == ParserError::None);
    require!(record(&mut p).1.weight == -42);
    ok!()
}

fn combat0(fixture: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(parse(&mut p, c"combat:1:-2:3") == ParserError::None);
    let (_, object) = record(&mut p);
    require!((object.to_h, object.to_d, object.to_a) == (1, -2, 3));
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

parse_case!(type_bad0, c"type:xyzzy" => UnrecognisedTval);
parse_case!(weight_bad0, c"weight:32769" => InvalidValue, c"weight:-32780" => InvalidValue);
parse_case!(effect_bad0, c"effect:XYZZY" => InvalidEffect, c"effect:TIMED_INC:XYZZY" => InvalidValue);
parse_case!(dice_bad0, c"effect:DAMAGE" => None, c"dice:a" => InvalidDice, c"dice:10+8d-1" => InvalidDice);
parse_case!(expr0, c"effect:DAMAGE" => None, c"dice:$B+$Dd$S" => None, c"expr:B:PLAYER_HP:/ 8" => None);
parse_case!(expr_bad0, c"effect:DAMAGE" => None, c"dice:10+$Ad6" => None,
    c"expr:A:PLAYER_LEVEL:% 8" => BadExpressionString, c"expr:B:DUNGEON_LEVEL:+ 0" => UnboundExpression);
parse_case!(flags_bad0, c"flags:XYZZY" => InvalidFlag, c"flags:IGNORE_XYZZY" => InvalidFlag);
parse_case!(values_bad0, c"values:XYZZY[-8]" => InvalidValue, c"values:RES_XYZZY[-1]" => InvalidValue);
parse_case!(conflict_flags_bad0, c"conflict-flags:XYZZY" => InvalidFlag);

fn effect0(fixture: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    for (line, index, subtype, radius, other) in [
        (c"effect:DAMAGE", EF_DAMAGE, 0, 0, 0),
        (
            c"effect:TIMED_INC:POISONED",
            EF_TIMED_INC,
            TMD_POISONED,
            0,
            0,
        ),
        (c"effect:SPOT:FIRE:3", EF_SPOT, PROJ_FIRE, 3, 0),
        (c"effect:SPOT:DARK_WEAK:2:5", EF_SPOT, PROJ_DARK_WEAK, 2, 5),
    ] {
        require!(parse(&mut p, line) == ParserError::None);
        let (effect, _) = last_effect(&mut p);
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

fn effect_yx0(fixture: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(parse(&mut p, c"effect:MAP_AREA") == ParserError::None);
    require!(parse(&mut p, c"effect-yx:6:8") == ParserError::None);
    let (effect, _) = last_effect(&mut p);
    require!((effect.y, effect.x) == (6, 8));
    ok!()
}

fn dice0(fixture: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(parse(&mut p, c"effect:TIMED_INC:POISONED") == ParserError::None);
    for (line, base, count, sides) in [(c"dice:8+2d10", 8, 2, 10), (c"dice:-4+4d8", -4, 4, 8)] {
        require!(parse(&mut p, line) == ParserError::None);
        let (effect, store) = last_effect(&mut p);
        require!(dice_test_values(
            store.dice(effect.dice.unwrap()).unwrap(),
            base,
            count,
            sides,
            0
        ));
    }
    ok!()
}

fn msg0(fixture: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(parse(&mut p, c"msg:Initial message.") == ParserError::None);
    require!(record(&mut p).1.effect_msg.as_deref() == Some(c"Initial message."));
    require!(parse(&mut p, c"msg: Continued.") == ParserError::None);
    require!(record(&mut p).1.effect_msg.as_deref() == Some(c"Initial message. Continued."));
    ok!()
}

fn time0(fixture: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(parse(&mut p, c"time:9+10d8") == ParserError::None);
    require!(
        record(&mut p).1.time
            == RandomValue {
                base: 9,
                dice: 10,
                sides: 8,
                m_bonus: 0
            }
    );
    ok!()
}

fn flags0(fixture: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(parse(&mut p, c"flags:AGGRAVATE") == ParserError::None);
    require!(parse(&mut p, c"flags:HATES_FIRE | IGNORE_ACID") == ParserError::None);
    let (_, object) = record(&mut p);
    require!(flag_has(&object.flags, OF_SIZE, OF_AGGRAVATE));
    require!(i32::from(object.el_info[ELEM_FIRE as usize].flags) & EL_INFO_HATES != 0);
    require!(i32::from(object.el_info[ELEM_ACID as usize].flags) & EL_INFO_IGNORE != 0);
    ok!()
}

fn values0(fixture: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(parse(&mut p, c"values:SPEED[-2]") == ParserError::None);
    require!(parse(&mut p, c"values:STEALTH[4] | RES_ELEC[3]") == ParserError::None);
    let (_, object) = record(&mut p);
    require!(object.modifiers[OBJ_MOD_SPEED as usize] == -2);
    require!(object.modifiers[OBJ_MOD_STEALTH as usize] == 4);
    require!(object.el_info[ELEM_ELEC as usize].res_level == 3);
    ok!()
}

fn desc0(fixture: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(parse(&mut p, c"desc:makes you frail") == ParserError::None);
    require!(record(&mut p).0.desc.as_deref() == Some(c"makes you frail"));
    require!(parse(&mut p, c"desc: and clumsy") == ParserError::None);
    require!(record(&mut p).0.desc.as_deref() == Some(c"makes you frail and clumsy"));
    ok!()
}

fn conflict0(fixture: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(parse(&mut p, c"conflict:chilled to the bone") == ParserError::None);
    require!(record(&mut p).0.conflict.as_deref() == Some(c"|chilled to the bone|"));
    require!(parse(&mut p, c"conflict:burning up") == ParserError::None);
    require!(record(&mut p).0.conflict.as_deref() == Some(c"|chilled to the bone||burning up|"));
    ok!()
}

fn conflict_flags0(fixture: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(parse(&mut p, c"conflict-flags:AFRAID") == ParserError::None);
    require!(parse(&mut p, c"conflict-flags:PROT_FEAR | NO_TELEPORT") == ParserError::None);
    let (curse, _) = record(&mut p);
    for flag in [OF_AFRAID, OF_PROT_FEAR, OF_NO_TELEPORT] {
        require!(flag_has(&curse.conflict_flags, OF_SIZE, flag));
    }
    ok!()
}

// src/tests/parse/curse.c:test_combined0:493-623.
fn combined0(fixture: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.parser();
    for line in [
        c"name:combined",
        c"type:helm",
        c"effect:CURE:POISONED",
        c"effect:TIMED_DEC:CUT",
        c"dice:20",
        c"effect:RESTORE_STAT:STR",
        c"effect:RESTORE_STAT:CON",
        c"effect:DRAIN_MANA",
        c"dice:15",
        c"effect:TIMED_INC:CONFUSED",
        c"dice:20+1d20",
        c"time:99+1d100",
        c"conflict:sickliness",
        c"conflict:poison",
        c"conflict-flags:SUST_STR | SUST_CON",
        c"msg:Combined message.",
        c"desc:Combined description.",
    ] {
        require!(parse(&mut p, line) == ParserError::None);
    }
    let table = table(&mut p);
    let curse = &table.records[0];
    let object = &table.objects[curse.obj.unwrap().0 as usize];
    require!(curse.name.as_deref() == Some(c"combined"));
    require!(curse
        .poss
        .iter()
        .enumerate()
        .all(|(index, &possible)| possible == (index == TV_HELM as usize)));
    require!(curse.conflict.as_deref() == Some(c"|sickliness||poison|"));
    require!(curse.desc.as_deref() == Some(c"Combined description."));
    require!(flag_count(&curse.conflict_flags, OF_SIZE) == 2);
    for flag in [OF_SUST_STR, OF_SUST_CON] {
        require!(flag_has(&curse.conflict_flags, OF_SIZE, flag));
    }
    require!(
        object
            == &Object {
                time: RandomValue {
                    base: 99,
                    dice: 1,
                    sides: 100,
                    m_bonus: 0
                },
                effect: object.effect,
                effect_msg: Some(c"Combined message.".to_owned()),
                ..Object::default()
            }
    );
    let mut next = object.effect;
    for (index, subtype, values) in [
        (EF_CURE, TMD_POISONED, None),
        (EF_TIMED_DEC, TMD_CUT, Some((20, 0, 0))),
        (EF_RESTORE_STAT, STAT_STR, None),
        (EF_RESTORE_STAT, STAT_CON, None),
        (EF_DRAIN_MANA, 0, Some((15, 0, 0))),
        (EF_TIMED_INC, TMD_CONFUSED, Some((20, 1, 20))),
    ] {
        let effect = table
            .effects
            .effect(next.expect("next curse effect"))
            .unwrap();
        require!(
            effect
                == &Effect {
                    index: index as u16,
                    subtype,
                    dice: effect.dice,
                    next: effect.next,
                    ..Effect::default()
                }
        );
        if let Some((base, count, sides)) = values {
            require!(dice_test_values(
                table.effects.dice(effect.dice.unwrap()).unwrap(),
                base,
                count,
                sides,
                0
            ));
        } else {
            require!(effect.dice.is_none());
        }
        next = effect.next;
    }
    require!(next.is_none());
    ok!()
}

fn missing_effect(fixture: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    for line in [
        c"effect-yx:5:10",
        c"dice:$B+2d4",
        c"expr:B:PLAYER_LEVEL:* 3 - 2",
    ] {
        require!(parse(&mut p, line) == ParserError::None);
        require!(record(&mut p).1.effect.is_none());
    }
    ok!()
}

fn missing_dice(fixture: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(parse(&mut p, c"effect:DAMAGE") == ParserError::None);
    require!(parse(&mut p, c"expr:B:PLAYER_LEVEL:+ 0") == ParserError::None);
    let (effect, _) = last_effect(&mut p);
    require!(i32::from(effect.index) == EF_DAMAGE);
    require!(effect.dice.is_none());
    ok!()
}

fn finish_checks_weight_and_preserves_bytes(fixture: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.parser();
    for line in [c"name:first\xFF", c"weight:-9", c"flags:MULTIPLY_WEIGHT"] {
        require!(parse(&mut p, line) == ParserError::None);
    }
    let mut constants = AngbandConstants::default();
    let mut log = TestLog::default();
    require!(
        finish_parse_curse(p, &mut constants, &mut log).err()
            == Some(ParserError::InvalidValue as i32)
    );
    require!(constants.curse_max == 2);
    require!(
        log.0
            == [
                c"Curse 'first\xFF' uses MULTIPLY_WEIGHT and has a negative weight adjustment"
                    .to_owned()
            ]
    );

    let mut p = fixture.parser();
    for line in [
        c"name:first\xFF",
        c"msg:first\xFE",
        c"name:second",
        c"conflict:first\xFF",
    ] {
        require!(parse(&mut p, line) == ParserError::None);
    }
    let table = finish_parse_curse(p, &mut constants, &mut log).expect("finish curses");
    require!(constants.curse_max == 3);
    require!(table.records[0] == Curse::default());
    require!(table.records[1].name.as_deref() == Some(c"second"));
    require!(table.records[2].name.as_deref() == Some(c"first\xFF"));
    require!(table.records.iter().all(|curse| curse.next.is_none()));
    require!(
        table.objects[table.records[2].obj.unwrap().0 as usize]
            .effect_msg
            .as_deref()
            == Some(c"first\xFE")
    );
    ok!()
}

fn main() -> ExitCode {
    let cases: [(&str, TestFunction<Fixture>); 28] = [
        ("missing_record_header0", missing_record_header0),
        ("name0", name0),
        ("type0", type0),
        ("type_bad0", type_bad0),
        ("combat0", combat0),
        ("weight0", weight0),
        ("weight_bad0", weight_bad0),
        ("effect0", effect0),
        ("effect_bad0", effect_bad0),
        ("effect_yx0", effect_yx0),
        ("dice0", dice0),
        ("dice_bad0", dice_bad0),
        ("expr0", expr0),
        ("expr_bad0", expr_bad0),
        ("msg0", msg0),
        ("time0", time0),
        ("flags0", flags0),
        ("flags_bad0", flags_bad0),
        ("values0", values0),
        ("values_bad0", values_bad0),
        ("desc0", desc0),
        ("conflict0", conflict0),
        ("conflict_flags0", conflict_flags0),
        ("conflict_flags_bad0", conflict_flags_bad0),
        ("combined0", combined0),
        ("missing_effect", missing_effect),
        ("missing_dice", missing_dice),
        (
            "finish_checks_weight_and_preserves_bytes",
            finish_checks_weight_and_preserves_bytes,
        ),
    ];
    suite_main(
        "parse/curse",
        |_| {
            let mut fixture = Fixture::default();
            messages_init(&mut fixture.messages);
            Ok(fixture)
        },
        |_| Ok(()),
        &cases.map(|(name, function)| TestCase { name, function }),
    )
}
