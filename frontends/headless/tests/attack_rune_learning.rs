use std::ffi::{CStr, CString};
use std::fmt::Write;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use angband::base::rand::rand_state_init;
use angband::base::util::Log;
use angband::game::message::{
    message_count, message_str, message_type, messages_init, messages_num,
};
use angband::game::paths::Paths;
use angband::list::tvals::{TV_ARROW, TV_BOW, TV_CLOAK, TV_HARD_ARMOR};
use angband::obj::curse::{append_object_curse, lookup_curse};
use angband::obj::gear::{equipped_item_by_slot_name, gear_insert_end, slot_by_name};
use angband::obj::knowledge::{
    equip_learn_on_melee_attack, equip_learn_on_ranged_attack, missile_learn_on_ranged_attack,
    object_set_base_known,
};
use angband::obj::make::object_prep;
use angband::obj::tval::tval_is_body_armor;
use angband::obj::types::{DetachedObject, Object, ObjectLocation, OBJ_NOTICE_ASSESSED};
use angband::obj::util::lookup_sval;
use angband::player::types::PlayerShapeId;
use angband::types::misc::{Aspect, ObjectContainer, ObjectId, ObjectRef};
use angband_headless::stock_birth::{create_stock_character, StockBirth, StockCharacter};

struct TestLog;
impl Log for TestLog {}

fn make_item(character: &mut StockCharacter, tval: i32, name: &CStr) -> DetachedObject {
    let kinds = &character.data.object_kinds.records;
    let sval = lookup_sval(kinds, tval, Some(name));
    let kind = kinds
        .iter()
        .find(|kind| kind.tval == tval && kind.sval == sval)
        .unwrap();
    let mut real = Object::default();
    object_prep(
        &character.data,
        &mut character.rng,
        &mut real,
        kind,
        0,
        Aspect::MAXIMISE,
    );
    let mut known = Object::default();
    object_set_base_known(
        &character.data,
        character.player.obj_k.as_deref().unwrap(),
        &real,
        &mut known,
    );
    known.notice |= OBJ_NOTICE_ASSESSED as u8;
    DetachedObject {
        real,
        known: Some(known),
    }
}

fn add_gear(
    character: &mut StockCharacter,
    tval: i32,
    name: &CStr,
    slot: Option<&CStr>,
) -> ObjectId {
    let mut item = Some(make_item(character, tval, name));
    let id = gear_insert_end(&mut character.player, &mut item).unwrap();
    if let Some(slot) = slot {
        let body = character.player.body.slots.unwrap().0;
        let slot = slot_by_name(&character.data.bodies.slots, &character.player, slot) as usize;
        character.data.bodies.slots[body + slot].obj = Some(id);
    }
    id
}

fn apply_setup(
    character: &mut StockCharacter,
    listed: [ObjectId; 5],
    detached: &mut DetachedObject,
    curse_indices: [i32; 3],
    setup: &str,
) {
    if setup == "-" {
        return;
    }
    for edit in setup.split(';') {
        let fields: Vec<_> = edit.split(':').collect();
        let [item, hit, damage, curses] = fields.as_slice() else {
            panic!("invalid setup {edit}");
        };
        let item = if *item == "detached" {
            &mut detached.real
        } else {
            let index = ["weapon", "bow", "body", "back", "ammo"]
                .iter()
                .position(|name| name == item)
                .unwrap();
            character
                .player
                .gear_object_and_known_mut(listed[index])
                .unwrap()
                .0
        };
        item.to_h = hit.parse().unwrap();
        item.to_d = damage.parse().unwrap();
        for curse in curses.bytes().filter(|&curse| curse != b'-') {
            let index = [b'e', b'i', b'a']
                .iter()
                .position(|&name| name == curse)
                .unwrap();
            assert!(append_object_curse(
                &character.data,
                &mut character.rng,
                Some(item),
                curse_indices[index],
                11 + index as i32,
            ));
        }
    }
}

fn known_fields(known: &Object, curse_indices: [i32; 3]) -> String {
    let [enveloping, irritation, air_swing] = curse_indices.map(|index| {
        known
            .curses
            .get(index as usize)
            .map_or(0, |curse| curse.power)
    });
    format!(
        "{},{},{enveloping},{irritation},{air_swing}",
        known.to_h, known.to_d
    )
}

fn listed_item(id: ObjectId) -> ObjectLocation<'static> {
    ObjectLocation::Listed(ObjectRef {
        container: ObjectContainer::Gear,
        id,
    })
}

#[test]
fn attacks_teach_combat_runes_in_pinned_c_order() {
    let user = std::env::temp_dir().join(format!(
        "angband-attack-rune-learning-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&user).unwrap();
    let paths = Paths {
        gamedata: CString::new(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../engine/angband/lib/gamedata")
                .as_os_str()
                .as_encoded_bytes(),
        )
        .unwrap(),
        user: CString::new(user.as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let mut rows = include_str!("../../../parity/tests/fixtures/attack-rune-learning.tsv").lines();
    assert_eq!(rows.next(), Some("case\tattack\tknown\tshape\tsetup\tlearned\tweapon\tbow\tbody\tback\tammo\tdetached\tupdate\tredraw\tnotice\tnext_rng\tmessages"));
    let mut cases = 0;
    for row in rows {
        let fields: Vec<_> = row.splitn(6, '\t').collect();
        let [case, attack, known, shape, setup, expected] = fields.as_slice() else {
            panic!("invalid row {row}");
        };
        let mut character = create_stock_character(
            &paths,
            StockBirth {
                seed: 17,
                race: 0,
                class: 0,
                name: Some(c"M6Fixture"),
            },
            &mut TestLog,
        )
        .unwrap();
        let kinds = &character.data.object_kinds.records;
        for item in character
            .player
            .gear_slots
            .iter_mut()
            .chain(&mut character.player.known_gear_slots)
            .flatten()
        {
            item.to_h = if tval_is_body_armor(Some(item)) {
                kinds[item.kind.unwrap().0 as usize].to_h.base as i16
            } else {
                0
            };
            item.to_d = 0;
        }
        let weapon =
            equipped_item_by_slot_name(&character.data.bodies.slots, &character.player, c"weapon")
                .unwrap();
        let bow = add_gear(&mut character, TV_BOW, c"Short Bow", Some(c"shooting"));
        let body = add_gear(&mut character, TV_HARD_ARMOR, c"Chain Mail", Some(c"body"));
        let back = add_gear(&mut character, TV_CLOAK, c"Cloak", Some(c"back"));
        let ammo = add_gear(&mut character, TV_ARROW, c"Arrow", None);
        let listed = [weapon, bow, body, back, ammo];
        let mut detached = Some(make_item(&mut character, TV_ARROW, c"Arrow"));
        let curse_indices = [c"enveloping", c"irritation", c"air swing"]
            .map(|name| lookup_curse(&character.data, Some(name)));
        assert!(curse_indices.into_iter().all(|index| index > 0));
        let learned = character.player.obj_k.as_mut().unwrap();
        learned.to_h = i16::from(known.contains('h'));
        learned.to_d = i16::from(known.contains('d'));
        learned.curses[curse_indices[0] as usize].power = i32::from(known.contains('e'));
        if *shape != "-" {
            let index = character
                .data
                .shapes
                .records
                .iter()
                .position(|entry| entry.name.as_ref().unwrap().to_bytes() == shape.as_bytes())
                .unwrap();
            character.player.shape = Some(PlayerShapeId(index as i32));
        }
        apply_setup(
            &mut character,
            listed,
            detached.as_mut().unwrap(),
            curse_indices,
            setup,
        );

        let StockCharacter {
            data,
            state,
            player,
            rng,
            messages,
            events,
            ..
        } = &mut character;
        player.upkeep.redraw = 0;
        player.upkeep.update = 0;
        player.upkeep.notice = 0;
        messages_init(messages);
        rng.state_i = 0;
        rand_state_init(rng, 0x6712);
        rng.rand_quick = false;
        match *attack {
            "listed" => missile_learn_on_ranged_attack(
                data,
                state,
                messages,
                events,
                player,
                listed_item(ammo),
            ),
            "launcher" => missile_learn_on_ranged_attack(
                data,
                state,
                messages,
                events,
                player,
                listed_item(bow),
            ),
            "detached" => missile_learn_on_ranged_attack(
                data,
                state,
                messages,
                events,
                player,
                ObjectLocation::Detached(&mut detached),
            ),
            "ranged" => equip_learn_on_ranged_attack(data, state, messages, events, player),
            "melee" => equip_learn_on_melee_attack(data, state, messages, events, player),
            _ => panic!("invalid attack {attack}"),
        }

        let mut observed = known_fields(player.obj_k.as_deref().unwrap(), curse_indices);
        for id in listed {
            let link = player.gear_object(id).unwrap().known.unwrap();
            let item = player.known_gear_slots[link.0 as usize].as_ref().unwrap();
            write!(observed, "\t{}", known_fields(item, curse_indices)).unwrap();
        }
        let detached_known = detached.as_ref().unwrap().known.as_ref().unwrap();
        let count = messages_num(messages);
        write!(
            observed,
            "\t{}\t{}\t{}\t{}\t{}\t{count}",
            known_fields(detached_known, curse_indices),
            player.upkeep.update,
            player.upkeep.redraw,
            player.upkeep.notice,
            rng.randint0(100_000)
        )
        .unwrap();
        for age in 0..count {
            write!(
                observed,
                "\t{}:{}:{}",
                message_type(messages, age),
                message_count(messages, age),
                message_str(messages, age).to_str().unwrap()
            )
            .unwrap();
        }
        assert_eq!(observed, *expected, "case {case}");
        cases += 1;
    }
    assert_eq!(cases, 20);
    std::fs::remove_dir_all(user).unwrap();
}
