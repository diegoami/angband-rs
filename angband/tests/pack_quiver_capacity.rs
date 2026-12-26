//! Synthetic pack capacity and inscription queries shared with the pinned C fixture.

use std::ffi::c_char;

use angband::base::bitflag::flag_on;
use angband::base::quark::{quark_add, quarks_init, Quarks};
use angband::list::object_flags::OF_THROWING;
use angband::list::options::OPT_ROGUE_LIKE_COMMANDS;
use angband::list::tvals::{TV_ARROW, TV_BOLT, TV_HAFTED, TV_POTION, TV_SWORD};
use angband::obj::gear::{pack_is_full, pack_is_overfull, pack_slots_used, preferred_quiver_slot};
use angband::obj::pile::pile_insert_end;
use angband::obj::types::{Object, OF_SIZE};
use angband::player::types::{EquipSlot, EquipSlotId, Player, PlayerBody};
use angband::types::misc::ObjectId;
use angband::types::state::GameData;

fn object(tval: i32, number: u8, throwing: bool) -> Object {
    let mut obj = Object {
        tval: tval as u8,
        number,
        ..Object::default()
    };
    if throwing {
        flag_on(&mut obj.flags, OF_SIZE, OF_THROWING);
    }
    obj
}

fn capacity_case(case: &str, data: &GameData, player: &Player, expected: (i32, bool, bool)) {
    let slots = pack_slots_used(data, Some(player));
    let full = pack_is_full(data, player);
    let overfull = pack_is_overfull(data, player);
    println!(
        "pack-quiver {case} {slots} {} {}",
        u8::from(full),
        u8::from(overfull)
    );
    assert_eq!((slots, full, overfull), expected, "{case}");
}

#[test]
fn quiver_units_share_pack_slots_and_pack_limits_are_strict() {
    let mut data = GameData::default();
    data.constants.pack_size = 6;
    data.constants.quiver_size = 4;
    data.constants.quiver_slot_size = 20;
    data.constants.thrown_quiver_mult = 4;
    data.bodies.slots = vec![
        EquipSlot {
            obj: Some(ObjectId(2)),
            ..EquipSlot::default()
        },
        EquipSlot {
            obj: Some(ObjectId(1)),
            ..EquipSlot::default()
        },
    ];
    let mut player = Player {
        body: PlayerBody {
            count: 1,
            slots: Some(EquipSlotId(1)),
            ..PlayerBody::default()
        },
        gear_slots: vec![
            None,
            Some(object(TV_SWORD, 1, false)),
            Some(object(TV_POTION, 11, false)),
            Some(object(TV_ARROW, 17, false)),
            Some(object(TV_BOLT, 9, true)),
            Some(object(TV_HAFTED, 3, true)),
            Some(object(TV_HAFTED, 3, true)),
            Some(object(TV_SWORD, 3, false)),
            Some(object(TV_ARROW, 60, false)),
        ],
        ..Player::default()
    };
    for index in 1..=7 {
        pile_insert_end(&mut player.gear_slots, &mut player.gear, ObjectId(index));
    }
    // Entries 4 and 5 are beyond the configured quiver, and item 8 has no gear link.
    player.upkeep.quiver = [3, 4, 5, 7, 6, 8].map(|id| Some(ObjectId(id))).to_vec();
    capacity_case("shared-partial-quiver", &data, &player, (5, false, false));

    data.constants.pack_size = 5;
    player.gear_slots[3].as_mut().unwrap().number = 19;
    capacity_case("exact-full-boundary", &data, &player, (5, true, false));
    player.gear_slots[3].as_mut().unwrap().number = 20;
    capacity_case("one-unit-over", &data, &player, (6, false, true));

    player.gear_slots[3].as_mut().unwrap().number = 17;
    player.upkeep.quiver[3] = Some(ObjectId(8));
    capacity_case("unlinked-quiver-alias", &data, &player, (5, true, false));
    player.upkeep.quiver[1] = Some(ObjectId(3));
    capacity_case("duplicate-quiver-alias", &data, &player, (6, false, true));

    data.constants.quiver_size = 0;
    capacity_case("no-quiver", &data, &player, (6, false, true));

    player.gear = None;
    data.constants.quiver_size = 4;
    capacity_case("empty-gear", &data, &player, (0, false, false));
    assert_eq!(pack_slots_used(&data, None), 0);
}

#[test]
fn preferred_slot_uses_the_first_matching_command_byte() {
    let mut quarks = Quarks::default();
    quarks_init(&mut quarks);
    let mut player = Player::default();
    for (case, tval, throwing, rogue, note, expected) in [
        ("without-note", TV_ARROW, false, false, None, -1),
        ("ineligible", TV_SWORD, false, false, Some(c"@f6"), -1),
        ("plain-note", TV_ARROW, false, false, Some(c"packed"), -1),
        ("standard-fire", TV_ARROW, false, false, Some(c"@f4"), 4),
        ("standard-throw", TV_ARROW, false, false, Some(c"@v6"), 6),
        ("throwing-item", TV_HAFTED, true, false, Some(c"@v8"), 8),
        (
            "throwing-item-fire",
            TV_HAFTED,
            true,
            false,
            Some(c"@f5"),
            5,
        ),
        (
            "ignore-rogue-key",
            TV_BOLT,
            false,
            false,
            Some(c"@t4 @f5"),
            5,
        ),
        ("rogue-fire", TV_BOLT, false, true, Some(c"@t4 @f5"), 4),
        ("rogue-throw", TV_BOLT, false, true, Some(c"@f2 @v7"), 7),
        (
            "ignore-standard-key",
            TV_BOLT,
            false,
            true,
            Some(c"@f3"),
            -1,
        ),
        ("first-fire", TV_ARROW, false, false, Some(c"@f4 @v5"), 4),
        ("first-throw", TV_ARROW, false, false, Some(c"@v2 @f7"), 2),
        ("adjacent-markers", TV_ARROW, false, false, Some(c"@@v7"), 7),
        (
            "case-sensitive-key",
            TV_ARROW,
            false,
            false,
            Some(c"@F9 @v6"),
            6,
        ),
        ("bare-marker", TV_ARROW, false, false, Some(c"@"), -1),
        ("terminal-command", TV_ARROW, false, false, Some(c"@f"), -48),
        (
            "first-nondigit",
            TV_ARROW,
            false,
            false,
            Some(c"@fx @f3"),
            72,
        ),
        (
            "negative-first-match",
            TV_ARROW,
            false,
            false,
            Some(c"@f/ @v7"),
            -1,
        ),
        ("single-digit", TV_ARROW, false, false, Some(c"@f99"), 9),
        (
            "high-byte",
            TV_ARROW,
            false,
            false,
            Some(c"@f\x80"),
            i32::from(0x80u8 as c_char) - 48,
        ),
    ] {
        let mut obj = object(tval, 1, throwing);
        obj.note = note.map_or(0, |note| quark_add(&mut quarks, note));
        player.opts.opt[OPT_ROGUE_LIKE_COMMANDS as usize] = rogue;
        let actual = preferred_quiver_slot(&player, &quarks, &obj);
        println!("pack-quiver {case} {actual}");
        assert_eq!(actual, expected, "{case}");
    }
}
