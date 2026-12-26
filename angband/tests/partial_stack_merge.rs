use angband::list::origins::{ORIGIN_DROP, ORIGIN_FLOOR, ORIGIN_MIXED};
use angband::list::tvals::{TV_ARROW, TV_GOLD, TV_ROD, TV_WAND};
use angband::obj::pile::{object_absorb_partial, OSTACK_QUIVER};
use angband::obj::types::{
    DetachedObject, FlavorId, Object, ObjectBase, ObjectBaseId, ObjectKind, ObjectLocation,
    OBJ_NOTICE_ASSESSED, TV_MAX,
};
use angband::player::types::Player;
use angband::types::misc::{
    EffectId, ObjectContainer, ObjectId, ObjectKindId, ObjectRef, RandomValue,
};
use angband::types::state::{EventBus, GameData, GameState, Messages};

const PACK: u32 = 0x02; // src/obj-pile.h:32.

fn fixture() -> GameData {
    let mut data = GameData::default();
    data.constants.quiver_slot_size = 12;
    data.constants.thrown_quiver_mult = 2;
    data.constants.ordinary_kind_max = TV_MAX as u16;
    data.object_bases = vec![ObjectBase {
        max_stack: 10,
        ..ObjectBase::default()
    }];
    data.object_kinds.records = (0..TV_MAX)
        .map(|tval| ObjectKind {
            kidx: tval as u32,
            tval: tval as i32,
            base: Some(ObjectBaseId(0)),
            flavor: (tval as i32 == TV_WAND).then_some(FlavorId(0)),
            ..ObjectKind::default()
        })
        .collect();
    data
}

fn stack(tval: i32, number: u8, pval: i16, timeout: i16) -> Object {
    Object {
        tval: tval as u8,
        kind: Some(ObjectKindId(tval as u32)),
        number,
        pval,
        timeout,
        time: RandomValue {
            base: 5,
            ..RandomValue::default()
        },
        ..Object::default()
    }
}

fn merge(
    data: &mut GameData,
    player: &mut Player,
    first: ObjectLocation<'_>,
    second: ObjectLocation<'_>,
    modes: [u32; 2],
) {
    object_absorb_partial(
        data,
        &mut GameState::default(),
        player,
        &mut Messages::default(),
        &mut EventBus::default(),
        first,
        second,
        modes[0],
        modes[1],
    );
}

fn print_record(case: &str, position: usize, object: &Object) {
    println!(
        "partial-stack {case} {position} {} {} {} {} {} {} {} {}",
        object.number,
        object.pval,
        object.timeout,
        object.note,
        object.origin,
        object.origin_depth,
        object.effect.map_or(0, |id| id.0),
        object.to_d,
    );
}

struct SplitCase {
    label: &'static str,
    tval: i32,
    dest: (u8, i16, i16),
    source: (u8, i16, i16),
    modes: [u32; 2],
    expected_dest: (u8, i16, i16),
    expected_source: (u8, i16, i16),
}

#[test]
fn detached_stacks_keep_both_records_and_distribute_only_applicable_fields() {
    let mut data = fixture();
    let mut player = Player::default();
    let cases = [
        SplitCase {
            label: "pack-wand",
            tval: TV_WAND,
            dest: (4, 9, 0),
            source: (9, 25, 0),
            modes: [PACK, PACK],
            expected_dest: (10, 25, 0),
            expected_source: (3, 9, 0),
        },
        SplitCase {
            label: "first-quiver-rod",
            tval: TV_ROD,
            dest: (2, 0, 8),
            source: (8, 0, 23),
            modes: [OSTACK_QUIVER, PACK],
            expected_dest: (6, 0, 28),
            expected_source: (4, 0, 3),
        },
        SplitCase {
            label: "rod-room",
            tval: TV_ROD,
            dest: (5, 0, 29),
            source: (7, 0, 19),
            modes: [OSTACK_QUIVER, PACK],
            expected_dest: (6, 0, 30),
            expected_source: (6, 0, 18),
        },
        SplitCase {
            label: "second-quiver-wand",
            tval: TV_WAND,
            dest: (8, 16, 0),
            source: (4, 9, 0),
            modes: [PACK, OSTACK_QUIVER],
            expected_dest: (6, 12, 0),
            expected_source: (6, 13, 0),
        },
        SplitCase {
            label: "narrowing-wand",
            tval: TV_WAND,
            dest: (8, 7, 0),
            source: (4, 32760, 0),
            modes: [PACK, OSTACK_QUIVER],
            expected_dest: (6, -16373, 0),
            expected_source: (6, -16396, 0),
        },
        SplitCase {
            label: "second-quiver-rod",
            tval: TV_ROD,
            dest: (8, 0, 21),
            source: (4, 0, 8),
            modes: [PACK, OSTACK_QUIVER],
            expected_dest: (6, 0, 11),
            expected_source: (6, 0, 18),
        },
        SplitCase {
            label: "rod-full-destination",
            tval: TV_ROD,
            dest: (8, 0, 35),
            source: (4, 0, 8),
            modes: [PACK, OSTACK_QUIVER],
            expected_dest: (6, 0, 35),
            expected_source: (6, 0, 8),
        },
        SplitCase {
            label: "both-quiver-ammo",
            tval: TV_ARROW,
            dest: (5, 0, 0),
            source: (10, 0, 0),
            modes: [OSTACK_QUIVER, OSTACK_QUIVER],
            expected_dest: (12, 0, 0),
            expected_source: (3, 0, 0),
        },
        SplitCase {
            label: "money-cap",
            tval: TV_GOLD,
            dest: (4, 30000, 0),
            source: (9, 5000, 0),
            modes: [PACK, PACK],
            expected_dest: (10, 32767, 0),
            expected_source: (3, 5000, 0),
        },
    ];
    for case in cases {
        let (number, pval, timeout) = case.dest;
        let mut dest = Some(DetachedObject {
            real: Object {
                origin: ORIGIN_FLOOR as u8,
                origin_depth: 4,
                ..stack(case.tval, number, pval, timeout)
            },
            known: None,
        });
        let (number, pval, timeout) = case.source;
        let mut source = Some(DetachedObject {
            real: Object {
                note: 17,
                origin: ORIGIN_DROP as u8,
                origin_depth: 7,
                ..stack(case.tval, number, pval, timeout)
            },
            known: None,
        });
        merge(
            &mut data,
            &mut player,
            ObjectLocation::Detached(&mut dest),
            ObjectLocation::Detached(&mut source),
            case.modes,
        );
        let dest = dest.unwrap().real;
        let source = source.unwrap().real;
        print_record(case.label, 0, &dest);
        print_record(case.label, 1, &source);
        assert_eq!((dest.number, dest.pval, dest.timeout), case.expected_dest);
        assert_eq!(
            (source.number, source.pval, source.timeout),
            case.expected_source
        );
        assert_eq!((dest.note, dest.origin), (17, ORIGIN_MIXED as u8));
        assert_eq!((source.note, source.origin), (17, ORIGIN_DROP as u8));
    }
}

fn gear_location(container: ObjectContainer, id: u16) -> ObjectLocation<'static> {
    ObjectLocation::Listed(ObjectRef {
        container,
        id: ObjectId(id),
    })
}

#[test]
fn known_and_live_merges_use_distinct_slots_and_project_the_live_transfer() {
    let mut data = fixture();
    let mut player = Player {
        obj_k: Some(Box::new(Object {
            to_d: 1,
            ..Object::default()
        })),
        gear: Some(ObjectId(0)),
        gear_k: Some(ObjectId(4)),
        gear_slots: vec![
            Some(Object {
                known: Some(ObjectId(4)),
                next: Some(ObjectId(2)),
                effect: Some(EffectId(1)),
                to_d: 7,
                ..stack(TV_WAND, 4, 12, 0)
            }),
            None,
            Some(Object {
                known: Some(ObjectId(1)),
                prev: Some(ObjectId(0)),
                effect: Some(EffectId(2)),
                note: 17,
                to_d: 7,
                ..stack(TV_WAND, 9, 25, 0)
            }),
        ],
        known_gear_slots: vec![
            None,
            Some(Object {
                prev: Some(ObjectId(4)),
                effect: Some(EffectId(2)),
                note: 25,
                notice: OBJ_NOTICE_ASSESSED as u8,
                ..stack(TV_WAND, 8, 17, 0)
            }),
            None,
            None,
            Some(Object {
                next: Some(ObjectId(1)),
                notice: OBJ_NOTICE_ASSESSED as u8,
                ..stack(TV_WAND, 4, 4, 0)
            }),
        ],
        ..Player::default()
    };

    merge(
        &mut data,
        &mut player,
        gear_location(ObjectContainer::KnownGear, 4),
        gear_location(ObjectContainer::KnownGear, 1),
        [PACK, PACK],
    );
    let known_dest = player.known_gear_slots[4].as_ref().unwrap();
    let known_source = player.known_gear_slots[1].as_ref().unwrap();
    print_record("gear-known", 0, known_dest);
    print_record("gear-known", 1, known_source);
    assert_eq!((known_dest.number, known_dest.pval), (10, 16));
    assert_eq!((known_source.number, known_source.pval), (2, 5));
    assert_eq!(player.gear_object(ObjectId(0)).unwrap().number, 4);

    merge(
        &mut data,
        &mut player,
        gear_location(ObjectContainer::Gear, 0),
        gear_location(ObjectContainer::Gear, 2),
        [PACK, PACK],
    );
    let dest = player.gear_object(ObjectId(0)).unwrap();
    let source = player.gear_object(ObjectId(2)).unwrap();
    let known_dest = player.known_gear_slots[4].as_ref().unwrap();
    let known_source = player.known_gear_slots[1].as_ref().unwrap();
    print_record("gear-after", 0, dest);
    print_record("gear-after", 1, source);
    print_record("gear-after", 2, known_dest);
    print_record("gear-after", 3, known_source);
    assert_eq!((dest.number, dest.pval, dest.note), (10, 28, 17));
    assert_eq!((source.number, source.pval), (3, 9));
    assert_eq!(
        (
            known_dest.number,
            known_dest.pval,
            known_dest.note,
            known_dest.effect,
            known_dest.to_d
        ),
        (10, 28, 25, Some(EffectId(1)), 7)
    );
    assert_eq!((known_source.number, known_source.pval), (2, 5));
    assert_eq!(dest.next, Some(ObjectId(2)));
    assert_eq!(known_dest.next, Some(ObjectId(1)));
}

#[test]
#[should_panic(expected = "partial stacks must be distinct")]
fn a_stack_cannot_be_merged_with_its_own_slot() {
    let mut player = Player {
        gear_slots: vec![Some(stack(TV_WAND, 4, 9, 0))],
        ..Player::default()
    };
    merge(
        &mut fixture(),
        &mut player,
        gear_location(ObjectContainer::Gear, 0),
        gear_location(ObjectContainer::Gear, 0),
        [PACK, PACK],
    );
}
