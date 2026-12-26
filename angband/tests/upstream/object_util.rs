//! Exercise the object utility cases in `src/tests/object/util.c`.

#[path = "../common/mod.rs"]
mod common;

use std::process::ExitCode;

use angband::base::bitflag::flag_on;
use angband::base::quark::{quark_add, quarks_init};
use angband::list::object_flags::{OF_MULTIPLY_WEIGHT, OF_TAKES_FUEL};
use angband::list::tvals::{TV_FLASK, TV_LIGHT, TV_ROD};
use angband::obj::types::{Curse, CurseData, Object, OF_SIZE};
use angband::obj::util::{check_for_inscrip_with_int, obj_can_refill, object_weight_one};
use angband::types::misc::ObjectId;
use angband::types::state::{GameData, GameState};
use common::runner::{no_setup, no_teardown, suite_main, RunOptions, TestCase, TestResult};

fn test_obj_can_refill(_: &mut (), _: &RunOptions) -> TestResult {
    let torch = Object {
        tval: TV_LIGHT as u8,
        timeout: 5000,
        ..Object::default()
    };
    let mut lantern = Object {
        tval: TV_LIGHT as u8,
        timeout: 7500,
        ..Object::default()
    };
    flag_on(&mut lantern.flags, OF_SIZE, OF_TAKES_FUEL);
    let flask = Object {
        tval: TV_FLASK as u8,
        ..Object::default()
    };
    let rod = Object {
        tval: TV_ROD as u8,
        timeout: 50,
        ..Object::default()
    };

    eq!(obj_can_refill(Some(&torch), Some(&torch)), false);
    eq!(obj_can_refill(Some(&lantern), Some(&torch)), false);
    eq!(obj_can_refill(Some(&lantern), Some(&lantern)), true);
    lantern.timeout = 0;
    eq!(obj_can_refill(Some(&lantern), Some(&lantern)), false);
    eq!(obj_can_refill(Some(&lantern), Some(&flask)), true);
    eq!(obj_can_refill(Some(&lantern), Some(&rod)), false);
    ok!()
}

fn test_basic_check_for_inscrip_with_uint(_: &mut (), _: &RunOptions) -> TestResult {
    let mut state = GameState::default();
    quarks_init(&mut state.quarks);
    let mut object = Object::default();
    for (note, count, value) in [
        (None, 0, 8974),
        (Some(c"@m1@b1@G1"), 0, 8974),
        (Some(c"=g@m1@b1@G1"), 0, 8974),
        (Some(c"=g5@m1@b1@G1"), 1, 5),
        (Some(c"@m1@b1=g8@G1=g5"), 2, 8),
    ] {
        object.note = note.map_or(0, |note| quark_add(&mut state.quarks, note));
        let mut actual = 8974;
        eq!(
            check_for_inscrip_with_int(&state, Some(&object), Some(c"=g"), Some(&mut actual)),
            count
        );
        eq!(actual, value);
    }
    ok!()
}

fn test_object_weight_one(_: &mut (), _: &RunOptions) -> TestResult {
    let mut data = GameData::default();
    for (id, (weight, multiply)) in [(0, false), (-1, false), (3, false), (90, true), (120, true)]
        .into_iter()
        .enumerate()
    {
        let mut template = Object {
            weight,
            ..Object::default()
        };
        if multiply {
            flag_on(&mut template.flags, OF_SIZE, OF_MULTIPLY_WEIGHT);
        }
        data.curses.objects.push(template);
        data.curses.records.push(Curse {
            obj: Some(ObjectId(id as u16)),
            ..Curse::default()
        });
    }

    for (active, count, weight, expected) in [
        (&[][..], 1, 100, 100),
        (&[], 10, 100, 100),
        (&[], 10, -5, 0),
        (&[0], 1, 100, 100),
        (&[0], 10, 100, 100),
        (&[0], 10, -5, 0),
        (&[1], 1, 100, 99),
        (&[1], 10, 100, 99),
        (&[1], 10, -5, 0),
        (&[1], 10, 0, 0),
        (&[1], 10, 1, 0),
        (&[2], 1, 100, 103),
        (&[2], 10, 100, 103),
        (&[2], 10, -5, 3),
        (&[2], 10, 0, 3),
        (&[2], 10, i16::MAX, i16::MAX),
        (&[1, 2], 1, 100, 102),
        (&[3], 1, 80, 72),
        (&[3], 10, 80, 72),
        (&[3], 10, -5, 0),
        (&[3], 10, 0, 0),
        (&[4], 1, 80, 96),
        (&[4], 10, 80, 96),
        (&[4], 10, -5, 1),
        (&[4], 10, 0, 1),
        (&[4], 10, i16::MAX, i16::MAX),
        (&[3, 4], 1, 80, 86),
    ] {
        let mut object = Object {
            number: count,
            weight,
            ..Object::default()
        };
        if !active.is_empty() {
            object.curses.resize(5, CurseData::default());
            for &id in active {
                object.curses[id].power = 1;
            }
        }
        eq!(object_weight_one(&data, Some(&object)), expected);
    }
    ok!()
}

fn main() -> ExitCode {
    suite_main(
        "object/util",
        no_setup,
        no_teardown,
        &[
            TestCase {
                name: "obj_can_refill",
                function: test_obj_can_refill,
            },
            TestCase {
                name: "basic_check_for_inscrip_with_uint",
                function: test_basic_check_for_inscrip_with_uint,
            },
            TestCase {
                name: "object_weight_one",
                function: test_object_weight_one,
            },
        ],
    )
}
