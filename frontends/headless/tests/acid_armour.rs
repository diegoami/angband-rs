use std::ffi::CString;
use std::fmt::Write as _;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use angband::base::rand::rand_state_init;
use angband::base::util::Log;
use angband::game::message::{
    message_count, message_str, message_type, messages_init, messages_num,
};
use angband::game::paths::Paths;
use angband::list::elements::ELEM_ACID;
use angband::list::tvals::{TV_CLOAK, TV_SOFT_ARMOR};
use angband::obj::gear::{equipped_item_by_slot_name, inven_carry, minus_ac, slot_by_name};
use angband::obj::make::object_prep;
use angband::obj::types::{DetachedObject, Object, EL_INFO_IGNORE};
use angband::types::misc::{Aspect, ObjectId};
use angband_headless::stock_birth::{create_stock_character, StockBirth, StockCharacter};

struct TestLog;
impl Log for TestLog {}

fn add_equipment(character: &mut StockCharacter, tval: i32) -> ObjectId {
    let kind = character
        .data
        .object_kinds
        .records
        .iter()
        .skip(1)
        .find(|kind| kind.tval == tval && kind.name.is_some())
        .unwrap();
    let mut real = Object::default();
    object_prep(
        &character.data,
        &mut character.rng,
        &mut real,
        kind,
        0,
        Aspect::MINIMISE,
    );
    let known = Object {
        kind: real.kind,
        ..Object::default()
    };
    inven_carry(
        &mut character.data,
        &mut character.state,
        &mut character.messages,
        &mut character.events,
        &mut character.player,
        &mut Some(DetachedObject {
            real,
            known: Some(known),
        }),
        false,
        false,
    )
    .unwrap()
}

fn configure_armour(character: &mut StockCharacter, id: ObjectId, ac: i16, ignores_acid: bool) {
    let (item, known) = character.player.gear_object_and_known_mut(id).unwrap();
    item.ac = ac;
    item.to_a = -2;
    item.el_info[ELEM_ACID as usize].flags = if ignores_acid {
        EL_INFO_IGNORE as u8
    } else {
        0
    };
    known.unwrap().to_a = 5;
    let kind = &mut character.data.object_kinds.records[item.kind.unwrap().0 as usize];
    kind.aware = true;
    kind.everseen = false;
}

#[test]
fn acid_armour_matches_pinned_c_selection_damage_and_rng() {
    let user = std::env::temp_dir().join(format!(
        "angband-acid-armour-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos(),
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
    let body = equipped_item_by_slot_name(&character.data.bodies.slots, &character.player, c"body")
        .unwrap_or_else(|| add_equipment(&mut character, TV_SOFT_ARMOR));
    let cloak = add_equipment(&mut character, TV_CLOAK);
    let gear = character.player.gear;
    let slot_start = character.player.body.slots.unwrap().0;
    let body_slot = slot_start
        + slot_by_name(&character.data.bodies.slots, &character.player, c"body") as usize;
    let cloak_slot = slot_start
        + slot_by_name(&character.data.bodies.slots, &character.player, c"back") as usize;
    let mut rows = include_str!("../../../parity/tests/fixtures/acid-armour.tsv").lines();
    assert_eq!(rows.next(), Some("mode\tseed\thit\tbody\tknown_body\tseen_body\tcloak\tknown_cloak\tseen_cloak\tupdate\tredraw\tnext_rng\tmessages"));

    for mode in 0..8 {
        for seed in 0..24 {
            configure_armour(
                &mut character,
                body,
                if mode == 4 { 2 } else { 5 },
                mode == 3,
            );
            configure_armour(&mut character, cloak, 4, mode == 6);
            let player = &mut character.player;
            player.gear = if mode == 0 { None } else { gear };
            character.data.bodies.slots[body_slot].obj = (!matches!(mode, 1 | 7)).then_some(body);
            character.data.bodies.slots[cloak_slot].obj = matches!(mode, 6 | 7).then_some(cloak);
            player.obj_k.as_deref_mut().unwrap().to_a = i16::from(mode != 5);
            player.upkeep.update = 0x200;
            player.upkeep.redraw = 0x20;
            messages_init(&mut character.messages);
            character.rng.state_i = 0;
            rand_state_init(&mut character.rng, 1234 + seed);
            character.rng.rand_quick = false;
            let hit = minus_ac(
                &mut character.data,
                &mut character.rng,
                &mut character.messages,
                &mut character.events,
                &mut character.state,
                Some(player),
            );
            let mut actual = format!("{mode}\t{seed}\t{}", u8::from(hit));
            for id in [body, cloak] {
                let (item, known) = player.gear_object_and_known_mut(id).unwrap();
                let kind = &character.data.object_kinds.records[item.kind.unwrap().0 as usize];
                write!(
                    actual,
                    "\t{}\t{}\t{}",
                    item.to_a,
                    known.unwrap().to_a,
                    u8::from(kind.everseen)
                )
                .unwrap();
            }
            let count = messages_num(&character.messages);
            write!(
                actual,
                "\t{}\t{}\t{}\t{count}",
                player.upkeep.update,
                player.upkeep.redraw,
                character.rng.randint0(100_000),
            )
            .unwrap();
            for age in 0..count {
                write!(
                    actual,
                    "\t{}:{}:{}",
                    message_type(&character.messages, age),
                    message_count(&character.messages, age),
                    message_str(&character.messages, age).to_str().unwrap(),
                )
                .unwrap();
            }
            assert_eq!(rows.next(), Some(actual.as_str()));
        }
    }
    assert_eq!(rows.next(), None);
    std::fs::remove_dir_all(user).unwrap();
}
