use angband::data::body::BodyTable;
use angband::list::equip_slots::{EQUIP_BOW, EQUIP_LIGHT, EQUIP_RING, EQUIP_WEAPON};
use angband::obj::gear::{
    equipped_item_by_slot_name, gear_last_item, object_is_carried, object_is_equipped,
    object_is_in_quiver, object_slot, slot_by_name, slot_object, slot_type_is,
};
use angband::obj::types::Object;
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
    let slots = [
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
