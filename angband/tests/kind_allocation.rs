//! Synthetic allocation weights and seeded selections shared with the pinned C fixture.

use angband::base::bitflag::flag_on;
use angband::base::rand::{rand_fix, Rng};
use angband::list::kind_flags::KF_GOOD;
use angband::list::tvals::{
    TV_ARROW, TV_BOLT, TV_CHEST, TV_CLOAK, TV_DIGGING, TV_HELM, TV_POTION, TV_SHOT, TV_SWORD,
    TV_WAND,
};
use angband::obj::make::{
    cleanup_kind_allocations, get_obj_num, init_kind_allocations, kind_is_good,
};
use angband::obj::types::{ObjectKind, KF_SIZE};
use angband::types::misc::{AngbandConstants, ObjectKindId, RandomValue};
use angband::types::state::{GameData, GameState};

fn fixture() -> GameData {
    let mut data = GameData {
        constants: AngbandConstants {
            k_max: 12,
            max_obj_depth: 3,
            great_obj: 20,
            ..AngbandConstants::default()
        },
        ..GameData::default()
    };
    for (index, (tval, min, max, weight)) in [
        (0, 0, 0, 0),
        (TV_POTION, 0, 1, 4),
        (TV_WAND, 1, 3, 2),
        (TV_POTION, 1, 2, 2),
        (TV_CLOAK, 0, 3, 3),
        (TV_ARROW, 2, 2, 6),
        (TV_SWORD, 0, 3, 2),
        (TV_BOLT, 3, 3, 1),
        (TV_WAND, 0, 3, 0),
        (TV_HELM, 1, 1, 1),
        (TV_SHOT, 0, 3, 0),
        (TV_DIGGING, 0, 3, 0),
    ]
    .into_iter()
    .enumerate()
    {
        data.object_kinds.records.push(ObjectKind {
            kidx: index as u32,
            tval,
            alloc_min: min,
            alloc_max: max,
            alloc_prob: weight,
            ..ObjectKind::default()
        });
    }
    let kinds = &mut data.object_kinds.records;
    for index in [3, 4, 6, 11] {
        flag_on(&mut kinds[index].kind_flags, KF_SIZE, KF_GOOD);
    }
    kinds[4].to_a.base = -1;
    kinds[6].to_d.base = -1;
    kinds[9].to_a = RandomValue {
        base: -1,
        dice: 1,
        sides: 6,
        ..RandomValue::default()
    };
    kinds[11].to_h.base = -1;
    data
}

#[test]
fn rows_include_both_depth_bounds_and_belong_to_one_game() {
    let data = fixture();
    let mut state = GameState::default();
    let mut other = GameState::default();
    init_kind_allocations(&data, &mut state);
    init_kind_allocations(&data, &mut other);
    assert_eq!(state.kind_allocations.len(), 4);
    let rows = &state.kind_allocations;
    assert_eq!(
        rows[0].normal.cumulative,
        [0, 0, 4, 4, 4, 7, 7, 9, 9, 9, 9, 9, 9]
    );
    assert_eq!(rows[0].good.cumulative, [0; 13]);
    assert_eq!(
        rows[1].normal.cumulative,
        [0, 0, 4, 6, 8, 11, 11, 13, 13, 13, 14, 14, 14]
    );
    assert_eq!(
        rows[1].good.cumulative,
        [0, 0, 0, 0, 2, 2, 2, 2, 2, 2, 3, 3, 3]
    );
    assert_eq!(rows[1].normal.tval_totals[TV_POTION as usize], 6);
    assert_eq!(rows[1].good.tval_totals[TV_POTION as usize], 2);
    assert_eq!(rows[2].good.tval_totals[TV_ARROW as usize], 6);
    assert_eq!(rows[3].good.tval_totals[TV_ARROW as usize], 0);
    assert_eq!(rows[3].good.tval_totals[TV_BOLT as usize], 1);
    cleanup_kind_allocations(&mut state);
    assert!(state.kind_allocations.is_empty());
    assert_eq!(other.kind_allocations[1].good.cumulative.last(), Some(&3));
    init_kind_allocations(&data, &mut state);
    assert_eq!(state.kind_allocations.len(), 4);
}

#[test]
fn cumulative_search_skips_zero_weights_at_boundaries() {
    let data = fixture();
    let mut state = GameState::default();
    init_kind_allocations(&data, &mut state);
    let mut rng = Rng::default();
    assert_eq!(get_obj_num(&data, &mut rng, &state, 0, true, 0), None);
    assert_eq!(rng.rand_value, 0);
    rand_fix(&mut rng, 0);
    assert_eq!(
        get_obj_num(&data, &mut rng, &state, 0, false, 0),
        Some(ObjectKindId(1))
    );
    rand_fix(&mut rng, 50);
    assert_eq!(
        get_obj_num(&data, &mut rng, &state, 1, false, 0),
        Some(ObjectKindId(3))
    );
    rand_fix(&mut rng, 80);
    assert_eq!(
        get_obj_num(&data, &mut rng, &state, 1, false, TV_POTION),
        Some(ObjectKindId(3))
    );
    rand_fix(&mut rng, 100);
    assert_eq!(
        get_obj_num(&data, &mut rng, &state, 1, true, 0),
        Some(ObjectKindId(9))
    );
}

#[test]
fn qualities_and_seeded_selections_match_c_fixture_cases() {
    let mut data = fixture();
    let mut state = GameState::default();
    init_kind_allocations(&data, &mut state);
    for (index, expected) in [
        false, false, false, true, false, true, false, true, false, true, false, false,
    ]
    .into_iter()
    .enumerate()
    {
        let good = kind_is_good(&data.object_kinds.records[index]);
        println!("kind-allocation quality {index} {}", u8::from(good));
        assert_eq!(good, expected, "kind {index}");
    }
    for (case, level, good, tval, great_obj) in [
        ("negative-depth", -2, false, 0, 20),
        ("town", 0, false, 0, 20),
        ("no-good", 0, true, 0, 20),
        ("middle", 1, false, 0, 20),
        ("typed", 1, false, TV_POTION, 20),
        ("typed-good", 1, true, TV_POTION, 20),
        ("empty-type", 1, false, TV_CHEST, 20),
        ("always-boost", 1, false, 0, 1),
        ("boosted-good", 1, true, 0, 1),
        ("clamped", 9, false, 0, 20),
        ("unit-weight", 3, true, TV_BOLT, 20),
    ] {
        data.constants.great_obj = great_obj;
        for seed in 0..24 {
            let mut rng = Rng::default();
            rng.rand_value = seed;
            let kind_id = get_obj_num(&data, &mut rng, &state, level, good, tval);
            let index = kind_id.map_or(-1, |id| id.0 as i32);
            println!("kind-allocation {case} {seed} {index} {}", rng.rand_value);
        }
    }
}
