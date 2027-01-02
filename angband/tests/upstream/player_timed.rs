//! Numeric transitions and observations from the pinned `src/tests/player/timed.c`.

use std::{cell::RefCell, ffi::CString, path::PathBuf, str::FromStr};

use angband::base::bitflag::flag_on;
use angband::base::rand::Rng;
use angband::data::gamedata::GameSeeds;
use angband::game::{event::event_add_handler, message::messages_init};
use angband::list::{
    elements::{ELEM_ACID, ELEM_POIS},
    message::{MSG_RECOVER, MSG_SCRAMBLE, MSG_SLOW, MSG_SPEED},
    object_flags::{OF_FREE_ACT, OF_SEE_INVIS},
    player_flags::PF_ROCK,
    player_timed::{
        TMD_COUNT, TMD_CUT, TMD_FAST, TMD_FOOD, TMD_OPP_ACID, TMD_OPP_POIS, TMD_POISONED,
        TMD_SCRAMBLE, TMD_SINVIS, TMD_SLOW, TMD_SPRINT,
    },
};
use angband::obj::{source::EffectSource, types::Object};
use angband::player::{
    calcs::PlayerDisplay,
    timed::{
        player_clear_timed, player_dec_timed, player_inc_check, player_inc_timed, player_set_timed,
        player_timed_grade_eq, timed_name_to_idx, LivePlayerTimedHooks, PlayerTimedContext,
        PlayerTimedHooks,
    },
    types::{
        ChunkId, EquipSlot, EquipSlotId, Player, PlayerClassId, PlayerRaceId, TimedEffectData,
    },
};
use angband::types::{
    event::{GameEventData, GameEventType, EVENT_INPUT_FLUSH, EVENT_MESSAGE},
    misc::{EffectId, HostDataId, MonsterId, ObjectId, OF_SIZE, PF_SIZE},
    state::{CommandQueue, EventBus, GameData, GameState, Paths},
};

const VECTORS: &str = include_str!("player_timed_vectors.txt");
const PR_STATUS: u32 = 0x0000_2000;

#[derive(Debug, PartialEq, Eq)]
enum Observation {
    Message(i32, String),
    InputFlush,
    Update {
        duration: i16,
        update: u32,
        redraw: u32,
    },
    LearnFlag(i32),
    LearnElement(i32),
}

#[test]
fn pinned_sprint_and_scramble_transitions_run_the_loaded_effects() {
    let mut data = load_data();
    let mut fixture = Fixture::new(&data);
    fixture.rng.rand_value = 0x631815;
    let original_cur = [10, 11, 12, 13, 14];
    let original_max = [15, 16, 17, 18, 19];
    let original_map = [0, 1, 2, 3, 4];
    fixture.player.stat_cur = original_cur;
    fixture.player.stat_max = original_max;
    fixture.player.stat_map = original_map;
    let mut hooks = LivePlayerTimedHooks::for_timed_table(PlayerDisplay {
        character_generated: false,
        map_is_visible: &|| false,
    });

    // Pinned test_set_timed6, with a fixed RNG and distinct current/max stats.
    type TimerCase = (i32, i16, i16, bool, &'static [(i32, &'static str)]);
    let cases: &[TimerCase] = &[
        (TMD_SPRINT, 0, 0, false, &[]),
        (TMD_SPRINT, 10, 10, false, &[]),
        (TMD_SPRINT, 50, 68, true, &[]),
        (
            TMD_SPRINT,
            0,
            35,
            true,
            &[(MSG_SPEED, "You start sprinting.")],
        ),
        (
            TMD_SPRINT,
            75,
            0,
            true,
            &[
                (MSG_RECOVER, "You suddenly stop sprinting."),
                (MSG_SLOW, "You feel yourself moving slower!"),
            ],
        ),
        (TMD_SCRAMBLE, 0, 0, false, &[]),
        (TMD_SCRAMBLE, 18, 18, false, &[]),
        (
            TMD_SCRAMBLE,
            80,
            85,
            true,
            &[(MSG_SCRAMBLE, "You are more scrambled!")],
        ),
        (
            TMD_SCRAMBLE,
            0,
            9,
            true,
            &[(MSG_SCRAMBLE, "Your body starts to scramble...")],
        ),
        (
            TMD_SCRAMBLE,
            8,
            0,
            true,
            &[(MSG_RECOVER, "Your body reasserts its true nature.")],
        ),
    ];
    for (case, &(idx, initial, target, notify, messages)) in cases.iter().enumerate() {
        fixture.player.timed[idx as usize] = initial;
        let context = &mut fixture.context(&mut data);
        assert_eq!(
            player_set_timed(context, &mut hooks, idx, i32::from(target), true, true),
            notify,
            "case {case}",
        );
        assert_eq!(context.player.timed[idx as usize], target, "case {case}");
        let slow = if case >= 4 { 100 } else { 0 };
        assert_eq!(context.player.timed[TMD_SLOW as usize], slow, "case {case}");
        let expected_seed = if case >= 8 { 4_110_719_672 } else { 0x631815 };
        assert_eq!(context.rng.rand_value, expected_seed, "case {case}");

        let expected_stats = if case == 8 {
            ([13, 10, 14, 12, 11], [18, 15, 19, 17, 16], [3, 0, 4, 2, 1])
        } else {
            (original_cur, original_max, original_map)
        };
        assert_eq!(
            (
                context.player.stat_cur,
                context.player.stat_max,
                context.player.stat_map
            ),
            expected_stats,
            "case {case}",
        );
        let observed = take_observations();
        let mut expected = messages
            .iter()
            .map(|&(kind, text)| Observation::Message(kind, text.to_owned()))
            .collect::<Vec<_>>();
        if notify {
            expected.push(Observation::InputFlush);
        }
        if case == 4 {
            expected.push(Observation::InputFlush);
        }
        assert_eq!(observed, expected, "case {case}");
    }
}

#[test]
fn sprint_expiry_ignores_free_action_and_preserves_no_disturb() {
    let mut data = load_data();
    let mut fixture = Fixture::new(&data);
    fixture.player.timed[TMD_SPRINT as usize] = 75;
    fixture.player.timed[TMD_SLOW as usize] = 8;
    flag_on(&mut fixture.player.state.flags, OF_SIZE, OF_FREE_ACT);
    let mut hooks = LivePlayerTimedHooks::for_timed_table(PlayerDisplay {
        character_generated: false,
        map_is_visible: &|| false,
    });
    let context = &mut fixture.context(&mut data);
    assert!(player_clear_timed(
        context, &mut hooks, TMD_SPRINT, true, false
    ));
    assert_eq!(context.player.timed[TMD_SPRINT as usize], 0);
    assert_eq!(context.player.timed[TMD_SLOW as usize], 108);
    assert_eq!(
        take_observations(),
        [Observation::Message(
            MSG_RECOVER,
            "You suddenly stop sprinting.".to_owned()
        )],
    );
}

thread_local! {
    static OBSERVATIONS: RefCell<Vec<Observation>> = const { RefCell::new(Vec::new()) };
}

fn record(observation: Observation) {
    OBSERVATIONS.with_borrow_mut(|events| events.push(observation));
}

fn take_observations() -> Vec<Observation> {
    OBSERVATIONS.with_borrow_mut(std::mem::take)
}

fn on_event(event: GameEventType, data: Option<&mut GameEventData>, _: Option<HostDataId>) {
    match (event, data) {
        (EVENT_INPUT_FLUSH, None) => record(Observation::InputFlush),
        (EVENT_MESSAGE, Some(GameEventData::Message(message))) => record(Observation::Message(
            message.r#type,
            message.msg.clone().expect("message event has text"),
        )),
        other => panic!("unexpected timer event {other:?}"),
    }
}

struct RecordingHooks(usize);

impl PlayerTimedHooks for RecordingHooks {
    fn run_effect(
        &mut self,
        _: &mut PlayerTimedContext<'_>,
        _: EffectId,
        _: EffectSource<'static>,
    ) {
        panic!("this case has no onset or expiry effect")
    }

    fn handle_stuff(&mut self, context: &mut PlayerTimedContext<'_>) {
        let upkeep = &context.player.upkeep;
        record(Observation::Update {
            duration: context.player.timed[self.0],
            update: upkeep.update,
            redraw: upkeep.redraw,
        });
    }

    fn learn_flag(&mut self, _: &mut PlayerTimedContext<'_>, flag: i32) {
        record(Observation::LearnFlag(flag));
    }

    fn learn_element(&mut self, _: &mut PlayerTimedContext<'_>, element: i32) {
        record(Observation::LearnElement(element));
    }

    fn smart_learn_flag(
        &mut self,
        _: &mut PlayerTimedContext<'_>,
        _: ChunkId,
        _: MonsterId,
        _: i32,
    ) {
        panic!("this case has no acting monster")
    }
}

struct Fixture {
    state: GameState,
    player: Player,
    rng: Rng,
    commands: CommandQueue,
    events: EventBus,
}

impl Fixture {
    fn new(data: &GameData) -> Self {
        let race = data
            .player_races
            .iter()
            .position(|race| race.ridx == 0)
            .unwrap();
        let class = data
            .classes
            .records
            .iter()
            .position(|class| class.cidx == 0)
            .unwrap();
        let mut state = GameState::default();
        messages_init(&mut state.messages);
        let mut events = EventBus::default();
        for kind in [EVENT_INPUT_FLUSH, EVENT_MESSAGE] {
            event_add_handler(&mut events, kind, on_event, None);
        }
        Self {
            state,
            player: Player {
                race: Some(PlayerRaceId(race as u32)),
                r#class: Some(PlayerClassId(class as u32)),
                timed: vec![0; TMD_COUNT],
                obj_k: Some(Box::default()),
                ..Player::default()
            },
            rng: Rng::default(),
            commands: CommandQueue::default(),
            events,
        }
    }

    fn context<'a>(&'a mut self, data: &'a mut GameData) -> PlayerTimedContext<'a> {
        PlayerTimedContext {
            data,
            state: &mut self.state,
            player: &mut self.player,
            rng: &mut self.rng,
            commands: &mut self.commands,
            events: &mut self.events,
        }
    }
}

fn load_data() -> GameData {
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../engine/angband/lib/gamedata");
    let paths = Paths {
        gamedata: CString::new(source.as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    GameData::load(&paths, GameSeeds::default()).unwrap().0
}

fn number<T: FromStr>(text: &str) -> T
where
    T::Err: std::fmt::Debug,
{
    text.parse().expect("numeric timer fixture value")
}

fn boolean(text: &str) -> bool {
    match text {
        "0" => false,
        "1" => true,
        other => panic!("invalid timer fixture boolean {other:?}"),
    }
}

fn learning(text: &str) -> impl Iterator<Item = Observation> + '_ {
    text.split(',').filter(|&value| value != "-").map(|value| {
        let value: i32 = number(value);
        if value > 0 {
            Observation::LearnFlag(value - 1)
        } else {
            Observation::LearnElement(-value - 1)
        }
    })
}

// Message keys name the loaded data field rather than duplicating its prose.
fn message_text(data: &GameData, effect: &TimedEffectData, key: i32) -> Option<String> {
    let message = match key {
        0 => return None,
        -1 => &effect.on_end,
        -2 => &effect.on_increase,
        -3 => &effect.on_decrease,
        _ => {
            let mut grade = effect.grade.unwrap();
            let grade_number = (key - 1) / 2;
            while data.timed_effects.grades[grade.0].grade != grade_number {
                grade = data.timed_effects.grades[grade.0].next.unwrap();
            }
            let grade = &data.timed_effects.grades[grade.0];
            if key % 2 == 1 {
                &grade.up_msg
            } else {
                &grade.down_msg
            }
        }
    };
    Some(message.as_deref().unwrap().to_str().unwrap().to_owned())
}

fn transition_defense(
    fixture: &mut Fixture,
    data: &mut GameData,
    slot: EquipSlotId,
    index: i32,
    live: i16,
    known: i16,
) {
    let player = &mut fixture.player;
    let knowledge = player.obj_k.as_mut().unwrap();
    player.body.slots = Some(slot);
    player.body.count = 1;
    data.bodies.slots[slot.0].obj = None;
    match index {
        TMD_OPP_ACID => {
            player.state.el_info[ELEM_ACID as usize].res_level = live;
            knowledge.el_info[ELEM_ACID as usize].res_level = known;
        }
        TMD_SINVIS => {
            if live != 0 {
                let mut weapon = Object::default();
                flag_on(&mut weapon.flags, OF_SIZE, OF_SEE_INVIS);
                player.gear_slots.push(Some(weapon));
                data.bodies.slots[slot.0].obj = Some(ObjectId(0));
            }
            if known != 0 {
                flag_on(&mut knowledge.flags, OF_SIZE, OF_SEE_INVIS);
            }
        }
        _ if live != 0 => {
            flag_on(&mut player.state.flags, OF_SIZE, OF_FREE_ACT);
        }
        _ => {}
    }
}

#[test]
fn pinned_timer_transitions_preserve_duration_notification_and_event_order() {
    let mut data = load_data();
    let slot = EquipSlotId(data.bodies.slots.len());
    data.bodies.slots.push(EquipSlot {
        name: Some(c"weapon".to_owned()),
        ..EquipSlot::default()
    });
    let mut count = 0;
    for (row_index, row) in VECTORS.lines().enumerate() {
        if !row.starts_with("timer ") {
            continue;
        }
        count += 1;
        let fields: Vec<_> = row.split_ascii_whitespace().collect();
        let ["timer", case, index, before, amount, notify, disturb, check, live, known, after, notified, tracked_message, recover_message, order, learned] =
            fields.as_slice()
        else {
            panic!("invalid timer fixture row: {row}");
        };
        let index: i32 = number(index);
        let mut fixture = Fixture::new(&data);
        transition_defense(
            &mut fixture,
            &mut data,
            slot,
            index,
            number(live),
            number(known),
        );
        fixture.player.timed[index as usize] = number(before);
        let mut context = fixture.context(&mut data);
        let mut hooks = RecordingHooks(index as usize);
        let (notify, disturb) = (boolean(notify), boolean(disturb));
        let result = if case.starts_with("set_timed") {
            player_set_timed(
                &mut context,
                &mut hooks,
                index,
                number(amount),
                notify,
                disturb,
            )
        } else if case.starts_with("inc_timed") {
            player_inc_timed(
                &mut context,
                &mut hooks,
                index,
                number(amount),
                notify,
                disturb,
                boolean(check),
            )
        } else if case.starts_with("dec_timed") {
            player_dec_timed(
                &mut context,
                &mut hooks,
                index,
                number(amount),
                notify,
                disturb,
            )
        } else {
            assert_eq!(*case, "clear_timed0");
            player_clear_timed(&mut context, &mut hooks, index, notify, disturb)
        };
        let after = number(after);
        assert_eq!(
            (context.player.timed[index as usize], result),
            (after, boolean(notified)),
            "timer row {}: {row}",
            row_index + 1,
        );
        let effect = &context.data.timed_effects.records[index as usize];
        let mut messages = [
            (effect.msgt, tracked_message),
            (MSG_RECOVER, recover_message),
        ]
        .into_iter()
        .filter_map(|(kind, key)| {
            message_text(context.data, effect, number(key))
                .map(|text| Observation::Message(kind, text))
        });
        let mut learned = learning(learned);
        let expected: Vec<_> = order
            .chars()
            .filter_map(|event| match event {
                'm' => Some(messages.next().expect("recorded message key")),
                'f' => Some(Observation::InputFlush),
                'u' => Some(Observation::Update {
                    duration: after,
                    update: effect.flag_update,
                    redraw: effect.flag_redraw | PR_STATUS,
                }),
                'l' => Some(learned.next().expect("recorded learning argument")),
                '-' => None,
                other => panic!("invalid event in timer fixture: {other}"),
            })
            .collect();
        assert!(
            messages.next().is_none() && learned.next().is_none(),
            "{row}"
        );
        assert_eq!(
            take_observations(),
            expected,
            "timer row {}: {row}",
            row_index + 1
        );
    }
    assert_eq!(count, 1_112);
}

#[test]
fn pinned_timer_resistance_checks_distinguish_live_and_known_state() {
    let mut data = load_data();
    let mut count = 0;
    for row in VECTORS.lines().filter(|row| row.starts_with("check ")) {
        count += 1;
        let fields: Vec<_> = row.split_ascii_whitespace().collect();
        let ["check", index, lore, live, known, suppressor, allowed, learned] = fields.as_slice()
        else {
            panic!("invalid resistance fixture row: {row}");
        };
        let mut fixture = Fixture::new(&data);
        let context = &mut fixture.context(&mut data);
        let player = &mut context.player;
        let index = number(index);
        match index {
            TMD_SLOW => {
                if boolean(live) {
                    flag_on(&mut player.state.flags, OF_SIZE, OF_FREE_ACT);
                }
                if boolean(known) {
                    flag_on(&mut player.known_state.flags, OF_SIZE, OF_FREE_ACT);
                }
            }
            TMD_CUT => {
                if boolean(live) {
                    flag_on(&mut player.state.pflags, PF_SIZE, PF_ROCK);
                }
                if boolean(known) {
                    flag_on(&mut player.known_state.pflags, PF_SIZE, PF_ROCK);
                }
            }
            TMD_POISONED | TMD_OPP_ACID => {
                let element = if index == TMD_POISONED {
                    ELEM_POIS
                } else {
                    ELEM_ACID
                } as usize;
                player.state.el_info[element].res_level = number(live);
                player.known_state.el_info[element].res_level = number(known);
                player.timed[TMD_OPP_POIS as usize] = number(suppressor);
            }
            TMD_FOOD | TMD_SINVIS => {}
            _ => panic!("unexpected resistance fixture timer: {index}"),
        }
        let mut hooks = RecordingHooks(index as usize);
        assert_eq!(
            player_inc_check(context, &mut hooks, index, boolean(lore)),
            boolean(allowed),
            "{row}"
        );
        assert_eq!(
            take_observations(),
            learning(learned).collect::<Vec<_>>(),
            "{row}"
        );
    }
    assert_eq!(count, 33);
}

#[test]
fn pinned_timer_name_and_grade_boundaries() {
    assert_eq!(timed_name_to_idx(Some(c"FAST")), TMD_FAST);
    assert_eq!(timed_name_to_idx(Some(c"FOOD")), TMD_FOOD);
    assert!(timed_name_to_idx(Some(c"XYZZY")) < 0);

    let data = load_data();
    let mut fixture = Fixture::new(&data);
    let table = &data.timed_effects;
    for index in [TMD_SLOW, TMD_CUT] {
        let mut previous = table.records[index as usize].grade.unwrap();
        let mut grades = Vec::new();
        while let Some(next) = table.grades[previous.0].next {
            let grade = &table.grades[next.0];
            grades.push((
                table.grades[previous.0].max + 1,
                grade.max,
                grade.name.as_deref(),
            ));
            previous = next;
        }
        fixture.player.timed[index as usize] = 0;
        for &(_, _, name) in &grades {
            assert!(!player_timed_grade_eq(table, &fixture.player, index, name));
        }
        for (current, &(lowest, highest, _)) in grades.iter().enumerate() {
            for duration in [lowest, highest] {
                fixture.player.timed[index as usize] = i16::try_from(duration).unwrap();
                for (other, &(_, _, name)) in grades.iter().enumerate() {
                    assert_eq!(
                        player_timed_grade_eq(table, &fixture.player, index, name),
                        current == other,
                        "timer {index}, duration {duration}, grade {other}",
                    );
                }
            }
        }
    }
}
