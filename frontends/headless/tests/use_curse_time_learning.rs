use std::ffi::CString;
use std::fmt::Write;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use angband::base::bitflag::{flag_off, flag_on, flag_union};
use angband::base::rand::rand_state_init;
use angband::base::util::Log;
use angband::game::message::{
    message_count, message_str, message_type, messages_init, messages_num,
};
use angband::game::paths::Paths;
use angband::list::object_flags::{OF_AGGRAVATE, OF_IMPAIR_HP, OF_IMPAIR_MANA, OF_REGEN};
use angband::obj::curse::{append_object_curse, lookup_curse};
use angband::obj::gear::equipped_item_by_slot_name;
use angband::obj::knowledge::{equip_learn_after_time, object_learn_on_use, player_learn_curse};
use angband::obj::properties::create_obj_flag_mask;
use angband::obj::types::{ObjectLocation, OFID_TIMED, OFT_MAX, OF_SIZE};
use angband::player::calcs::PlayerDisplay;
use angband::player::types::PlayerShapeId;
use angband::types::misc::{ObjectContainer, ObjectRef};
use angband_headless::stock_birth::{create_stock_character, StockBirth};

struct TestLog;
impl Log for TestLog {}

fn hex(flags: &[u8]) -> String {
    flags.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[test]
fn use_curse_and_time_learning_match_the_pinned_c() {
    let user = std::env::temp_dir().join(format!(
        "angband-use-curse-time-learning-{}-{}",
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
    let mut rows =
        include_str!("../../../parity/tests/fixtures/use-curse-time-learning.tsv").lines();
    assert!(rows.next().unwrap().starts_with("mode\tlearned_flags"));
    for mode in (0..8).chain(10..13).chain(20..26) {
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
        let pack = if mode >= 20 { mode % 2 } else { 0 };
        let used = player.upkeep.inven[pack].unwrap();
        let vulnerability = lookup_curse(data, Some(c"vulnerability"));
        let mana = lookup_curse(data, Some(c"impair mana recovery"));
        assert!(vulnerability > 0 && mana > 0);
        let learned = player.obj_k.as_mut().unwrap();
        learned.curses[vulnerability as usize].power = 0;
        learned.curses[mana as usize].power = 0;
        for flag in [OF_AGGRAVATE, OF_IMPAIR_HP, OF_IMPAIR_MANA, OF_REGEN] {
            flag_off(&mut learned.flags, OF_SIZE, flag);
        }

        if [1, 4, 7].contains(&mode) {
            let (item, _) = player.gear_object_and_known_mut(weapon).unwrap();
            flag_on(&mut item.flags, OF_SIZE, OF_AGGRAVATE);
            flag_on(&mut item.flags, OF_SIZE, OF_IMPAIR_HP);
        }
        let curses: &[(i32, i32)] = match mode {
            2 | 3 => &[(vulnerability, 15), (mana, 11)],
            10 | 11 => &[(vulnerability, 15)],
            _ => &[],
        };
        for &(curse, power) in curses {
            let (item, _) = player.gear_object_and_known_mut(weapon).unwrap();
            append_object_curse(data, &mut character.rng, Some(item), curse, power);
        }
        if mode == 4 {
            let mut timed = [0; OF_SIZE];
            create_obj_flag_mask(data, &mut timed, true, &[OFID_TIMED as i32, OFT_MAX as i32]);
            flag_union(&mut player.obj_k.as_mut().unwrap().flags, &timed, OF_SIZE);
        }
        if mode == 5 {
            let index = data
                .shapes
                .records
                .iter()
                .position(|shape| shape.name.as_deref() == Some(c"werewolf"))
                .unwrap();
            player.shape = Some(PlayerShapeId(index as i32));
        }
        if mode == 6 {
            let (item, _) = player.gear_object_and_known_mut(used).unwrap();
            flag_on(&mut item.flags, OF_SIZE, OF_AGGRAVATE);
        }
        if mode == 7 {
            let learned = player.obj_k.as_mut().unwrap();
            flag_on(&mut learned.flags, OF_SIZE, OF_AGGRAVATE);
        }
        let kind = player.gear_object(used).unwrap().kind.unwrap().0 as usize;
        if mode >= 20 {
            let record = &mut data.object_kinds.records[kind];
            record.aware = mode >= 24;
            record.level = match mode {
                20 | 21 => 0,
                22 | 23 => 40,
                _ => 12,
            };
            let (_, known) = player.gear_object_and_known_mut(used).unwrap();
            known.unwrap().effect = None;
            if mode >= 24 {
                player.lev = 5;
            }
        }
        player.upkeep.playing = mode != 3;
        player.upkeep.redraw = 0;
        player.upkeep.update = 0;
        player.upkeep.notice = 0;
        messages_init(&mut character.messages);
        character.rng.state_i = 0;
        rand_state_init(&mut character.rng, 0x6712);
        character.rng.rand_quick = false;

        if mode < 10 {
            equip_learn_after_time(
                data,
                &mut character.state,
                &mut character.messages,
                &mut character.events,
                player,
            );
        } else if mode < 20 {
            for _ in 0..if mode == 11 { 2 } else { 1 } {
                player_learn_curse(
                    data,
                    &mut character.state,
                    &mut character.messages,
                    &mut character.events,
                    player,
                    vulnerability as usize,
                );
            }
        } else {
            let map_is_visible = || true;
            object_learn_on_use(
                data,
                &mut character.state,
                &mut character.rng,
                &mut character.messages,
                &mut character.events,
                &mut character.commands,
                &PlayerDisplay {
                    character_generated: true,
                    map_is_visible: &map_is_visible,
                },
                player,
                ObjectLocation::Listed(ObjectRef {
                    container: ObjectContainer::Gear,
                    id: used,
                }),
            );
        }

        let known = |id| {
            let known = player.gear_object(id).unwrap().known.unwrap();
            player.known_gear_slots[usize::from(known.0)]
                .as_ref()
                .unwrap()
        };
        let power = |curses: &[angband::obj::types::CurseData], index: i32| {
            curses.get(index as usize).map_or(0, |curse| curse.power)
        };
        let learned = player.obj_k.as_ref().unwrap();
        let count = messages_num(&character.messages);
        let mut actual = format!(
            "{mode}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{count}",
            hex(&learned.flags),
            hex(&known(weapon).flags),
            hex(&known(used).flags),
            power(&learned.curses, vulnerability),
            power(&learned.curses, mana),
            power(&known(weapon).curses, vulnerability),
            power(&known(weapon).curses, mana),
            player.exp,
            player.lev,
            u8::from(data.object_kinds.records[kind].aware),
            u8::from(known(used).effect.is_some()),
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
        assert_eq!(Some(actual.as_str()), rows.next(), "mode {mode}");
    }
    assert_eq!(rows.next(), None);
    std::fs::remove_dir_all(user).unwrap();
}
