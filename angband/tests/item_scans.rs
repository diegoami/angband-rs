//! Synthetic scan order and observation cases shared with the pinned C fixture.

use std::cell::Cell;

use angband::base::bitflag::flag_on;
use angband::cave::cave_new;
use angband::list::player_timed::{TMD_IMAGE, TMD_MAX};
use angband::list::square_flags::SQUARE_SEEN;
use angband::list::terrain::FEAT_FLOOR;
use angband::list::tvals::{TV_FLASK, TV_GOLD};
use angband::obj::pile::{
    item_is_available, pile_insert_end, scan_distant_floor, scan_floor, scan_items, OFLOOR_SENSE,
    OFLOOR_TEST, OFLOOR_TOP, OFLOOR_VISIBLE, USE_EQUIP, USE_FLOOR, USE_INVEN, USE_QUIVER,
};
use angband::obj::types::{Object, ObjectKind, OBJ_NOTICE_IGNORE, OBJ_NOTICE_IMAGINED};
use angband::player::types::{ChunkId, EquipSlot, EquipSlotId, Player, PlayerBody};
use angband::types::cave::{Feature, SQUARE_SIZE};
use angband::types::misc::{Loc, ObjectContainer, ObjectId, ObjectKindId, ObjectRef};
use angband::types::state::{GameData, GameState, Rng};

const GRID: Loc = Loc { x: 1, y: 1 };
const OTHER: Loc = Loc { x: 2, y: 1 };
const OUTSIDE: Loc = Loc { x: -1, y: 1 };
const SEED: u32 = 321;
const VISIBLE: u32 = OFLOOR_TEST | OFLOOR_SENSE | OFLOOR_VISIBLE;
const ALL: i32 = USE_INVEN | USE_EQUIP | USE_QUIVER | USE_FLOOR;
const SENTINEL: i32 = 99;
const OUTPUT: usize = 9;

struct Fixture {
    data: GameData,
    state: GameState,
    p: Player,
    live: ChunkId,
    known: ChunkId,
}

fn object(kind: u32, tag: u16, grid: Loc) -> Object {
    Object {
        kind: Some(ObjectKindId(kind)),
        oidx: tag,
        number: tag as u8,
        tval: if kind == 1 || kind == 4 {
            TV_GOLD
        } else {
            TV_FLASK
        } as u8,
        grid,
        ..Object::default()
    }
}

impl Fixture {
    fn new(order: &[u16]) -> Self {
        let mut data = GameData {
            features: vec![Feature::default(); FEAT_FLOOR as usize + 1],
            ..GameData::default()
        };
        data.constants.pack_size = 4;
        data.constants.quiver_size = 2;
        data.constants.floor_size = 5;
        data.object_kinds.records = (0..5)
            .map(|kidx| ObjectKind {
                kidx,
                tval: if kidx == 1 || kidx == 4 {
                    TV_GOLD
                } else {
                    TV_FLASK
                },
                ..ObjectKind::default()
            })
            .collect();
        data.artifacts.unknown_item_kind = Some(ObjectKindId(3));
        data.artifacts.unknown_gold_kind = Some(ObjectKindId(4));
        data.bodies.slots = vec![
            EquipSlot {
                obj: Some(ObjectId(6)),
                ..EquipSlot::default()
            },
            EquipSlot {
                obj: Some(ObjectId(4)),
                ..EquipSlot::default()
            },
            EquipSlot::default(),
        ];

        let mut state = GameState::default();
        let live = cave_new(&data, &mut state, 4, 4).unwrap();
        let known = cave_new(&data, &mut state, 4, 4).unwrap();
        state.cave = Some(live);
        let chunk = state.chunk_mut(live).unwrap();
        chunk.squares[1][1].feat = FEAT_FLOOR as u8;
        flag_on(&mut chunk.squares[1][1].info, SQUARE_SIZE, SQUARE_SEEN);
        for id in 1..=5 {
            chunk.objects[usize::from(id)] = Some(object(if id == 1 { 1 } else { 2 }, id, GRID));
            pile_insert_end(
                &mut chunk.objects,
                &mut chunk.squares[1][1].obj,
                ObjectId(id),
            );
        }
        chunk.objects[6] = Some(object(2, 6, Loc::default()));
        chunk.objects[8] = Some(object(2, 8, OTHER));
        chunk.squares[1][2].obj = Some(ObjectId(8));
        for &id in order {
            if let Some(obj) = chunk.objects[usize::from(id)].as_mut() {
                obj.known = Some(ObjectId(id));
            }
        }
        let chunk = state.chunk_mut(known).unwrap();
        for &id in order {
            let mut obj = object(
                match id {
                    1 => 4,
                    4 => 3,
                    _ => 2,
                },
                id,
                GRID,
            );
            obj.notice = match id {
                3 => OBJ_NOTICE_IGNORE as u8,
                6 => OBJ_NOTICE_IMAGINED as u8,
                _ => 0,
            };
            chunk.objects[usize::from(id)] = Some(obj);
            pile_insert_end(
                &mut chunk.objects,
                &mut chunk.squares[1][1].obj,
                ObjectId(id),
            );
        }

        let mut p = Player {
            grid: GRID,
            cave: Some(known),
            body: PlayerBody {
                count: 2,
                slots: Some(EquipSlotId(1)),
                ..PlayerBody::default()
            },
            timed: vec![0; TMD_MAX as usize],
            ..Player::default()
        };
        p.timed[TMD_IMAGE as usize] = 1;
        p.gear_slots.push(None);
        for id in 1..=6 {
            let mut obj = object(if id == 2 { 1 } else { 2 }, 10 + id, Loc::default());
            obj.oidx = 0;
            p.gear_slots.push(Some(obj));
            if id != 6 {
                pile_insert_end(&mut p.gear_slots, &mut p.gear, ObjectId(id));
            }
        }
        p.upkeep.inven = vec![
            Some(ObjectId(1)),
            None,
            Some(ObjectId(2)),
            Some(ObjectId(3)),
            Some(ObjectId(6)),
        ];
        p.upkeep.quiver = vec![Some(ObjectId(5)), Some(ObjectId(1)), Some(ObjectId(6))];
        Self {
            data,
            state,
            p,
            live,
            known,
        }
    }

    fn remembered_feature(&self) -> u8 {
        self.state.chunk(self.known).unwrap().squares[1][1].feat
    }
}

fn rng() -> Rng {
    let mut rng = Rng::default();
    rng.rand_value = SEED;
    rng
}

fn observed_seed(calls: usize) -> u32 {
    let mut rng = rng();
    for _ in 0..calls {
        if !rng.one_in_(128) {
            rng.one_in_(128);
        }
    }
    rng.rand_value
}

fn report(
    case: &str,
    fixture: &Fixture,
    rng: &Rng,
    tests: u32,
    count: i32,
    slots: [i32; OUTPUT],
    expected: (&[i32], usize),
) {
    let (expected, observations) = expected;
    let feat = fixture.remembered_feature();
    println!(
        "item-scan {case} {count} {tests} {} {feat} {slots:?}",
        rng.rand_value
    );
    assert_eq!(count as usize, expected.len(), "{case}");
    assert_eq!(&slots[..expected.len()], expected, "{case}");
    assert!(
        slots[expected.len()..].iter().all(|&tag| tag == SENTINEL),
        "{case}"
    );
    assert_eq!(rng.rand_value, observed_seed(observations), "{case}");
    assert_eq!(
        feat,
        if observations == 0 {
            0
        } else {
            FEAT_FLOOR as u8
        },
        "{case}"
    );
}

fn floor(
    case: &str,
    order: &[u16],
    mode: u32,
    max: i32,
    grid: Loc,
    filter: bool,
    expected: (&[i32], usize, u32),
) {
    let (expected, observations, calls) = expected;
    let mut f = Fixture::new(order);
    f.p.grid = grid;
    let mut rng = rng();
    let tested = Cell::new(0);
    let tester = |obj: &Object| {
        tested.set(tested.get() + 1);
        obj.number >= 4
    };
    let tester = filter.then_some(&tester as &dyn Fn(&Object) -> bool);
    let mut slots = [Some(ObjectId(SENTINEL as u16)); OUTPUT];
    let count = scan_floor(
        &f.data,
        &mut f.state,
        &mut rng,
        &mut slots,
        max,
        &f.p,
        mode,
        tester,
    );
    assert_eq!(tested.get(), calls, "{case}");
    report(
        case,
        &f,
        &rng,
        tested.get(),
        count,
        slots.map(|id| id.map_or(-1, |id| i32::from(id.0))),
        (expected, observations),
    );
}

#[test]
fn floor_filters_and_observation_follow_actual_order_and_limits() {
    let full = [4, 3, 5, 1];
    let markers = [4, 3, 1];
    floor(
        "floor-raw",
        &full,
        0,
        9,
        GRID,
        true,
        (&[1, 2, 3, 4, 5], 0, 0),
    );
    floor(
        "floor-test",
        &full,
        OFLOOR_TEST,
        9,
        GRID,
        true,
        (&[4, 5], 0, 4),
    );
    floor(
        "floor-sense",
        &full,
        OFLOOR_SENSE,
        9,
        GRID,
        false,
        (&[1, 3, 4, 5], 0, 0),
    );
    floor(
        "floor-top",
        &full,
        OFLOOR_TEST | OFLOOR_TOP | OFLOOR_SENSE,
        9,
        GRID,
        true,
        (&[4], 0, 3),
    );
    floor(
        "floor-visible-bypass",
        &markers,
        VISIBLE,
        9,
        GRID,
        false,
        (&[3, 4], 2, 0),
    );
    floor(
        "floor-visible-ignore",
        &[3, 1],
        VISIBLE,
        9,
        GRID,
        false,
        (&[], 1, 0),
    );
    floor(
        "floor-visible-limited",
        &markers,
        VISIBLE,
        1,
        GRID,
        false,
        (&[3], 1, 0),
    );
    floor(
        "floor-empty-output",
        &markers,
        VISIBLE,
        0,
        GRID,
        true,
        (&[], 0, 0),
    );
    floor(
        "floor-out-of-bounds",
        &markers,
        VISIBLE,
        9,
        OUTSIDE,
        true,
        (&[], 0, 0),
    );
}

#[test]
fn distant_scan_resolves_remembered_order_and_counts_vacant_results() {
    for (case, order, unignoring, limit, grid, expected) in [
        (
            "distant-paired",
            &[5, 3, 4, 1, 6][..],
            0,
            9,
            GRID,
            &[5, 1, 6][..],
        ),
        ("distant-vacant", &[7, 4, 5][..], 1, 9, GRID, &[-1, 5][..]),
        ("distant-limited", &[7, 4, 5][..], 1, 1, GRID, &[-1][..]),
        ("distant-out-of-bounds", &[5][..], 0, 9, OUTSIDE, &[][..]),
    ] {
        let mut f = Fixture::new(order);
        f.p.unignoring = unignoring;
        let mut slots = [Some(ObjectId(SENTINEL as u16)); OUTPUT];
        let count = scan_distant_floor(&f.data, &f.state, &mut slots, limit, &f.p, grid);
        report(
            case,
            &f,
            &rng(),
            0,
            count,
            slots.map(|id| id.map_or(-1, |id| i32::from(id.0))),
            (expected, 0),
        );
    }
}

#[test]
fn combined_scan_observes_floor_even_when_the_output_is_full() {
    for (case, mode, max, floor_max, expected, observations, calls) in [
        (
            "combined-all",
            ALL,
            9,
            5,
            &[11, 13, 14, 15, 11, 3, 4][..],
            2,
            9,
        ),
        ("combined-full", ALL, 1, 5, &[11][..], 2, 5),
        ("combined-no-room", ALL, 0, 5, &[][..], 2, 4),
        (
            "combined-gear-only",
            USE_EQUIP | USE_QUIVER,
            9,
            5,
            &[14, 15, 11][..],
            0,
            3,
        ),
        (
            "combined-floor-limit",
            ALL,
            9,
            1,
            &[11, 13, 14, 15, 11, 3][..],
            1,
            7,
        ),
    ] {
        let mut f = Fixture::new(&[4, 3, 1]);
        f.data.constants.floor_size = floor_max;
        let mut rng = rng();
        let tested = Cell::new(0);
        let accept = |_: &Object| {
            tested.set(tested.get() + 1);
            true
        };
        let mut slots = [Some(ObjectRef {
            container: ObjectContainer::Stock,
            id: ObjectId(SENTINEL as u16),
        }); OUTPUT];
        let count = scan_items(
            &f.data,
            &mut f.state,
            &mut rng,
            &mut slots,
            max,
            &f.p,
            mode,
            Some(&accept),
        );
        assert_eq!(tested.get(), calls, "{case}");
        let tags = slots.map(|obj| match obj {
            Some(ObjectRef {
                container: ObjectContainer::Gear,
                id,
            }) => 10 + i32::from(id.0),
            Some(ObjectRef {
                container: ObjectContainer::Chunk,
                id,
            }) => i32::from(id.0),
            Some(ObjectRef {
                container: ObjectContainer::Stock,
                id,
            }) => i32::from(id.0),
            other => panic!("unexpected scan reference: {other:?}"),
        });
        report(
            case,
            &f,
            &rng,
            tested.get(),
            count,
            tags,
            (expected, observations),
        );
    }
}

#[test]
fn availability_uses_the_current_floor_pile_and_real_gear() {
    let mut f = Fixture::new(&[3, 6]);
    assert!(f.state.chunk(f.live).unwrap().object(ObjectId(6)).is_some());
    for (case, container, id, expected) in [
        ("available-gear", ObjectContainer::Gear, 3, true),
        ("available-unlinked-gear", ObjectContainer::Gear, 6, false),
        ("available-floor", ObjectContainer::Chunk, 3, true),
        (
            "available-remembered",
            ObjectContainer::KnownChunk,
            3,
            false,
        ),
        ("available-orphan", ObjectContainer::Chunk, 6, false),
        ("available-distant", ObjectContainer::Chunk, 8, false),
    ] {
        let result = item_is_available(
            &f.p,
            &f.state,
            ObjectRef {
                container,
                id: ObjectId(id),
            },
        );
        println!("item-scan {case} {}", u8::from(result));
        assert_eq!(result, expected, "{case}");
    }
    f.state.cave = None;
    assert!(!item_is_available(
        &f.p,
        &f.state,
        ObjectRef {
            container: ObjectContainer::Chunk,
            id: ObjectId(3)
        }
    ));
}
