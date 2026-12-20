// Cases from src/tests/parse/e-info.c:105-757.
use super::parse;
use crate::common::runner::{suite_main, RunOptions, TestCase, TestFunction, TestResult};
use crate::{ok, require};
use angband::base::bitflag::flag_on;
use angband::data::ego_item::{
    cleanup_ego, finish_parse_ego, init_parse_ego, EgoLookups, EgoParse, NO_MINIMUM,
};
use angband::data::object::ItemPropertyLookups;
use angband::data::parser::{parser_priv, Parser, ParserError};
use angband::list::elements::{ELEM_ACID, ELEM_POIS};
use angband::list::kind_flags::KF_RAND_POWER;
use angband::list::object_flags::{OF_FEATHER, OF_PROT_FEAR, OF_SEE_INVIS};
use angband::list::object_modifiers::{OBJ_MOD_INFRA, OBJ_MOD_SPEED, OBJ_MOD_STEALTH};
use angband::list::tvals::{TV_CLOAK, TV_HELM, TV_SWORD};
use angband::obj::types::{
    Activation, ActivationId, Brand, Curse, EgoItem, ObjectKind, Slay, EL_INFO_IGNORE, KF_SIZE,
};
use angband::types::misc::{AngbandConstants, RandomValue, OF_SIZE};
use std::ffi::CStr;
use std::process::ExitCode;
use std::sync::LazyLock;

pub(super) static BRANDS: LazyLock<[Brand; 3]> = LazyLock::new(|| {
    [
        Brand::default(),
        Brand {
            code: Some(c"COLD_2".to_owned()),
            ..Brand::default()
        },
        Brand {
            code: Some(c"ACID_3".to_owned()),
            ..Brand::default()
        },
    ]
});

pub(super) static SLAYS: LazyLock<[Slay; 3]> = LazyLock::new(|| {
    [
        Slay::default(),
        Slay {
            code: Some(c"ORC_3".to_owned()),
            ..Slay::default()
        },
        Slay {
            code: Some(c"ANIMAL_2".to_owned()),
            ..Slay::default()
        },
    ]
});

pub(super) static CURSES: LazyLock<[Curse; 3]> = LazyLock::new(|| {
    [
        Curse::default(),
        Curse {
            name: Some(c"vulnerability".to_owned()),
            ..Curse::default()
        },
        Curse {
            name: Some(c"teleportation".to_owned()),
            ..Curse::default()
        },
    ]
});

static KINDS: LazyLock<[ObjectKind; 6]> = LazyLock::new(|| {
    let entries = [
        (c"& Cloak~", TV_CLOAK, 1),
        (c"& Fur Cloak~", TV_CLOAK, 2),
        (c"& Dagger~", TV_SWORD, 1),
        (c"& Rapier~", TV_SWORD, 2),
        (c"& Skullcap~", TV_HELM, 1),
        (c"& Steel Helm~", TV_HELM, 2),
    ];
    std::array::from_fn(|index| {
        let (name, tval, sval) = entries[index];
        ObjectKind {
            name: Some(name.to_owned()),
            kidx: index as u32,
            tval,
            sval,
            ..ObjectKind::default()
        }
    })
});

pub(super) fn activations(names: [&CStr; 3]) -> [Activation; 4] {
    std::array::from_fn(|index| Activation {
        name: index.checked_sub(1).map(|slot| names[slot].to_owned()),
        index: index as i32,
        next: (index < 3).then_some(ActivationId(index as i32 + 1)),
        ..Activation::default()
    })
}

static ACTIVATIONS: LazyLock<[Activation; 4]> =
    LazyLock::new(|| activations([c"CURE_POISON", c"RESTORE_MANA", c"ILLUMINATION"]));

type EgoParser = Parser<EgoParse<'static>>;

fn setup(_: &RunOptions) -> Result<EgoParser, String> {
    init_parse_ego(EgoLookups {
        object_kinds: &*KINDS,
        activations: &*ACTIVATIONS,
        properties: ItemPropertyLookups {
            brands: &*BRANDS,
            slays: &*SLAYS,
            curses: &*CURSES,
        },
    })
    .ok_or_else(|| "could not initialize ego-item parser".into())
}

fn teardown(p: &mut EgoParser) -> Result<(), String> {
    let mut constants = AngbandConstants::default();
    let mut rows = finish_parse_ego(
        std::mem::replace(p, setup(&RunOptions::default())?),
        &mut constants,
    )
    .map_err(|error| format!("ego-item finish returned {error}"))?;
    cleanup_ego(&mut rows);
    Ok(())
}

fn current(p: &mut EgoParser) -> &EgoItem {
    parser_priv(p)
        .unwrap()
        .table
        .records
        .last()
        .expect("ego item")
}

fn check(p: &mut EgoParser, line: &CStr, check: impl FnOnce(&EgoItem) -> TestResult) -> TestResult {
    require!(parse(p, line) == ParserError::None);
    check(current(p))
}

fn rejects(p: &mut EgoParser, lines: &[&CStr], error: ParserError) -> TestResult {
    for line in lines {
        require!(parse(p, line) == error);
    }
    ok!()
}

fn missing_header(p: &mut EgoParser, _: &RunOptions) -> TestResult {
    require!(parser_priv(p).unwrap().table.records.is_empty());
    rejects(
        p,
        &[
            c"info:1000:10",
            c"alloc:40:10 to 100",
            c"type:sword",
            c"item:helm:Skullcap",
            c"combat:d6:d6:d4",
            c"min-combat:15:255:0",
            c"act:ILLUMINATION",
            c"time:30+1d30",
            c"flags:FEATHER | IGNORE_FIRE",
            c"flags-off:TAKES_FUEL | HATES_ACID",
            c"values:STEALTH[d2]",
            c"min-values:STEALTH[0] | SPEED[0]",
            c"desc:Example",
            c"slay:ORC_3",
            c"brand:COLD_2",
            c"curse:vulnerability:10",
        ],
        ParserError::MissingRecordHeader,
    )
}

fn name(p: &mut EgoParser, _: &RunOptions) -> TestResult {
    check(p, c"name:of Resist Lightning", |e| {
        require!(
            *e == EgoItem {
                name: Some(c"of Resist Lightning".to_owned()),
                min_to_h: NO_MINIMUM,
                min_to_d: NO_MINIMUM,
                min_to_a: NO_MINIMUM,
                ..EgoItem::default()
            }
        );
        ok!()
    })
}

fn alloc_bad(p: &mut EgoParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"alloc:40:10 100") == ParserError::InvalidAllocation);
    rejects(
        p,
        &[
            c"alloc:40:-1 to 100",
            c"alloc:40:0 to 290",
            c"alloc:40:370 to 40",
            c"alloc:40:30 to -7",
            c"alloc:40:-70 to -3",
            c"alloc:40:-10 to 371",
            c"alloc:40:268 to 500",
        ],
        ParserError::OutOfBounds,
    )
}

fn possible_items(p: &mut EgoParser) -> Vec<u32> {
    let table = &parser_priv(p).unwrap().table;
    let mut result = Vec::new();
    let mut next = table.records.last().unwrap().poss_items;
    while let Some(id) = next {
        let item = &table.possible_items[id.0];
        result.push(item.kidx);
        next = item.next;
    }
    result
}

fn ego_type(p: &mut EgoParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"type:sword") == ParserError::None);
    require!(possible_items(p) == [3, 2]);
    ok!()
}

fn type_bad(p: &mut EgoParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"type:xyzzy") == ParserError::UnrecognisedTval);
    require!(parse(p, c"type:light") == ParserError::NoKindForEgoType);
    ok!()
}

fn item(p: &mut EgoParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"item:helm:Skullcap") == ParserError::None);
    let possible = possible_items(p);
    require!(possible.iter().all(|&index| (index as usize) < KINDS.len()));
    require!(possible.contains(&4));
    ok!()
}

fn item_bad(p: &mut EgoParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"item:xyzzy:Dagger") == ParserError::UnrecognisedTval);
    require!(parse(p, c"item:sword:Skullcap") == ParserError::UnrecognisedSval);
    ok!()
}

fn flags(p: &mut EgoParser, _: &RunOptions) -> TestResult {
    for line in [
        c"flags:",
        c"flags:SEE_INVIS",
        c"flags:RAND_POWER | IGNORE_ACID",
    ] {
        require!(parse(p, line) == ParserError::None);
    }
    let mut expected_flags = [0; OF_SIZE];
    flag_on(&mut expected_flags, OF_SIZE, OF_SEE_INVIS);
    let mut expected_kind_flags = [0; KF_SIZE];
    flag_on(&mut expected_kind_flags, KF_SIZE, KF_RAND_POWER);
    let e = current(p);
    require!(e.flags == expected_flags && e.kind_flags == expected_kind_flags);
    for (index, element) in e.el_info.iter().enumerate() {
        require!(
            i32::from(element.flags)
                == if index == ELEM_ACID as usize {
                    EL_INFO_IGNORE
                } else {
                    0
                }
        );
    }
    ok!()
}

fn flags_off(p: &mut EgoParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"flags-off:") == ParserError::None);
    require!(current(p).flags_off == [0; OF_SIZE]);
    require!(parse(p, c"flags-off:FEATHER") == ParserError::None);
    require!(parse(p, c"flags-off:SEE_INVIS | PROT_FEAR") == ParserError::None);
    let mut expected = [0; OF_SIZE];
    for flag in [OF_FEATHER, OF_SEE_INVIS, OF_PROT_FEAR] {
        flag_on(&mut expected, OF_SIZE, flag);
    }
    require!(current(p).flags_off == expected);
    ok!()
}

fn values(p: &mut EgoParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"values:STEALTH[1+2d3]") == ParserError::None);
    require!(parse(p, c"values:INFRA[3] | RES_POIS[1]") == ParserError::None);
    let e = current(p);
    for (index, modifier) in e.modifiers.iter().enumerate() {
        let expected = match index as i32 {
            OBJ_MOD_STEALTH => RandomValue {
                base: 1,
                dice: 2,
                sides: 3,
                m_bonus: 0,
            },
            OBJ_MOD_INFRA => RandomValue {
                base: 3,
                ..RandomValue::default()
            },
            _ => RandomValue::default(),
        };
        require!(*modifier == expected);
    }
    for (index, element) in e.el_info.iter().enumerate() {
        require!(element.res_level == if index == ELEM_POIS as usize { 1 } else { 0 });
    }
    ok!()
}

fn min_values(p: &mut EgoParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"min-values:SPEED[1]") == ParserError::None);
    require!(parse(p, c"min-values:STEALTH[2] | INFRA[4]") == ParserError::None);
    for (index, value) in current(p).min_modifiers.iter().enumerate() {
        let expected = match index as i32 {
            OBJ_MOD_SPEED => 1,
            OBJ_MOD_STEALTH => 2,
            OBJ_MOD_INFRA => 4,
            _ => 0,
        };
        require!(*value == expected);
    }
    ok!()
}

fn curse(p: &mut EgoParser, _: &RunOptions) -> TestResult {
    for line in [c"curse:teleportation:0", c"curse:teleportation:-8"] {
        require!(parse(p, line) == ParserError::None);
        require!(current(p).curses.is_empty());
    }
    require!(parse(p, c"curse:vulnerability:12") == ParserError::None);
    require!(current(p).curses == [0, 12, 0]);
    ok!()
}

pub(super) fn suite() -> ExitCode {
    let cases: [(&str, TestFunction<EgoParser>); 30] = [
        ("missing_record_header0", missing_header),
        ("order", |p, _| {
            rejects(p, &[c"info:4"], ParserError::MissingField)
        }),
        ("name0", name),
        ("info0", |p, _| {
            check(p, c"info:6:8", |e| {
                require!((e.cost, e.rating) == (6, 8));
                ok!()
            })
        }),
        ("alloc0", |p, _| {
            check(p, c"alloc:40:10 to 100", |e| {
                require!((e.alloc_prob, e.alloc_min, e.alloc_max) == (40, 10, 100));
                ok!()
            })
        }),
        ("alloc_bad0", alloc_bad),
        ("type0", ego_type),
        ("type_bad0", type_bad),
        ("item0", item),
        ("item_bad0", item_bad),
        ("combat0", |p, _| {
            check(p, c"combat:1d2:3d4:5d6", |e| {
                require!(
                    (
                        e.to_h.dice,
                        e.to_h.sides,
                        e.to_d.dice,
                        e.to_d.sides,
                        e.to_a.dice,
                        e.to_a.sides
                    ) == (1, 2, 3, 4, 5, 6)
                );
                ok!()
            })
        }),
        ("min_combat0", |p, _| {
            check(p, c"min-combat:10:13:4", |e| {
                require!((e.min_to_h, e.min_to_d, e.min_to_a) == (10, 13, 4));
                ok!()
            })
        }),
        ("act0", |p, _| {
            check(p, c"act:ILLUMINATION", |e| {
                require!(e.activation == Some(ActivationId(3)));
                ok!()
            })
        }),
        ("act_bad0", |p, _| {
            check(p, c"act:XYZZY", |e| {
                require!(e.activation.is_none());
                ok!()
            })
        }),
        ("time0", |p, _| {
            check(p, c"time:100+1d200", |e| {
                require!(
                    (e.time.base, e.time.dice, e.time.sides, e.time.m_bonus) == (100, 1, 200, 0)
                );
                ok!()
            })
        }),
        ("flags0", flags),
        ("flags_bad0", |p, _| {
            rejects(
                p,
                &[c"flags:XYZZY", c"flags:HATES_XYZZY", c"flags:IGNORE_XYZZY"],
                ParserError::InvalidFlag,
            )
        }),
        ("flags_off0", flags_off),
        ("flags_off_bad0", |p, _| {
            rejects(p, &[c"flags-off:XYZZY"], ParserError::InvalidFlag)
        }),
        ("values0", values),
        ("values_bad0", |p, _| {
            rejects(
                p,
                &[
                    c"values:XYZZY[2]",
                    c"values:RES_XYZZY[3]",
                    c"values:STEALTH1]",
                    c"values:RES_POIS1]",
                    c"values:STEALTH[1",
                    c"values:RES_POIS[1",
                ],
                ParserError::InvalidValue,
            )
        }),
        ("min_values0", min_values),
        ("min_values_bad0", |p, _| {
            rejects(
                p,
                &[
                    c"min-values:XYZZY[3]",
                    c"min-values:STEALTH1]",
                    c"min-values:STEALTH[1",
                ],
                ParserError::InvalidValue,
            )
        }),
        ("desc0", |p, _| {
            require!(parse(p, c"desc:foo") == ParserError::None);
            check(p, c"desc: bar", |e| {
                require!(e.text.as_deref() == Some(c"foo bar"));
                ok!()
            })
        }),
        ("slay0", |p, _| {
            check(p, c"slay:ANIMAL_2", |e| {
                require!(e.slays == [false, false, true]);
                ok!()
            })
        }),
        ("slay_bad0", |p, _| {
            rejects(p, &[c"slay:XYZZY"], ParserError::UnrecognisedSlay)
        }),
        ("brand0", |p, _| {
            check(p, c"brand:COLD_2", |e| {
                require!(e.brands == [false, true, false]);
                ok!()
            })
        }),
        ("brand_bad0", |p, _| {
            rejects(p, &[c"brand:XYZZY"], ParserError::UnrecognisedBrand)
        }),
        ("curse0", curse),
        ("curse_bad0", |p, _| {
            rejects(p, &[c"curse:xyzzy:5"], ParserError::UnrecognisedCurse)
        }),
    ];
    suite_main(
        "parse/e-info",
        setup,
        teardown,
        &cases.map(|(name, function)| TestCase { name, function }),
    )
}
