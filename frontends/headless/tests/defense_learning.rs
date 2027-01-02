use std::ffi::CString;
use std::fmt::Write;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use angband::base::rand::rand_state_init;
use angband::base::util::Log;
use angband::cave::cave_new;
use angband::game::message::{
    message_count, message_str, message_type, messages_init, messages_num,
};
use angband::game::paths::Paths;
use angband::mon::attack::check_hit;
use angband::obj::curse::{append_object_curse, lookup_curse};
use angband::obj::gear::equipped_item_by_slot_name;
use angband::player::types::PlayerShapeId;
use angband::types::state::{GameState, Stores};
use angband_headless::stock_birth::{create_stock_character, StockBirth};

struct TestLog;
impl Log for TestLog {}

#[test]
fn monster_hit_checks_teach_equipment_knowledge_like_the_pinned_c() {
    let user = std::env::temp_dir().join(format!(
        "angband-defense-learning-{}-{}",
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
    let mut rows = include_str!("../../../parity/tests/fixtures/defense-learning.tsv").lines();
    assert_eq!(rows.next(), Some("mode\thit_score\tarmor\thit\tlearned_armor\tweapon_known_armor\tbody_known_armor\tvulnerability\tenveloping\tupdate\tredraw\tnotice\tnext_rng\tmessages"));
    for mode in 0..10 {
        for (score, armor) in [(0, 0), (12, 72), (80, 5), (230, 101)] {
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
            let data = &mut character.data;
            let player = &mut character.player;
            let weapon = equipped_item_by_slot_name(&data.bodies.slots, player, c"weapon").unwrap();
            let body = equipped_item_by_slot_name(&data.bodies.slots, player, c"body");
            let vulnerability = lookup_curse(data, Some(c"vulnerability"));
            let enveloping = lookup_curse(data, Some(c"enveloping"));
            assert!(vulnerability > 0 && enveloping > 0);
            for obj in player
                .gear_slots
                .iter_mut()
                .chain(&mut player.known_gear_slots)
                .flatten()
            {
                obj.to_a = 0;
            }
            let learned = player.obj_k.as_mut().unwrap();
            learned.to_a = i16::from(mode == 1);
            learned.curses[vulnerability as usize].power = 0;
            learned.curses[enveloping as usize].power = 0;

            let (item, _) = player.gear_object_and_known_mut(weapon).unwrap();
            match mode {
                2 => item.to_a = 8,
                3 => item.to_a = -7,
                4 | 5 => {
                    append_object_curse(data, &mut character.rng, Some(item), vulnerability, 15);
                    if mode == 5 {
                        append_object_curse(data, &mut character.rng, Some(item), enveloping, 11);
                    }
                }
                6 | 7 => {
                    let name = if mode == 6 { c"bat" } else { c"normal" };
                    let index = data
                        .shapes
                        .records
                        .iter()
                        .position(|shape| shape.name.as_deref() == Some(name))
                        .unwrap();
                    player.shape = Some(PlayerShapeId(index as i32));
                }
                8 => {
                    let irritation = lookup_curse(data, Some(c"irritation"));
                    append_object_curse(data, &mut character.rng, Some(item), irritation, 12);
                }
                9 => {
                    let pack = player.upkeep.inven[0].unwrap();
                    player.gear_object_and_known_mut(pack).unwrap().0.to_a = 6;
                }
                _ => {}
            }
            player.state.ac = armor;
            player.state.to_a = mode - 4;
            player.upkeep.redraw = 0;
            player.upkeep.update = 0;
            player.upkeep.notice = 0;
            messages_init(&mut character.messages);
            character.rng.state_i = 0;
            rand_state_init(&mut character.rng, 0x6712);
            character.rng.rand_quick = false;
            // There is no live dungeon during stock birth.
            let mut chunks = GameState::default();
            let empty = cave_new(data, &mut chunks, 1, 1).unwrap();
            let hit = check_hit(
                data,
                chunks.chunk(empty).unwrap(),
                &mut Stores,
                &mut character.rng,
                &mut character.messages,
                &mut character.events,
                &mut character.state,
                Some(player),
                score,
            );
            let known_armor = |id| {
                player
                    .gear_object(id)
                    .and_then(|item| item.known)
                    .and_then(|id| player.known_gear_slots.get(id.0 as usize))
                    .and_then(Option::as_ref)
                    .map_or(0, |item| item.to_a)
            };
            let learned = player.obj_k.as_ref().unwrap();
            let count = messages_num(&character.messages);
            let mut actual = format!(
                "{mode}\t{score}\t{armor}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{count}",
                u8::from(hit),
                learned.to_a,
                known_armor(weapon),
                body.map_or(0, known_armor),
                learned.curses[vulnerability as usize].power,
                learned.curses[enveloping as usize].power,
                player.upkeep.update,
                player.upkeep.redraw,
                player.upkeep.notice,
                character.rng.randint0(100_000)
            );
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
            assert_eq!(
                Some(actual.as_str()),
                rows.next(),
                "mode {mode}, score {score}, armor {armor}"
            );
        }
    }
    assert_eq!(rows.next(), None);
    std::fs::remove_dir_all(user).unwrap();
}
