use angband::base::bitflag::{flag_has, flag_on};
use angband::base::rand::{randcalc, Rng};
use angband::list::elements::{ELEM_ACID, ELEM_DARK, ELEM_FIRE};
use angband::list::kind_flags::{
    KF_RAND_BASE_RES, KF_RAND_HI_RES, KF_RAND_POWER, KF_RAND_RES_POWER, KF_RAND_SUSTAIN,
};
use angband::list::object_flags::{
    OF_FEATHER, OF_FREE_ACT, OF_REGEN, OF_SEE_INVIS, OF_SLOW_DIGEST, OF_SUST_INT, OF_SUST_STR,
    OF_SUST_WIS,
};
use angband::obj::make::ego_apply_magic;
use angband::obj::types::{
    ActivationId, Brand, Curse, EgoItem, EgoItemId, ObjProperty, Object, Slay, ELEM_BASE_MIN,
    ELEM_HIGH_MAX, ELEM_HIGH_MIN, EL_INFO_HATES, EL_INFO_IGNORE, EL_INFO_RANDOM, KF_SIZE,
    OBJ_PROPERTY_FLAG, OFT_MISC, OFT_PROT, OFT_SUST, OF_SIZE, TV_MAX,
};
use angband::types::misc::{Aspect, ObjectId, RandomValue};
use angband::types::state::GameData;

const SEED: u32 = 7693;
const LEVEL: i32 = 27;

fn roll(base: i32) -> RandomValue {
    RandomValue {
        base,
        dice: 1,
        sides: 4,
        m_bonus: 5,
    }
}

fn property(index: i32, subtype: i32) -> ObjProperty {
    ObjProperty {
        next: None,
        r#type: OBJ_PROPERTY_FLAG as i32,
        subtype,
        id_type: 0,
        index,
        power: 0,
        mult: 0,
        type_mult: [0; TV_MAX],
        name: None,
        adjective: None,
        neg_adj: None,
        msg: None,
        desc: None,
    }
}

fn templates() -> GameData {
    let mut data = GameData::default();
    data.object_properties.records = vec![
        property(0, 0),
        property(OF_SUST_INT, OFT_SUST as i32),
        property(OF_SUST_WIS, OFT_SUST as i32),
        property(OF_SUST_STR, OFT_SUST as i32),
        property(OF_REGEN, OFT_MISC as i32),
        property(OF_FREE_ACT, OFT_PROT as i32),
        property(OF_FEATHER, OFT_MISC as i32),
    ];
    let mut ego = EgoItem {
        eidx: 1,
        to_h: roll(1),
        to_d: roll(11),
        to_a: roll(21),
        brands: vec![false, false, true],
        slays: vec![false, false, true],
        curses: vec![0, 3],
        activation: Some(ActivationId(2)),
        time: roll(60),
        ..EgoItem::default()
    };
    ego.modifiers[0] = roll(-1);
    ego.modifiers[1] = roll(31);
    ego.el_info[ELEM_DARK as usize].res_level = 2;
    ego.el_info[ELEM_DARK as usize].flags = EL_INFO_IGNORE as u8;
    flag_on(&mut ego.flags, OF_SIZE, OF_SEE_INVIS);
    flag_on(&mut ego.flags, OF_SIZE, OF_SLOW_DIGEST);
    flag_on(&mut ego.flags_off, OF_SIZE, OF_SLOW_DIGEST);
    data.egos.records = vec![EgoItem::default(), ego];
    data.brands.push(Brand::default());
    data.slays.push(Slay::default());
    for multiplier in [2, 4] {
        data.brands.push(Brand {
            name: Some(c"test brand".into()),
            multiplier,
            ..Brand::default()
        });
        data.slays.push(Slay {
            race_flag: 1,
            multiplier,
            ..Slay::default()
        });
    }
    data.curses.records = vec![
        Curse::default(),
        Curse {
            obj: Some(ObjectId(0)),
            ..Curse::default()
        },
    ];
    data.curses.objects = vec![Object {
        time: roll(80),
        ..Object::default()
    }];
    data
}

fn item(full_resists: bool) -> Object {
    let mut obj = Object {
        ego: Some(EgoItemId(1)),
        activation: Some(ActivationId(1)),
        time: roll(50),
        to_h: 2,
        to_d: 3,
        to_a: 4,
        brands: vec![false, true, false],
        slays: vec![false, true, false],
        ..Object::default()
    };
    obj.modifiers[0] = 2;
    obj.modifiers[1] = 3;
    if full_resists {
        for element in &mut obj.el_info[ELEM_BASE_MIN as usize..ELEM_HIGH_MAX as usize] {
            element.res_level = 1;
        }
    }
    obj.el_info[ELEM_ACID as usize].res_level = -1;
    obj.el_info[ELEM_ACID as usize].flags = EL_INFO_HATES as u8;
    obj.el_info[ELEM_FIRE as usize].res_level = 3;
    flag_on(&mut obj.flags, OF_SIZE, OF_SUST_STR);
    flag_on(&mut obj.flags, OF_SIZE, OF_FREE_ACT);
    flag_on(&mut obj.flags, OF_SIZE, OF_SLOW_DIGEST);
    obj
}

fn rng(seed: u32) -> Rng {
    let mut rng = Rng::default();
    rng.rand_value = seed;
    rng
}

fn report(case: &str, obj: &Object, rng: &Rng) {
    let relevant = [
        i32::from(obj.to_h),
        i32::from(obj.to_d),
        i32::from(obj.to_a),
        obj.activation.unwrap().0,
        obj.time.base,
        i32::from(obj.brands[1]),
        i32::from(obj.brands[2]),
        i32::from(obj.slays[1]),
        i32::from(obj.slays[2]),
        obj.curses[1].power,
        obj.curses[1].timeout,
    ];
    print!("ego-case {case}");
    for value in relevant
        .into_iter()
        .chain(obj.flags.map(i32::from))
        .chain(obj.modifiers.map(i32::from))
        .chain(
            obj.el_info
                .iter()
                .flat_map(|info| [i32::from(info.res_level), i32::from(info.flags)]),
        )
    {
        print!(" {value}");
    }
    println!(" {}", rng.rand_value);
}

#[test]
fn ego_overlay_preserves_roll_order_and_merges_record_fields() {
    let data = templates();
    let ego = &data.egos.records[1];
    let mut obj = item(false);
    let mut expected = rng(SEED);
    let mut actual = rng(SEED);
    let bonuses = [ego.to_h, ego.to_d, ego.to_a]
        .map(|value| randcalc(&mut expected, value, LEVEL, Aspect::RANDOMISE) as i16);
    let modifiers = ego
        .modifiers
        .map(|value| randcalc(&mut expected, value, LEVEL, Aspect::RANDOMISE) as i16);
    let timeout = randcalc(&mut expected, roll(80), 0, Aspect::RANDOMISE);
    ego_apply_magic(&data, &mut actual, &mut obj, LEVEL);
    report("overlay", &obj, &actual);

    assert_eq!(
        [obj.to_h, obj.to_d, obj.to_a],
        [2 + bonuses[0], 3 + bonuses[1], 4 + bonuses[2]]
    );
    assert_eq!(&obj.modifiers[..2], &[2 + modifiers[0], 3 + modifiers[1]]);
    assert_eq!(&obj.modifiers[2..], &modifiers[2..]);
    assert_eq!(obj.brands, [false, false, true]);
    assert_eq!(obj.slays, [false, false, true]);
    assert_eq!((obj.curses[1].power, obj.curses[1].timeout), (3, timeout));
    assert!(flag_has(&obj.flags, OF_SIZE, OF_SEE_INVIS));
    assert!(!flag_has(&obj.flags, OF_SIZE, OF_SLOW_DIGEST));
    assert_eq!(obj.el_info[ELEM_ACID as usize].res_level, 0);
    assert_eq!(obj.el_info[ELEM_ACID as usize].flags, EL_INFO_HATES as u8);
    assert_eq!(obj.el_info[ELEM_FIRE as usize].res_level, 3);
    assert_eq!(obj.el_info[ELEM_DARK as usize].res_level, 2);
    assert_eq!(obj.activation, Some(ActivationId(2)));
    assert_eq!(obj.time, roll(60));
    assert_eq!(actual, expected);
}

#[test]
fn optional_property_priority_respects_occupied_candidates() {
    let mut data = templates();
    data.egos.records[1].activation = None;
    for (name, flags, seed, full_resists, random_resist) in [
        (
            "sustain-priority",
            &[KF_RAND_SUSTAIN, KF_RAND_POWER, KF_RAND_RES_POWER][..],
            SEED,
            false,
            false,
        ),
        ("power", &[KF_RAND_POWER][..], SEED, false, false),
        (
            "base",
            &[KF_RAND_BASE_RES, KF_RAND_HI_RES][..],
            SEED,
            false,
            true,
        ),
        ("high", &[KF_RAND_HI_RES][..], SEED, false, true),
        ("pick-power", &[KF_RAND_RES_POWER][..], 1, false, false),
        ("pick-base", &[KF_RAND_RES_POWER][..], SEED, false, true),
        ("base-full", &[KF_RAND_BASE_RES][..], SEED, true, false),
        ("high-full", &[KF_RAND_HI_RES][..], SEED, true, false),
    ] {
        let ego = &mut data.egos.records[1];
        ego.kind_flags = [0; KF_SIZE];
        for &flag in flags {
            flag_on(&mut ego.kind_flags, KF_SIZE, flag);
        }
        let mut obj = item(full_resists);
        let mut rng = rng(seed);
        ego_apply_magic(&data, &mut rng, &mut obj, LEVEL);
        report(name, &obj, &rng);

        let selected: Vec<_> = obj
            .el_info
            .iter()
            .enumerate()
            .filter(|(_, el)| el.flags & EL_INFO_RANDOM as u8 != 0)
            .map(|(index, _)| index as i32)
            .collect();
        assert_eq!(selected.len(), usize::from(random_resist), "{name}");
        if let [index] = &selected[..] {
            let range = if name == "high" {
                ELEM_HIGH_MIN..ELEM_HIGH_MAX
            } else {
                // Only fire and acid already have a nonzero base resistance.
                assert_ne!(*index, ELEM_ACID);
                assert_ne!(*index, ELEM_FIRE);
                ELEM_BASE_MIN..ELEM_HIGH_MIN
            };
            assert!(range.contains(index), "{name}");
        } else if name == "sustain-priority" {
            assert_ne!(
                flag_has(&obj.flags, OF_SIZE, OF_SUST_INT),
                flag_has(&obj.flags, OF_SIZE, OF_SUST_WIS)
            );
        } else if name == "power" || name == "pick-power" {
            assert_ne!(
                flag_has(&obj.flags, OF_SIZE, OF_REGEN),
                flag_has(&obj.flags, OF_SIZE, OF_FEATHER)
            );
        }
        assert_eq!(obj.activation, Some(ActivationId(1)), "{name}");
        assert_eq!(obj.time, roll(50), "{name}");
    }
}

#[test]
fn exhausted_flag_candidates_leave_the_item_and_draw_order_alone() {
    let mut data = templates();
    let mut with_choice = item(false);
    let mut without_choice = item(false);
    for flag in [OF_SUST_INT, OF_SUST_WIS, OF_SUST_STR] {
        flag_on(&mut with_choice.flags, OF_SIZE, flag);
        flag_on(&mut without_choice.flags, OF_SIZE, flag);
    }
    let mut rng_with_choice = rng(SEED);
    let mut rng_without_choice = rng(SEED);
    ego_apply_magic(&data, &mut rng_without_choice, &mut without_choice, LEVEL);
    flag_on(
        &mut data.egos.records[1].kind_flags,
        KF_SIZE,
        KF_RAND_SUSTAIN,
    );
    ego_apply_magic(&data, &mut rng_with_choice, &mut with_choice, LEVEL);
    assert_eq!(with_choice, without_choice);
    assert_eq!(rng_with_choice, rng_without_choice);
}
