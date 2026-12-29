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
use angband::list::tvals::{TV_ARROW, TV_ROD, TV_SOFT_ARMOR, TV_SWORD, TV_WAND};
use angband::obj::gear::{equipped_item_by_slot_name, inven_carry};
use angband::obj::knowledge::object_set_base_known;
use angband::obj::make::object_prep;
use angband::obj::types::{ArtifactId, DetachedObject, Object, EL_INFO_HATES, EL_INFO_IGNORE};
use angband::rules::project::obj::inven_damage;
use angband::types::misc::{Aspect, ObjectId};
use angband_headless::stock_birth::{create_stock_character, StockBirth, StockCharacter};

struct TestLog;
impl Log for TestLog {}

fn add_to_pack(character: &mut StockCharacter, tval: i32) -> ObjectId {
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
    real.number = if [TV_WAND, TV_ROD, TV_ARROW].contains(&tval) {
        5
    } else {
        1
    };
    real.pval = 12;
    real.timeout = 45;
    real.to_h = 7;
    real.to_d = 6;
    real.to_a = 5;
    let mut known = Object::default();
    object_set_base_known(
        &character.data,
        character.player.obj_k.as_deref().unwrap(),
        &real,
        &mut known,
    );
    known.to_h = 2;
    known.to_d = 3;
    known.to_a = 4;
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

#[test]
fn inventory_elemental_damage_matches_pinned_c_gear_notices_and_rng() {
    let user = std::env::temp_dir().join(format!(
        "angband-inventory-elemental-damage-{}-{}",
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
    let tvals = [
        TV_WAND,
        TV_ROD,
        TV_SWORD,
        TV_SOFT_ARMOR,
        TV_SWORD,
        TV_ROD,
        TV_WAND,
        TV_ARROW,
    ];
    let mut rows =
        include_str!("../../../parity/tests/fixtures/inventory-elemental-damage.tsv").lines();
    assert_eq!(
        rows.next(),
        Some("mode\tchance\tdestroyed\tupdate\tredraw\tnotice\tweight\tnext_rng\tobject\tmessages")
    );
    for (mode, &tval) in tvals.iter().enumerate() {
        let chances = [-1, 0, 300, 3000, 8900]
            .into_iter()
            .chain((mode == 0 || mode == 7).then_some(10_000));
        for chance in chances {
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
            let acid = ELEM_ACID as usize;
            for obj in character.player.gear_slots.iter_mut().flatten() {
                obj.el_info[acid].flags = 0;
            }
            let target = if mode == 4 {
                equipped_item_by_slot_name(
                    &character.data.bodies.slots,
                    &character.player,
                    c"weapon",
                )
                .unwrap()
            } else {
                add_to_pack(&mut character, tval)
            };
            let player = &mut character.player;
            let (obj, _) = player.gear_object_and_known_mut(target).unwrap();
            obj.el_info[acid].flags =
                (EL_INFO_HATES | if mode == 6 { EL_INFO_IGNORE } else { 0 }) as u8;
            if mode == 5 {
                obj.artifact = Some(ArtifactId(1));
            }
            let learned = player.obj_k.as_deref_mut().unwrap();
            learned.to_h = 1;
            learned.to_d = 0;
            learned.to_a = 1;
            messages_init(&mut character.messages);
            player.upkeep.update = 0;
            player.upkeep.redraw = 0;
            player.upkeep.notice = 0;
            character.rng.state_i = 0;
            rand_state_init(&mut character.rng, 0x2712 + 17 * mode as u32);
            character.rng.rand_quick = false;
            let destroyed = inven_damage(
                &paths,
                &mut character.data,
                &mut character.rng,
                &mut character.messages,
                &mut character.commands,
                &mut character.events,
                &mut character.state,
                &mut TestLog,
                Some(player),
                ELEM_ACID,
                chance,
            );
            let mut actual = format!(
                "{mode}\t{chance}\t{destroyed}\t{}\t{}\t{}\t{}\t{}\t",
                player.upkeep.update,
                player.upkeep.redraw,
                player.upkeep.notice,
                player.upkeep.total_weight,
                character.rng.randint0(100_000),
            );
            if let Some((item, known)) = player.gear_object_and_known_mut(target) {
                let known = known.unwrap();
                write!(
                    actual,
                    "{},{},{},{},{},{},{},{},{}",
                    item.number,
                    item.pval,
                    item.timeout,
                    item.to_h,
                    item.to_d,
                    item.to_a,
                    known.to_h,
                    known.to_d,
                    known.to_a
                )
                .unwrap();
            } else {
                actual.push('-');
            }
            let count = messages_num(&character.messages);
            write!(actual, "\t{count}").unwrap();
            for age in 0..count {
                write!(
                    actual,
                    "\t{}:{}:{}",
                    message_type(&character.messages, age),
                    message_count(&character.messages, age),
                    message_str(&character.messages, age).to_str().unwrap()
                )
                .unwrap();
            }
            assert_eq!(rows.next(), Some(actual.as_str()));
        }
    }
    assert_eq!(rows.next(), None);
    std::fs::remove_dir_all(user).unwrap();
}
