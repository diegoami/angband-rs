use std::cell::Cell;

use angband::base::bitflag::{flag_has, flag_on};
use angband::base::rand::rand_state_init;
use angband::base::types::loc;
use angband::cave::cave_new;
use angband::game::event::event_add_handler;
use angband::game::message::{message_str, messages_init, messages_num};
use angband::list::mon_temp_flags::{MFLAG_AWARE, MFLAG_VISIBLE};
use angband::list::mon_timed::MON_TMD_SLEEP;
use angband::list::terrain_flags::TF_PROJECT;
use angband::mon::group::monster_group_rouse;
use angband::mon::msg::show_monster_messages;
use angband::mon::types::{
    Monster, MonsterGroup, MonsterGroupType::PRIMARY_GROUP, MonsterLore, MonsterRace, MFLAG_SIZE,
};
use angband::mon::util::MonsterTransition;
use angband::player::types::{Player, PlayerUpkeep};
use angband::types::cave::{Feature, TF_SIZE};
use angband::types::event::GameEventType::EVENT_MESSAGE;
use angband::types::misc::{AngbandConstants, MonsterId, MonsterRaceId};
use angband::types::state::{EventBus, GameData, GameState, Log, Rng};

struct TestLog;
impl Log for TestLog {}

thread_local! {
    static MESSAGE_EVENTS: Cell<u32> = const { Cell::new(0) };
}

#[test]
fn group_rousing_matches_pinned_c_in_member_order() {
    const LOCATIONS: [(i32, i32); 8] = [
        (5, 5),
        (6, 5),
        (3, 5),
        (5, 8),
        (4, 4),
        (5, 1),
        (6, 4),
        (9, 9),
    ];
    let mut floor = Feature::default();
    flag_on(&mut floor.flags, TF_SIZE, TF_PROJECT);
    let mut data = GameData {
        constants: AngbandConstants {
            level_monster_max: 9,
            ..AngbandConstants::default()
        },
        features: vec![floor, Feature::default()],
        ..GameData::default()
    };
    data.monsters.records.push(MonsterRace {
        name: Some(c"Lumen".to_owned()),
        ..MonsterRace::default()
    });

    let mut cases = include_str!("fixtures/monster-group-rouse.tsv").lines();
    assert_eq!(
        cases.next(),
        Some("scenario\tseed\tquick\taware\treverse\tself_sleep\tempty\tredraw\tmessage_count\tevents\tnext_rng\tlatest_message\tsleep_and_awareness")
    );
    assert_eq!(cases.clone().count(), 39);
    for row in cases {
        let fields: Vec<_> = row.split('\t').collect();
        let [_, seed, quick, aware, reverse, self_sleep, empty, redraw, message_count, events, next, message, monsters] =
            fields.as_slice()
        else {
            panic!("invalid monster group rouse row {row}");
        };
        let mut state = GameState::default();
        messages_init(&mut state.messages);
        state.lore.records.push(MonsterLore::default());
        let chunk = cave_new(&data, &mut state, 11, 11).unwrap();
        state.cave = Some(chunk);
        let arena = state.chunk_mut(chunk).unwrap();
        arena.mon_max = 9;
        arena.squares[5][4].feat = 1;
        arena.squares[6][5].feat = 1;
        for (slot, (x, y)) in (1..=8i16).zip(LOCATIONS) {
            let mut monster = Monster {
                midx: i32::from(slot),
                race: Some(MonsterRaceId(0)),
                grid: loc(x, y),
                ..Monster::default()
            };
            monster.m_timed[MON_TMD_SLEEP as usize] = match slot {
                1 if *self_sleep == "1" => 4,
                1 | 7 => 0,
                _ => 5 + slot,
            };
            if slot != 5 {
                flag_on(&mut monster.mflag, MFLAG_SIZE, MFLAG_VISIBLE);
            }
            if (slot == 1 && *aware == "1") || slot == 6 {
                flag_on(&mut monster.mflag, MFLAG_SIZE, MFLAG_AWARE);
            }
            if slot == 1 {
                monster.group_info[PRIMARY_GROUP as usize].index = 1;
            }
            arena.monsters[slot as usize] = Some(monster);
        }
        let mut group = MonsterGroup {
            index: 1,
            leader: 1,
            ..MonsterGroup::default()
        };
        if *empty == "0" {
            group.member_list.extend((1..=7).map(MonsterId));
        }
        if *reverse == "1" {
            group.member_list.reverse();
        }
        arena.monster_groups[1] = Some(group);

        let mut player = Player {
            upkeep: Box::new(PlayerUpkeep {
                redraw: 8,
                health_who: Some(MonsterId(2)),
                ..PlayerUpkeep::default()
            }),
            ..Player::default()
        };
        let seed = seed.parse().unwrap();
        let mut rng = Rng::default();
        rand_state_init(&mut rng, seed);
        rng.rand_value = seed;
        rng.rand_quick = *quick == "1";
        let mut event_bus = EventBus::default();
        MESSAGE_EVENTS.set(0);
        event_add_handler(
            &mut event_bus,
            EVENT_MESSAGE,
            |_, _, _| MESSAGE_EVENTS.set(MESSAGE_EVENTS.get() + 1),
            None,
        );
        monster_group_rouse(
            &mut MonsterTransition {
                data: &mut data,
                player: &mut player,
                rng: &mut rng,
                events: &mut event_bus,
                state: &mut state,
                chunk,
                monster: MonsterId(1),
                panel_contains: &|_| true,
                relocate: &mut |_, _, _, _, _, _, _, _| panic!("rousing relocated a monster"),
            },
            &mut TestLog,
        );
        show_monster_messages(
            &data,
            &player,
            &mut state.messages,
            &mut event_bus,
            &mut state.monster_messages,
        );

        let count = messages_num(&state.messages);
        let last = if count == 0 {
            "-"
        } else {
            message_str(&state.messages, 0).to_str().unwrap()
        };
        let arena = state.chunk(chunk).unwrap();
        let observed = arena.monsters[1..9]
            .iter()
            .map(|monster| {
                let monster = monster.as_ref().unwrap();
                let timer = monster.m_timed[MON_TMD_SLEEP as usize];
                let aware = u8::from(flag_has(&monster.mflag, MFLAG_SIZE, MFLAG_AWARE));
                format!("{timer}:{aware}")
            })
            .collect::<Vec<_>>()
            .join(",");
        assert_eq!(observed, *monsters, "{row}");
        assert_eq!(
            player.upkeep.redraw,
            redraw.parse::<u32>().unwrap(),
            "{row}"
        );
        assert_eq!(count, message_count.parse::<u16>().unwrap(), "{row}");
        assert_eq!(
            MESSAGE_EVENTS.get(),
            events.parse::<u32>().unwrap(),
            "{row}"
        );
        assert_eq!(last, *message, "{row}");
        assert_eq!(
            rng.randint0(1_000_000),
            next.parse::<i32>().unwrap(),
            "{row}"
        );
    }
}
