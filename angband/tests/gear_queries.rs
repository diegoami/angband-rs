use angband::data::body::BodyTable;
use angband::list::equip_slots::{
    EQUIP_AMULET, EQUIP_BODY_ARMOR, EQUIP_BOOTS, EQUIP_BOW, EQUIP_CLOAK, EQUIP_GLOVES, EQUIP_HAT,
    EQUIP_LIGHT, EQUIP_RING, EQUIP_SHIELD, EQUIP_WEAPON,
};
use angband::list::tvals::{
    TV_AMULET, TV_ARROW, TV_BOOTS, TV_BOW, TV_CLOAK, TV_CROWN, TV_DIGGING, TV_DRAG_ARMOR,
    TV_GLOVES, TV_HAFTED, TV_HARD_ARMOR, TV_HELM, TV_LIGHT, TV_NULL, TV_POLEARM, TV_POTION,
    TV_RING, TV_SHIELD, TV_SOFT_ARMOR, TV_SWORD,
};
use angband::obj::gear::{
    equipped_item_by_slot_name, gear_last_item, gear_to_label, object_is_carried,
    object_is_equipped, object_is_in_quiver, object_slot, slot_by_name, slot_object, slot_type_is,
    wield_slot,
};
use angband::obj::types::Object;
use angband::player::calcs::equipped_item_slot;
use angband::player::types::{EquipSlot, EquipSlotId, Player, PlayerBody, PlayerBodyId};
use angband::types::misc::{AngbandConstants, ObjectContainer, ObjectId, ObjectRef};
use angband::types::state::GameData;
use std::ffi::CStr;

fn check(case: &str, observed: i32, expected: i32) {
    println!("gear-query {case} {observed}");
    assert_eq!(observed, expected, "{case}");
}

fn object_number(obj: Option<ObjectId>) -> i32 {
    obj.map_or(0, |id| i32::from(id.0))
}

fn slot(r#type: i32, name: &CStr, obj: Option<ObjectId>) -> EquipSlot {
    EquipSlot {
        r#type: r#type as u16,
        name: Some(name.to_owned()),
        obj,
        ..EquipSlot::default()
    }
}

#[test]
fn equipment_queries_use_body_relative_indices() {
    let mut slots = [
        slot(EQUIP_BOW, c"grip", Some(ObjectId(5))),
        slot(EQUIP_RING, c"wrist", None),
        slot(EQUIP_WEAPON, c"grip", Some(ObjectId(3))),
        slot(EQUIP_RING, c"Grip", Some(ObjectId(4))),
        slot(EQUIP_LIGHT, c"grip", Some(ObjectId(2))),
        slot(EQUIP_LIGHT, c"lantern", Some(ObjectId(5))),
    ];
    let player = Player {
        body: PlayerBody {
            count: 4,
            slots: Some(EquipSlotId(1)),
            ..PlayerBody::default()
        },
        ..Player::default()
    };
    let game_data = GameData {
        bodies: BodyTable {
            head: Some(PlayerBodyId(1)),
            bodies: vec![
                PlayerBody {
                    count: 1,
                    slots: Some(EquipSlotId(0)),
                    ..PlayerBody::default()
                },
                PlayerBody {
                    count: 1,
                    slots: Some(EquipSlotId(1)),
                    ..PlayerBody::default()
                },
            ],
            slots: vec![
                slot(EQUIP_WEAPON, c"untaken", None),
                slot(EQUIP_LIGHT, c"lamp", None),
            ],
        },
        ..GameData::default()
    };

    check(
        "named-first-match",
        slot_by_name(&slots, &player, c"grip"),
        1,
    );
    check(
        "named-exact-case",
        slot_by_name(&slots, &player, c"Grip"),
        2,
    );
    check(
        "live-slot-type",
        i32::from(slot_type_is(
            &game_data,
            &slots,
            Some(&player),
            1,
            EQUIP_WEAPON,
        )),
        1,
    );
    check(
        "live-slot-other-type",
        i32::from(slot_type_is(
            &game_data,
            &slots,
            Some(&player),
            1,
            EQUIP_LIGHT,
        )),
        0,
    );
    check(
        "default-slot-type",
        i32::from(slot_type_is(&game_data, &slots, None, 0, EQUIP_LIGHT)),
        1,
    );
    check(
        "default-slot-other-type",
        i32::from(slot_type_is(&game_data, &slots, None, 0, EQUIP_WEAPON)),
        0,
    );
    check(
        "slot-empty",
        object_number(slot_object(&slots, &player, 0)),
        0,
    );
    check(
        "slot-occupied",
        object_number(slot_object(&slots, &player, 3)),
        2,
    );
    check(
        "equipped-by-name",
        object_number(equipped_item_by_slot_name(&slots, &player, c"grip")),
        3,
    );
    check(
        "empty-by-name",
        object_number(equipped_item_by_slot_name(&slots, &player, c"wrist")),
        0,
    );
    check(
        "no-body-by-name",
        object_number(equipped_item_by_slot_name(
            &slots,
            &Player::default(),
            c"wrist",
        )),
        0,
    );
    check(
        "object-slot-worn",
        object_slot(&slots, &player.body, ObjectId(3)),
        1,
    );
    check(
        "object-slot-outside-body",
        object_slot(&slots, &player.body, ObjectId(5)),
        4,
    );
    check(
        "object-equipped",
        i32::from(object_is_equipped(&slots, &player.body, ObjectId(3))),
        1,
    );
    check(
        "object-unworn",
        i32::from(object_is_equipped(&slots, &player.body, ObjectId(5))),
        0,
    );

    assert_eq!(slot_object(&slots, &player, -1), None);
    assert_eq!(slot_object(&slots, &player, 4), None);
    assert!(!slot_type_is(&game_data, &slots, None, 1, EQUIP_LIGHT));
    assert!(!slot_type_is(
        &game_data,
        &slots,
        Some(&player),
        4,
        EQUIP_LIGHT
    ));

    for (case, item, expected) in [
        ("equipped-slot-missing", None, 4),
        ("equipped-slot-worn", Some(ObjectId(3)), 1),
        ("equipped-slot-outside-body", Some(ObjectId(5)), 4),
    ] {
        check(
            case,
            equipped_item_slot(&slots, &player.body, item),
            expected,
        );
    }
    check(
        "equipped-slot-empty-body",
        equipped_item_slot(&slots, &PlayerBody::default(), Some(ObjectId(3))),
        0,
    );
    slots[4].obj = Some(ObjectId(3));
    check(
        "equipped-slot-first-match",
        equipped_item_slot(&slots, &player.body, Some(ObjectId(3))),
        1,
    );
    let missing_layout = PlayerBody {
        count: player.body.count,
        ..PlayerBody::default()
    };
    assert_eq!(
        equipped_item_slot(&slots, &missing_layout, Some(ObjectId(3))),
        4
    );
}

#[test]
#[should_panic(expected = "the named equipment slot exists")]
fn an_unknown_slot_name_fails() {
    let slots = [slot(EQUIP_RING, c"wrist", None)];
    let player = Player {
        body: PlayerBody {
            count: 1,
            slots: Some(EquipSlotId(0)),
            ..PlayerBody::default()
        },
        ..Player::default()
    };
    slot_by_name(&slots, &player, c"missing");
}

#[test]
fn gear_and_quiver_queries_follow_their_respective_links() {
    let game_data = GameData {
        constants: AngbandConstants {
            quiver_size: 2,
            ..AngbandConstants::default()
        },
        ..GameData::default()
    };
    let mut player = Player {
        gear: Some(ObjectId(4)),
        gear_slots: vec![
            None,
            Some(Object {
                prev: Some(ObjectId(4)),
                ..Object::default()
            }),
            Some(Object::default()),
            None,
            Some(Object {
                next: Some(ObjectId(1)),
                ..Object::default()
            }),
        ],
        known_gear_slots: vec![None, Some(Object::default())],
        ..Player::default()
    };
    player.upkeep.quiver = vec![Some(ObjectId(1)), None, Some(ObjectId(4))];
    let carried = |container, id| {
        i32::from(object_is_carried(
            &player,
            ObjectRef {
                container,
                id: ObjectId(id),
            },
        ))
    };

    check("carried-head", carried(ObjectContainer::Gear, 4), 1);
    check("carried-tail", carried(ObjectContainer::Gear, 1), 1);
    check("carried-unlinked", carried(ObjectContainer::Gear, 2), 0);
    check(
        "carried-known-alias",
        carried(ObjectContainer::KnownGear, 1),
        0,
    );
    check("carried-floor-alias", carried(ObjectContainer::Chunk, 1), 0);
    check(
        "quivered",
        i32::from(object_is_in_quiver(&game_data, &player, ObjectId(1))),
        1,
    );
    check(
        "beyond-quiver-limit",
        i32::from(object_is_in_quiver(&game_data, &player, ObjectId(4))),
        0,
    );
    check("gear-tail", object_number(gear_last_item(&player)), 1);
    player.gear = None;
    check("empty-gear", object_number(gear_last_item(&player)), 0);
}

#[test]
fn shortcuts_prioritize_equipment_then_quiver_then_pack() {
    let mut slots = vec![EquipSlot::default(); 9];
    slots[0].obj = Some(ObjectId(2));
    slots[8].obj = Some(ObjectId(1));
    let game_data = GameData {
        bodies: BodyTable {
            slots,
            ..BodyTable::default()
        },
        constants: AngbandConstants {
            quiver_size: 3,
            pack_size: 23,
            ..AngbandConstants::default()
        },
        ..GameData::default()
    };
    let mut player = Player {
        body: PlayerBody {
            count: 8,
            slots: Some(EquipSlotId(1)),
            ..PlayerBody::default()
        },
        ..Player::default()
    };
    player.upkeep.quiver = vec![
        Some(ObjectId(1)),
        None,
        Some(ObjectId(2)),
        Some(ObjectId(4)),
    ];
    player.upkeep.inven = vec![None; 24];
    for (index, id) in [(2, 1), (1, 2), (22, 3), (7, 4), (23, 5)] {
        player.upkeep.inven[index] = Some(ObjectId(id));
    }

    for (label, id, expected) in [
        ("shortcut-equipment", 1, b'i'),
        ("shortcut-quiver", 2, b'2'),
        ("shortcut-pack-uppercase", 3, b'A'),
        ("shortcut-pack-past-quiver-limit", 4, b'i'),
        ("shortcut-past-pack-limit", 5, 0),
        ("shortcut-missing", 6, 0),
    ] {
        check(
            label,
            i32::from(gear_to_label(&game_data, &player, ObjectId(id))),
            i32::from(expected),
        );
    }
}

#[test]
fn wield_slot_uses_the_players_body_and_prefers_open_slots() {
    // The loaded default body has its own bow slot before the active body's slice.
    let mut game_data = GameData {
        bodies: BodyTable {
            head: Some(PlayerBodyId(0)),
            bodies: vec![PlayerBody {
                count: 1,
                slots: Some(EquipSlotId(0)),
                ..PlayerBody::default()
            }],
            slots: [
                EQUIP_BOW,
                EQUIP_RING,
                EQUIP_RING,
                EQUIP_LIGHT,
                EQUIP_RING,
                EQUIP_WEAPON,
                EQUIP_BOW,
                EQUIP_AMULET,
                EQUIP_CLOAK,
                EQUIP_SHIELD,
                EQUIP_GLOVES,
                EQUIP_BOOTS,
                EQUIP_BODY_ARMOR,
                EQUIP_HAT,
                EQUIP_RING,
            ]
            .into_iter()
            .map(|r#type| EquipSlot {
                r#type: r#type as u16,
                ..EquipSlot::default()
            })
            .collect(),
        },
        ..GameData::default()
    };
    let mut player = Player {
        body: PlayerBody {
            count: 12,
            slots: Some(EquipSlotId(2)),
            ..PlayerBody::default()
        },
        ..Player::default()
    };
    for (case, tval, expected) in [
        ("wield-first-open-ring", TV_RING, 0),
        ("wield-light", TV_LIGHT, 1),
        ("wield-digger", TV_DIGGING, 3),
        ("wield-hafted", TV_HAFTED, 3),
        ("wield-polearm", TV_POLEARM, 3),
        ("wield-sword", TV_SWORD, 3),
        ("wield-bow", TV_BOW, 4),
        ("wield-amulet", TV_AMULET, 5),
        ("wield-cloak", TV_CLOAK, 6),
        ("wield-shield", TV_SHIELD, 7),
        ("wield-gloves", TV_GLOVES, 8),
        ("wield-boots", TV_BOOTS, 9),
        ("wield-soft-armor", TV_SOFT_ARMOR, 10),
        ("wield-hard-armor", TV_HARD_ARMOR, 10),
        ("wield-dragon-armor", TV_DRAG_ARMOR, 10),
        ("wield-helm", TV_HELM, 11),
        ("wield-crown", TV_CROWN, 11),
        ("wield-ammo", TV_ARROW, -1),
        ("wield-potion", TV_POTION, -1),
        ("wield-typeless", TV_NULL, -1),
    ] {
        let obj = Object {
            tval: tval as u8,
            ..Object::default()
        };
        check(case, wield_slot(&game_data, &player, Some(&obj)), expected);
    }
    let ring = Object {
        tval: TV_RING as u8,
        ..Object::default()
    };
    game_data.bodies.slots[2].obj = Some(ObjectId(1));
    check(
        "wield-second-open-ring",
        wield_slot(&game_data, &player, Some(&ring)),
        2,
    );
    game_data.bodies.slots[4].obj = Some(ObjectId(2));
    check(
        "wield-full-rings",
        wield_slot(&game_data, &player, Some(&ring)),
        0,
    );

    player.body.slots = Some(EquipSlotId(3));
    player.body.count = 2;
    check(
        "wield-alternate-body",
        wield_slot(&game_data, &player, Some(&ring)),
        1,
    );
    let bow = Object {
        tval: TV_BOW as u8,
        ..Object::default()
    };
    check(
        "wield-no-compatible-slot",
        wield_slot(&game_data, &player, Some(&bow)),
        2,
    );
    check(
        "wield-empty-body",
        wield_slot(&game_data, &Player::default(), Some(&bow)),
        0,
    );
    assert_eq!(wield_slot(&game_data, &player, None), -1);
}
