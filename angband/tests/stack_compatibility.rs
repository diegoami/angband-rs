//! Synthetic stack comparisons shared with the pinned C fixture.

use angband::list::tvals::{
    TV_ARROW, TV_CHEST, TV_LIGHT, TV_MAX, TV_POTION, TV_ROD, TV_SWORD, TV_WAND,
};
use angband::obj::pile::{
    object_mergeable, object_similar, object_stackable, OSTACK_LIST, OSTACK_QUIVER, OSTACK_STORE,
};
use angband::obj::types::{
    ArtifactId, CurseData, EgoItemId, Object, ObjectBase, ObjectBaseId, ObjectKind, EL_INFO_HATES,
    EL_INFO_IGNORE, EL_INFO_RANDOM,
};
use angband::player::types::{EquipSlot, EquipSlotId, Player, PlayerBody};
use angband::types::misc::{ObjectId, ObjectKindId};
use angband::types::state::GameData;

fn check(case: &str, observed: bool, expected: bool) {
    println!("stack-compatibility {case} {}", u8::from(observed));
    assert_eq!(observed, expected, "{case}");
}

fn object(tval: i32, number: u8) -> Object {
    Object {
        kind: Some(ObjectKindId(tval as u32)),
        tval: tval as u8,
        number,
        oidx: 1,
        ..Object::default()
    }
}

fn game_data() -> GameData {
    let mut data = GameData::default();
    data.object_bases.push(ObjectBase {
        max_stack: 12,
        ..ObjectBase::default()
    });
    data.object_kinds.records = (0..TV_MAX)
        .map(|tval| ObjectKind {
            base: Some(ObjectBaseId(0)),
            kidx: tval as u32,
            tval,
            ..ObjectKind::default()
        })
        .collect();
    data.curses.records.resize_with(2, Default::default);
    data.constants.quiver_slot_size = 8;
    data.constants.thrown_quiver_mult = 3;
    data
}

#[test]
fn similarity_checks_real_equipment_identity_and_shared_properties() {
    let mut data = game_data();
    data.bodies.slots = vec![
        EquipSlot::default(),
        EquipSlot {
            obj: Some(ObjectId(1)),
            ..EquipSlot::default()
        },
    ];
    let player = Player {
        body: PlayerBody {
            count: 2,
            slots: Some(EquipSlotId(0)),
            ..PlayerBody::default()
        },
        gear_slots: vec![None, Some(object(TV_POTION, 1))],
        ..Player::default()
    };
    let first = object(TV_POTION, 1);
    let mut second = object(TV_POTION, 1);
    let equipped = player.gear_object(ObjectId(1)).unwrap();
    let similar = |first: &Object, second: &Object| {
        object_similar(&data, &player, first, None, second, None, 0)
    };
    check("self", similar(&first, &first), false);
    check("equipped-first", similar(equipped, &second), false);
    check("equipped-second", similar(&first, equipped), false);
    check("detached-with-same-index", similar(&first, &second), true);

    second.mimicking_m_idx = 1;
    check("mimic", similar(&first, &second), false);
    second.mimicking_m_idx = 0;
    let other_kind = object(TV_WAND, 1);
    check("different-kind", similar(&first, &other_kind), false);
    check(
        "unknown-list-kind",
        object_similar(
            &data,
            &player,
            &first,
            Some(&first),
            &second,
            Some(&other_kind),
            OSTACK_LIST,
        ),
        false,
    );
    assert!(!object_similar(
        &data,
        &player,
        &first,
        Some(&first),
        &second,
        None,
        OSTACK_LIST,
    ));

    second.flags[0] = 1;
    check("different-flags", similar(&first, &second), false);
    second.flags[0] = 0;
    second.el_info[0].flags = EL_INFO_RANDOM as u8;
    check("random-element-flag", similar(&first, &second), true);
    second.el_info[0].flags = EL_INFO_HATES as u8;
    check("element-hates-flag", similar(&first, &second), false);
    second.el_info[0].flags = EL_INFO_IGNORE as u8;
    check("element-ignore-flag", similar(&first, &second), false);
    second.el_info[0].flags = 0;
    second.el_info[0].res_level = 1;
    check("element-resistance", similar(&first, &second), false);
    second.el_info[0].res_level = 0;
    second.artifact = Some(ArtifactId(1));
    check("artifact", similar(&first, &second), false);

    let chest1 = object(TV_CHEST, 1);
    let chest2 = object(TV_CHEST, 1);
    check("chests", similar(&chest1, &chest2), false);
    let rod1 = object(TV_ROD, 1);
    let mut rod2 = object(TV_ROD, 1);
    rod2.timeout = 20;
    check("charging-rods", similar(&rod1, &rod2), true);
}

#[test]
fn stackability_accounts_for_charges_and_inscriptions() {
    let data = game_data();
    let player = Player::default();
    let mut first = object(TV_WAND, 1);
    let mut second = object(TV_WAND, 1);
    first.pval = i16::MAX - 1;
    second.pval = 1;
    first.note = 7;
    second.note = 9;
    check(
        "charges-at-limit",
        object_similar(&data, &player, &first, None, &second, None, 0),
        true,
    );
    check(
        "different-inscriptions",
        object_stackable(&data, &player, &first, None, &second, None, 0),
        false,
    );
    second.note = first.note;
    check(
        "same-inscription",
        object_stackable(&data, &player, &first, None, &second, None, 0),
        true,
    );
    second.note = 0;
    check(
        "one-uninscribed",
        object_stackable(&data, &player, &first, None, &second, None, 0),
        true,
    );
    second.pval = 2;
    check(
        "charges-over-limit",
        object_stackable(&data, &player, &first, None, &second, None, 0),
        false,
    );
}

#[test]
fn wearable_similarity_tracks_knowledge_fuel_and_curses() {
    let data = game_data();
    let player = Player::default();
    let mut first = object(TV_SWORD, 1);
    let mut second = object(TV_SWORD, 1);
    first.to_h = 3;
    second.to_h = 3;
    let mut known_first = object(TV_SWORD, 1);
    known_first.to_h = 3;
    let mut known_second = object(TV_SWORD, 1);
    check(
        "mixed-knowledge-list",
        object_similar(
            &data,
            &player,
            &first,
            Some(&known_first),
            &second,
            Some(&known_second),
            OSTACK_LIST,
        ),
        false,
    );
    check(
        "mixed-knowledge-pack",
        object_similar(
            &data,
            &player,
            &first,
            Some(&known_first),
            &second,
            Some(&known_second),
            0,
        ),
        true,
    );
    known_second.to_h = 3;
    check(
        "full-knowledge-list",
        object_similar(
            &data,
            &player,
            &first,
            Some(&known_first),
            &second,
            Some(&known_second),
            OSTACK_LIST,
        ),
        true,
    );

    let similar = |first: &Object, second: &Object| {
        object_similar(&data, &player, first, None, second, None, 0)
    };
    second.ds = 2;
    check("different-dice", similar(&first, &second), false);
    second.ds = 0;
    second.to_a = 1;
    check("different-bonuses", similar(&first, &second), false);
    second.to_a = 0;
    second.modifiers[0] = 1;
    check("different-modifiers", similar(&first, &second), false);
    second.modifiers[0] = 0;
    second.ego = Some(EgoItemId(1));
    check("different-egos", similar(&first, &second), false);
    second.ego = None;

    first.curses = vec![
        CurseData::default(),
        CurseData {
            power: 2,
            timeout: 1,
        },
    ];
    second.curses = vec![
        CurseData::default(),
        CurseData {
            power: 3,
            timeout: 2,
        },
    ];
    check("different-curse-power", similar(&first, &second), false);
    second.curses[1].power = 2;
    check("different-curse-timeout", similar(&first, &second), true);
    first.timeout = 2;
    second.timeout = 2;
    check("recharging-wearable", similar(&first, &second), false);

    let mut first = object(TV_LIGHT, 1);
    let mut second = object(TV_LIGHT, 1);
    first.timeout = 10;
    second.timeout = 11;
    check("different-light-fuel", similar(&first, &second), false);
    second.timeout = 10;
    check("same-light-fuel", similar(&first, &second), true);
}

#[test]
fn merging_uses_base_limits_and_quiver_capacity_outside_stores() {
    let data = game_data();
    let player = Player::default();
    let mergeable = |first: &Object, second: &Object, mode| {
        object_mergeable(&data, &player, first, None, second, None, mode)
    };
    let mut first = object(TV_ARROW, 5);
    let mut second = object(TV_ARROW, 7);
    check("base-at-limit", mergeable(&first, &second, 0), true);
    second.number = 8;
    check("base-over-limit", mergeable(&first, &second, 0), false);
    check(
        "store-skips-base",
        mergeable(&first, &second, OSTACK_STORE),
        true,
    );
    check(
        "store-skips-quiver",
        mergeable(&first, &second, OSTACK_STORE | OSTACK_QUIVER),
        true,
    );
    second.number = 3;
    check(
        "quiver-ammo-at-limit",
        mergeable(&first, &second, OSTACK_QUIVER),
        true,
    );
    second.number = 4;
    check(
        "quiver-ammo-over-limit",
        mergeable(&first, &second, OSTACK_QUIVER),
        false,
    );
    first.number = 250;
    second.number = 10;
    check("wide-stack-total", mergeable(&first, &second, 0), false);

    let first = object(TV_SWORD, 1);
    let mut second = object(TV_SWORD, 1);
    check(
        "quiver-thrown-at-limit",
        mergeable(&first, &second, OSTACK_QUIVER),
        true,
    );
    second.number = 2;
    check(
        "quiver-thrown-over-limit",
        mergeable(&first, &second, OSTACK_QUIVER),
        false,
    );
}
