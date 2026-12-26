//! Evidence for the reusable object utility calls, independent of object allocation.

mod common;

use std::ffi::CString;

use angband::base::bitflag::flag_on;
use angband::base::util::Log;
use angband::data::gamedata::{GameData, GameSeeds, GameState};
use angband::list::options::OPT_BIRTH_RANDARTS;
use angband::obj::types::{EgoItemId, Object, OF_SIZE};
use angband::obj::util::{flavor_init, object_flags, object_flags_known, objkind_byid};
use angband::player::types::Player;
use angband::types::misc::{Bitflag, ObjectKindId};
use angband::types::state::{Paths, Rng};
use angband_parity::json::JsonValue;
use angband_parity::reference::VectorFile;

struct TestLog;
impl Log for TestLog {}

fn load(seed: u32) -> (Paths, GameData, GameState, common::TempDir) {
    let root = common::repository_root();
    let user = common::TempDir::new("object-utilities");
    let paths = Paths {
        gamedata: CString::new(
            root.join("engine/angband/lib/gamedata")
                .as_os_str()
                .as_encoded_bytes(),
        )
        .unwrap(),
        user: CString::new(user.path().as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let (data, state) = GameData::load(
        &paths,
        GameSeeds {
            flavor: seed,
            randart: 0,
        },
    )
    .expect("pinned data");
    (paths, data, state, user)
}

fn mix(hash: u64, value: u32) -> u64 {
    (hash ^ u64::from(value)).wrapping_mul(0x100000001b3)
}

fn flavor_fingerprints(data: &GameData) -> (usize, u64, usize, u64) {
    let (mut kinds, mut flavors) = (0xcbf29ce484222325, 0xcbf29ce484222325);
    let mut flavored = 0;
    for kind in &data.object_kinds.records {
        let id = kind
            .flavor
            .map(|id| data.flavors.records[id.0 as usize].fidx);
        flavored += usize::from(id.is_some());
        for value in [kind.kidx, id.unwrap_or(u32::MAX), u32::from(kind.aware)] {
            kinds = mix(kinds, value);
        }
    }

    let mut listed = 0;
    let mut next = data.flavors.head;
    while let Some(id) = next {
        let flavor = &data.flavors.records[id.0 as usize];
        next = flavor.next;
        listed += 1;
        for value in [flavor.fidx, u32::from(flavor.tval), u32::from(flavor.sval)] {
            flavors = mix(flavors, value);
        }
        if let Some(text) = &flavor.text {
            for &byte in text.as_bytes() {
                flavors = mix(flavors, u32::from(byte));
            }
        }
        flavors = mix(flavors, 0);
    }
    (flavored, kinds, listed, flavors)
}

#[test]
fn flavor_assignment_matches_the_seeded_c_evidence() {
    // Produced by fixtures/object_flavors.c in the pinned container.
    let cases = [
        (
            0x5eed,
            false,
            (229, 0x57578cfe72915f29, 302, 0x3a6bab0e75d9f1e6),
            894404518,
        ),
        (
            1,
            false,
            (229, 0xba36d833df42388e, 302, 0xb248cc2cd422dfb8),
            3938869097,
        ),
        (
            1,
            true,
            (229, 0xcb7ebc4b8d958f8b, 302, 0x958ba77d18751a2a),
            3938869097,
        ),
    ];
    for (seed, randomize_fixed, expected, quick_state) in cases {
        let (paths, mut data, mut state, _user) = load(seed);
        state.turn = 1;
        let mut player = Player::default();
        player.opts.opt[OPT_BIRTH_RANDARTS as usize] = randomize_fixed;
        let mut rng = Rng::default();
        flavor_init(
            &paths,
            &mut data,
            &player,
            &mut rng,
            &mut state,
            &mut TestLog,
        );
        assert_eq!(
            flavor_fingerprints(&data),
            expected,
            "seed {seed}, randomize {randomize_fixed}"
        );
        assert_eq!(
            rng.rand_value, quick_state,
            "seed {seed}, randomize {randomize_fixed}"
        );
        assert!(!rng.rand_quick);
    }
}

fn number(value: &JsonValue) -> i32 {
    let JsonValue::Number(text) = value else {
        panic!("capture field must be a number")
    };
    text.parse().unwrap()
}

fn flag_mask(value: &JsonValue) -> [Bitflag; OF_SIZE] {
    let mut flags = [0; OF_SIZE];
    for flag in value.as_array().unwrap() {
        flag_on(&mut flags, OF_SIZE, number(flag));
    }
    flags
}

#[test]
fn flags_and_kind_lookups_match_the_template_capture() {
    let (_, mut data, _, _user) = load(1);
    let vector = VectorFile::load(
        &common::repository_root().join("parity/reference/objects/vec-flags.json.xz"),
    )
    .unwrap();
    let mut tested = 0;
    let mut unavailable = 0;
    for row in vector.value.get("cases").unwrap().as_array().unwrap() {
        if row.get("available") == Some(&JsonValue::Bool(false)) {
            unavailable += 1;
            continue;
        }
        let state = number(row.get("knowledge").unwrap());
        let kind_id = number(row.get("kind").unwrap());
        let kind = objkind_byid(&mut data, kind_id).expect("captured kind");
        assert_eq!(kind.kidx, kind_id as u32);
        kind.aware = state >= 2;

        let flags = flag_mask(row.get("flags").unwrap());
        let expected_known = flag_mask(row.get("known_flags").unwrap());
        let source = row.get("source").and_then(JsonValue::as_str).unwrap();
        let ego = (source == "ego").then(|| EgoItemId(number(row.get("id").unwrap()) as u32));
        let obj = Object {
            kind: Some(ObjectKindId(kind_id as u32)),
            ego,
            flags,
            ..Object::default()
        };
        let known = Object {
            flags: if state == 3 { flags } else { [0; OF_SIZE] },
            ..Object::default()
        };
        let mut actual = [u8::MAX; OF_SIZE];
        object_flags(Some(&obj), &mut actual);
        assert_eq!(actual, flags, "case {tested}");
        object_flags_known(&data, &obj, Some(&known), &mut actual);
        assert_eq!(
            actual, expected_known,
            "case {tested} ({source}, kind {kind_id}, knowledge {state})"
        );
        tested += 1;
    }
    assert_eq!((tested, unavailable), (2604, 1));
}

#[test]
fn effect_queries_keep_activation_and_object_stores_distinct() {
    use angband::list::effects::{EF_BALL, EF_HEAL_HP};
    use angband::list::tvals::TV_RING;
    use angband::obj::types::{Activation, ActivationId, Effect};
    use angband::obj::util::{obj_can_activate, obj_needs_aim, object_effect};
    use angband::rules::effects::EffectStore;

    let mut data = GameData::default();
    let mut items = EffectStore::default();
    let healing = items
        .insert_effect(Effect {
            index: EF_HEAL_HP as u16,
            ..Effect::default()
        })
        .unwrap();
    let aimed = data
        .activations
        .effects
        .insert_effect(Effect {
            index: EF_BALL as u16,
            ..Effect::default()
        })
        .unwrap();
    assert_eq!(healing, aimed);
    data.activations.records.push(Activation {
        effect: Some(aimed),
        ..Activation::default()
    });
    data.activations.records.push(Activation::default());

    let mut obj = Object {
        tval: TV_RING as u8,
        effect: Some(healing),
        ..Object::default()
    };
    let (store, effect_id) = object_effect(&data, &items, Some(&obj)).unwrap();
    assert!(std::ptr::eq(store, &items));
    assert_eq!(effect_id, healing);
    assert!(!obj_needs_aim(&data, &items, Some(&obj)));

    obj.activation = Some(ActivationId(0));
    let (store, effect_id) = object_effect(&data, &items, Some(&obj)).unwrap();
    assert!(std::ptr::eq(store, &data.activations.effects));
    assert_eq!(effect_id, aimed);
    assert!(obj_needs_aim(&data, &items, Some(&obj)));
    assert!(obj_can_activate(&data, Some(&obj)));
    obj.timeout = 1;
    assert!(!obj_can_activate(&data, Some(&obj)));
    obj.activation = Some(ActivationId(1));
    assert!(object_effect(&data, &items, Some(&obj)).is_none());
}

#[test]
fn description_and_confirmation_use_caller_owned_renderers() {
    use angband::base::util::my_strcpy;
    use angband::game::message::{message_str, messages_init};
    use angband::obj::util::{print_custom_message, verify_object};
    use angband::types::state::{EventBus, Messages};

    let player = Player::default();
    let obj = Object {
        number: 2,
        ..Object::default()
    };
    let mut describe = |buf: &mut [u8], obj: Option<&Object>, mode: u32, _: Option<&Player>| {
        assert!(obj.is_some());
        assert_eq!(mode, 0x43);
        my_strcpy(buf, c"two sample tools", buf.len())
    };
    let mut confirm = |prompt: &std::ffi::CStr| {
        assert_eq!(prompt, c"Use two sample tools? ");
        true
    };
    assert!(verify_object(
        Some(c"Use"),
        Some(&obj),
        Some(&player),
        &mut describe,
        &mut confirm
    ));

    let mut messages = Messages::default();
    messages_init(&mut messages);
    let mut events = EventBus::default();
    let mut describe = |buf: &mut [u8], _: Option<&Object>, mode: u32, _: Option<&Player>| {
        assert_eq!(mode, 0x40);
        my_strcpy(buf, c"two tools", buf.len())
    };
    let mut kind = |buf: &mut [u8], _: &Object| {
        my_strcpy(buf, c"tool", buf.len());
    };
    print_custom_message(
        &player,
        &mut messages,
        &mut events,
        Some(&obj),
        Some(c"{name} {is} {kind}s"),
        0,
        Some(&player),
        &mut describe,
        &mut kind,
    );
    assert_eq!(message_str(&messages, 0), c"two tools are tools");
}

#[test]
fn charge_transfers_preserve_stack_limits_and_recharge_thresholds() {
    use angband::list::tvals::{TV_ROD, TV_WAND};
    use angband::obj::util::{distribute_charges, number_charging, recharge_timeout};
    use angband::types::misc::RandomValue;

    let mut rng = Rng::default();
    let mut wand = Object {
        tval: TV_WAND as u8,
        number: 5,
        pval: 11,
        ..Object::default()
    };
    let mut target = Object {
        tval: TV_WAND as u8,
        number: 2,
        pval: 6,
        ..Object::default()
    };
    distribute_charges(&mut rng, Some(&mut wand), Some(&mut target), 2, false);
    assert_eq!((wand.pval, target.pval), (7, 10));

    let mut rod = Object {
        tval: TV_ROD as u8,
        number: 4,
        timeout: 25,
        time: RandomValue {
            base: 10,
            ..RandomValue::default()
        },
        ..Object::default()
    };
    let mut target = Object {
        tval: TV_ROD as u8,
        number: 2,
        timeout: 18,
        time: rod.time,
        ..Object::default()
    };
    distribute_charges(&mut rng, Some(&mut rod), Some(&mut target), 2, false);
    assert_eq!((rod.timeout, target.timeout), (5, 38));
    target.number = 4;
    assert_eq!(number_charging(&mut rng, Some(&target)), 4);
    assert!(!recharge_timeout(&mut rng, Some(&mut target)));
    assert!(recharge_timeout(&mut rng, Some(&mut target)));
    assert_eq!(target.timeout, 30);
}
