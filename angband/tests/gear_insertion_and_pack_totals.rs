//! Paired synthetic checks for gear insertion and pack counts.

use angband::base::bitflag::flag_on;
use angband::list::object_flags::OF_THROWING;
use angband::list::tvals::{TV_HAFTED, TV_POTION, TV_ROD, TV_SCROLL};
use angband::obj::gear::{gear_insert_end, gear_to_label, object_pack_total};
use angband::obj::types::{ArtifactId, DetachedObject, Object, OF_SIZE};
use angband::player::types::{EquipSlot, EquipSlotId, Player, PlayerBody, PlayerUpkeep};
use angband::types::misc::{ObjectId, ObjectKindId};
use angband::types::state::GameData;

fn object(tval: i32, number: u8, note: usize) -> Object {
    let mut obj = Object {
        kind: Some(ObjectKindId(tval as u32)),
        tval: tval as u8,
        number,
        note,
        ..Object::default()
    };
    if tval == TV_HAFTED {
        flag_on(&mut obj.flags, OF_SIZE, OF_THROWING);
    }
    obj
}

fn detached(tval: i32, number: u8, note: usize) -> DetachedObject {
    DetachedObject {
        real: object(tval, number, note),
        known: Some(Object {
            pval: 30 + i16::from(number),
            ..object(tval, number, note)
        }),
    }
}

fn append(p: &mut Player, tval: i32, number: u8, note: usize) -> ObjectId {
    let mut incoming = Some(detached(tval, number, note));
    let id = gear_insert_end(p, &mut incoming).unwrap();
    assert!(incoming.is_none());
    id
}

fn check_pairs(case: &str, p: &Player, expected: &[u8]) {
    let (mut real, mut known) = (p.gear, p.gear_k);
    let (mut prev_real, mut prev_known) = (None, None);
    print!("gear-insertion {case}");
    for &number in expected {
        let r = p.gear_object(real.unwrap()).unwrap();
        let k = p.known_gear_slots[usize::from(known.unwrap().0)]
            .as_ref()
            .unwrap();
        assert_eq!((r.number, k.number), (number, number));
        assert_eq!(r.known, known);
        assert_eq!((r.prev, k.prev), (prev_real, prev_known));
        assert_eq!((r.oidx, k.oidx), (0, 0));
        assert_eq!(k.pval, 30 + i16::from(number));
        print!(" {}:{}", r.number, k.pval);
        (prev_real, prev_known) = (real, known);
        (real, known) = (r.next, k.next);
    }
    println!();
    assert_eq!((real, known), (None, None));
}

#[test]
fn insertion_keeps_both_orders_and_uses_independent_arena_slots() {
    let upkeep = PlayerUpkeep {
        total_weight: 201,
        inven_cnt: 4,
        quiver_cnt: 8,
        update: 2,
        notice: 4,
        redraw: 16,
        ..PlayerUpkeep::default()
    };
    let mut empty = Player {
        upkeep: Box::new(upkeep.clone()),
        ..Player::default()
    };
    assert_eq!(append(&mut empty, TV_POTION, 4, 0), ObjectId(0));
    check_pairs("head", &empty, &[4]);
    assert_eq!(*empty.upkeep, upkeep);

    let DetachedObject { mut real, known } = detached(TV_POTION, 6, 0);
    real.known = Some(ObjectId(0));
    let mut player = Player {
        gear: Some(ObjectId(1)),
        gear_k: Some(ObjectId(0)),
        gear_slots: vec![None, Some(real)],
        known_gear_slots: vec![known, None],
        upkeep: Box::new(upkeep.clone()),
        ..Player::default()
    };
    assert_eq!(append(&mut player, TV_POTION, 8, 0), ObjectId(0));
    assert_eq!(
        player.gear_object(ObjectId(0)).unwrap().known,
        Some(ObjectId(1))
    );
    check_pairs("append-vacancies", &player, &[6, 8]);
    assert_eq!(
        (player.gear, player.gear_k),
        (Some(ObjectId(1)), Some(ObjectId(0)))
    );

    assert_eq!(append(&mut player, TV_POTION, 10, 0), ObjectId(2));
    check_pairs("append-growth", &player, &[6, 8, 10]);
    assert_eq!(*player.upkeep, upkeep);
}

#[test]
fn failed_insertion_preserves_the_detached_pair() {
    let mut player = Player::default();
    assert_eq!(gear_insert_end(&mut player, &mut None), None);
    let incomplete = DetachedObject {
        real: object(TV_POTION, 3, 0),
        known: None,
    };
    let mut incoming = Some(incomplete);
    assert_eq!(gear_insert_end(&mut player, &mut incoming), None);
    assert_eq!(incoming.as_ref().unwrap().real.number, 3);

    player
        .known_gear_slots
        .resize_with(usize::from(u16::MAX) + 1, || Some(Object::default()));
    let mut incoming = Some(detached(TV_POTION, 5, 0));
    assert_eq!(gear_insert_end(&mut player, &mut incoming), None);
    assert_eq!(incoming, Some(detached(TV_POTION, 5, 0)));
    assert!(player.gear_slots.is_empty());
    assert_eq!((player.gear, player.gear_k), (None, None));
}

fn check_total(
    case: &str,
    data: &GameData,
    p: &Player,
    template: &Object,
    ignore_inscrip: bool,
    expected: (u16, u8, u8),
) {
    let mut first = Some(ObjectId(u16::MAX));
    let total = object_pack_total(data, p, template, None, ignore_inscrip, Some(&mut first));
    let quantity = first.map_or(0, |id| p.gear_object(id).unwrap().number);
    let label = first.map_or(0, |id| gear_to_label(data, p, id) as u8);
    println!("pack-total {case} {total} {quantity} {label}");
    assert_eq!((total, quantity, label), expected, "{case}");
}

#[test]
fn counts_preserve_identity_inscriptions_and_pinned_label_order() {
    let mut data = GameData::default();
    data.constants.pack_size = 23;
    data.constants.quiver_size = 3;
    let mut player = Player::default();
    let [unlabelled, pack_later, pack_first, quiver_later, quiver_first, equipped, _, _] = [
        (TV_HAFTED, 2, 1),
        (TV_HAFTED, 3, 1),
        (TV_HAFTED, 5, 1),
        (TV_HAFTED, 7, 2),
        (TV_HAFTED, 11, 1),
        (TV_HAFTED, 13, 1),
        (TV_SCROLL, 17, 1),
        (TV_HAFTED, 19, 0),
    ]
    .map(|(tval, number, note)| append(&mut player, tval, number, note));
    data.bodies.slots.push(EquipSlot {
        obj: Some(equipped),
        ..EquipSlot::default()
    });
    player.body = PlayerBody {
        count: 1,
        slots: Some(EquipSlotId(0)),
        ..PlayerBody::default()
    };
    let template = object(TV_HAFTED, 1, 1);

    check_total("uncomputed", &data, &player, &template, true, (47, 2, 0));
    player.upkeep.inven = vec![Some(pack_first), None, Some(pack_later)];
    check_total(
        "pack-labels",
        &data,
        &player,
        &template,
        true,
        (47, 5, b'a'),
    );
    player.upkeep.quiver = vec![Some(quiver_first), None, Some(quiver_later)];
    check_total(
        "quiver-labels",
        &data,
        &player,
        &template,
        true,
        (47, 11, b'0'),
    );
    check_total(
        "matching-inscription",
        &data,
        &player,
        &template,
        false,
        (40, 11, b'0'),
    );
    check_total(
        "blank-inscription",
        &data,
        &player,
        &object(TV_HAFTED, 1, 0),
        false,
        (47, 11, b'0'),
    );
    check_total(
        "other-inscription",
        &data,
        &player,
        &object(TV_HAFTED, 1, 2),
        false,
        (26, 7, b'2'),
    );
    check_total(
        "carried-template",
        &data,
        &player,
        player.gear_object(quiver_later).unwrap(),
        false,
        (26, 7, b'2'),
    );
    check_total(
        "equipped-template",
        &data,
        &player,
        player.gear_object(equipped).unwrap(),
        true,
        (0, 0, 0),
    );
    check_total(
        "no-match",
        &data,
        &player,
        &object(TV_ROD, 1, 1),
        true,
        (0, 0, 0),
    );
    let total = object_pack_total(&data, &player, &template, None, true, None);
    println!("pack-total no-output {total} 0 0");
    assert_eq!(total, 47);

    player.upkeep.inven.resize(23, None);
    player.upkeep.inven[22] = Some(unlabelled);
    check_total(
        "first-uppercase-retained",
        &data,
        &player,
        &template,
        true,
        (47, 2, b'A'),
    );
    player.upkeep.inven.fill(None);
    player.upkeep.quiver.clear();
    player.upkeep.inven[22] = Some(pack_later);
    check_total(
        "later-uppercase-ignored",
        &data,
        &player,
        &template,
        true,
        (47, 2, 0),
    );

    let artifact = player.gear_slots[usize::from(unlabelled.0)]
        .as_mut()
        .unwrap();
    artifact.artifact = Some(ArtifactId(1));
    check_total(
        "nonstackable-self",
        &data,
        &player,
        player.gear_object(unlabelled).unwrap(),
        true,
        (2, 2, 0),
    );
}

#[test]
fn pack_total_wraps_at_the_pinned_counter_width() {
    let data = GameData::default();
    let mut player = Player::default();
    for _ in 0..258 {
        append(&mut player, TV_POTION, 255, 0);
    }
    check_total(
        "wrapped",
        &data,
        &player,
        &object(TV_POTION, 1, 0),
        false,
        (254, 255, 0),
    );
}
