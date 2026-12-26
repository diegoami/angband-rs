//! Synthetic stack absorption cases shared with the pinned C fixture.

use angband::cave::cave_new;
use angband::cave::square::square_object;
use angband::list::origins::{ORIGIN_DROP, ORIGIN_FLOOR, ORIGIN_MIXED};
use angband::list::tvals::{TV_GOLD, TV_ROD, TV_WAND};
use angband::obj::pile::{object_absorb, pile_insert_end};
use angband::obj::types::{
    DetachedObject, FlavorId, Object, ObjectBase, ObjectBaseId, ObjectKind, ObjectLocation,
    OBJ_NOTICE_ASSESSED, TV_MAX,
};
use angband::player::types::{ChunkId, Player};
use angband::types::misc::{EffectId, Loc, ObjectContainer, ObjectId, ObjectKindId, ObjectRef};
use angband::types::state::{EventBus, GameData, GameState, Messages};
use angband::types::store::{Store, StoreId};

const GRID: Loc = Loc { x: 1, y: 1 };
const DEST: ObjectId = ObjectId(2);
const SOURCE: ObjectId = ObjectId(1);
const KNOWN_DEST: ObjectId = ObjectId(4);
const KNOWN_SOURCE: ObjectId = ObjectId(3);

fn fixture() -> (GameData, GameState, Player) {
    let mut data = GameData::default();
    data.constants.ordinary_kind_max = TV_MAX as u16;
    data.object_bases.push(ObjectBase {
        max_stack: 10,
        ..ObjectBase::default()
    });
    data.object_kinds.records = (0..TV_MAX)
        .map(|tval| ObjectKind {
            kidx: tval as u32,
            tval: tval as i32,
            base: Some(ObjectBaseId(0)),
            flavor: (tval as i32 == TV_WAND).then_some(FlavorId(0)),
            ..ObjectKind::default()
        })
        .collect();
    let mut state = GameState::default();
    state.cave = cave_new(&data, &mut state, 3, 3);
    let player = Player {
        cave: cave_new(&data, &mut state, 3, 3),
        obj_k: Some(Box::new(Object {
            to_d: 1,
            ..Object::default()
        })),
        ..Player::default()
    };
    (data, state, player)
}

fn stack(tval: i32, number: u8, pval: i16, timeout: i16) -> Object {
    Object {
        kind: Some(ObjectKindId(tval as u32)),
        tval: tval as u8,
        number,
        pval,
        timeout,
        ..Object::default()
    }
}

fn wand(source: bool) -> DetachedObject {
    let (number, pval, effect, note, origin, depth, known_number, known_pval, known_note) =
        if source {
            (5, 25, 2, 17, ORIGIN_DROP, 7, 1, 17, 25)
        } else {
            (4, 12, 1, 0, ORIGIN_FLOOR, 4, 2, 4, 0)
        };
    DetachedObject {
        real: Object {
            effect: Some(EffectId(effect)),
            note,
            origin: origin as u8,
            origin_depth: depth,
            to_d: 7,
            ..stack(TV_WAND, number, pval, 0)
        },
        known: Some(Object {
            effect: source.then_some(EffectId(2)),
            note: known_note,
            origin: origin as u8,
            origin_depth: depth,
            notice: OBJ_NOTICE_ASSESSED as u8,
            ..stack(TV_WAND, known_number, known_pval, 0)
        }),
    }
}

fn listed(container: ObjectContainer, id: ObjectId) -> ObjectLocation<'static> {
    ObjectLocation::Listed(ObjectRef { container, id })
}

fn absorb(
    data: &mut GameData,
    state: &mut GameState,
    p: &mut Player,
    c: Option<ChunkId>,
    dest: ObjectLocation<'_>,
    source: ObjectLocation<'_>,
) {
    object_absorb(
        data,
        state,
        p,
        &mut Messages::default(),
        &mut EventBus::default(),
        c,
        dest,
        source,
    );
}

fn append(arena: &mut Vec<Option<Object>>, head: &mut Option<ObjectId>, id: ObjectId, obj: Object) {
    let index = usize::from(id.0);
    if arena.len() <= index {
        arena.resize_with(index + 1, || None);
    }
    arena[index] = Some(obj);
    pile_insert_end(arena, head, id);
}

fn floor(state: &mut GameState, c: ChunkId, id: ObjectId, obj: Object) {
    let chunk = state.chunk_mut(c).unwrap();
    let obj = Object {
        grid: GRID,
        oidx: id.0,
        ..obj
    };
    let head = &mut chunk.squares[GRID.y as usize][GRID.x as usize].obj;
    append(&mut chunk.objects, head, id, obj);
}

fn print(case: &str, position: usize, obj: &Object) {
    println!(
        "full-stack {case} {position} {} {} {} {} {} {} {} {} {}",
        obj.number,
        obj.pval,
        obj.timeout,
        obj.note,
        obj.origin,
        obj.origin_depth,
        obj.effect.map_or(0, |id| id.0),
        obj.to_d,
        obj.oidx
    );
}

fn check_floor(listed_source: bool) {
    let (mut data, mut state, mut p) = fixture();
    let active = state.cave.unwrap();
    let remembered = p.cave.unwrap();
    let dest = wand(false);
    floor(
        &mut state,
        active,
        DEST,
        Object {
            known: Some(DEST),
            ..dest.real
        },
    );
    let mut source = wand(true);
    source.real.number = 9;
    let mut detached = Some(source);
    if listed_source {
        let source = detached.take().unwrap();
        floor(&mut state, remembered, SOURCE, source.known.unwrap());
        floor(
            &mut state,
            active,
            SOURCE,
            Object {
                known: Some(SOURCE),
                ..source.real
            },
        );
    }
    floor(&mut state, remembered, DEST, dest.known.unwrap());
    let tracked = if listed_source {
        ObjectRef {
            container: ObjectContainer::KnownChunk,
            id: SOURCE,
        }
    } else {
        ObjectRef {
            container: ObjectContainer::Chunk,
            id: DEST,
        }
    };
    p.upkeep.object = Some(tracked);
    p.upkeep.redraw = 0x80;
    p.upkeep.object_kind = Some(ObjectKindId(TV_WAND as u32));
    let source = if listed_source {
        listed(ObjectContainer::Chunk, SOURCE)
    } else {
        ObjectLocation::Detached(&mut detached)
    };
    absorb(
        &mut data,
        &mut state,
        &mut p,
        listed_source.then_some(active),
        listed(ObjectContainer::Chunk, DEST),
        source,
    );
    assert!(detached.is_none());
    assert_eq!(p.upkeep.object, (!listed_source).then_some(tracked));
    assert_eq!(p.upkeep.redraw, 0x80);
    assert_eq!(p.upkeep.object_kind, Some(ObjectKindId(TV_WAND as u32)));
    let case = if listed_source {
        "floor-listed"
    } else {
        "floor-detached"
    };
    for (column, c) in [active, remembered].into_iter().enumerate() {
        let chunk = state.chunk(c).unwrap();
        let dest = chunk.object(DEST).unwrap();
        assert_eq!(square_object(chunk, GRID), Some(DEST));
        assert!(chunk.object(SOURCE).is_none());
        assert_eq!((dest.prev, dest.next), (None, None));
        assert_eq!(dest.known, (column == 0).then_some(DEST));
        print(case, column, dest);
    }
    let dest = state.chunk(active).unwrap().object(DEST).unwrap();
    let known = state.chunk(remembered).unwrap().object(DEST).unwrap();
    assert_eq!(
        (dest.number, dest.pval, dest.note, dest.origin),
        (10, 37, 17, ORIGIN_MIXED as u8)
    );
    assert_eq!(
        (known.number, known.pval, known.effect, known.to_d),
        (2, 12, Some(EffectId(1)), 7)
    );
}

#[test]
fn floor_absorption_projects_before_blending_and_retires_the_source_pair() {
    check_floor(false);
    check_floor(true);
}

#[test]
fn a_supplied_inactive_chunk_keeps_its_own_stack_and_ignores_the_active_slot() {
    let (mut data, mut state, mut p) = fixture();
    let active = state.cave.unwrap();
    let inactive = cave_new(&data, &mut state, 3, 3).unwrap();
    floor(&mut state, active, DEST, stack(TV_ROD, 3, 0, 7));
    floor(
        &mut state,
        inactive,
        DEST,
        Object {
            note: 50,
            ..stack(TV_ROD, 4, 0, 12)
        },
    );
    let tracked = ObjectRef {
        container: ObjectContainer::Chunk,
        id: DEST,
    };
    p.upkeep.object = Some(tracked);
    let mut source = Some(DetachedObject {
        real: stack(TV_ROD, 3, 0, 19),
        known: None,
    });
    absorb(
        &mut data,
        &mut state,
        &mut p,
        Some(inactive),
        listed(ObjectContainer::Chunk, DEST),
        ObjectLocation::Detached(&mut source),
    );
    assert!(source.is_none());
    assert_eq!(p.upkeep.object, Some(tracked));
    let other = state.chunk(inactive).unwrap().object(DEST).unwrap();
    let actual = state.chunk(active).unwrap().object(DEST).unwrap();
    assert_eq!((other.number, other.timeout, other.note), (7, 31, 50));
    assert_eq!((actual.number, actual.timeout), (3, 7));
    print("inactive-floor", 0, other);
    print("inactive-floor", 1, actual);
}

#[test]
fn gear_absorption_keeps_the_destination_slots_and_aligns_the_known_count() {
    let (mut data, mut state, mut p) = fixture();
    let dest = wand(false);
    let source = wand(true);
    for (id, known, pair) in [(DEST, KNOWN_DEST, dest), (SOURCE, KNOWN_SOURCE, source)] {
        append(
            &mut p.gear_slots,
            &mut p.gear,
            id,
            Object {
                known: Some(known),
                ..pair.real
            },
        );
        append(
            &mut p.known_gear_slots,
            &mut p.gear_k,
            known,
            pair.known.unwrap(),
        );
    }
    append(
        &mut p.gear_slots,
        &mut p.gear,
        ObjectId(0),
        Object {
            known: Some(ObjectId(5)),
            ..stack(TV_ROD, 9, 0, 0)
        },
    );
    append(
        &mut p.known_gear_slots,
        &mut p.gear_k,
        ObjectId(5),
        stack(TV_ROD, 9, 0, 0),
    );
    p.upkeep.object = Some(ObjectRef {
        container: ObjectContainer::Gear,
        id: SOURCE,
    });
    p.upkeep.total_weight = 139;
    absorb(
        &mut data,
        &mut state,
        &mut p,
        None,
        listed(ObjectContainer::Gear, DEST),
        listed(ObjectContainer::Gear, SOURCE),
    );
    let real = p.gear_object(DEST).unwrap();
    let known = p.known_gear_slots[usize::from(KNOWN_DEST.0)]
        .as_ref()
        .unwrap();
    assert_eq!(
        (p.gear, p.gear_k, real.known),
        (Some(DEST), Some(KNOWN_DEST), Some(KNOWN_DEST))
    );
    assert_eq!(
        (real.prev, real.next, known.prev, known.next),
        (None, Some(ObjectId(0)), None, Some(ObjectId(5)))
    );
    assert_eq!(p.gear_object(ObjectId(0)).unwrap().prev, Some(DEST));
    assert_eq!(
        p.known_gear_slots[5].as_ref().unwrap().prev,
        Some(KNOWN_DEST)
    );
    assert!(p.gear_object(SOURCE).is_none());
    assert!(p.known_gear_slots[usize::from(KNOWN_SOURCE.0)].is_none());
    assert_eq!(p.upkeep.object, None);
    assert_eq!(p.upkeep.total_weight, 139);
    assert_eq!((real.number, real.pval, real.note), (9, 37, 17));
    assert_eq!(
        (
            known.number,
            known.pval,
            known.note,
            known.effect,
            known.to_d
        ),
        (9, 21, 25, None, 0)
    );
    print("gear", 0, real);
    print("gear", 1, known);
}

#[test]
fn home_absorption_uses_the_named_stores_known_slot_and_keeps_its_count() {
    let (mut data, mut state, mut p) = fixture();
    for _ in 0..2 {
        let mut stock = Store {
            stock_num: 1,
            ..Store::default()
        };
        let dest = wand(false);
        append(
            &mut stock.stock_slots,
            &mut stock.stock,
            DEST,
            Object {
                known: Some(KNOWN_DEST),
                ..dest.real
            },
        );
        append(
            &mut stock.known_stock_slots,
            &mut stock.stock_k,
            KNOWN_DEST,
            dest.known.unwrap(),
        );
        state.stores.push(stock);
    }
    let mut source = Some(wand(true));
    absorb(
        &mut data,
        &mut state,
        &mut p,
        None,
        ObjectLocation::Stock {
            store: StoreId(1),
            id: DEST,
        },
        ObjectLocation::Detached(&mut source),
    );
    assert!(source.is_none());
    for (index, store) in state.stores.iter_mut().enumerate() {
        assert_eq!(
            (store.stock_num, store.stock, store.stock_k),
            (1, Some(DEST), Some(KNOWN_DEST))
        );
        let (real, known) = store.stock_object_and_known_mut(DEST).unwrap();
        let known = known.unwrap();
        assert_eq!(real.known, Some(KNOWN_DEST));
        if index == 1 {
            assert_eq!((real.number, real.pval, real.note), (9, 37, 17));
            assert_eq!(
                (
                    known.number,
                    known.pval,
                    known.note,
                    known.effect,
                    known.to_d
                ),
                (3, 21, 25, None, 0)
            );
        } else {
            assert_eq!(
                (real.number, real.pval, known.number, known.pval),
                (4, 12, 2, 4)
            );
        }
        print("home", 2 * index, real);
        print("home", 2 * index + 1, known);
    }
}

#[test]
fn detached_money_caps_quantity_and_value_with_no_known_stack() {
    let (mut data, mut state, mut p) = fixture();
    let mut dest = Some(DetachedObject {
        real: stack(TV_GOLD, 8, 30_000, 0),
        known: None,
    });
    let mut source = Some(DetachedObject {
        real: stack(TV_GOLD, 7, 8_000, 0),
        known: None,
    });
    absorb(
        &mut data,
        &mut state,
        &mut p,
        None,
        ObjectLocation::Detached(&mut dest),
        ObjectLocation::Detached(&mut source),
    );
    assert!(source.is_none());
    let dest = dest.unwrap();
    assert_eq!((dest.real.number, dest.real.pval), (10, i16::MAX));
    assert!(dest.known.is_none());
    print("money", 0, &dest.real);
}
