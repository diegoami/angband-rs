use angband::base::bitflag::{flag_has, flag_off, flag_on};
use angband::base::rand::randcalc;
use angband::list::object_flags::{OF_BURNS_OUT, OF_FREE_ACT, OF_REGEN, OF_TAKES_FUEL};
use angband::list::tvals::{TV_BOW, TV_LIGHT, TV_WAND};
use angband::obj::make::{copy_artifact_data, make_fake_artifact, object_prep};
use angband::obj::types::{
    ActivationId, Artifact, ArtifactId, Brand, Curse, ElementInfo, Object, ObjectBase,
    ObjectBaseId, ObjectKind, Slay, OF_SIZE,
};
use angband::types::misc::{Aspect, EffectId, ObjectId, ObjectKindId, RandomValue};
use angband::types::state::{GameData, Rng};

const SEED: u32 = 7693;

fn roll(base: i32) -> RandomValue {
    RandomValue {
        base,
        dice: 1,
        sides: 4,
        m_bonus: 0,
    }
}

fn setup() -> GameData {
    let mut data = GameData::default();
    data.constants.fuel_torch = 30;
    data.constants.default_lamp = 70;
    let mut base = ObjectBase::default();
    flag_on(&mut base.flags, OF_SIZE, OF_FREE_ACT);
    base.el_info[0] = ElementInfo {
        res_level: 3,
        flags: 1,
    };
    data.object_bases.push(base);

    let mut light = ObjectKind {
        kidx: 1,
        tval: TV_LIGHT,
        sval: 2,
        base: Some(ObjectBaseId(0)),
        ac: 1,
        dd: 2,
        ds: 3,
        weight: 5,
        effect: Some(EffectId(7)),
        time: roll(120),
        activation: Some(ActivationId(1)),
        charge: roll(20),
        pval: roll(30),
        to_h: roll(40),
        to_d: roll(50),
        to_a: roll(60),
        brands: vec![false, true, false],
        slays: vec![false, true, false],
        curses: vec![0, 7],
        ..ObjectKind::default()
    };
    flag_on(&mut light.flags, OF_SIZE, OF_BURNS_OUT);
    flag_on(&mut light.flags, OF_SIZE, OF_TAKES_FUEL);
    light.modifiers[0] = roll(10);
    light.modifiers[1] = roll(0);
    light.el_info[0] = ElementInfo {
        res_level: -1,
        flags: 2,
    };
    data.object_kinds.records = vec![ObjectKind::default(), light];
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
    data.brands = vec![Brand::default()];
    data.slays = vec![Slay::default()];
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
    data
}

fn rng() -> Rng {
    let mut rng = Rng::default();
    rng.rand_value = SEED;
    rng
}

fn report(case: &str, obj: &Object, rng: &Rng) {
    let fields = [
        obj.kind.map_or(0, |id| id.0 as i32),
        obj.artifact.map_or(0, |id| id.0 as i32),
        obj.activation.map_or(0, |id| id.0),
        obj.effect.map_or(0, |id| id.0 as i32),
        i32::from(obj.number),
        i32::from(obj.weight),
        i32::from(obj.pval),
        i32::from(obj.timeout),
        i32::from(obj.modifiers[0]),
        i32::from(obj.modifiers[1]),
        i32::from(obj.to_h),
        i32::from(obj.to_d),
        i32::from(obj.to_a),
        obj.time.base,
        i32::from(obj.el_info[0].res_level),
        i32::from(obj.el_info[0].flags),
        i32::from(obj.el_info[1].res_level),
        i32::from(flag_has(&obj.flags, OF_SIZE, OF_BURNS_OUT)),
        i32::from(flag_has(&obj.flags, OF_SIZE, OF_TAKES_FUEL)),
        i32::from(flag_has(&obj.flags, OF_SIZE, OF_FREE_ACT)),
        i32::from(flag_has(&obj.flags, OF_SIZE, OF_REGEN)),
        i32::from(obj.brands[1]),
        i32::from(obj.brands[2]),
        i32::from(obj.slays[1]),
        i32::from(obj.slays[2]),
        obj.curses[1].power,
        obj.curses[1].timeout,
    ];
    println!("template-case {case} {fields:?} {}", rng.rand_value);
}

#[test]
fn kinds_apply_defaults_and_roll_fields_in_order() {
    let data = setup();
    let light = &data.object_kinds.records[1];
    let mut obj = Object::default();
    for (case, tval, burnout, pval, timeout) in [
        ("burning", TV_LIGHT, true, 0, 30),
        ("refillable", TV_LIGHT, false, 0, 70),
        ("charges", TV_WAND, false, 24, 0),
        ("multiplier", TV_BOW, false, 34, 0),
    ] {
        let mut kind = light.clone();
        kind.tval = tval;
        if !burnout {
            flag_off(&mut kind.flags, OF_SIZE, OF_BURNS_OUT);
        }
        obj.known = Some(ObjectId(3));
        obj.artifact = Some(ArtifactId(7));
        obj.note = 10;
        let mut rng = rng();
        object_prep(&data, &mut rng, &mut obj, &kind, 0, Aspect::MAXIMISE);
        report(case, &obj, &rng);
        assert_eq!(obj.kind, Some(ObjectKindId(1)));
        assert_eq!(obj.effect, Some(EffectId(7)));
        assert_eq!((obj.pval, obj.timeout, obj.number), (pval, timeout, 1));
        assert_eq!((obj.known, obj.artifact, obj.note), (None, None, 0));
        assert_eq!(
            obj.el_info[0],
            ElementInfo {
                res_level: -1,
                flags: 3
            }
        );
        assert!(!flag_has(&obj.flags, OF_SIZE, OF_FREE_ACT));
    }

    let mut wand = light.clone();
    wand.tval = TV_WAND;
    let mut actual_rng = rng();
    let mut expected_rng = rng();
    let modifiers = wand
        .modifiers
        .map(|value| randcalc(&mut expected_rng, value, 0, Aspect::RANDOMISE) as i16);
    let charge = randcalc(&mut expected_rng, wand.charge, 0, Aspect::RANDOMISE) as i16;
    let to_h = randcalc(&mut expected_rng, wand.to_h, 0, Aspect::RANDOMISE) as i16;
    let to_d = randcalc(&mut expected_rng, wand.to_d, 0, Aspect::RANDOMISE) as i16;
    let to_a = randcalc(&mut expected_rng, wand.to_a, 0, Aspect::RANDOMISE) as i16;
    let curse_time = randcalc(&mut expected_rng, roll(80), 0, Aspect::RANDOMISE);
    object_prep(
        &data,
        &mut actual_rng,
        &mut obj,
        &wand,
        0,
        Aspect::RANDOMISE,
    );
    report("randomised", &obj, &actual_rng);
    assert_eq!(obj.modifiers, modifiers);
    assert_eq!(
        (obj.pval, obj.to_h, obj.to_d, obj.to_a),
        (charge, to_h, to_d, to_a)
    );
    assert_eq!(obj.curses[1].timeout, curse_time);
    assert_eq!(actual_rng, expected_rng);
}

#[test]
fn artifact_overlays_merge_modifiers_and_resolve_activation() {
    let data = setup();
    let mut artifact = Artifact {
        aidx: 2,
        tval: TV_LIGHT,
        sval: 2,
        activation: Some(ActivationId(2)),
        time: roll(160),
        weight: 11,
        to_h: -2,
        to_d: 3,
        to_a: 4,
        brands: vec![false, false, true],
        slays: vec![false, false, true],
        curses: vec![0, 9],
        ..Artifact::default()
    };
    artifact.modifiers[1] = 8;
    artifact.el_info[0].flags = 4;
    artifact.el_info[1].res_level = 2;
    flag_on(&mut artifact.flags, OF_SIZE, OF_REGEN);
    flag_on(&mut artifact.flags, OF_SIZE, OF_TAKES_FUEL);

    let mut obj = Object::default();
    let mut rng = rng();
    let mut messages = Default::default();
    let mut event_bus = Default::default();
    assert!(make_fake_artifact(
        &data,
        &mut rng,
        &mut messages,
        &mut event_bus,
        &mut obj,
        &artifact
    ));
    report("artifact", &obj, &rng);
    assert_eq!(obj.artifact, Some(ArtifactId(2)));
    assert_eq!(obj.activation, Some(ActivationId(2)));
    assert_eq!(obj.time, roll(160));
    assert_eq!(obj.timeout, 0);
    assert_eq!(
        obj.el_info[0],
        ElementInfo {
            res_level: -1,
            flags: 7
        }
    );
    assert_eq!(obj.el_info[1].res_level, 2);
    assert_eq!(obj.brands, [false, false, true]);
    assert_eq!(obj.slays, [false, false, true]);
    assert_eq!(obj.curses[1].power, 9);
    assert!(!flag_has(&obj.flags, OF_SIZE, OF_BURNS_OUT));
    assert!(flag_has(&obj.flags, OF_SIZE, OF_TAKES_FUEL));

    artifact.activation = None;
    copy_artifact_data(&data, &mut rng, &mut obj, &artifact);
    report("kind-activation", &obj, &rng);
    assert_eq!(obj.activation, Some(ActivationId(1)));
    assert_eq!(obj.time, roll(120));

    assert!(!make_fake_artifact(
        &data,
        &mut rng,
        &mut messages,
        &mut event_bus,
        &mut obj,
        &Artifact::default()
    ));
    artifact.sval = 99;
    assert!(!make_fake_artifact(
        &data,
        &mut rng,
        &mut messages,
        &mut event_bus,
        &mut obj,
        &artifact
    ));
    report("failed-lookups", &obj, &rng);
    assert_eq!(obj.artifact, Some(ArtifactId(2)));
    assert_eq!(obj.activation, Some(ActivationId(1)));
}
