//! Compare generated objects with the pinned vec-make numeric capture.

mod common;
#[path = "common/m5_object_vectors.rs"]
mod m5_object_vectors;

use angband_parity::reference::VectorFile;
use common::repository_root;
use m5_object_vectors::check_made_cases;

#[test]
fn made_objects_match_the_pinned_vector() {
    let path = repository_root().join("parity/reference/objects/vec-make.json.xz");
    let reference = VectorFile::load(&path).expect("the pinned creation vector");
    check_made_cases(&reference, 0, false);
}

#[test]
fn generation_caps_out_of_depth_price_and_narrows_quantity_before_clamping() {
    use angband::base::rand::{rand_fix, Rng};
    use angband::cave::cave_new;
    use angband::list::tvals::TV_POTION;
    use angband::obj::make::{init_kind_allocations, make_object};
    use angband::obj::types::{ObjectBase, ObjectBaseId, ObjectKind};
    use angband::player::types::Player;
    use angband::types::misc::{AngbandConstants, RandomValue};
    use angband::types::state::{EventBus, GameData, GameState, Messages};

    let mut data = GameData {
        constants: AngbandConstants {
            k_max: 2,
            max_obj_depth: 20,
            great_obj: 20,
            ..AngbandConstants::default()
        },
        object_bases: vec![ObjectBase {
            max_stack: 3,
            ..ObjectBase::default()
        }],
        ..GameData::default()
    };
    data.object_kinds.records = vec![
        ObjectKind::default(),
        ObjectKind {
            base: Some(ObjectBaseId(0)),
            kidx: 1,
            tval: TV_POTION,
            alloc_min: 6,
            alloc_max: 20,
            alloc_prob: 1,
            cost: i32::MAX - 3,
            ..ObjectKind::default()
        },
    ];
    let mut state = GameState::default();
    init_kind_allocations(&data, &mut state);
    let chunk = cave_new(&data, &mut state, 1, 1).unwrap();
    let player = Player::default();
    let mut rng = Rng::default();
    rand_fix(&mut rng, 50);
    let mut messages = Messages::default();
    let mut bus = EventBus::default();
    let mut value = 0;
    for depth in [0, 1] {
        state.chunk_mut(chunk).unwrap().depth = depth;
        let obj = make_object(
            &data,
            &player,
            &mut rng,
            &mut messages,
            &mut bus,
            &mut state,
            Some(chunk),
            8,
            false,
            false,
            false,
            Some(&mut value),
            TV_POTION,
        )
        .unwrap();
        assert_eq!((obj.number, value), (1, i32::MAX));
    }

    let kind = &mut data.object_kinds.records[1];
    kind.cost = 100;
    kind.gen_mult_prob = 100;
    kind.stack_size = RandomValue {
        base: 258,
        ..RandomValue::default()
    };
    let obj = make_object(
        &data,
        &player,
        &mut rng,
        &mut messages,
        &mut bus,
        &mut state,
        None,
        8,
        false,
        false,
        false,
        Some(&mut value),
        TV_POTION,
    )
    .unwrap();
    assert_eq!((obj.number, value), (2, 200));
}

#[test]
fn acquirement_preserves_drop_order_and_stamps_player_depth() {
    use angband::base::bitflag::flag_on;
    use angband::base::rand::Rng;
    use angband::cave::cave_new;
    use angband::game::message::{messages_init, messages_num};
    use angband::list::kind_flags::KF_GOOD;
    use angband::list::options::OPT_BIRTH_STACKING;
    use angband::list::origins::ORIGIN_ACQUIRE;
    use angband::list::terrain::FEAT_FLOOR;
    use angband::list::terrain_flags::{TF_FLOOR, TF_LOS, TF_OBJECT};
    use angband::list::tvals::TV_POTION;
    use angband::obj::make::{acquirement, init_kind_allocations};
    use angband::obj::types::{ObjectBase, ObjectBaseId, ObjectKind, KF_SIZE};
    use angband::player::types::Player;
    use angband::types::cave::{Feature, TF_SIZE};
    use angband::types::misc::{AngbandConstants, Loc, ObjectKindId, RandomValue};
    use angband::types::state::{EventBus, GameData, GameState, Messages};
    use std::fmt::Write;

    let start = Loc { x: 4, y: 4 };
    // Pinned C fixture rows: quick RNG state, then optional stack size and origin depth.
    let cases = [
        (
            "ordinary",
            31,
            25,
            3,
            false,
            10,
            true,
            (492_709_537, Some((10, 25))),
        ),
        (
            "great",
            71,
            320,
            4,
            true,
            10,
            true,
            (2_470_280_319, Some((12, 255))),
        ),
        ("empty", 101, 25, 3, false, 0, true, (1_477_300_679, None)),
        ("zero", 27, 25, 0, true, 10, true, (27, None)),
        (
            "blocked",
            53,
            25,
            2,
            false,
            10,
            false,
            (4_258_282_321, None),
        ),
    ];
    for (name, seed, depth, count, great, weight, floor, (expected_rng, expected_stack)) in cases {
        let mut data = GameData {
            constants: AngbandConstants {
                k_max: 2,
                ordinary_kind_max: 2,
                floor_size: 2,
                max_obj_depth: 40,
                max_depth: 40,
                great_obj: 20,
                great_ego: 20,
                level_monster_max: 8,
                ..AngbandConstants::default()
            },
            features: vec![Feature::default(); FEAT_FLOOR as usize + 1],
            object_bases: vec![ObjectBase {
                max_stack: 20,
                ..ObjectBase::default()
            }],
            ..GameData::default()
        };
        for flag in [TF_LOS, TF_OBJECT, TF_FLOOR] {
            flag_on(&mut data.features[FEAT_FLOOR as usize].flags, TF_SIZE, flag);
        }
        let mut kind = ObjectKind {
            kidx: 1,
            tval: TV_POTION,
            base: Some(ObjectBaseId(0)),
            aware: true,
            name: Some(c"Test Item".into()),
            alloc_max: 40,
            alloc_prob: weight,
            gen_mult_prob: 100,
            stack_size: RandomValue {
                base: 2,
                dice: 1,
                sides: 2,
                ..RandomValue::default()
            },
            ..ObjectKind::default()
        };
        flag_on(&mut kind.kind_flags, KF_SIZE, KF_GOOD);
        data.object_kinds.records = vec![ObjectKind::default(), kind];
        let mut state = GameState::default();
        init_kind_allocations(&data, &mut state);
        let live = cave_new(&data, &mut state, 9, 9).unwrap();
        let known = cave_new(&data, &mut state, 9, 9).unwrap();
        state.cave = Some(live);
        let chunk = state.chunk_mut(live).unwrap();
        chunk.depth = 8;
        if floor {
            chunk.squares[4][4].feat = FEAT_FLOOR as u8;
            chunk.squares[4][5].feat = FEAT_FLOOR as u8;
        }
        let mut player = Player {
            depth,
            cave: Some(known),
            obj_k: Some(Box::default()),
            ..Player::default()
        };
        player.opts.opt[OPT_BIRTH_STACKING as usize] = true;
        let mut rng = Rng::default();
        rng.rand_value = seed;
        let mut messages = Messages::default();
        messages_init(&mut messages);
        acquirement(
            &mut data,
            &mut player,
            &mut rng,
            &mut state,
            &mut messages,
            &mut EventBus::default(),
            start,
            5,
            count,
            great,
        );

        let message_count = messages_num(&messages);
        let mut row = format!("acquirement {name} {} {message_count}", rng.rand_value);
        let mut objects = state.chunk(live).unwrap().objects.iter().flatten();
        if let Some((number, depth)) = expected_stack {
            let obj = objects.next().unwrap();
            assert_eq!(obj.oidx, 1, "{name}");
            assert_eq!(obj.kind, Some(ObjectKindId(1)), "{name}");
            assert_eq!(obj.grid, start, "{name}");
            assert_eq!(obj.known, None, "{name}");
            assert_eq!(obj.origin, ORIGIN_ACQUIRE as u8, "{name}");
            assert_eq!((obj.number, obj.origin_depth), (number, depth), "{name}");
            write!(
                row,
                " {} {} {} {} {} {} {} {}",
                obj.oidx,
                obj.kind.unwrap().0,
                obj.number,
                u8::from(obj.known.is_some()),
                obj.origin,
                obj.origin_depth,
                obj.grid.x,
                obj.grid.y,
            )
            .unwrap();
        }
        assert!(objects.next().is_none(), "{name}");
        assert_eq!(message_count, 0, "{name}");
        assert_eq!(rng.rand_value, expected_rng, "{name}");
        println!("{row}");
    }
}
