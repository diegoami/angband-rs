//! Numeric starting-gear checks against the pinned C birth routine.

use std::ffi::CString;

use angband::base::bitflag::flag_has;
use angband::base::rand::{rand_div, rand_state_init};
use angband::data::gamedata::GameSeeds;
use angband::list::object_flags::{OF_DIG_1, OF_LIGHT_2, OF_THROWING};
use angband::list::options::{OPT_BIRTH_AI_LEARN, OPT_BIRTH_START_KIT};
use angband::list::tvals::{TV_FOOD, TV_LIGHT, TV_SWORD, TV_WAND};
use angband::obj::types::OF_SIZE;
use angband::player::birth::{player_generate, player_init, player_outfit};
use angband::player::types::{Player, StartItem, StartItemId};
use angband::types::state::{CommandQueue, EventBus, GameData, Paths, Rng};

mod common;
use common::{repository_root, TempDir};

#[test]
fn starting_gear_matches_the_pinned_outfit() {
    // The pinned C probe uses the same synthetic list with three option
    // configurations at seed 17. Snapshot columns follow the captures below.
    let cases = [
        (
            true,
            false,
            1_000,
            (408, 108, 2, 26, 927),
            &[
                [19, 1, 1, 5, 0, 0, 18, 3, 1, 1, 1],
                [9, 1, 1, 0, 0, 0, 18, 3, 1, 1, 1],
                [28, 1, 4, -1, 0, 0, 18, 2, 4, 1, 1],
                [23, 1, 1, -1, 7, 7, 18, 2, 1, 1, 1],
                [9, 1, 1, -1, 0, 0, 18, 2, 1, 1, 1],
                [19, 1, 2, -1, 0, 0, 18, 2, 2, 1, 1],
            ][..],
        ),
        (
            true,
            true,
            1,
            (0, 204, 2, 26, 927),
            &[
                [19, 1, 1, 5, 0, 0, 18, 3, 1, 1, 1],
                [9, 1, 1, 0, 0, 0, 18, 3, 1, 1, 1],
                [28, 1, 7, -1, 0, 0, 18, 2, 7, 1, 1],
                [19, 2, 2, -1, 0, 0, 18, 2, 2, 1, 1],
                [9, 1, 1, -1, 0, 0, 18, 2, 1, 1, 1],
                [19, 1, 2, -1, 0, 0, 18, 2, 2, 1, 1],
            ][..],
        ),
        (
            false,
            true,
            1_000,
            (446, 76, 1, 26, 927),
            &[
                [19, 1, 1, 5, 0, 0, 18, 3, 1, 1, 1],
                [28, 1, 2, -1, 0, 0, 18, 2, 2, 1, 1],
                [19, 2, 1, -1, 0, 0, 18, 2, 1, 1, 1],
            ][..],
        ),
    ];
    let data_dir = repository_root().join("engine/angband/lib/gamedata");
    let user = TempDir::new("m6-player-outfit");
    let paths = Paths {
        gamedata: CString::new(data_dir.as_os_str().as_encoded_bytes()).unwrap(),
        user: CString::new(user.path().as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };

    for (kit, learn, gold, summary, expected_gear) in cases {
        let (mut data, mut game) = GameData::load(&paths, GameSeeds::default()).unwrap();
        let mut player = Player::default();
        let mut events = EventBus::default();
        let mut commands = CommandQueue::default();
        let mut rng = Rng::default();
        player_init(&mut data, &mut game, &mut events, &mut player);
        player_generate(&data, &mut rng, &mut player, None, None, true);
        let class = player.r#class.unwrap().0 as usize;
        let race = &data.player_races[player.race.unwrap().0 as usize];
        player.body = data.bodies.bodies[race.body as usize].clone();
        player.stat_cur.fill(10);
        player.stat_max.fill(10);
        player.au = gold;
        player.opts.opt[OPT_BIRTH_START_KIT as usize] = kit;
        player.opts.opt[OPT_BIRTH_AI_LEARN as usize] = learn;

        let specs = [
            (TV_LIGHT, 0, 2, 4, 0),
            (TV_SWORD, 0, 2, 3, 0),
            (TV_FOOD, 0, 3, 5, 0),
            (TV_WAND, 0, 1, 3, OPT_BIRTH_AI_LEARN),
            (TV_LIGHT, 1, 2, 3, -OPT_BIRTH_AI_LEARN),
            (TV_FOOD, 0, 2, 4, -OPT_BIRTH_AI_LEARN),
        ];
        data.classes.start_items = specs
            .into_iter()
            .enumerate()
            .map(|(index, (tval, kind_index, min, max, option))| {
                let kind = data
                    .object_kinds
                    .records
                    .iter()
                    .filter(|kind| kind.tval == tval && kind.name.is_some())
                    .nth(kind_index)
                    .unwrap();
                StartItem {
                    tval,
                    sval: kind.sval,
                    min,
                    max,
                    eopts: if option == 0 { vec![] } else { vec![option, 0] },
                    next: (index + 1 < specs.len()).then_some(StartItemId(index + 1)),
                }
            })
            .collect();
        data.classes.records[class].start_items = Some(StartItemId(0));

        let mut messages = std::mem::take(&mut game.messages);
        rng.state_i = 0;
        rand_state_init(&mut rng, 17);
        rng.rand_quick = false;
        player_outfit(
            &mut data,
            &mut game,
            &mut rng,
            &mut messages,
            &mut commands,
            &mut events,
            &mut player,
        );
        let rng_index = rng.state_i;
        let next_roll = rand_div(&mut rng, 1_000);
        assert_eq!(
            (
                player.au,
                player.upkeep.total_weight,
                player.upkeep.equip_cnt,
                rng_index,
                next_roll
            ),
            summary,
            "starting kit {kit}, learn option {learn}"
        );

        let mut actual_gear = Vec::new();
        let mut real_id = player.gear;
        let mut known_id = player.gear_k;
        let start = player.body.slots.unwrap().0;
        let slots = &data.bodies.slots[start..start + usize::from(player.body.count)];
        while let Some(id) = real_id {
            let item = player.gear_object(id).unwrap();
            assert_eq!(item.known, known_id);
            let known = player.known_gear_slots[usize::from(known_id.unwrap().0)]
                .as_ref()
                .unwrap();
            let kind = &data.object_kinds.records[item.kind.unwrap().0 as usize];
            let equip_slot = slots.iter().position(|slot| slot.obj == Some(id));
            // Kind type and subtype, count, slot, actual and known charges,
            // birth origin, notice flags, known count, awareness and first sight.
            actual_gear.push([
                i32::from(item.tval),
                i32::from(item.sval),
                i32::from(item.number),
                equip_slot.map_or(-1, |slot| slot as i32),
                i32::from(item.pval),
                i32::from(known.pval),
                i32::from(item.origin),
                i32::from(known.notice),
                i32::from(known.number),
                i32::from(kind.aware),
                i32::from(kind.everseen),
            ]);
            real_id = item.next;
            known_id = known.next;
        }
        assert_eq!(known_id, None);
        assert_eq!(
            actual_gear, expected_gear,
            "starting kit {kit}, learn option {learn}"
        );
        let learned = player.obj_k.as_ref().unwrap();
        assert_eq!((learned.dd, learned.ds, learned.ac), (1, 1, 1));
        for property in [OF_LIGHT_2, OF_DIG_1, OF_THROWING] {
            assert!(flag_has(&learned.flags, OF_SIZE, property));
        }
    }
}
