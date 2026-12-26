//! Synthetic stack copies and splits shared with the pinned C fixture.

use std::ffi::CString;

use angband::list::tvals::{TV_POTION, TV_ROD, TV_WAND};
use angband::obj::pile::{object_copy, object_copy_amt, object_split};
use angband::obj::types::{ArtifactId, CurseData, EgoItemId, Object};
use angband::player::types::Player;
use angband::types::misc::{Loc, ObjectId, ObjectKindId, RandomValue};
use angband::types::state::GameData;

#[test]
fn copying_preserves_identity_and_owns_its_properties() {
    let source = Object {
        kind: Some(ObjectKindId(2)),
        ego: Some(EgoItemId(3)),
        artifact: Some(ArtifactId(4)),
        prev: Some(ObjectId(1)),
        next: Some(ObjectId(3)),
        known: Some(ObjectId(6)),
        oidx: 2,
        grid: Loc { x: 7, y: 8 },
        number: 5,
        tval: TV_POTION as u8,
        pval: 11,
        timeout: 17,
        note: 73,
        brands: vec![false, true, false],
        slays: vec![false, false, true],
        curses: vec![
            CurseData::default(),
            CurseData {
                power: 9,
                timeout: 12,
            },
            CurseData::default(),
        ],
        effect_msg: Some(CString::new("synthetic effect").unwrap()),
        ..Object::default()
    };
    let mut copy = Object::default();
    object_copy(&mut copy, &source);
    let same_identity =
        copy.kind == source.kind && copy.ego == source.ego && copy.artifact == source.artifact;
    let detached = copy.prev.is_none() && copy.next.is_none();
    assert!(same_identity && detached);
    assert_eq!(copy.known, source.known);
    assert_eq!(copy.oidx, source.oidx);
    assert_eq!(copy.grid, source.grid);
    assert_eq!(copy.effect_msg, source.effect_msg);
    assert_ne!(
        copy.effect_msg.as_ref().unwrap().as_ptr(),
        source.effect_msg.as_ref().unwrap().as_ptr()
    );
    assert_eq!(copy.brands, source.brands);
    assert_eq!(copy.slays, source.slays);
    assert_eq!(copy.curses, source.curses);
    println!(
        "stack-copy ordinary {} {} {} {} {} {} {} {} {}",
        u8::from(same_identity),
        u8::from(detached),
        u8::from(copy.known == source.known),
        copy.oidx,
        copy.grid.x,
        copy.grid.y,
        copy.number,
        copy.note,
        u8::from(copy.effect_msg == source.effect_msg)
    );

    copy.brands[1] = false;
    copy.slays[2] = false;
    copy.curses[1].power = 2;
    assert!(source.brands[1] && source.slays[2]);
    assert_eq!(source.curses[1].power, 9);
    println!(
        "stack-copy owned-properties {} {} {}",
        u8::from(source.brands[1]),
        u8::from(source.slays[2]),
        source.curses[1].power
    );

    object_copy_amt(&mut copy, &source, 2);
    assert_eq!(
        (copy.number, copy.pval, copy.timeout, copy.note),
        (2, 11, 17, 73)
    );
    println!(
        "stack-copy ordinary-quantity {} {} {} {}",
        copy.number, copy.pval, copy.timeout, copy.note
    );
}

#[test]
fn quantity_copies_leave_source_charges_and_timeout_in_place() {
    let mut source = Object {
        number: 5,
        tval: TV_WAND as u8,
        pval: 13,
        ..Object::default()
    };
    let mut copy = Object::default();
    object_copy_amt(&mut copy, &source, 2);
    assert_eq!(
        (copy.number, copy.pval, source.number, source.pval),
        (2, 5, 5, 13)
    );
    println!(
        "stack-copy wand-quantity {} {} {} {}",
        copy.number, copy.pval, source.number, source.pval
    );

    source = Object {
        number: 5,
        tval: TV_ROD as u8,
        time: RandomValue {
            base: 4,
            dice: 1,
            sides: 5,
            m_bonus: 10,
        },
        pval: 29,
        ..Object::default()
    };
    for (name, timeout, expected) in [("rod-capped", 32, 14), ("rod-remaining", 9, 9)] {
        source.timeout = timeout;
        object_copy_amt(&mut copy, &source, 2);
        assert_eq!(
            (copy.number, copy.timeout, copy.pval, source.timeout),
            (2, expected, 29, timeout)
        );
        println!(
            "stack-copy {name} {} {} {} {}",
            copy.number, copy.timeout, copy.pval, source.timeout
        );
    }
    source.timeout = 32;
    let split = object_split(&GameData::default(), &mut source, None, 2);
    assert_eq!(
        (
            split.real.number,
            split.real.timeout,
            split.real.pval,
            source.number,
            source.timeout
        ),
        (2, 14, 29, 3, 18)
    );
    println!(
        "stack-copy rod-split {} {} {} {} {}",
        split.real.number, split.real.timeout, split.real.pval, source.number, source.timeout
    );
}

#[test]
fn split_aligns_known_count_and_detaches_both_new_records() {
    let known_id = ObjectId(1);
    let mut player = Player {
        gear_slots: vec![Some(Object {
            number: 5,
            tval: TV_WAND as u8,
            pval: 13,
            note: 7,
            known: Some(known_id),
            oidx: 4,
            next: Some(ObjectId(2)),
            ..Object::default()
        })],
        known_gear_slots: vec![
            None,
            Some(Object {
                number: 7,
                tval: TV_WAND as u8,
                pval: 8,
                note: 9,
                oidx: 4,
                next: Some(ObjectId(3)),
                brands: vec![false, true, false],
                ..Object::default()
            }),
        ],
        ..Player::default()
    };
    let (source, known) = player.gear_object_and_known_mut(ObjectId(0)).unwrap();
    let known = known.unwrap();
    let mut split = object_split(&GameData::default(), source, Some(known), 2);
    let split_known = split.known.as_mut().unwrap();

    assert_eq!((source.number, source.pval, source.note), (3, 8, 7));
    assert_eq!((known.number, known.pval, known.note), (3, 5, 9));
    assert_eq!(
        (split.real.number, split.real.pval, split.real.note),
        (2, 5, 7)
    );
    assert_eq!(
        (split_known.number, split_known.pval, split_known.note),
        (2, 3, 9)
    );
    println!(
        "stack-copy wand-split {} {} {} {} {} {} {} {}",
        split.real.number,
        split.real.pval,
        source.number,
        source.pval,
        split_known.number,
        split_known.pval,
        known.number,
        known.pval
    );
    assert_eq!(source.known, Some(known_id));
    let source_links = source.next == Some(ObjectId(2)) && known.next == Some(ObjectId(3));
    let detached_links = split.real.prev.is_none()
        && split.real.next.is_none()
        && split_known.prev.is_none()
        && split_known.next.is_none()
        && split.real.known.is_none()
        && split_known.known.is_none();
    assert!(source_links && detached_links);
    assert_eq!((source.oidx, known.oidx), (4, 4));
    assert_eq!((split.real.oidx, split_known.oidx), (0, 0));
    assert_eq!(split_known.brands, known.brands);
    split_known.brands[1] = false;
    assert!(known.brands[1]);
    println!(
        "stack-copy split-identity {} {} {} {} {} {} {} {} {}",
        u8::from(source_links),
        u8::from(detached_links),
        source.oidx,
        known.oidx,
        split.real.oidx,
        split_known.oidx,
        split.real.note,
        split_known.note,
        u8::from(known.brands[1])
    );
}

#[test]
fn empty_wand_split_moves_no_charges() {
    let mut source = Object {
        number: 5,
        tval: TV_WAND as u8,
        pval: 13,
        ..Object::default()
    };
    let split = object_split(&GameData::default(), &mut source, None, 0);
    assert_eq!(
        (
            split.real.number,
            split.real.pval,
            source.number,
            source.pval
        ),
        (0, 0, 5, 13)
    );
    println!(
        "stack-copy empty-split {} {} {} {}",
        split.real.number, split.real.pval, source.number, source.pval
    );
}

#[test]
fn split_has_no_slot_link_when_the_known_record_is_unavailable() {
    let orphaned_link = Some(ObjectId(7));
    let mut source = Object {
        number: 4,
        known: orphaned_link,
        ..Object::default()
    };
    let split = object_split(&GameData::default(), &mut source, None, 1);
    assert_eq!(source.known, orphaned_link);
    assert!(split.real.known.is_none());
    assert!(split.known.is_none());
}
