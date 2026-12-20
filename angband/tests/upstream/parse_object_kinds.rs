// Cases from src/tests/parse/k-info.c:70-853.
use super::{colors, parse};
use crate::common::runner::{suite_main, RunOptions, TestCase, TestFunction, TestResult};
use crate::{ok, require};
use angband::base::bitflag::flag_has;
use angband::base::color::{COLOUR_L_WHITE, COLOUR_RED};
use angband::base::dice::dice_test_values;
use angband::data::object::{
    init_parse_object, ItemPropertyLookups, ObjectKindLookups, ObjectKindParse,
};
use angband::data::object_base::ObjectBaseTable;
use angband::data::parser::{parser_priv, Parser, ParserError};
use angband::game::message::messages_init;
use angband::list::effects::{EF_ARC, EF_LIGHT_LEVEL, EF_SPOT, EF_TIMED_INC};
use angband::list::elements::{ELEM_COLD, ELEM_ELEC};
use angband::list::kind_flags::{KF_EASY_KNOW, KF_INSTA_ART};
use angband::list::object_flags::{OF_FEATHER, OF_SLOW_DIGEST};
use angband::list::object_modifiers::{OBJ_MOD_SPEED, OBJ_MOD_STEALTH};
use angband::list::player_timed::TMD_CUT;
use angband::list::projections::{PROJ_ACID, PROJ_FIRE};
use angband::list::tvals::TV_FOOD;
use angband::obj::types::{
    Brand, Curse, Effect, ObjectBase, ObjectKind, Slay, EL_INFO_IGNORE, KF_SIZE,
};
use angband::rules::effects::EffectLookupContext;
use angband::types::misc::{RandomValue, OF_SIZE};
use angband::types::state::{EventBus, Messages};
use std::ffi::CStr;
use std::process::ExitCode;

struct Fixture {
    bases: ObjectBaseTable,
    brands: [Brand; 2],
    slays: [Slay; 2],
    curses: [Curse; 3],
    messages: Messages,
    events: EventBus,
}

impl Fixture {
    fn parser(&mut self) -> Parser<ObjectKindParse<'_>> {
        self.bases[TV_FOOD as usize].num_svals = 0;
        init_parse_object(
            ObjectKindLookups {
                object_bases: &mut self.bases,
                colors: colors(),
                properties: ItemPropertyLookups {
                    brands: &self.brands,
                    slays: &self.slays,
                    curses: &self.curses,
                },
            },
            EffectLookupContext {
                shapes: &[],
                summons: &[],
                messages: &mut self.messages,
                event_bus: &mut self.events,
            },
        )
        .expect("object-kind parser")
    }

    fn record(&mut self) -> Parser<ObjectKindParse<'_>> {
        let mut p = self.parser();
        assert_eq!(parse(&mut p, c"name:Test Object Kind"), ParserError::None);
        p
    }
}

fn setup(_: &RunOptions) -> Result<Fixture, String> {
    let mut bases = std::array::from_fn(|_| ObjectBase::default());
    bases[TV_FOOD as usize].tval = TV_FOOD;
    let mut messages = Messages::default();
    messages_init(&mut messages);
    Ok(Fixture {
        bases,
        brands: [
            Brand::default(),
            Brand {
                code: Some(c"COLD_2".to_owned()),
                ..Brand::default()
            },
        ],
        slays: [
            Slay::default(),
            Slay {
                code: Some(c"ORC_3".to_owned()),
                ..Slay::default()
            },
        ],
        curses: [
            Curse::default(),
            Curse {
                name: Some(c"vulnerability".to_owned()),
                ..Curse::default()
            },
            Curse {
                name: Some(c"teleportation".to_owned()),
                ..Curse::default()
            },
        ],
        messages,
        events: EventBus::default(),
    })
}

fn current<'p>(p: &'p mut Parser<ObjectKindParse<'_>>) -> &'p ObjectKind {
    parser_priv(p)
        .unwrap()
        .table
        .records
        .last()
        .expect("object kind")
}

fn check_kind(
    fixture: &mut Fixture,
    line: &CStr,
    check: impl FnOnce(&ObjectKind) -> TestResult,
) -> TestResult {
    let mut p = fixture.record();
    require!(parse(&mut p, line) == ParserError::None);
    check(current(&mut p))
}

fn rejects(f: &mut Fixture, lines: &[&CStr], error: ParserError) -> TestResult {
    let mut p = f.record();
    for line in lines {
        require!(parse(&mut p, line) == error);
    }
    ok!()
}

fn missing_header(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = f.parser();
    require!(parser_priv(&mut p).unwrap().table.records.is_empty());
    for line in [
        c"type:TV_FOOD",
        c"graphics:~:blue",
        c"level:10",
        c"weight:2",
        c"cost:50",
        c"alloc:3:1 to 75",
        c"attack:0:0:0",
        c"armor:0:0",
        c"charges:0",
        c"pile:50:1d4",
        c"flags:IGNORE_ACID",
        c"power:10",
        c"effect:DAMAGE",
        c"effect-yx:7:14",
        c"dice:$B+5d8",
        c"expr:B:PLAYER_LEVEL:+ 0",
        c"msg:Example",
        c"vis-msg:Example",
        c"time:5+2d10",
        c"pval:0",
        c"values:RES_FIRE[-1]",
        c"desc:Example",
        c"slay:ORC_3",
        c"brand:FIRE_2",
        c"curse:teleportation:20",
    ] {
        require!(parse(&mut p, line) == ParserError::MissingRecordHeader);
    }
    ok!()
}

fn name(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = f.record();
    require!(current(&mut p).name.as_deref() == Some(c"Test Object Kind"));
    ok!()
}

fn type_bad(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = f.record();
    require!(parse(&mut p, c"type:xyzzy") == ParserError::UnrecognisedTval);
    let kind = current(&mut p);
    require!((kind.tval, kind.sval) == (0, 0));
    ok!()
}

fn alloc_bad(f: &mut Fixture, _: &RunOptions) -> TestResult {
    rejects(
        f,
        &[
            c"alloc:2:7",
            c"alloc:1:2to 7",
            c"alloc:1:2 to7",
            c"alloc:1:a to 7",
            c"alloc:1:2 to b",
            c"alloc:1:-8989999988989898889389 to 1",
            c"alloc:1:1 to 3892867393957396729696739023",
            c"alloc:1:1119392572692029396720296 to 3399268202846826927928487928482968283293",
            c"alloc:1:2 x 7",
            c"alloc:1:2 sto 7",
            c"alloc:1:2 top 7",
        ],
        ParserError::InvalidAllocation,
    )
}

fn flags(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = f.record();
    require!(parse(&mut p, c"flags:EASY_KNOW | FEATHER") == ParserError::None);
    let kind = current(&mut p);
    require!(flag_has(&kind.flags, OF_SIZE, OF_FEATHER));
    require!(!flag_has(&kind.flags, OF_SIZE, OF_SLOW_DIGEST));
    require!(flag_has(&kind.kind_flags, KF_SIZE, KF_EASY_KNOW));
    require!(!flag_has(&kind.kind_flags, KF_SIZE, KF_INSTA_ART));
    require!(parse(&mut p, c"flags:IGNORE_COLD") == ParserError::None);
    for (index, info) in current(&mut p).el_info.iter().enumerate() {
        require!(
            i32::from(info.flags)
                == if index == ELEM_COLD as usize {
                    EL_INFO_IGNORE
                } else {
                    0
                }
        );
    }
    ok!()
}

fn missing_effect(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = f.record();
    require!(current(&mut p).effect.is_none());
    for line in [c"effect-yx:3:7", c"dice:d$S", c"expr:S:PLAYER_LEVEL:+ 0"] {
        require!(parse(&mut p, line) == ParserError::None);
        require!(current(&mut p).effect.is_none());
    }
    ok!()
}

fn tail<'p>(p: &'p mut Parser<ObjectKindParse<'_>>) -> &'p Effect {
    let table = &parser_priv(p).unwrap().table;
    let mut id = table.records.last().unwrap().effect.expect("effect");
    loop {
        let effect = table.effects.effect(id).expect("effect link");
        match effect.next {
            Some(next) => id = next,
            None => return effect,
        }
    }
}

fn effects(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = f.record();
    for (line, index, subtype, radius, other) in [
        (c"effect:LIGHT_LEVEL", EF_LIGHT_LEVEL, 0, 0, 0),
        (c"effect:TIMED_INC:CUT", EF_TIMED_INC, TMD_CUT, 0, 0),
        (c"effect:SPOT:ACID:2", EF_SPOT, PROJ_ACID, 2, 0),
        (c"effect:ARC:FIRE:5:30", EF_ARC, PROJ_FIRE, 5, 30),
    ] {
        require!(parse(&mut p, line) == ParserError::None);
        let effect = tail(&mut p);
        require!(i32::from(effect.index) == index);
        require!((effect.subtype, effect.radius, effect.other) == (subtype, radius, other));
        require!(effect.dice.is_none() && effect.msg.is_none());
        require!((effect.y, effect.x) == (0, 0));
    }
    ok!()
}

fn effect_bad(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = f.record();
    require!(parse(&mut p, c"effect:XYZT") == ParserError::InvalidEffect);
    require!(parse(&mut p, c"effect:BALL:XYZT:3") == ParserError::InvalidValue);
    ok!()
}

fn effect_yx(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = f.record();
    require!(parse(&mut p, c"effect:MAP_AREA") == ParserError::None);
    require!(parse(&mut p, c"effect-yx:11:23") == ParserError::None);
    let effect = tail(&mut p);
    require!((effect.y, effect.x) == (11, 23));
    ok!()
}

fn dice(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = f.record();
    require!(parse(&mut p, c"effect:BOLT:FIRE") == ParserError::None);
    for (line, base, count, sides) in [(c"dice:5d8", 0, 5, 8), (c"dice:3+4d6", 3, 4, 6)] {
        require!(parse(&mut p, line) == ParserError::None);
        let dice = tail(&mut p).dice.expect("effect dice");
        let store = &parser_priv(&mut p).unwrap().table.effects;
        require!(dice_test_values(
            store.dice(dice).unwrap(),
            base,
            count,
            sides,
            0
        ));
    }
    ok!()
}

fn dice_bad(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = f.record();
    require!(parse(&mut p, c"effect:SPOT:LIGHT_WEAK:3:10") == ParserError::None);
    require!(parse(&mut p, c"dice:d6+d8") == ParserError::InvalidDice);
    ok!()
}

fn missing_dice(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = f.record();
    require!(parse(&mut p, c"effect:TIMED_INC:SINVIS") == ParserError::None);
    require!(parse(&mut p, c"expr:B:PLAYER_LEVEL:/ 6 + 1") == ParserError::None);
    ok!()
}

fn expression(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = f.record();
    for line in [
        c"effect:RESTORE_MANA",
        c"dice:$B",
        c"expr:B:PLAYER_HP:/ 50 + 15",
    ] {
        require!(parse(&mut p, line) == ParserError::None);
    }
    ok!()
}

fn expression_bad(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = f.record();
    require!(parse(&mut p, c"effect:TIMED_INC:OPP_FIRE") == ParserError::None);
    require!(parse(&mut p, c"dice:20+$Ad4") == ParserError::None);
    require!(
        parse(&mut p, c"expr:A:PLAYER_LEVEL:+ ( PLAYER_HP / 100 )")
            == ParserError::BadExpressionString
    );
    require!(parse(&mut p, c"expr:B:PLAYER_LEVEL:/ 8 + 1") == ParserError::UnboundExpression);
    ok!()
}

fn values(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = f.record();
    require!(parse(&mut p, c"values:STEALTH[-5]") == ParserError::None);
    require!(parse(&mut p, c"values:RES_ELEC[3] | SPEED[1+1d2]") == ParserError::None);
    let kind = current(&mut p);
    for (index, value) in kind.modifiers.iter().enumerate() {
        let expected = match index as i32 {
            OBJ_MOD_STEALTH => RandomValue {
                base: -5,
                ..RandomValue::default()
            },
            OBJ_MOD_SPEED => RandomValue {
                base: 1,
                dice: 1,
                sides: 2,
                m_bonus: 0,
            },
            _ => RandomValue::default(),
        };
        require!(*value == expected);
    }
    for (index, info) in kind.el_info.iter().enumerate() {
        require!(info.res_level == if index == ELEM_ELEC as usize { 3 } else { 0 });
    }
    ok!()
}

fn values_bad(f: &mut Fixture, _: &RunOptions) -> TestResult {
    rejects(f, &[
        c"values:XYZZY[8]", c"values:RES_XYZZY[-1]", c"values:STEALTH1]",
        c"values:RES_ELEC1]", c"values:STEALTH[1", c"values:RES_ELEC[1",
        c"values:STEALTH[-1+0000000000000000000000000001d000000000000000000000001M0000000000000000000001]",
    ], ParserError::InvalidValue)
}

fn append(
    f: &mut Fixture,
    lines: [&CStr; 2],
    expected: [&CStr; 2],
    field: impl Fn(&ObjectKind) -> Option<&CStr>,
) -> TestResult {
    let mut p = f.record();
    for (line, expected) in lines.into_iter().zip(expected) {
        require!(parse(&mut p, line) == ParserError::None);
        require!(field(current(&mut p)) == Some(expected));
    }
    ok!()
}

fn curse(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = f.record();
    for line in [c"curse:vulnerability:0", c"curse:vulnerability:-5"] {
        require!(parse(&mut p, line) == ParserError::None);
        require!(current(&mut p).curses.is_empty());
    }
    require!(parse(&mut p, c"curse:teleportation:5") == ParserError::None);
    require!(current(&mut p).curses == [0, 0, 5]);
    ok!()
}

pub(super) fn suite() -> ExitCode {
    let cases: [(&str, TestFunction<Fixture>); 40] = [
        ("missing_record_header0", missing_header),
        ("name0", name),
        ("graphics0", |f, _| {
            check_kind(f, c"graphics:~:red", |k| {
                require!((k.d_char, k.d_attr) == ('~' as i32, COLOUR_RED));
                ok!()
            })
        }),
        ("graphics1", |f, _| {
            check_kind(f, c"graphics:!:W", |k| {
                require!((k.d_char, k.d_attr) == ('!' as i32, COLOUR_L_WHITE));
                ok!()
            })
        }),
        ("type_bad0", type_bad),
        ("type0", |f, _| {
            check_kind(f, c"type:food", |k| {
                require!((k.tval, k.sval) == (TV_FOOD, 1));
                ok!()
            })
        }),
        ("level0", |f, _| {
            check_kind(f, c"level:10", |k| {
                require!(k.level == 10);
                ok!()
            })
        }),
        ("weight0", |f, _| {
            check_kind(f, c"weight:5", |k| {
                require!(k.weight == 5);
                ok!()
            })
        }),
        ("cost0", |f, _| {
            check_kind(f, c"cost:120", |k| {
                require!(k.cost == 120);
                ok!()
            })
        }),
        ("alloc0", |f, _| {
            check_kind(f, c"alloc:3:4 to 6", |k| {
                require!((k.alloc_prob, k.alloc_min, k.alloc_max) == (3, 4, 6));
                ok!()
            })
        }),
        ("alloc_bad0", alloc_bad),
        ("attack0", |f, _| {
            check_kind(f, c"attack:4d8:1d4:2d5", |k| {
                require!(
                    (
                        k.dd,
                        k.ds,
                        k.to_h.dice,
                        k.to_h.sides,
                        k.to_d.dice,
                        k.to_d.sides
                    ) == (4, 8, 1, 4, 2, 5)
                );
                ok!()
            })
        }),
        ("armor0", |f, _| {
            check_kind(f, c"armor:3:7d6", |k| {
                require!((k.ac, k.to_a.dice, k.to_a.sides) == (3, 7, 6));
                ok!()
            })
        }),
        ("charges0", |f, _| {
            check_kind(f, c"charges:2d8", |k| {
                require!((k.charge.dice, k.charge.sides) == (2, 8));
                ok!()
            })
        }),
        ("pile0", |f, _| {
            check_kind(f, c"pile:4:3d6", |k| {
                require!((k.gen_mult_prob, k.stack_size.dice, k.stack_size.sides) == (4, 3, 6));
                ok!()
            })
        }),
        ("flags0", flags),
        ("flags_bad0", |f, _| {
            rejects(f, &[c"flags:XYZZY"], ParserError::InvalidFlag)
        }),
        ("power0", |f, _| {
            check_kind(f, c"power:17", |k| {
                require!(k.power == 17);
                ok!()
            })
        }),
        ("missing_effect0", missing_effect),
        ("effect0", effects),
        ("effect_bad0", effect_bad),
        ("effect_yx0", effect_yx),
        ("dice0", dice),
        ("dice_bad0", dice_bad),
        ("missing_dice0", missing_dice),
        ("expr0", expression),
        ("expr_bad0", expression_bad),
        ("msg0", |f, _| {
            append(
                f,
                [
                    c"msg:It feels warm to the touch.",
                    c"msg: And gives off an incredible stench.",
                ],
                [
                    c"It feels warm to the touch.",
                    c"It feels warm to the touch. And gives off an incredible stench.",
                ],
                |k| k.effect_msg.as_deref(),
            )
        }),
        ("vis_msg0", |f, _| {
            append(
                f,
                [c"vis-msg:It glows.", c"vis-msg: And emits some sparks."],
                [c"It glows.", c"It glows. And emits some sparks."],
                |k| k.vis_msg.as_deref(),
            )
        }),
        ("time0", |f, _| {
            check_kind(f, c"time:4d5", |k| {
                require!((k.time.dice, k.time.sides) == (4, 5));
                ok!()
            })
        }),
        ("values0", values),
        ("values_bad0", values_bad),
        ("desc0", |f, _| {
            append(
                f,
                [c"desc:foo bar", c"desc: baz"],
                [c"foo bar", c"foo bar baz"],
                |k| k.text.as_deref(),
            )
        }),
        ("pval0", |f, _| {
            check_kind(f, c"pval:1+2d3M4", |k| {
                require!((k.pval.base, k.pval.dice, k.pval.sides, k.pval.m_bonus) == (1, 2, 3, 4));
                ok!()
            })
        }),
        ("slay0", |f, _| {
            check_kind(f, c"slay:ORC_3", |k| {
                require!(k.slays == [false, true]);
                ok!()
            })
        }),
        ("slay_bad0", |f, _| {
            rejects(f, &[c"slay:XYZZY"], ParserError::UnrecognisedSlay)
        }),
        ("brand0", |f, _| {
            check_kind(f, c"brand:COLD_2", |k| {
                require!(k.brands == [false, true]);
                ok!()
            })
        }),
        ("brand_bad0", |f, _| {
            rejects(f, &[c"brand:XYZZY"], ParserError::UnrecognisedBrand)
        }),
        ("curse0", curse),
        ("curse_bad0", |f, _| {
            rejects(f, &[c"curse:xyzzy:15"], ParserError::UnrecognisedCurse)
        }),
    ];
    suite_main(
        "parse/k-info",
        setup,
        |_| Ok(()),
        &cases.map(|(name, function)| TestCase { name, function }),
    )
}
