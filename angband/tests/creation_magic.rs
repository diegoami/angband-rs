//! Synthetic creation inputs paired with the pinned C apply_magic fixture.

use angband::base::bitflag::{flag_has, flag_on};
use angband::base::rand::Rng;
use angband::game::message::{messages_init, messages_num};
use angband::list::kind_flags::KF_INSTA_ART;
use angband::list::object_flags::{OF_BLESSED, OF_TAKES_FUEL};
use angband::list::object_modifiers::OBJ_MOD_SPEED;
use angband::list::options::OPT_BIRTH_NO_ARTIFACTS;
use angband::list::tvals::{
    TV_ARROW, TV_BOW, TV_CHEST, TV_MAX, TV_POTION, TV_RING, TV_SOFT_ARMOR, TV_SWORD,
};
use angband::obj::make::{apply_magic, init_ego_allocations};
use angband::obj::types::{
    Artifact, ArtifactId, ArtifactUpkeep, ChestTrap, Curse, EgoItem, EgoItemId, Object, ObjectKind,
    PossItem, PossItemId, KF_SIZE, OF_SIZE,
};
use angband::player::types::Player;
use angband::types::misc::{AngbandConstants, ObjectId, ObjectKindId, RandomValue};
use angband::types::state::{EventBus, GameData, GameState, Messages};

const ALLOW: u16 = 1 << 0;
const GOOD: u16 = 1 << 1;
const GREAT: u16 = 1 << 2;
const EXTRA: u16 = 1 << 3;
const DISABLED: u16 = 1 << 4;
const PLURAL: u16 = 1 << 5;
const CREATED: u16 = 1 << 6;
const PREASSIGNED: u16 = 1 << 7;
const EGO: u16 = 1 << 8;
const BLESSED: u16 = 1 << 9;
const WIDTH: u16 = 1 << 10;

fn fixture() -> (GameData, GameState) {
    let mut data = GameData {
        constants: AngbandConstants {
            k_max: 10,
            a_max: 6,
            e_max: 3,
            max_depth: 40,
            max_obj_depth: 40,
            great_ego: 5,
            curse_max: 3,
            ..AngbandConstants::default()
        },
        ..GameData::default()
    };
    for (index, (tval, sval)) in [
        (0, 0),
        (TV_SWORD, 1),
        (TV_SOFT_ARMOR, 1),
        (TV_ARROW, 1),
        (TV_CHEST, 1),
        (TV_RING, 1),
        (TV_POTION, 1),
        (TV_SWORD, 2),
        (TV_RING, 2),
        (TV_BOW, 1),
    ]
    .into_iter()
    .enumerate()
    {
        data.object_kinds.records.push(ObjectKind {
            kidx: index as u32,
            tval,
            sval,
            ..ObjectKind::default()
        });
    }
    let kinds = &mut data.object_kinds.records;
    kinds[4].level = 48;
    kinds[5].name = Some(c"Speed".to_owned());
    kinds[8].name = Some(c"plain".to_owned());
    flag_on(&mut kinds[7].kind_flags, KF_SIZE, KF_INSTA_ART);
    data.artifacts.records = vec![
        Artifact::default(),
        Artifact {
            aidx: 1,
            tval: TV_SWORD,
            sval: 2,
            name: Some(c"first sample".to_owned()),
            alloc_max: 40,
            alloc_prob: 100,
            ..Artifact::default()
        },
        Artifact {
            aidx: 2,
            tval: TV_RING,
            sval: 99,
            ..Artifact::default()
        },
        Artifact {
            aidx: 3,
            tval: TV_SWORD,
            sval: 1,
            name: Some(c"depth sample".to_owned()),
            alloc_min: 20,
            alloc_max: 4,
            alloc_prob: 100,
            ..Artifact::default()
        },
        Artifact {
            aidx: 4,
            tval: TV_SWORD,
            sval: 1,
            name: Some(c"second sample".to_owned()),
            alloc_max: 40,
            alloc_prob: 100,
            to_h: 27,
            to_d: 19,
            to_a: -2,
            ac: 3,
            dd: 4,
            ds: 6,
            weight: 13,
            curses: vec![0, 6, 0],
            ..Artifact::default()
        },
        Artifact {
            aidx: 5,
            tval: TV_SWORD,
            sval: 1,
            name: Some(c"third sample".to_owned()),
            alloc_max: 40,
            alloc_prob: 100,
            to_h: -4,
            to_d: 32,
            to_a: 3,
            ac: 2,
            dd: 6,
            ds: 8,
            weight: 18,
            ..Artifact::default()
        },
    ];
    data.artifacts.records[4].modifiers[0] = 3;
    data.artifacts.records[5].modifiers[0] = -3;
    data.egos.possible_items = vec![
        PossItem {
            kidx: 1,
            next: None,
        },
        PossItem {
            kidx: 2,
            next: None,
        },
    ];
    data.egos.records = vec![
        EgoItem::default(),
        EgoItem {
            eidx: 1,
            alloc_max: 40,
            alloc_prob: 5,
            poss_items: Some(PossItemId(0)),
            to_h: RandomValue {
                base: 1,
                ..RandomValue::default()
            },
            min_to_h: 12,
            min_to_d: 255,
            min_to_a: 13,
            ..EgoItem::default()
        },
        EgoItem {
            eidx: 2,
            alloc_min: 3,
            alloc_max: 40,
            alloc_prob: 5,
            poss_items: Some(PossItemId(1)),
            to_a: RandomValue {
                base: 2,
                ..RandomValue::default()
            },
            min_to_h: 255,
            min_to_d: 255,
            min_to_a: 17,
            ..EgoItem::default()
        },
    ];
    data.egos.records[1].min_modifiers[0] = 6;
    data.egos.records[2].min_modifiers[0] = 9;
    data.curses.objects = vec![Object {
        time: RandomValue {
            base: 3,
            dice: 1,
            sides: 5,
            ..RandomValue::default()
        },
        ..Object::default()
    }];
    let eligibility = |types: &[i32]| (0..TV_MAX).map(|tval| types.contains(&tval)).collect();
    data.curses.records = vec![
        Curse::default(),
        Curse {
            name: Some(c"first".to_owned()),
            poss: eligibility(&[TV_SWORD, TV_SOFT_ARMOR, TV_RING]),
            obj: Some(ObjectId(0)),
            ..Curse::default()
        },
        Curse {
            name: Some(c"second".to_owned()),
            poss: eligibility(&[TV_SOFT_ARMOR]),
            obj: Some(ObjectId(0)),
            ..Curse::default()
        },
    ];
    data.chest_traps.records = [(0, 1), (1, 2), (30, 4), (48, 8), (49, 16)]
        .into_iter()
        .map(|(level, pval)| ChestTrap {
            level,
            pval,
            ..ChestTrap::default()
        })
        .collect();
    let mut state = GameState::default();
    init_ego_allocations(&data, &mut state);
    (data, state)
}

#[test]
fn synthetic_creation_preserves_templates_and_rng() {
    let (data, mut state) = fixture();
    let mut saw_curse = false;
    let mut saw_speed = false;
    for (label, kind, depth, level, settings) in [
        ("rolled", 1, 12, 12, 0),
        ("excellent", 1, 12, 12, GOOD | GREAT),
        ("existing-ego", 1, 12, 12, GOOD | GREAT | EGO),
        ("blessed", 1, 12, 12, GOOD | GREAT | BLESSED),
        ("weapon-width", 9, 12, 12, GOOD | GREAT | WIDTH),
        ("artifact", 1, 8, 12, ALLOW | GOOD | GREAT),
        ("special-kind", 7, 8, 12, ALLOW | GOOD | GREAT),
        ("town", 1, 0, 12, ALLOW | GOOD | GREAT),
        ("disabled", 1, 8, 12, ALLOW | GOOD | GREAT | DISABLED),
        ("plural", 1, 8, 12, ALLOW | GOOD | GREAT | PLURAL),
        ("already-created", 1, 8, 12, ALLOW | GOOD | GREAT | CREATED),
        ("preassigned", 1, 8, 12, ALLOW | GOOD | GREAT | PREASSIGNED),
        ("preassigned-no-roll", 1, 8, 12, GOOD | GREAT | PREASSIGNED),
        ("forced-great", 1, 8, -33, ALLOW | GREAT),
        ("extra", 1, 8, -33, ALLOW | EXTRA),
        ("armour", 2, 12, 12, GOOD | GREAT),
        ("missile", 3, 12, 12, GOOD | GREAT),
        ("chest", 4, 12, 12, 0),
        ("speed", 5, 12, 12, 0),
        ("potion", 6, 12, 12, 0),
        ("plain-ring", 8, 12, 12, 0),
    ] {
        let has = |flag| settings & flag != 0;
        let mut player = Player {
            depth,
            ..Player::default()
        };
        player.opts.opt[OPT_BIRTH_NO_ARTIFACTS as usize] = has(DISABLED);
        let template = &data.object_kinds.records[kind];
        for seed in 0..32 {
            let mut rng = Rng::default();
            rng.rand_value = seed;
            let mut messages = Messages::default();
            messages_init(&mut messages);
            let mut event_bus = EventBus::default();
            state.artifact_upkeep = (0..6)
                .map(|aidx| ArtifactUpkeep {
                    aidx,
                    created: aidx == 4 && has(CREATED),
                    ..ArtifactUpkeep::default()
                })
                .collect();
            let mut obj = Object {
                kind: Some(ObjectKindId(kind as u32)),
                tval: template.tval as u8,
                sval: template.sval as u8,
                number: if has(PLURAL) { 2 } else { 1 },
                dd: 2,
                ds: 4,
                timeout: 17,
                to_h: if has(WIDTH) { i16::MAX - 1 } else { 0 },
                artifact: has(PREASSIGNED).then_some(ArtifactId(5)),
                ego: has(EGO).then_some(EgoItemId(1)),
                ..Object::default()
            };
            obj.modifiers[0] = -4;
            flag_on(&mut obj.flags, OF_SIZE, OF_TAKES_FUEL);
            if has(BLESSED) {
                flag_on(&mut obj.flags, OF_SIZE, OF_BLESSED);
            }
            let power = apply_magic(
                &data,
                &player,
                &mut rng,
                &mut messages,
                &mut event_bus,
                &mut state,
                &mut obj,
                level,
                has(ALLOW),
                has(GOOD),
                has(GREAT),
                has(EXTRA),
            );
            let artifact = obj.artifact.map_or(-1, |id| i64::from(id.0));
            let ego = obj.ego.map_or(-1, |id| i64::from(id.0));
            let [first, second] =
                [1, 2].map(|slot| obj.curses.get(slot).copied().unwrap_or_default());
            let speed = obj.modifiers[OBJ_MOD_SPEED as usize];
            saw_speed |= speed != 0;
            saw_curse |= power != 3 && (first.power != 0 || second.power != 0);
            match label {
                "artifact" | "forced-great" | "extra" => {
                    assert_eq!((power, artifact, messages_num(&messages)), (3, 4, 1));
                    assert!(state.artifact_upkeep[4].created);
                }
                "already-created" | "preassigned" => {
                    assert_eq!((power, artifact), (3, 5));
                    assert!(state.artifact_upkeep[5].created);
                    if label == "preassigned" {
                        assert_eq!(messages_num(&messages), 0);
                    }
                }
                "special-kind" => assert_eq!((artifact, messages_num(&messages)), (-1, 1)),
                "town" | "disabled" | "plural" => {
                    assert_eq!((artifact, messages_num(&messages)), (-1, 0));
                }
                "existing-ego" => {
                    assert_eq!((ego, obj.modifiers[0]), (1, 6));
                    assert!(obj.to_h >= 12 && obj.to_a >= 13 && obj.to_d < 255);
                }
                "blessed" => assert_eq!((first.power, second.power), (0, 0)),
                _ => {}
            }
            let values = [
                i64::from(power),
                artifact,
                ego,
                i64::from(obj.to_h),
                i64::from(obj.to_d),
                i64::from(obj.to_a),
                i64::from(obj.ac),
                i64::from(obj.dd),
                i64::from(obj.ds),
                i64::from(obj.weight),
                i64::from(obj.pval),
                i64::from(obj.number),
                i64::from(obj.modifiers[0]),
                i64::from(speed),
                i64::from(obj.timeout),
                i64::from(first.power),
                i64::from(first.timeout),
                i64::from(second.power),
                i64::from(second.timeout),
                i64::from(flag_has(&obj.flags, OF_SIZE, OF_TAKES_FUEL)),
                i64::from(state.artifact_upkeep[4].created),
                i64::from(state.artifact_upkeep[5].created),
                i64::from(messages_num(&messages)),
                i64::from(rng.rand_value),
            ];
            let row = values
                .iter()
                .map(i64::to_string)
                .collect::<Vec<_>>()
                .join(" ");
            println!("creation-magic {label} {seed} {row}");
        }
    }
    assert!(saw_curse && saw_speed);
}
