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
