//! Synthetic remembered piles shared with the pinned C fixture.

use angband::base::rand::Rng;
use angband::cave::{cave_new, map::map_info};
use angband::list::player_timed::{TMD_IMAGE, TMD_MAX};
use angband::list::terrain::FEAT_FLOOR;
use angband::list::tvals::{TV_FLASK, TV_GOLD};
use angband::obj::ignore::kind_ignore_when_aware;
use angband::obj::types::{Object, ObjectKind, OBJ_NOTICE_IMAGINED};
use angband::player::types::Player;
use angband::types::cave::{Feature, GridData, GridLightLevel};
use angband::types::misc::{Loc, ObjectId, ObjectKindId};
use angband::types::state::{GameData, GameState};

const GRID: Loc = Loc { x: 1, y: 1 };
const SEED: u32 = 321;

fn object(data: &GameData, id: u16, kind: u32) -> Object {
    Object {
        kind: Some(ObjectKindId(kind)),
        tval: data.object_kinds.records[kind as usize].tval as u8,
        oidx: id,
        grid: GRID,
        ..Object::default()
    }
}

/// Pair remembered items with live arena slots, including an imagined item
/// whose base is still listed in the arena but lies on no live square.
fn fixture(remembered_order: &[u16]) -> (GameData, GameState, Player) {
    let mut player = Player {
        timed: vec![0; TMD_MAX as usize],
        ..Player::default()
    };
    let mut data = GameData {
        features: vec![Feature::default(); FEAT_FLOOR as usize + 1],
        ..GameData::default()
    };
    data.object_kinds.records = (0..=7)
        .map(|kidx| ObjectKind {
            kidx,
            tval: if kidx == 5 || kidx == 7 {
                TV_GOLD
            } else {
                TV_FLASK
            },
            ..ObjectKind::default()
        })
        .collect();
    data.object_kinds.records[1].aware = true;
    kind_ignore_when_aware(&mut player, data.object_kinds.records.get_mut(1));
    data.artifacts.unknown_item_kind = Some(ObjectKindId(6));
    data.artifacts.unknown_gold_kind = Some(ObjectKindId(5));

    let mut state = GameState::default();
    let live_id = cave_new(&data, &mut state, 3, 3).unwrap();
    let known_id = cave_new(&data, &mut state, 3, 3).unwrap();
    let live = state.chunk_mut(live_id).unwrap();
    live.squares[1][1].obj = Some(ObjectId(6));

    let actual_kinds = [3, 3, 4, 3, 1, 3, 7];
    let actual_order = [6, 5, 2, 7, 4, 1];
    for (i, &id) in actual_order.iter().enumerate() {
        let mut real = object(&data, id, actual_kinds[usize::from(id - 1)]);
        real.prev = i.checked_sub(1).map(|p| ObjectId(actual_order[p]));
        real.next = actual_order.get(i + 1).copied().map(ObjectId);
        live.objects[usize::from(id)] = Some(real);
    }
    let mut orphan = object(&data, 3, 4);
    orphan.grid = Loc::default();
    live.objects[3] = Some(orphan);
    for &id in remembered_order {
        live.objects[usize::from(id)].as_mut().unwrap().known = Some(ObjectId(id));
    }

    let known = state.chunk_mut(known_id).unwrap();
    known.squares[1][1].feat = FEAT_FLOOR as u8;
    known.squares[1][1].obj = remembered_order.first().copied().map(ObjectId);
    let remembered_kinds = [6, 3, 4, 3, 2, 3, 5];
    for (i, &id) in remembered_order.iter().enumerate() {
        let slot = usize::from(id);
        let mut memory = object(&data, id, remembered_kinds[slot - 1]);
        memory.prev = i.checked_sub(1).map(|p| ObjectId(remembered_order[p]));
        memory.next = remembered_order.get(i + 1).copied().map(ObjectId);
        if id == 3 {
            memory.notice = OBJ_NOTICE_IMAGINED as u8;
        }
        known.objects[slot] = Some(memory);
    }

    state.cave = Some(live_id);
    player.cave = Some(known_id);
    (data, state, player)
}

fn check(
    case: &str,
    order: &[u16],
    unignoring: bool,
    hallucinating: bool,
    expected_objects: [u32; 4],
    expected_hallucination: bool,
    expected_seed: u32,
) {
    let (data, mut state, mut player) = fixture(order);
    player.unignoring = u8::from(unignoring);
    player.timed[TMD_IMAGE as usize] = i16::from(hallucinating);
    let mut rng = Rng::default();
    rng.rand_value = SEED;
    let mut grid = GridData {
        m_idx: 99,
        f_idx: 99,
        first_kind: Some(ObjectKindId(99)),
        trap: None,
        multiple_objects: true,
        unseen_object: true,
        unseen_money: true,
        lighting: GridLightLevel::LIGHTING_DARK,
        in_view: true,
        is_player: true,
        hallucinate: true,
    };
    map_info(&data, &mut state, &player, &mut rng, GRID, &mut grid);

    let objects = [
        grid.first_kind.map_or(0, |kind| kind.0),
        u32::from(grid.multiple_objects),
        u32::from(grid.unseen_object),
        u32::from(grid.unseen_money),
    ];
    let [first, multiple, unseen_object, unseen_money] = objects;
    println!(
        "map-object-case {case} {first} {multiple} {unseen_object} {unseen_money} {} {} {} {} {} {} {}",
        u8::from(grid.hallucinate),
        rng.rand_value,
        grid.f_idx,
        grid.m_idx,
        grid.lighting as u8,
        u8::from(grid.in_view),
        u8::from(grid.is_player),
    );
    assert_eq!(objects, expected_objects, "{case}");
    assert_eq!(grid.hallucinate, expected_hallucination, "{case}");
    assert_eq!(rng.rand_value, expected_seed, "{case}");
    assert_eq!(grid.f_idx, FEAT_FLOOR as u32, "{case}");
    assert_eq!(grid.m_idx, 0, "{case}");
    assert_eq!(grid.lighting, GridLightLevel::LIGHTING_LIT, "{case}");
    assert!(
        !grid.in_view && !grid.is_player && grid.trap.is_none(),
        "{case}"
    );
}

#[test]
fn remembered_objects_drive_map_observations_in_pile_order() {
    check("actual-only", &[], false, false, [0, 0, 0, 0], false, SEED);
    let order = [5, 2, 7, 3, 1];
    check("ignore", &order, false, false, [3, 1, 0, 1], false, SEED);
    check("unignore", &order, true, false, [2, 1, 0, 0], false, SEED);
    check("imagined", &[3], false, false, [4, 0, 0, 0], false, SEED);
    check(
        "unseen-only",
        &[1, 7],
        false,
        false,
        [0, 0, 1, 1],
        false,
        SEED,
    );
    check(
        "same-kind",
        &[7, 1, 2, 4],
        false,
        false,
        [3, 1, 1, 1],
        false,
        SEED,
    );
    check(
        "hallucinate-known",
        &[5, 3],
        false,
        true,
        [4, 0, 0, 0],
        true,
        SEED,
    );
    check(
        "hallucinate-ignored",
        &[5],
        false,
        true,
        [0, 0, 0, 0],
        false,
        3_787_437_095,
    );
}
