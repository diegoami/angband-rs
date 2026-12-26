//! Exercise `src/tests/object/pile.c` and the real/known arena boundary.

#[path = "../common/mod.rs"]
mod common;

use std::process::ExitCode;

use angband::cave::{cave_new, delist_object, list_object};
use angband::obj::pile::{
    object_delete, object_free, object_new, object_pile_free, pile_contains, pile_excise,
    pile_insert, pile_insert_end, pile_last_item,
};
use angband::obj::types::{Object, OBJ_NOTICE_IMAGINED};
use angband::player::types::Player;
use angband::types::misc::{Loc, ObjectContainer, ObjectId, ObjectRef};
use angband::types::state::{GameData, GameState};
use common::runner::{no_setup, no_teardown, suite_main, RunOptions, TestCase, TestResult};

fn pile_checking(_: &mut (), _: &RunOptions) -> TestResult {
    let mut arena = std::array::from_fn::<_, 4, _>(|_| Some(object_new()));
    let (one, two, three, four) = (ObjectId(0), ObjectId(1), ObjectId(2), ObjectId(3));
    let mut pile = None;

    pile_insert(&mut arena, &mut pile, one);
    eq!(pile_contains(&arena, pile, Some(one)), true);
    eq!(pile_contains(&arena, pile, Some(two)), false);
    ptreq!(pile, Some(one));
    ptreq!(pile_last_item(&arena, pile), Some(one));

    pile_insert_end(&mut arena, &mut pile, two);
    eq!(pile_contains(&arena, pile, Some(one)), true);
    eq!(pile_contains(&arena, pile, Some(two)), true);
    eq!(pile_contains(&arena, pile, Some(three)), false);
    ptreq!(pile, Some(one));
    ptreq!(pile_last_item(&arena, pile), Some(two));

    pile_insert_end(&mut arena, &mut pile, three);
    eq!(pile_contains(&arena, pile, Some(one)), true);
    eq!(pile_contains(&arena, pile, Some(two)), true);
    eq!(pile_contains(&arena, pile, Some(three)), true);
    ptreq!(pile, Some(one));
    ptreq!(arena[2].as_ref().unwrap().prev, Some(two));
    ptreq!(pile_last_item(&arena, pile), Some(three));

    pile_excise(&mut arena, &mut pile, one);
    ptreq!(pile, Some(two));
    eq!(pile_contains(&arena, pile, Some(one)), false);
    pile_insert(&mut arena, &mut pile, one);

    pile_excise(&mut arena, &mut pile, three);
    ptreq!(pile, Some(one));
    eq!(pile_contains(&arena, pile, Some(three)), false);
    ptreq!(pile_last_item(&arena, pile), Some(two));
    ptreq!(arena[1].as_ref().unwrap().prev, Some(one));
    let mut deleted = Some(three);
    object_delete(
        ObjectContainer::Gear,
        &mut None,
        &mut arena,
        None,
        &mut deleted,
    );
    null!(deleted);
    eq!(arena[2].is_none(), true);

    arena[2] = Some(object_new());
    pile_insert_end(&mut arena, &mut pile, three);
    pile_insert_end(&mut arena, &mut pile, four);
    pile_excise(&mut arena, &mut pile, three);
    ptreq!(pile, Some(one));

    let links = arena.each_ref().map(|slot| {
        let obj = slot.as_ref().unwrap();
        (obj.prev, obj.next)
    });
    require!(
        links
            == [
                (None, Some(two)),
                (Some(one), Some(four)),
                (None, None),
                (Some(two), None)
            ]
    );

    object_pile_free(ObjectContainer::Gear, &mut None, &mut arena, None, pile);
    object_free(arena[2].take().unwrap());
    eq!(arena.iter().all(Option::is_none), true);
    ok!()
}

fn append_and_delete_linked_pile(_: &mut (), _: &RunOptions) -> TestResult {
    let (first, middle, last) = (ObjectId(0), ObjectId(1), ObjectId(2));
    let mut arena = [Some(object_new()), Some(object_new()), Some(object_new())];
    let mut tail = None;
    pile_insert_end(&mut arena, &mut tail, middle);
    pile_insert_end(&mut arena, &mut tail, last);

    let mut pile = Some(first);
    pile_insert_end(&mut arena, &mut pile, tail.unwrap());
    ptreq!(pile_last_item(&arena, pile), Some(last));
    ptreq!(arena[1].as_ref().unwrap().prev, Some(first));
    ptreq!(arena[1].as_ref().unwrap().next, Some(last));

    let mut tracked = Some(ObjectRef {
        container: ObjectContainer::KnownGear,
        id: middle,
    });
    let mut deleted = Some(middle);
    object_delete(
        ObjectContainer::Gear,
        &mut tracked,
        &mut arena,
        None,
        &mut deleted,
    );
    null!(deleted);
    ptreq!(
        tracked,
        Some(ObjectRef {
            container: ObjectContainer::KnownGear,
            id: middle
        })
    );
    ptreq!(arena[0].as_ref().unwrap().next, Some(last));
    ptreq!(arena[2].as_ref().unwrap().prev, Some(first));
    ok!()
}

fn preserve_remembered_records(_: &mut (), _: &RunOptions) -> TestResult {
    let remembered = ObjectId(1);
    let unseen = ObjectId(2);
    let mut actual = [
        None,
        Some(Object {
            known: Some(remembered),
            oidx: remembered.0,
            grid: Loc { x: 2, y: 3 },
            held_m_idx: 7,
            mimicking_m_idx: 8,
            ..Object::default()
        }),
        Some(Object {
            oidx: unseen.0,
            ..Object::default()
        }),
    ];
    let mut known = [
        None,
        Some(Object {
            oidx: remembered.0,
            notice: 1,
            ..Object::default()
        }),
        None,
    ];

    let mut pile = Some(remembered);
    pile_insert_end(&mut actual, &mut pile, unseen);
    let mut tracked = Some(ObjectRef {
        container: ObjectContainer::Chunk,
        id: remembered,
    });
    object_delete(
        ObjectContainer::Chunk,
        &mut tracked,
        &mut actual,
        Some(&mut known),
        &mut pile,
    );
    null!(tracked);
    ptreq!(pile, Some(remembered));
    let retained = actual[1].as_ref().unwrap();
    eq!(retained.oidx, remembered.0);
    ptreq!(retained.known, Some(remembered));
    require!(retained.grid == Loc::default());
    require!((retained.prev, retained.next) == (None, None));
    require!((retained.held_m_idx, retained.mimicking_m_idx) == (0, 0));
    eq!(
        known[1].as_ref().unwrap().notice,
        1 | OBJ_NOTICE_IMAGINED as u8
    );
    null!(actual[2].as_ref().unwrap().prev);

    let mut pile = Some(remembered);
    pile_insert_end(&mut actual, &mut pile, unseen);
    let mut tracked = Some(ObjectRef {
        container: ObjectContainer::Chunk,
        id: unseen,
    });
    object_pile_free(
        ObjectContainer::Chunk,
        &mut tracked,
        &mut actual,
        Some(&mut known),
        pile,
    );
    null!(tracked);
    eq!(actual[1].is_some(), true);
    eq!(actual[2].is_none(), true);

    let mut remembered_id = Some(remembered);
    object_delete(
        ObjectContainer::KnownChunk,
        &mut tracked,
        &mut known,
        None,
        &mut remembered_id,
    );
    null!(remembered_id);
    eq!(known[1].is_none(), true);
    object_delete(
        ObjectContainer::Chunk,
        &mut tracked,
        &mut actual,
        Some(&mut known),
        &mut pile,
    );
    null!(pile);
    eq!(actual[1].is_none(), true);
    ok!()
}

fn cave_slot_reservations_and_growth(_: &mut (), _: &RunOptions) -> TestResult {
    let data = GameData::default();
    let mut state = GameState::default();
    let actual = cave_new(&data, &mut state, 2, 2).unwrap();
    let known = cave_new(&data, &mut state, 2, 2).unwrap();
    let inactive = cave_new(&data, &mut state, 2, 2).unwrap();
    state.cave = Some(actual);
    let player = Player {
        cave: Some(known),
        ..Player::default()
    };
    for chunk in [actual, known, inactive] {
        let chunk = state.chunk_mut(chunk).unwrap();
        chunk.objects.truncate(4);
        chunk.obj_max = 3;
    }

    state.chunk_mut(known).unwrap().objects[1] = Some(Object {
        oidx: 1,
        ..Object::default()
    });
    let mut incoming = Some(object_new());
    require!(list_object(&mut state, &player, actual, &mut incoming) == Some(ObjectId(2)));
    eq!(incoming.is_none(), true);
    eq!(state.chunk(actual).unwrap().objects[1].is_none(), true);
    require!(list_object(&mut state, &player, actual, &mut incoming).is_none());

    let mut incoming = Some(object_new());
    require!(list_object(&mut state, &player, actual, &mut incoming) == Some(ObjectId(3)));
    for chunk in [actual, known] {
        let chunk = state.chunk(chunk).unwrap();
        eq!(chunk.obj_max, 131);
        eq!(chunk.objects.len(), 132);
        eq!(chunk.objects[131].is_none(), true);
    }
    eq!(
        state.chunk(actual).unwrap().objects[3]
            .as_ref()
            .unwrap()
            .oidx,
        3
    );
    eq!(
        state.chunk(known).unwrap().objects[1]
            .as_ref()
            .unwrap()
            .oidx,
        1
    );
    eq!(state.chunk(known).unwrap().objects[3].is_none(), true);

    state.chunk_mut(known).unwrap().objects[2] = Some(Object {
        oidx: 2,
        ..Object::default()
    });
    require!(delist_object(&mut state, &player, actual, ObjectId(2)).is_none());
    require!(
        delist_object(&mut state, &player, known, ObjectId(2))
            .unwrap()
            .oidx
            == 0
    );
    let mut moved = delist_object(&mut state, &player, actual, ObjectId(2));
    eq!(moved.as_ref().unwrap().oidx, 0);
    require!(list_object(&mut state, &player, actual, &mut moved) == Some(ObjectId(2)));

    let mut incoming = Some(object_new());
    require!(list_object(&mut state, &player, inactive, &mut incoming) == Some(ObjectId(1)));
    eq!(state.chunk(inactive).unwrap().obj_max, 3);
    require!(
        delist_object(&mut state, &player, inactive, ObjectId(1))
            .unwrap()
            .oidx
            == 0
    );
    ok!()
}

fn slot_limit_keeps_incoming_object(_: &mut (), _: &RunOptions) -> TestResult {
    let data = GameData::default();
    let mut state = GameState::default();
    let chunk = cave_new(&data, &mut state, 2, 2).unwrap();
    let player = Player::default();
    let last = u16::MAX;
    let actual = state.chunk_mut(chunk).unwrap();
    actual.objects = (0..=last)
        .map(|index| {
            (index != 0 && index != last).then(|| Object {
                oidx: index,
                ..Object::default()
            })
        })
        .collect();
    actual.obj_max = last;
    let mut incoming = Some(Object {
        number: 7,
        ..Object::default()
    });

    require!(list_object(&mut state, &player, chunk, &mut incoming).is_none());
    eq!(incoming.as_ref().unwrap().number, 7);
    let actual = state.chunk(chunk).unwrap();
    eq!(actual.obj_max, last);
    eq!(actual.objects.len(), usize::from(last) + 1);
    eq!(actual.objects[usize::from(last)].is_none(), true);
    ok!()
}

fn main() -> ExitCode {
    suite_main(
        "object/pile",
        no_setup,
        no_teardown,
        &[
            TestCase {
                name: "pile checking",
                function: pile_checking,
            },
            TestCase {
                name: "append and delete linked pile",
                function: append_and_delete_linked_pile,
            },
            TestCase {
                name: "preserve remembered records",
                function: preserve_remembered_records,
            },
            TestCase {
                name: "cave slot reservations and growth",
                function: cave_slot_reservations_and_growth,
            },
            TestCase {
                name: "slot limit keeps incoming object",
                function: slot_limit_keeps_incoming_object,
            },
        ],
    )
}
