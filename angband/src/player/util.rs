#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::bitflag::flag_has;
use crate::base::form::strnfmt;
use crate::base::rand::Rng;
use crate::base::util::{Log, Quit, TextHooks};
use crate::cave::square::{square_monster, square_set_mon};
use crate::cave::{cave_monster, cave_monster_max, DDD};
use crate::game::cmd::core::{cmd_cancel_repeat, cmd_verb, cmdq_flush};
use crate::game::event::{event_signal, event_signal_point};
use crate::game::message::msg;
use crate::list::object_flags::{OF_IMPAIR_HP, OF_IMPAIR_MANA, OF_REGEN, OF_TRAP_IMMUNE};
use crate::list::player_flags::PF_COMBAT_REGEN;
use crate::list::player_timed::{
    TMD_ATT_VAMP, TMD_CONFUSED, TMD_CUT, TMD_FOOD, TMD_INVULN, TMD_PARALYZED, TMD_POISONED,
    TMD_STUN, TMD_TRAPSAFE,
};
use crate::mon::predicate::{monster_is_in_view, monster_is_obvious};
use crate::mon::types::Monster;
use crate::obj::gear::equipped_item_by_slot_name;
use crate::obj::knowledge::equip_learn_flag;
use crate::obj::pile::object_copy;
use crate::obj::tval::tval_is_melee_weapon;
use crate::obj::types::Object;
use crate::obj::util::obj_can_takeoff;
use crate::player::calcs::calc_bonuses;
use crate::player::timed::{
    player_clear_timed, player_timed_continues_rest, PlayerTimedContext, PlayerTimedHooks,
};
use crate::player::types::{Player, PlayerShapeId, PlayerState, SKILL_DIGGING, STAT_MAX};
use crate::rules::store::store_update;
use crate::types::cave::Chunk;
use crate::types::cmd::CmdCode;
use crate::types::event::GameEventType::{EVENT_INPUT_FLUSH, EVENT_MAP, EVENT_PLAYERMOVED};
use crate::types::misc::{Loc, ObjectId, OF_SIZE, PF_SIZE};
use crate::types::state::{
    CommandQueue, EventBus, GameData, GameState, Messages, Terminals, Ui, VariadicArg,
};
use crate::types::target::Target;
use crate::ui::input::get_char;
use std::ffi::{CStr, CString};

use crate::base::util::my_strcpy;
use crate::game::score::{enter_score, ScoreDate};
use crate::list::terrain::FEAT_HOME;
use crate::obj::knowledge::{learn_all_runes, object_flavor_aware};
use crate::obj::types::ObjectLocation;
use crate::player::calcs::{handle_stuff, PlayerDisplay};
use crate::player::history::history_unmask_unknown;
use crate::types::misc::{ObjectContainer, ObjectRef};
use crate::types::score::WINNING_HOW;
use crate::types::state::Paths;
use crate::types::store::StoreId;

/// Conditional rest modes (`src/player-util.h:51-56`).
pub const REST_COMPLETE: i16 = -2;
pub const REST_ALL_POINTS: i16 = -1;
pub const REST_SOME_POINTS: i16 = -3;

// Over-exertion flags (`src/player-util.h:36-43`).
pub const PY_EXERT_CON: i32 = 0x01;
pub const PY_EXERT_FAINT: i32 = 0x02;
pub const PY_EXERT_SCRAMBLE: i32 = 0x04;
pub const PY_EXERT_CUT: i32 = 0x08;
pub const PY_EXERT_CONF: i32 = 0x10;
pub const PY_EXERT_HALLU: i32 = 0x20;
pub const PY_EXERT_SLOW: i32 = 0x40;
pub const PY_EXERT_HP: i32 = 0x80;

const PU_BONUS: u32 = 0x0000_0001;
const PU_TORCH: u32 = 0x0000_0002;
const PR_MISC: u32 = 0x0000_0001;
const PR_TITLE: u32 = 0x0000_0002;
const PR_EQUIP: u32 = 0x0008_0000;
const PR_HP: u32 = 0x0000_0040;
const PR_MANA: u32 = 0x0000_0080;
const PR_STATE: u32 = 0x0000_8000;

// `src/player-util.h:27-31,61`.
const PY_REGEN_NORMAL: i32 = 197;
const PY_REGEN_WEAK: i32 = 98;
const PY_REGEN_FAINT: i32 = 33;
const PY_REGEN_HPBASE: i32 = 1442;
const PY_REGEN_MNBASE: i32 = 524;
const REST_REQUIRED_FOR_REGEN: i32 = 5;
const RESOURCE_UNIT: i32 = 65536;

/// Port of `src/player-util.c:lookup_player_shape:971-982`.
pub fn lookup_player_shape<'a>(
    shapes: &'a [crate::player::types::PlayerShape],
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    name: Option<&std::ffi::CStr>,
) -> Option<&'a crate::player::types::PlayerShape> {
    let name = name?;
    if let Some(shape) = shapes.iter().find(|shape| {
        shape
            .name
            .as_ref()
            .is_some_and(|candidate| candidate.as_c_str() == name)
    }) {
        return Some(shape);
    }
    crate::game::message::msg(
        messages,
        event_bus,
        Some(c"Could not find %s shape!"),
        &[crate::types::state::VariadicArg::Text(name.to_owned())],
    );
    None
}

/// Port of `src/player-util.c:shape_name_to_idx:987-995`.
pub fn shape_name_to_idx(
    shapes: &[crate::player::types::PlayerShape],
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    name: Option<&std::ffi::CStr>,
) -> i32 {
    lookup_player_shape(shapes, messages, event_bus, name).map_or(-1, |shape| shape.sidx)
}

/// Find the first catalogue entry with the given shape index.
/// Port of `src/player-util.c:player_shape_by_idx:1000-1011`.
pub fn player_shape_by_idx<'a>(
    shapes: &'a [crate::player::types::PlayerShape],
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    index: i32,
) -> Option<&'a crate::player::types::PlayerShape> {
    if let Some(shape) = shapes.iter().find(|shape| shape.sidx == index) {
        return Some(shape);
    }
    crate::game::message::msg(
        messages,
        event_bus,
        Some(c"Could not find shape %d!"),
        &[crate::types::state::VariadicArg::Signed(i64::from(index))],
    );
    None
}

/// Check the name of the player's assigned shape against the normal shape.
/// Port of `src/player-util.c:player_is_shapechanged:1065-1068`.
pub fn player_is_shapechanged(
    shapes: &[crate::player::types::PlayerShape],
    p: Option<&Player>,
) -> bool {
    p.and_then(|player| player.shape)
        .and_then(|id| usize::try_from(id.0).ok())
        .and_then(|index| shapes.get(index))
        .and_then(|shape| shape.name.as_deref())
        .is_some_and(|name| name != c"normal")
}

#[cfg(test)]
#[test]
fn player_shape_queries_match_pinned_c() {
    use crate::game::message::{message_str, messages_init};
    use crate::player::types::{PlayerShape, PlayerShapeId};
    use crate::types::state::{EventBus, Messages};

    let catalogue = [
        (c"normal", 7),
        (c"Normal", 9),
        (c"Mirage", 9),
        (c"Quartz", -4),
    ]
    .map(|(name, sidx)| PlayerShape {
        name: Some(name.to_owned()),
        sidx,
        ..PlayerShape::default()
    });
    let mut cases = include_str!("../../../parity/tests/fixtures/player-shape-lookup.tsv").lines();
    assert_eq!(cases.next(), Some("kind\tinput\tresult\tmessage"));
    let mut events = EventBus::default();
    let mut player = Player::default();
    assert!(!player_is_shapechanged(&catalogue, Some(&player)));

    for row in cases {
        let fields: Vec<&str> = row.split('\t').collect();
        let [kind, input, result, message] = fields.as_slice() else {
            panic!("invalid player shape row {row}");
        };
        let index = input.parse().unwrap();
        if *kind == "lookup" {
            let mut messages = Messages::default();
            messages_init(&mut messages);
            let shape = player_shape_by_idx(&catalogue, &mut messages, &mut events, index);
            let actual = shape
                .and_then(|shape| shape.name.as_ref())
                .map_or("-", |name| name.to_str().unwrap());
            assert_eq!(actual, *result, "{row}");
            let actual_message = message_str(&messages, 0).to_str().unwrap();
            assert_eq!(
                actual_message,
                if *message == "-" { "" } else { message },
                "{row}"
            );
        } else {
            assert_eq!(*kind, "changed", "{row}");
            player.shape = Some(PlayerShapeId(index));
            assert_eq!(
                player_is_shapechanged(&catalogue, Some(&player)),
                *result == "1",
                "{row}"
            );
        }
    }
}

/// Apply the player's movement-rate adjustment to the configured energy cost.
/// Port of `src/player-util.c:energy_per_move:323-328`.
pub fn energy_per_move(game_data: &GameData, p: Option<&mut Player>) -> i32 {
    let player = p.expect("movement energy requires a player");
    let moves = i64::from(player.state.num_moves);
    let scale = 1 + moves.abs();
    let energy = i64::from(game_data.constants.move_energy);
    (energy * (scale - moves) / scale) as i32
}

#[test]
fn movement_energy_matches_the_pinned_signed_scaling() {
    let mut data = GameData::default();
    let mut player = Player::default();
    let moves = [-15, -3, -1, 0, 1, 3, 7, 21];

    // Pinned C results for slowed, normal, and accelerated movement.
    for (energy, outcomes) in [
        (100, [193, 175, 150, 100, 50, 25, 12, 4]),
        (110, [213, 192, 165, 110, 55, 27, 13, 5]),
        (1, [1, 1, 1, 1, 0, 0, 0, 0]),
    ] {
        data.constants.move_energy = energy;
        for (rate, expected) in moves.into_iter().zip(outcomes) {
            player.state.num_moves = rate;
            assert_eq!(energy_per_move(&data, Some(&mut player)), expected);
        }
    }
}

/// Find the first eligible melee weapon with the highest known digging skill.
/// Port of `src/player-util.c:player_best_digger:744-789`.
pub fn player_best_digger(
    game_data: &GameData,
    game_state: &GameState,
    p: Option<&mut Player>,
    forbid_stack: bool,
) -> Option<ObjectId> {
    let player = p?;
    player.body.slots?;
    let equipped = equipped_item_by_slot_name(&game_data.bodies.slots, player, c"weapon");
    let mut next = player.gear;
    let mut best = None;
    let mut best_score = -1;
    while let Some(id) = next {
        let object = player.gear_object(id).expect("live player gear");
        next = object.next;
        if !tval_is_melee_weapon(Some(object))
            || object.number == 0
            || (forbid_stack && object.number > 1)
            || !obj_can_takeoff(game_data, Some(object))
        {
            continue;
        }

        let mut candidate = Object::default();
        let mut known_candidate = Object::default();
        let replacement = if Some(id) == equipped {
            None
        } else {
            // The C evaluates a single item without splitting the original stack.
            object_copy(&mut candidate, object);
            candidate.number = 1;
            let known = object
                .known
                .and_then(|id| player.known_gear_slots.get(usize::from(id.0)))
                .and_then(Option::as_ref)
                .map(|record| {
                    object_copy(&mut known_candidate, record);
                    &known_candidate
                });
            Some((&candidate, known))
        };

        let mut state = PlayerState::default();
        calc_bonuses(
            game_data,
            game_state,
            replacement,
            player,
            &mut state,
            true,
            false,
        );
        let score = state.skills[SKILL_DIGGING];
        if score > best_score {
            best = Some(id);
            best_score = score;
        }
    }
    best
}

#[test]
fn best_digger_matches_pinned_gear_order_and_stack_filters() {
    use crate::base::bitflag::flag_on;
    use crate::list::equip_slots::{EQUIP_BOW, EQUIP_WEAPON};
    use crate::list::object_flags::OF_STICKY;
    use crate::list::object_modifiers::OBJ_MOD_TUNNEL;
    use crate::list::tvals::{TV_BOW, TV_SWORD};
    use crate::player::types::{
        EquipSlot, EquipSlotId, PlayerBody, PlayerClass, PlayerClassId, PlayerRace, PlayerRaceId,
    };

    let mut data = GameData::default();
    data.player_races.push(PlayerRace::default());
    data.classes.records.push(PlayerClass {
        max_attacks: 5,
        min_weight: 10,
        att_multiply: 5,
        ..PlayerClass::default()
    });
    data.bodies.slots.push(EquipSlot {
        r#type: EQUIP_WEAPON as u16,
        name: Some(c"weapon".to_owned()),
        obj: Some(ObjectId(0)),
        ..EquipSlot::default()
    });
    data.bodies.slots.push(EquipSlot {
        r#type: EQUIP_BOW as u16,
        name: Some(c"shooting".to_owned()),
        ..EquipSlot::default()
    });
    let state = GameState::default();

    let mut player = Player {
        race: Some(PlayerRaceId(0)),
        r#class: Some(PlayerClassId(0)),
        body: PlayerBody {
            slots: Some(EquipSlotId(0)),
            count: 2,
            ..PlayerBody::default()
        },
        gear: Some(ObjectId(0)),
        ..Player::default()
    };
    player.stat_cur.fill(18);
    player.stat_max.fill(18);
    let mut runes = Box::<Object>::default();
    runes.modifiers[OBJ_MOD_TUNNEL as usize] = 1;
    player.obj_k = Some(runes);

    let quantities = [1, 3, 1, 1, 1, 0, 1];
    let tunneling = [4, 11, 8, 8, 100, 101, 102];
    for (index, (&number, bonus)) in quantities.iter().zip(tunneling).enumerate() {
        let id = ObjectId(index as u16);
        let mut object = Object {
            next: (index + 1 < quantities.len()).then_some(ObjectId(id.0 + 1)),
            known: Some(id),
            number,
            tval: if index == 6 {
                TV_BOW as u8
            } else {
                TV_SWORD as u8
            },
            ..Object::default()
        };
        object.modifiers[OBJ_MOD_TUNNEL as usize] = bonus;
        if index == 4 {
            flag_on(&mut object.flags, OF_SIZE, OF_STICKY);
        }
        player.gear_slots.push(Some(object));
        player.known_gear_slots.push(Some(Object {
            number,
            ..Object::default()
        }));
    }

    // The pinned C ranking probe chose the stack when allowed, then the
    // first tied single item when stacks were excluded.
    assert_eq!(
        player_best_digger(&data, &state, Some(&mut player), false),
        Some(ObjectId(1))
    );
    assert_eq!(
        player_best_digger(&data, &state, Some(&mut player), true),
        Some(ObjectId(2))
    );
    player.gear_slots[1].as_mut().unwrap().next = Some(ObjectId(3));
    player.gear_slots[3].as_mut().unwrap().next = Some(ObjectId(2));
    player.gear_slots[2].as_mut().unwrap().next = Some(ObjectId(4));
    assert_eq!(
        player_best_digger(&data, &state, Some(&mut player), true),
        Some(ObjectId(3))
    );

    // An unknown tunneling rune contributes nothing to the known-only score.
    player.obj_k.as_mut().unwrap().modifiers[OBJ_MOD_TUNNEL as usize] = 0;
    assert_eq!(
        player_best_digger(&data, &state, Some(&mut player), false),
        Some(ObjectId(0))
    );
    player.gear = Some(ObjectId(4));
    assert_eq!(
        player_best_digger(&data, &state, Some(&mut player), false),
        None
    );
    assert_eq!(data.bodies.slots[0].obj, Some(ObjectId(0)));
    for (index, expected) in quantities.into_iter().enumerate() {
        assert_eq!(player.gear_slots[index].as_ref().unwrap().number, expected);
        assert_eq!(
            player.known_gear_slots[index].as_ref().unwrap().number,
            expected
        );
    }
}

/// Apply stat steps, using ten points per increase from the 18 threshold.
/// Port of `src/player-util.c:modify_stat_value:339-369`.
pub fn modify_stat_value(value: i32, amount: i32) -> i16 {
    let mut value = value;
    for _ in 0..amount {
        value += if value < 18 { 1 } else { 10 };
    }
    for _ in amount..0 {
        if value >= 28 {
            value -= 10;
        } else if value > 18 {
            value = 18;
        } else if value > 3 {
            value -= 1;
        } else {
            break;
        }
    }
    value as i16
}

/// Return true for a conditional rest count.
/// Port of `src/player-util.c:player_resting_is_special:1382-1392`.
pub fn player_resting_is_special(count: i16) -> bool {
    matches!(count, REST_COMPLETE | REST_ALL_POINTS | REST_SOME_POINTS)
}

/// Get the last requested rest count.
/// Port of `src/player-util.c:player_get_resting_repeat_count:1526-1529`.
pub fn player_get_resting_repeat_count(game_state: &GameState, _p: Option<&mut Player>) -> i32 {
    game_state.player_resting_repeat_count
}

/// Remember the last requested rest count for command repeat.
/// Port of `src/player-util.c:player_set_resting_repeat_count:1537-1540`.
pub fn player_set_resting_repeat_count(
    game_state: &mut GameState,
    _p: Option<&mut Player>,
    count: i16,
) {
    game_state.player_resting_repeat_count = i32::from(count);
}

#[test]
fn resting_repeat_count_matches_pinned_c() {
    use std::fmt::Write as _;

    let mut game = GameState::default();
    let other_game = GameState::default();
    let mut player = Player::default();
    player.upkeep.resting = 5;
    let initial = player_get_resting_repeat_count(&game, None);
    let mut output = format!("initial\t{initial}\n");
    for (index, count) in [i16::MIN, -3, -2, -1, 0, 1, 9999, i16::MAX]
        .into_iter()
        .enumerate()
    {
        let mut current = (index % 2 == 1).then_some(&mut player);
        let before = player_get_resting_repeat_count(&game, current.as_deref_mut());
        player_set_resting_repeat_count(&mut game, current.as_deref_mut(), count);
        let after = player_get_resting_repeat_count(&game, current);
        writeln!(output, "{count}\t{before}\t{after}").unwrap();
    }
    assert_eq!(
        output,
        include_str!("../../../parity/tests/fixtures/rest-repeat.tsv")
    );
    assert_eq!(player.upkeep.resting, 5);
    assert_eq!(player_get_resting_repeat_count(&other_game, None), 0);
}

/// Return true while the player has a positive or conditional rest count.
/// Port of `src/player-util.c:player_is_resting:1397-1401`.
pub fn player_is_resting(p: Option<&Player>) -> bool {
    p.is_some_and(|p| {
        let count = p.upkeep.resting;
        count > 0 || player_resting_is_special(count as i16)
    })
}

/// Read the remaining rest count or the active rest mode.
/// Port of `src/player-util.c:player_resting_count:1406-1409`.
pub fn player_resting_count(p: Option<&Player>) -> i16 {
    p.map_or(0, |p| p.upkeep.resting as i16)
}

/// Set a rest count or conditional rest mode, consuming an interruption first.
/// Port of `src/player-util.c:player_resting_set_count:1425-1445`.
pub fn player_resting_set_count(game_state: &mut GameState, p: Option<&mut Player>, count: i16) {
    let Some(player) = p else {
        return;
    };
    player.upkeep.resting = if std::mem::take(&mut game_state.player_rest_disturb)
        || (count < 0 && !player_resting_is_special(count))
    {
        0
    } else {
        i32::from(count.min(9999))
    };
}

/// Cancel the current rest and record whether it was interrupted.
/// Port of `src/player-util.c:player_resting_cancel:1450-1455`.
pub fn player_resting_cancel(game_state: &mut GameState, p: Option<&mut Player>, disturbed: bool) {
    let Some(player) = p else {
        return;
    };
    player_resting_set_count(game_state, Some(player), 0);
    game_state.player_turns_rested = 0;
    game_state.player_rest_disturb = disturbed;
}

/// Cancel automatic repetition, resting, and running, then flush input.
/// Port of `src/player-util.c:disturb:1641-1671`.
pub fn disturb(
    command_queue: &mut CommandQueue,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    p: Option<&mut Player>,
) {
    let Some(player) = p else {
        return;
    };
    cmd_cancel_repeat(player, command_queue, game_state);

    if player_is_resting(Some(player)) {
        player_resting_cancel(game_state, Some(player), true);
        player.upkeep.redraw |= PR_STATE;
    }

    if player.upkeep.running != 0 {
        player.upkeep.running = 0;
        player.upkeep.steps = Vec::new();
        cmdq_flush(command_queue);
        event_signal(event_bus, EVENT_PLAYERMOVED);
        player.upkeep.update |= PU_TORCH;
        event_signal_point(event_bus, EVENT_MAP, -1, -1);
    }

    event_signal(event_bus, EVENT_INPUT_FLUSH);
}

/// Update the player's light fuel
/// Port of `src/player-util.c:player_update_light:682-738`.
pub fn player_update_light(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::player::types::Player>,
) {
    use crate::game::world::is_daytime;
    use crate::list::object_flags::{OF_BURNS_OUT, OF_NO_FUEL};
    use crate::list::player_timed::TMD_BLIND;
    use crate::obj::gear::gear_object_for_use;
    use crate::obj::tval::tval_is_light;
    use crate::types::slots;

    let Some(player) = p else {
        return;
    };
    let in_daylight = player.depth == 0 && is_daytime(game_data, game_state);
    let blind = player.timed.get(TMD_BLIND as usize).copied().unwrap_or(0) != 0;
    let equipped = equipped_item_by_slot_name(&game_data.bodies.slots, player, c"light");
    let burning_light = equipped
        .and_then(|id| {
            slots::get_mut(&mut player.gear_slots, usize::from(id.0)).map(|light| (id, light))
        })
        .filter(|(_, light)| {
            !in_daylight
                && tval_is_light(Some(light))
                && light.timeout > 0
                && !flag_has(&light.flags, OF_SIZE, OF_NO_FUEL)
        });
    if let Some((id, light)) = burning_light {
        light.timeout -= 1;
        if light.timeout < 100 || light.timeout % 100 == 0 {
            player.upkeep.redraw |= PR_EQUIP;
        }
        if blind {
            light.timeout = light.timeout.max(1);
        } else if light.timeout == 0 {
            let burns_out = flag_has(&light.flags, OF_SIZE, OF_BURNS_OUT);
            disturb(command_queue, event_bus, game_state, Some(player));
            msg(messages, event_bus, Some(c"Your light has gone out!"), &[]);
            if burns_out {
                let mut none_left = false;
                gear_object_for_use(
                    game_data,
                    game_state,
                    command_queue,
                    messages,
                    event_bus,
                    player,
                    id,
                    1,
                    false,
                    &mut none_left,
                );
            }
        } else if light.timeout < 50 && light.timeout % 20 == 0 {
            disturb(command_queue, event_bus, game_state, Some(player));
            msg(
                messages,
                event_bus,
                Some(c"Your light is growing faint."),
                &[],
            );
        }
    }
    player.upkeep.update |= PU_TORCH;
}

#[test]
fn equipped_light_fuel_matches_pinned_c() {
    use std::cell::Cell;

    use crate::base::bitflag::flag_on;
    use crate::game::event::event_add_handler;
    use crate::game::message::{message_str, messages_init, messages_num};
    use crate::list::equip_slots::EQUIP_LIGHT;
    use crate::list::object_flags::{OF_BURNS_OUT, OF_NO_FUEL};
    use crate::list::player_timed::{TMD_BLIND, TMD_MAX};
    use crate::list::tvals::{TV_FOOD, TV_LIGHT};
    use crate::obj::types::ObjectKind;
    use crate::player::types::{EquipSlot, EquipSlotId, PlayerBody};
    use crate::types::event::{GameEventData, GameEventType};
    use crate::types::misc::{HostDataId, ObjectKindId};
    use crate::types::state::{Log, Paths};

    struct TestLog;
    impl Log for TestLog {}

    thread_local! {
        static FLUSHES: Cell<i32> = const { Cell::new(0) };
    }

    fn record_flush(_: GameEventType, _: Option<&mut GameEventData>, _: Option<HostDataId>) {
        FLUSHES.set(FLUSHES.get() + 1);
    }

    let cases = include_str!("../../../parity/tests/fixtures/player-light-fuel.tsv");
    for row in cases.lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let name = fields[0];
        let values: Vec<i32> = fields[1..19]
            .iter()
            .map(|value| value.parse().unwrap())
            .collect();
        let [depth, turn, equipped, is_light, fuel, blind, no_fuel, burns_out, expected @ ..] =
            values.as_slice()
        else {
            panic!("Invalid case {name}")
        };
        let tval = if *is_light != 0 { TV_LIGHT } else { TV_FOOD };
        let id = ObjectId(0);
        let mut data = GameData::default();
        data.constants.day_length = 20;
        data.constants.pack_size = 2;
        data.constants.quiver_size = 1;
        data.constants.quiver_slot_size = 8;
        data.constants.thrown_quiver_mult = 2;
        data.bodies.slots.push(EquipSlot {
            name: Some(c"light".to_owned()),
            r#type: EQUIP_LIGHT as u16,
            obj: (*equipped != 0).then_some(id),
            ..EquipSlot::default()
        });
        data.object_kinds.records.push(ObjectKind {
            name: Some(c"& Test light~".to_owned()),
            tval,
            sval: 1,
            aware: true,
            ..ObjectKind::default()
        });
        let new_light = || Object {
            kind: Some(ObjectKindId(0)),
            number: 1,
            weight: 3,
            tval: tval as u8,
            sval: 1,
            ..Object::default()
        };
        let mut real = Object {
            known: Some(id),
            timeout: *fuel as i16,
            ..new_light()
        };
        if *no_fuel != 0 {
            flag_on(&mut real.flags, OF_SIZE, OF_NO_FUEL);
        }
        if *burns_out != 0 {
            flag_on(&mut real.flags, OF_SIZE, OF_BURNS_OUT);
        }
        let mut player = Player {
            depth: *depth as i16,
            body: PlayerBody {
                count: 1,
                slots: Some(EquipSlotId(0)),
                ..PlayerBody::default()
            },
            gear: Some(id),
            gear_k: Some(id),
            gear_slots: vec![Some(real)],
            known_gear_slots: vec![Some(new_light())],
            timed: vec![0; TMD_MAX as usize],
            unignoring: 1,
            ..Player::default()
        };
        player.timed[TMD_BLIND as usize] = *blind as i16;
        player.upkeep.equip_cnt = *equipped;
        player.upkeep.total_weight = 3;
        player.upkeep.notice = 0x80;
        player.upkeep.update = 0x80;
        player.upkeep.redraw = 0x80;
        let mut state = GameState {
            turn: *turn,
            character_dungeon: true,
            ..GameState::default()
        };
        let mut messages = Messages::default();
        let mut events = EventBus::default();
        messages_init(&mut messages);
        FLUSHES.set(0);
        event_add_handler(&mut events, EVENT_INPUT_FLUSH, record_flush, None);

        let mut world = GameState::default();
        let chunk = crate::cave::cave_new(&data, &mut world, 1, 1).unwrap();
        player_update_light(
            &Paths::default(),
            &mut data,
            world.chunk(chunk).unwrap(),
            &mut Rng::default(),
            &mut messages,
            &mut CommandQueue::default(),
            &mut events,
            &mut state,
            &mut TestLog,
            Some(&mut player),
        );

        assert_eq!(player.gear, player.gear_object(id).map(|_| id), "{name}");
        assert_eq!(
            player.gear_k.is_some(),
            player.known_gear_slots[0].is_some(),
            "{name}"
        );
        let actual = [
            player
                .gear_object(id)
                .map_or(-1, |obj| i32::from(obj.timeout)),
            i32::from(data.bodies.slots[0].obj.is_some()),
            i32::from(player.gear_k.is_some()),
            player.upkeep.equip_cnt,
            player.upkeep.total_weight,
            player.upkeep.notice as i32,
            player.upkeep.update as i32,
            player.upkeep.redraw as i32,
            FLUSHES.get(),
            i32::from(messages_num(&messages)),
        ];
        assert_eq!(actual, expected, "{name}");
        assert_eq!(
            message_str(&messages, 0).to_bytes(),
            fields[19].as_bytes(),
            "{name}"
        );
    }
}

#[test]
fn disturbance_cancels_rest_and_running_and_preserves_event_order() {
    use std::cell::RefCell;

    use crate::game::event::event_add_handler;
    use crate::types::event::{GameEventData, GameEventType};
    use crate::types::misc::{HostDataId, Loc};

    thread_local! {
        static EVENTS: RefCell<Vec<(GameEventType, Option<Loc>)>> =
            const { RefCell::new(Vec::new()) };
    }

    fn record(event: GameEventType, data: Option<&mut GameEventData>, _: Option<HostDataId>) {
        let grid = match data {
            Some(GameEventData::Point(grid)) => Some(*grid),
            _ => None,
        };
        EVENTS.with_borrow_mut(|events| events.push((event, grid)));
    }

    let mut player = Player::default();
    player.upkeep.resting = 15;
    player.upkeep.running = 4;
    player.upkeep.steps = vec![1, 2, 3, 4];
    let mut state = GameState {
        player_turns_rested: 13,
        ..GameState::default()
    };
    let mut commands = CommandQueue::default();
    let mut events = EventBus::default();
    for event in [EVENT_PLAYERMOVED, EVENT_MAP, EVENT_INPUT_FLUSH] {
        event_add_handler(&mut events, event, record, None);
    }

    disturb(&mut commands, &mut events, &mut state, Some(&mut player));
    assert_eq!(player.upkeep.resting, 0);
    assert_eq!(player.upkeep.running, 0);
    assert!(player.upkeep.steps.is_empty());
    assert_eq!(state.player_turns_rested, 0);
    assert!(state.player_rest_disturb);
    assert_eq!(player.upkeep.update, 2);
    assert_eq!(player.upkeep.redraw, 32768);
    assert_eq!(
        EVENTS.with_borrow_mut(std::mem::take),
        [
            (EVENT_PLAYERMOVED, None),
            (EVENT_MAP, Some(Loc { x: -1, y: -1 })),
            (EVENT_INPUT_FLUSH, None),
        ]
    );

    for (count, expected) in [(12, 0), (20000, 9999), (REST_SOME_POINTS, -3), (-11, 0)] {
        player_resting_set_count(&mut state, Some(&mut player), count);
        assert_eq!(player.upkeep.resting, expected);
        assert!(!state.player_rest_disturb);
    }

    player.upkeep.update = 0;
    player.upkeep.redraw = 0;
    disturb(&mut commands, &mut events, &mut state, Some(&mut player));
    assert_eq!(player.upkeep.update, 0);
    assert_eq!(player.upkeep.redraw, 0);
    assert!(!state.player_rest_disturb);
    assert_eq!(
        EVENTS.with_borrow_mut(std::mem::take),
        [(EVENT_INPUT_FLUSH, None)]
    );
}

/// Check the player's actual object flags.
/// Port of `src/player-util.c:player_of_has:1545-1549`.
pub fn player_of_has(p: Option<&Player>, flag: i32) -> bool {
    p.is_some_and(|p| flag_has(&p.state.flags, OF_SIZE, flag))
}

/// Check whether the player is immune to an element.
/// Port of `src/player-util.c:player_is_immune:1562-1565`.
pub fn player_is_immune(p: Option<&Player>, element: i32) -> bool {
    p.and_then(|player| player.state.el_info.get(element as usize))
        .is_some_and(|info| info.res_level == 3)
}

/// Confirm access to the gameplay debug commands and mark the save for scoring.
/// Port of `src/player-util.c:player_can_debug_prereq:1296-1307`.
pub fn player_can_debug_prereq(
    player: &mut Player,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    ui: &mut dyn crate::types::state::Ui,
) -> bool {
    use crate::game::input::confirm_debug;
    use crate::game::score::NOSCORE_DEBUG;

    if player.noscore & NOSCORE_DEBUG != 0 {
        return true;
    }
    if !confirm_debug(messages, event_bus, ui) {
        return false;
    }
    player.noscore |= NOSCORE_DEBUG;
    true
}

#[cfg(test)]
#[test]
fn gameplay_debug_prerequisite_matches_pinned_c() {
    use crate::game::message::{messages_init, messages_num};
    use crate::types::state::Ui;

    struct TestUi {
        consent: bool,
        calls: u8,
    }
    impl Ui for TestUi {
        fn confirm_debug(&mut self) -> Option<bool> {
            self.calls += 1;
            Some(self.consent)
        }
    }

    let mut cases = include_str!("../../../parity/tests/fixtures/player-debug-prereq.tsv").lines();
    assert_eq!(
        cases.next(),
        Some("previous\tconsent\tallowed\tflags\tprompts")
    );
    for row in cases {
        let fields: Vec<&str> = row.split('\t').collect();
        let [previous, consent, allowed, flags, prompts] = fields.as_slice() else {
            panic!("invalid gameplay debug row {row}");
        };
        let mut player = Player {
            noscore: previous.parse().unwrap(),
            ..Player::default()
        };
        let mut ui = TestUi {
            consent: *consent == "1",
            calls: 0,
        };
        let mut messages = Messages::default();
        messages_init(&mut messages);
        let mut events = EventBus::default();

        let result = player_can_debug_prereq(&mut player, &mut messages, &mut events, &mut ui);

        assert_eq!(result, *allowed == "1", "{row}");
        assert_eq!(player.noscore, flags.parse::<u16>().unwrap(), "{row}");
        assert_eq!(ui.calls, prompts.parse::<u8>().unwrap(), "{row}");
        assert_eq!(messages_num(&messages), 0);
    }
}

/// See how much damage the player will take from terrain.
///
/// \param grid is the location of the terrain
/// \param actual will, if true, cause the player to learn the appropriate
/// runes if equipment or effects mitigate the damage.
/// Port of `src/player-util.c:player_check_terrain_damage:913-935`.
pub fn player_check_terrain_damage(
    context: &mut crate::player::timed::PlayerTimedContext<'_>,
    messages: &mut Messages,
    grid: Loc,
    actual: bool,
) -> i32 {
    use crate::cave::square::square_isfiery;
    use crate::list::elements::ELEM_FIRE;
    use crate::list::object_flags::OF_FEATHER;
    use crate::rules::project::player::adjust_dam_live;
    use crate::types::misc::Aspect;

    let Some(cave) = context.state.cave.and_then(|id| context.state.chunk(id)) else {
        return 0;
    };
    if !square_isfiery(context.data, cave, grid) {
        return 0;
    }

    let player = &mut *context.player;
    let base_damage = 100 + context.rng.randint1(100);
    let resistance = i32::from(player.state.el_info[ELEM_FIRE as usize].res_level);
    let damage = adjust_dam_live(
        context.data,
        context.rng,
        messages,
        context.events,
        context.state,
        Some(player),
        ELEM_FIRE,
        base_damage,
        Aspect::RANDOMISE,
        resistance,
        actual,
    );
    if player_of_has(Some(player), OF_FEATHER) {
        if actual {
            equip_learn_flag(
                context.data,
                context.state,
                messages,
                context.events,
                player,
                OF_FEATHER,
            );
        }
        damage / 2
    } else {
        damage
    }
}

/// Apply damage from a square to the player's inventory and hit points.
/// Port of `src/player-util.c:player_take_terrain_damage:940-966`.
pub fn player_take_terrain_damage(
    paths: &crate::types::state::Paths,
    context: &mut crate::player::timed::PlayerTimedContext<'_>,
    messages: &mut Messages,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    grid: Loc,
) {
    use crate::cave::square::{feat_is_fiery, square};
    use crate::list::options::OPT_SHOW_DAMAGE;
    use crate::list::projections::PROJ_FIRE;
    use crate::rules::project::obj::inven_damage;
    use crate::types::state::VariadicArg::{Signed, Text};

    let damage = player_check_terrain_damage(context, messages, grid, true);
    if damage == 0 {
        return;
    }
    let reduced = player_apply_damage_reduction(Some(context.player), damage);
    let cave = context.state.cave.and_then(|id| context.state.chunk(id));
    let Some(terrain) = cave.and_then(|cave| square(cave, grid)) else {
        return;
    };
    let feat = terrain.feat;
    if feat_is_fiery(context.data, i32::from(feat)) {
        let text = context.data.features[usize::from(feat)]
            .hurt_msg
            .as_deref()
            .unwrap_or(c"");
        if reduced > 0 && context.player.opts.opt[OPT_SHOW_DAMAGE as usize] {
            msg(
                messages,
                context.events,
                Some(c"%s (%d)"),
                &[Text(text.to_owned()), Signed(i64::from(reduced))],
            );
        } else {
            msg(
                messages,
                context.events,
                Some(c"%s"),
                &[Text(text.to_owned())],
            );
        }
        inven_damage(
            paths,
            context.data,
            context.rng,
            messages,
            context.commands,
            context.events,
            context.state,
            log,
            Some(context.player),
            PROJ_FIRE,
            damage,
        );
    }
    let cause = context.data.features[usize::from(feat)]
        .die_msg
        .as_deref()
        .unwrap_or(c"");
    take_hit(
        context.rng,
        messages,
        context.commands,
        context.events,
        context.state,
        ui,
        context.player,
        reduced,
        cause,
    );
}

#[test]
fn player_terrain_damage_matches_pinned_c() {
    use crate::base::bitflag::flag_on;
    use crate::base::rand::rand_state_init;
    use crate::list::elements::ELEM_FIRE;
    use crate::list::equip_slots::EQUIP_BOOTS;
    use crate::list::object_flags::OF_FEATHER;
    use crate::list::terrain_flags::TF_FIERY;
    use crate::list::tvals::TV_BOOTS;
    use crate::obj::types::ObjectKind;
    use crate::player::timed::PlayerTimedContext;
    use crate::player::types::{EquipSlot, EquipSlotId, PlayerBody, PlayerRaceId};
    use crate::types::cave::{Feature, TF_SIZE};
    use crate::types::misc::{ObjectKindId, RandomValue};
    use crate::types::projection::Projection;

    let mut data = GameData {
        features: vec![Feature::default(), Feature::default()],
        ..GameData::default()
    };
    flag_on(&mut data.features[1].flags, TF_SIZE, TF_FIERY);
    data.projections
        .resize(ELEM_FIRE as usize + 1, Projection::default());
    data.projections[ELEM_FIRE as usize] = Projection {
        numerator: 2,
        denominator: RandomValue {
            base: 4,
            dice: 1,
            sides: 3,
            m_bonus: 0,
        },
        ..Projection::default()
    };
    let boots = ObjectId(0);
    data.bodies.slots.push(EquipSlot {
        r#type: EQUIP_BOOTS as u16,
        name: Some(c"feet".to_owned()),
        obj: Some(boots),
        ..EquipSlot::default()
    });
    data.object_kinds.records.push(ObjectKind {
        name: Some(c"& Test boot~".to_owned()),
        tval: TV_BOOTS,
        sval: 1,
        ..ObjectKind::default()
    });
    let make_boots = || Object {
        kind: Some(ObjectKindId(0)),
        number: 1,
        tval: TV_BOOTS as u8,
        sval: 1,
        ..Object::default()
    };
    let cases = include_str!("../../../parity/tests/fixtures/player-terrain-damage.tsv");
    assert_eq!(cases.lines().count(), 41);
    for row in cases.lines().skip(1) {
        let fields: Vec<i32> = row
            .split('\t')
            .map(|value| value.parse().unwrap())
            .collect();
        let [fiery, resistance, feather, actual, expected @ ..] = fields.as_slice() else {
            panic!("Invalid vector {row}")
        };
        let mut player = Player {
            race: Some(PlayerRaceId(0)),
            body: PlayerBody {
                count: 1,
                slots: Some(EquipSlotId(0)),
                ..PlayerBody::default()
            },
            gear: Some(boots),
            gear_k: Some(boots),
            gear_slots: vec![Some(Object {
                known: Some(boots),
                to_h: 2,
                ..make_boots()
            })],
            known_gear_slots: vec![Some(make_boots())],
            obj_k: Some(Box::default()),
            ..Player::default()
        };
        player.state.el_info[ELEM_FIRE as usize].res_level = *resistance as i16;
        if *feather != 0 {
            flag_on(&mut player.state.flags, OF_SIZE, OF_FEATHER);
        }
        let mut world = GameState::default();
        let chunk = crate::cave::cave_new(&data, &mut world, 1, 1).unwrap();
        world.cave = Some(chunk);
        world.chunk_mut(chunk).unwrap().squares[0][0].feat = *fiery as u8;
        let mut rng = Rng::default();
        rand_state_init(&mut rng, 117);
        rng.rand_quick = false;

        let mut context = PlayerTimedContext {
            data: &mut data,
            state: &mut world,
            player: &mut player,
            rng: &mut rng,
            commands: &mut CommandQueue::default(),
            events: &mut EventBus::default(),
        };
        let damage = player_check_terrain_damage(
            &mut context,
            &mut Messages::default(),
            Loc { x: 0, y: 0 },
            *actual != 0,
        );
        let known = player.known_gear_slots[0].as_ref().unwrap();
        assert_eq!(
            [
                damage,
                rng.randint0(100000),
                i32::from(known.el_info[ELEM_FIRE as usize].res_level),
                i32::from(flag_has(&known.flags, OF_SIZE, OF_FEATHER))
            ],
            expected,
            "{row}"
        );
    }
}

/// Check active trap protection and the player's trap immunity flag.
/// Port of `src/player-util.c:player_is_trapsafe:1073-1078`.
pub fn player_is_trapsafe(p: Option<&Player>) -> bool {
    p.and_then(|p| p.timed.get(TMD_TRAPSAFE as usize))
        .is_some_and(|&duration| duration != 0)
        || player_of_has(p, OF_TRAP_IMMUNE)
}

#[test]
fn resting_queries_keep_conditional_modes_and_the_count_width() {
    let mut player = Player::default();
    for (count, special, resting) in [
        (-4, false, false),
        (-3, true, true),
        (-2, true, true),
        (-1, true, true),
        (0, false, false),
        (1, false, true),
        (9999, false, true),
    ] {
        player.upkeep.resting = i32::from(count);
        assert_eq!(player_resting_is_special(count), special, "count {count}");
        assert_eq!(player_is_resting(Some(&player)), resting, "count {count}");
        assert_eq!(player_resting_count(Some(&player)), count);
    }

    player.upkeep.resting = 1 << 16;
    assert!(player_is_resting(Some(&player)));
    assert_eq!(player_resting_count(Some(&player)), 0);
    assert!(!player_is_resting(None));
    assert_eq!(player_resting_count(None), 0);
}

#[test]
fn trap_protection_reads_timers_and_actual_object_flags() {
    use crate::base::bitflag::flag_on;
    use crate::list::object_flags::{OF_FREE_ACT, OF_NONE};

    let mut player = Player::default();
    flag_on(&mut player.known_state.flags, OF_SIZE, OF_TRAP_IMMUNE);
    flag_on(&mut player.state.flags, OF_SIZE, OF_FREE_ACT);
    assert!(player_of_has(Some(&player), OF_FREE_ACT));
    assert!(!player_of_has(Some(&player), OF_NONE));
    assert!(!player_of_has(Some(&player), OF_TRAP_IMMUNE));
    assert!(!player_is_trapsafe(Some(&player)));
    assert!(!player_is_trapsafe(None));
    assert!(!player_of_has(None, OF_FREE_ACT));

    let trap_timer = TMD_TRAPSAFE as usize;
    player.timed.resize(trap_timer + 1, 0);
    assert!(!player_is_trapsafe(Some(&player)));
    for duration in [1, -1] {
        player.timed[trap_timer] = duration;
        assert!(player_is_trapsafe(Some(&player)));
        assert!(!player_of_has(Some(&player), OF_TRAP_IMMUNE));
    }

    player.timed[trap_timer] = 0;
    flag_on(&mut player.state.flags, OF_SIZE, OF_TRAP_IMMUNE);
    assert!(player_of_has(Some(&player), OF_TRAP_IMMUNE));
    assert!(player_is_trapsafe(Some(&player)));
    player.timed.clear();
    assert!(player_is_trapsafe(Some(&player)));
}

/// Swap the current and maximum stats, recording their original positions.
/// Port of `src/player-util.c:player_scramble_stats:375-403`.
pub fn player_scramble_stats(rng: &mut Rng, p: Option<&mut Player>) {
    let p = p.expect("the player whose stats are scrambled");
    for i in (1..STAT_MAX).rev() {
        // The C draws from 0..i, excluding i itself.
        let j = rng.randint0(i as i32) as usize;
        p.stat_cur.swap(i, j);
        p.stat_max.swap(i, j);
        p.stat_map.swap(i, j);
    }
    p.upkeep.update |= PU_BONUS;
}

/// Restore the current and maximum stats to their original positions.
/// Port of `src/player-util.c:player_fix_scramble:409-431`.
pub fn player_fix_scramble(p: Option<&mut Player>) {
    let p = p.expect("the player whose stats are restored");
    let mut current = [0; STAT_MAX];
    let mut maximum = [0; STAT_MAX];
    for (i, &original) in p.stat_map.iter().enumerate() {
        let original = original as usize;
        current[original] = p.stat_cur[i];
        maximum[original] = p.stat_max[i];
    }
    p.stat_cur = current;
    p.stat_max = maximum;
    p.stat_map = std::array::from_fn(|i| i as i16);
    p.upkeep.update |= PU_BONUS;
}

/// Adjust hit points by a signed amount in units of 1/65536 HP.
/// Port of `src/player-util.c:player_adjust_hp_precise:532-578`.
pub fn player_adjust_hp_precise(p: Option<&mut Player>, hp_gain: i32) {
    let p = p.expect("the player receiving a hit point adjustment");
    let before = pack_resource(p.chp, p.chp_frac);
    let after = before.saturating_add(hp_gain).min(pack_resource(p.mhp, 0));
    let (whole, fraction) = unpack_resource(after);
    if p.chp != whole {
        p.upkeep.redraw |= PR_HP;
    }
    p.chp = whole;
    p.chp_frac = fraction;
}

/// Adjust mana by a signed amount in units of 1/65536 SP and return the change.
/// Port of `src/player-util.c:player_adjust_mana_precise:585-653`.
pub fn player_adjust_mana_precise(p: Option<&mut Player>, sp_gain: i32) -> i32 {
    let p = p.expect("the player receiving a mana adjustment");
    if sp_gain == 0 {
        return 0;
    }
    let before = pack_resource(p.csp, p.csp_frac);
    let after = before
        .saturating_add(sp_gain)
        .clamp(0, pack_resource(p.msp, 0));
    let (whole, fraction) = unpack_resource(after);
    if p.csp != whole {
        p.upkeep.redraw |= PR_MANA;
    }
    p.csp = whole;
    p.csp_frac = fraction;
    after.wrapping_sub(before)
}

fn pack_resource(whole: i16, fraction: u16) -> i32 {
    i32::from(whole) * RESOURCE_UNIT + i32::from(fraction)
}

fn unpack_resource(value: i32) -> (i16, u16) {
    (
        value.div_euclid(RESOURCE_UNIT) as i16,
        value.rem_euclid(RESOURCE_UNIT) as u16,
    )
}

/// Heal a share of the missing hit points based on mana spent.
/// Port of `src/player-util.c:convert_mana_to_hp:655-677`.
pub fn convert_mana_to_hp(p: Option<&mut Player>, sp_long: i32) {
    let p = p.expect("the player converting mana to health");
    if sp_long <= 0 || p.msp == 0 || p.mhp == p.chp {
        return;
    }
    let missing_hp =
        i64::from(pack_resource(p.mhp, 0)) - i64::from(pack_resource(p.chp, p.chp_frac));
    let ratio = (i64::from(p.msp.max(10)) * 131072 / i64::from(sp_long)).max(4);
    player_adjust_hp_precise(Some(p), (missing_hp / ratio) as i32);
}

/// Regenerate one turn's worth of hit points.
/// Port of `src/player-util.c:player_regen_hp:436-481`.
pub fn player_regen_hp(
    game_data: &mut GameData,
    chunk: &crate::types::cave::Chunk<Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    p: Option<&mut Player>,
) {
    let p = p.expect("the player regenerating health");
    let old_hp = p.chp;
    let food = i32::from(p.timed[TMD_FOOD as usize]);
    let thresholds = &game_data.timed_effects.food;
    let mut percent = if food >= thresholds.weak {
        PY_REGEN_NORMAL
    } else if food >= thresholds.faint {
        PY_REGEN_WEAK
    } else if food >= thresholds.starve {
        PY_REGEN_FAINT
    } else {
        0
    };
    let fed_pct = food / i32::from(game_data.constants.food_value);
    percent = percent * (100 + fed_pct / 3) / 100;
    if player_of_has(Some(p), OF_REGEN) {
        percent *= 2;
    }
    if player_resting_can_regenerate(game_state, Some(p)) {
        percent *= 2;
    }
    if player_of_has(Some(p), OF_IMPAIR_HP) {
        percent /= 2;
    }
    if [TMD_PARALYZED, TMD_POISONED, TMD_STUN, TMD_CUT]
        .iter()
        .any(|&effect| p.timed[effect as usize] != 0)
    {
        percent = 0;
    }
    let gain = i32::from(p.mhp) * percent + PY_REGEN_HPBASE;
    player_adjust_hp_precise(Some(p), gain);
    if old_hp != p.chp {
        for flag in [OF_REGEN, OF_IMPAIR_HP] {
            equip_learn_flag(game_data, game_state, messages, event_bus, p, flag);
        }
    }
}

/// Regenerate one turn's worth of mana, or convert lost mana to combat healing.
/// Port of `src/player-util.c:player_regen_mana:487-530`.
pub fn player_regen_mana(
    game_data: &mut GameData,
    chunk: &crate::types::cave::Chunk<Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    p: Option<&mut Player>,
) {
    let p = p.expect("the player regenerating mana");
    let old_mana = p.csp;
    let combat_regen = flag_has(&p.state.pflags, PF_SIZE, PF_COMBAT_REGEN);
    let mut percent = PY_REGEN_NORMAL;
    if !combat_regen || p.chp <= p.mhp / 2 {
        if player_of_has(Some(p), OF_REGEN) {
            percent *= 2;
        }
        if player_resting_can_regenerate(game_state, Some(p)) {
            percent *= 2;
        }
    }
    if combat_regen {
        percent /= -2;
    } else if player_of_has(Some(p), OF_IMPAIR_MANA) {
        percent /= 2;
    }
    let mut gain = i32::from(p.msp) * percent;
    if percent >= 0 {
        gain += PY_REGEN_MNBASE;
    }
    let actual_gain = player_adjust_mana_precise(Some(p), gain);
    if actual_gain < 0 && combat_regen {
        convert_mana_to_hp(Some(p), -actual_gain * 2);
    }
    if old_mana != p.csp {
        p.upkeep.redraw |= PR_MANA;
        for flag in [OF_REGEN, OF_IMPAIR_MANA] {
            equip_learn_flag(game_data, game_state, messages, event_bus, p, flag);
        }
    }
}

/// Check whether the player has earned the regeneration bonus from resting.
/// Port of `src/player-util.c:player_resting_can_regenerate:1461-1465`.
pub fn player_resting_can_regenerate(game_state: &GameState, p: Option<&Player>) -> bool {
    game_state.player_turns_rested >= REST_REQUIRED_FOR_REGEN
        || player_resting_is_special(player_resting_count(p))
}

/// Spend a turn resting and record the counters used by regeneration.
/// Port of `src/player-util.c:player_resting_step_turn:1472-1489`.
pub fn player_resting_step_turn(
    game_data: &GameData,
    game_state: &mut GameState,
    p: Option<&mut Player>,
) {
    let p = p.expect("the player taking a resting turn");
    if p.upkeep.resting > 0 {
        p.upkeep.resting -= 1;
        p.upkeep.redraw |= PR_STATE;
    }
    p.upkeep.energy_use = i32::from(game_data.constants.move_energy);
    p.resting_turn += 1;
    game_state.player_turns_rested += 1;
}

/// Stop conditional resting when its chosen recovery conditions are met.
/// Port of `src/player-util.c:player_resting_complete_special:1495-1516`.
pub fn player_resting_complete_special(
    game_data: &GameData,
    command_queue: &mut CommandQueue,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    p: Option<&mut Player>,
) {
    let p = p.expect("the player completing rest");
    let full_health = p.chp == p.mhp;
    let full_mana = p.csp == p.msp;
    let finished = match player_resting_count(Some(p)) {
        REST_ALL_POINTS => full_health && full_mana,
        REST_COMPLETE => {
            full_health
                && (full_mana || flag_has(&p.state.pflags, PF_SIZE, PF_COMBAT_REGEN))
                && !player_timed_continues_rest(game_data, Some(p))
                && p.word_recall == 0
                && p.deep_descent == 0
        }
        REST_SOME_POINTS => full_health || full_mana,
        _ => false,
    };
    if finished {
        disturb(command_queue, event_bus, game_state, Some(p));
    }
}

/// Apply invulnerability, then flat and percentage damage reduction.
/// Port of `src/player-util.c:player_apply_damage_reduction:167-178`.
pub fn player_apply_damage_reduction(p: Option<&mut Player>, dam: i32) -> i32 {
    let player = p.expect("the player receiving damage");
    if player.timed[TMD_INVULN as usize] != 0 && dam < 9000 {
        return 0;
    }
    let dam = (i64::from(dam) - i64::from(player.state.dam_red)).max(0);
    let reduced = dam - dam * i64::from(player.state.perc_dam_red) / 100;
    reduced.clamp(0, i64::from(i32::MAX)) as i32
}

/// Apply confusion to a direction and report when the action was affected.
/// Port of `src/player-util.c:player_confuse_dir:1353-1377`.
pub fn player_confuse_dir(
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    p: Option<&mut Player>,
    dp: Option<&mut i32>,
    too: bool,
) -> bool {
    let player = p.expect("the player choosing a direction");
    let direction = dp.expect("the chosen direction");
    if player.timed[TMD_CONFUSED as usize] == 0 {
        return false;
    }
    let chosen = if *direction == 5 || rng.randint0(100) < 75 {
        i32::from(DDD[rng.randint0(8) as usize])
    } else {
        *direction
    };
    if too {
        msg(messages, event_bus, Some(c"You are too confused."), &[]);
        return true;
    }
    if chosen != *direction {
        msg(messages, event_bus, Some(c"You are confused."), &[]);
        *direction = chosen;
        return true;
    }
    false
}

/// Check whether the player resists an element.
/// Port of `src/player-util.c:player_resists:1554-1557`.
pub fn player_resists(p: Option<&Player>, element: i32) -> bool {
    p.and_then(|player| player.state.el_info.get(element as usize))
        .is_some_and(|info| info.res_level > 0)
}

/// Place the player on an unoccupied square and consume pending stair creation.
/// Port of `src/player-util.c:player_place:1570-1583`.
pub fn player_place(c: Option<&mut Chunk<Object, Monster>>, p: Option<&mut Player>, grid: Loc) {
    let cave = c.expect("the destination cave");
    let player = p.expect("the player being placed");
    assert!(square_monster(cave, grid).is_none());
    player.grid = grid;
    square_set_mon(cave, grid, -1);
    player.upkeep.create_down_stair = false;
    player.upkeep.create_up_stair = false;
}

/// Check for a recognisable monster in the player's field of view.
/// Port of `src/player-util.c:player_has_monster_in_view:1717-1729`.
pub fn player_has_monster_in_view(chunk: &Chunk<Object, Monster>, p: Option<&Player>) -> bool {
    (1..cave_monster_max(chunk)).any(|id| {
        let monster = cave_monster(chunk, id);
        monster_is_obvious(monster) && monster_is_in_view(monster)
    })
}

#[test]
fn damage_reduction_and_confusion_match_pinned_turns() {
    use crate::list::player_timed::TMD_COUNT;
    let mut player = Player {
        timed: vec![0; TMD_COUNT],
        ..Player::default()
    };
    player.state.dam_red = 6;
    player.state.perc_dam_red = 25;
    for (damage, protected, expected) in [
        (100, false, 71),
        (4, false, 0),
        (17, false, 9),
        (8999, true, 0),
        (9000, true, 6746),
    ] {
        player.timed[TMD_INVULN as usize] = i16::from(protected);
        assert_eq!(
            player_apply_damage_reduction(Some(&mut player), damage),
            expected
        );
    }

    let mut rng = Rng::default();
    rng.rand_value = 0x631815;
    let mut messages = Messages::default();
    let mut events = EventBus::default();
    for (case, (mut direction, changed, expected, state)) in [
        (2, false, 2, 6_494_229),
        (5, true, 6, 1_355_142_954),
        (6, false, 6, 3_225_917_723),
        (8, true, 8, 4_110_719_672),
        (2, true, 4, 1_883_388_918),
        (1, false, 1, 3_502_025_719),
    ]
    .into_iter()
    .enumerate()
    {
        player.timed[TMD_CONFUSED as usize] = i16::from(case != 0);
        let actual = player_confuse_dir(
            &mut rng,
            &mut messages,
            &mut events,
            Some(&mut player),
            Some(&mut direction),
            case == 3,
        );
        assert_eq!(
            (actual, direction, rng.rand_value),
            (changed, expected, state)
        );
    }
}

/// Search for traps or secret doors
/// Rust ownership signature.
/// Port of `src/player-util.c:search:1676-1712`.
pub fn search(
    game_data: &mut GameData,
    game_state: &mut GameState,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    command_queue: &mut CommandQueue,
    event_bus: &mut EventBus,
) {
    use crate::cave::square::{square_issecretdoor, square_object};
    use crate::cave::view::no_light;
    use crate::gen::util::place_closed_door;
    use crate::list::player_timed::{TMD_BLIND, TMD_IMAGE};
    use crate::obj::chest::is_trapped_chest;
    use crate::obj::ignore::ignore_item_ok;
    use crate::types::slots;

    let Some(cave_id) = game_state.cave else {
        return;
    };
    let timed = |effect: i32| player.timed.get(effect as usize).copied().unwrap_or(0) != 0;
    if timed(TMD_BLIND) || no_light(game_state, player) || timed(TMD_CONFUSED) || timed(TMD_IMAGE) {
        return;
    }

    for y in player.grid.y - 1..=player.grid.y + 1 {
        for x in player.grid.x - 1..=player.grid.x + 1 {
            let grid = Loc { x, y };
            let cave = game_state.chunk(cave_id).expect("a level in play");
            if square_issecretdoor(game_data, cave, grid) {
                msg(
                    messages,
                    event_bus,
                    Some(c"You have found a secret door."),
                    &[],
                );
                place_closed_door(
                    game_data, player, rng, messages, event_bus, game_state, cave_id, grid,
                );
                disturb(command_queue, event_bus, game_state, Some(player));
            }

            let cave = game_state.chunk(cave_id).expect("a level in play");
            let mut item = square_object(cave, grid);
            while let Some(object) =
                item.and_then(|id| game_state.chunk(cave_id).and_then(|cave| cave.object(id)))
            {
                item = object.next;
                let Some((memory_id, known_id)) = player.cave.zip(object.known) else {
                    continue;
                };
                let Some(known) = game_state
                    .chunk(memory_id)
                    .and_then(|memory| memory.object(known_id))
                else {
                    continue;
                };
                if ignore_item_ok(
                    game_data,
                    game_state,
                    Some(player),
                    Some(object),
                    Some(known),
                ) || !is_trapped_chest(Some(object))
                    || known.pval == object.pval
                {
                    continue;
                }
                let pval = object.pval;
                msg(
                    messages,
                    event_bus,
                    Some(c"You have discovered a trap on the chest!"),
                    &[],
                );
                let memory = game_state
                    .chunk_mut(memory_id)
                    .expect("the remembered level");
                slots::get_mut(&mut memory.objects, usize::from(known_id.0))
                    .expect("the remembered chest")
                    .pval = pval;
                disturb(command_queue, event_bus, game_state, Some(player));
            }
        }
    }
}

/// Increment to the next or decrement to the preceding level
/// accounting for the stair skip value in constants
/// Keep in mind to check all intermediate level for unskippable
/// quests
/// Port of `src/player-util.c:dungeon_get_next_level:54-74`.
pub fn dungeon_get_next_level(
    game_data: &crate::types::state::GameData,
    mut p: Option<&mut crate::player::types::Player>,
    dlev: i32,
    added: i32,
) -> i32 {
    use crate::player::quest::is_quest;

    let max_depth = i32::from(game_data.constants.max_depth) - 1;
    let target_depth =
        (dlev + added * i32::from(game_data.constants.stair_skip)).clamp(0, max_depth.max(0));
    (dlev..=target_depth)
        .find(|&depth| is_quest(game_data, p.as_deref_mut(), depth))
        .unwrap_or(target_depth)
}
/// Set recall depth for a player recalling from town
/// Port of `src/player-util.c:player_set_recall_depth:79-93`.
pub fn player_set_recall_depth(
    game_data: &crate::types::state::GameData,
    p: Option<&mut crate::player::types::Player>,
) {
    use crate::list::options::OPT_BIRTH_FORCE_DESCEND;
    use crate::player::quest::is_quest;

    let Some(player) = p else {
        return;
    };
    let max_depth = i32::from(player.max_depth);
    if player.opts.opt[OPT_BIRTH_FORCE_DESCEND as usize]
        && max_depth < i32::from(game_data.constants.max_depth) - 1
        && !is_quest(game_data, Some(player), max_depth)
    {
        player.recall_depth = dungeon_get_next_level(game_data, Some(player), max_depth, 1) as i16;
    }
    player.recall_depth = player.recall_depth.max(1);
}

/// Change depth and schedule generation and autosave on arrival.
/// Port of `src/player-util.c:dungeon_change_level:141-156`.
pub fn dungeon_change_level(
    game_data: &mut GameData,
    game_state: &mut GameState,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    log: &mut dyn Log,
    daycount: &mut u16,
    dlev: i32,
) -> Result<(), Quit> {
    player.depth = dlev as i16;
    if dlev == 0 && *daycount != 0 {
        store_update(
            game_data, game_state, player, rng, messages, event_bus, log, daycount,
        )?;
    }
    player.upkeep.generate_level = true;
    player.upkeep.autosave = true;
    Ok(())
}

/// Check whether the player can read and optionally explain the first obstacle.
/// Port of `src/player-util.c:player_can_read:1166-1197`.
pub fn player_can_read(
    chunk: &Chunk<Object, Monster>,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    player: Option<&Player>,
    show_msg: bool,
) -> bool {
    use crate::cave::square::square_isseen;
    use crate::list::player_timed::{TMD_AMNESIA, TMD_BLIND, TMD_CONFUSED};

    let Some(player) = player else {
        return false;
    };
    let timed = |effect| {
        player
            .timed
            .get(effect as usize)
            .is_some_and(|&value| value != 0)
    };
    let failure = if timed(TMD_BLIND) {
        c"You can't see anything."
    } else if !square_isseen(chunk, player.grid) {
        c"You have no light to read by."
    } else if timed(TMD_CONFUSED) {
        c"You are too confused to read!"
    } else if timed(TMD_AMNESIA) {
        c"You can't remember how to read!"
    } else {
        return true;
    };
    if show_msg {
        crate::game::message::msg(messages, event_bus, Some(failure), &[]);
    }
    false
}

/// Check the read command, which can also release a commanded monster.
/// Port of `src/player-util.c:player_can_read_prereq:1264-1272`.
pub fn player_can_read_prereq(
    player: &Player,
    chunk: &Chunk<Object, Monster>,
    messages: &mut Messages,
    event_bus: &mut EventBus,
) -> bool {
    use crate::list::player_timed::TMD_COMMAND;

    player
        .timed
        .get(TMD_COMMAND as usize)
        .is_some_and(|&value| value != 0)
        || player_can_read(chunk, messages, event_bus, Some(player), true)
}

#[cfg(test)]
#[test]
fn reading_prerequisites_match_pinned_c() {
    use crate::base::bitflag::flag_on;
    use crate::cave::cave_new;
    use crate::game::message::{message_str, messages_init};
    use crate::list::player_timed::{TMD_AMNESIA, TMD_BLIND, TMD_COMMAND, TMD_CONFUSED, TMD_MAX};
    use crate::list::square_flags::SQUARE_SEEN;
    use crate::types::cave::SQUARE_SIZE;

    let mut state = GameState::default();
    let chunk = cave_new(&GameData::default(), &mut state, 1, 1).unwrap();
    let chunk = state.chunk_mut(chunk).unwrap();
    let mut player = Player {
        timed: vec![0; TMD_MAX as usize],
        ..Player::default()
    };
    let mut events = EventBus::default();
    let mut cases =
        include_str!("../../../parity/tests/fixtures/player-reading-prereq.tsv").lines();
    assert_eq!(cases.next(), Some("conditions\tmode\tallowed\tmessage"));
    for row in cases {
        let fields: Vec<&str> = row.split('\t').collect();
        let [conditions, mode, allowed, message] = fields.as_slice() else {
            panic!("invalid player reading row {row}");
        };
        let conditions: u8 = conditions.parse().unwrap();
        let mode: u8 = mode.parse().unwrap();
        player.timed[TMD_BLIND as usize] = i16::from(conditions & 1 != 0);
        player.timed[TMD_CONFUSED as usize] = i16::from(conditions & 4 != 0);
        player.timed[TMD_AMNESIA as usize] = i16::from(conditions & 8 != 0);
        player.timed[TMD_COMMAND as usize] = i16::from(mode == 3);
        chunk.squares[0][0].info.fill(0);
        if conditions & 2 == 0 {
            flag_on(&mut chunk.squares[0][0].info, SQUARE_SIZE, SQUARE_SEEN);
        }

        let mut messages = Messages::default();
        messages_init(&mut messages);
        let actual = if mode < 2 {
            player_can_read(chunk, &mut messages, &mut events, Some(&player), mode == 1)
        } else {
            player_can_read_prereq(&player, chunk, &mut messages, &mut events)
        };
        assert_eq!(actual, *allowed == "1", "{row}");
        let actual_message = message_str(&messages, 0).to_str().unwrap();
        assert_eq!(
            actual_message,
            if *message == "-" { "" } else { message },
            "{row}"
        );
    }
}

/// Ask which visited level to recall to when persistent levels offer a choice.
/// Port of `src/player-util.c:player_get_recall_depth:100-136`.
pub fn player_get_recall_depth(
    chunk_list: &crate::types::state::ChunkList,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &GameState,
    ui: &mut dyn crate::types::state::Ui,
    p: Option<&mut Player>,
) -> bool {
    use crate::game::input::get_quantity;
    use crate::list::options::OPT_BIRTH_FORCE_DESCEND;

    let Some(player) = p else {
        return false;
    };
    if player.max_depth <= 0 || player.opts.opt[OPT_BIRTH_FORCE_DESCEND as usize] {
        return true;
    }
    let prompt = c"Which level do you wish to return to (0 to cancel)? ";
    loop {
        let depth = get_quantity(ui, Some(prompt), i32::from(player.max_depth));
        if depth == 0 {
            return false;
        }
        if chunk_list.ids.iter().any(|&id| {
            game_state
                .chunk(id)
                .is_some_and(|chunk| chunk.depth == depth)
        }) {
            player.recall_depth = depth as i16;
            return true;
        }
        msg(
            messages,
            event_bus,
            Some(c"You must choose a level you have previously visited."),
            &[],
        );
    }
}

#[test]
fn persistent_recall_prompt_matches_pinned_c() {
    use crate::cave::cave_new;
    use crate::game::message::{message_count, message_str, messages_init};
    use crate::gen::chunk::chunk_list_add;
    use crate::list::options::OPT_BIRTH_FORCE_DESCEND;
    use crate::types::state::{ChunkList, Ui};
    use std::ffi::CStr;
    use std::fmt::Write;

    struct PromptUi<'a> {
        answers: &'a [i32],
        trace: &'a mut String,
    }

    impl Ui for PromptUi<'_> {
        fn get_quantity(&mut self, prompt: Option<&CStr>, maximum: i32) -> i32 {
            let answer = match self.answers.split_first() {
                Some((&answer, rest)) => {
                    self.answers = rest;
                    answer.min(maximum)
                }
                None => 0,
            };
            let prompt = prompt.unwrap().to_str().unwrap();
            writeln!(self.trace, "Q\t{maximum}\t{prompt}\t{answer}").unwrap();
            answer
        }
    }

    let mut actual = String::new();
    let mut state = GameState::default();
    let mut list = ChunkList::default();
    for depth in [2, 5, 14, 2] {
        let chunk = cave_new(&GameData::default(), &mut state, 1, 1).unwrap();
        state.chunk_mut(chunk).unwrap().depth = depth;
        chunk_list_add(&mut list, chunk);
    }
    let cases: [(i16, bool, &[i32]); 8] = [
        (0, false, &[5]),
        (14, true, &[5]),
        (14, false, &[0]),
        (14, false, &[5]),
        (14, false, &[8, 3, 0]),
        (14, false, &[8, 2]),
        (14, false, &[999]),
        (-1, false, &[5]),
    ];
    for (scenario, (max_depth, force, answers)) in cases.into_iter().enumerate() {
        let mut player = Player {
            max_depth,
            recall_depth: 8,
            ..Player::default()
        };
        player.opts.opt[OPT_BIRTH_FORCE_DESCEND as usize] = force;
        let mut messages = Messages::default();
        messages_init(&mut messages);
        writeln!(actual, "C\t{scenario}").unwrap();
        let accepted = player_get_recall_depth(
            &list,
            &mut messages,
            &mut EventBus::default(),
            &state,
            &mut PromptUi {
                answers,
                trace: &mut actual,
            },
            Some(&mut player),
        );
        let count = message_count(&messages, 0);
        let last = message_str(&messages, 0).to_str().unwrap();
        writeln!(
            actual,
            "R\t{}\t{}\t{count}\t{last}\tend",
            u8::from(accepted),
            player.recall_depth
        )
        .unwrap();
    }
    let expected = include_str!("../../../parity/tests/fixtures/persistent-recall-prompt.tsv");
    assert_eq!(actual, expected);
}

/// Apply hitpoint damage and handle the player's warnings and death.
/// Port of `src/player-util.c:take_hit:197-276`.
pub fn take_hit(
    rng: &mut Rng,
    messages: &mut Messages,
    command_queue: &mut CommandQueue,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    ui: &mut dyn crate::types::state::Ui,
    p: &mut Player,
    dam: i32,
    kb_str: &std::ffi::CStr,
) {
    use crate::base::util::my_strcpy;
    use crate::game::input::get_check;
    use crate::game::message::{bell, msgt};
    use crate::list::message::{MSG_DEATH, MSG_HITPOINT_WARN};
    use crate::list::options::OPT_CHEAT_LIVE;
    use crate::list::player_timed::TMD_BLOODLUST;
    use crate::types::event::GameEventType::{EVENT_CHEAT_DEATH, EVENT_MESSAGE_FLUSH};

    let old_hp = i32::from(p.chp);
    let warning = i32::from(p.mhp) * i32::from(p.opts.hitpoint_warn) / 10;
    if p.is_dead || dam <= 0 {
        return;
    }

    disturb(command_queue, event_bus, game_state, Some(p));
    p.chp = p.chp.wrapping_sub(dam as i16);
    if flag_has(&p.state.pflags, PF_SIZE, PF_COMBAT_REGEN)
        && !matches!(
            kb_str.to_bytes(),
            b"poison" | b"a fatal wound" | b"starvation"
        )
        && p.mhp != 0
    {
        let mana_per_hp = (i32::from(p.msp.max(10)) * RESOURCE_UNIT) / i32::from(p.mhp);
        player_adjust_mana_precise(Some(p), mana_per_hp.wrapping_mul(dam));
    }
    p.upkeep.redraw |= PR_HP;

    if p.chp < 0 {
        let bloodlust = p.timed.get(TMD_BLOODLUST as usize).copied().unwrap_or(0);
        if bloodlust != 0 && i32::from(p.chp) + i32::from(bloodlust) + i32::from(p.lev) >= 0 {
            if rng.randint0(10) != 0 {
                msg(
                    messages,
                    event_bus,
                    Some(c"Your lust for blood keeps you alive!"),
                    &[],
                );
            } else {
                msg(
                    messages,
                    event_bus,
                    Some(c"So great was his prowess and skill in warfare, the Elves said: "),
                    &[],
                );
                msg(
                    messages,
                    event_bus,
                    Some(c"'The Mormegil cannot be slain, save by mischance.'"),
                    &[],
                );
            }
        } else {
            let capacity = p.died_from.0.len();
            my_strcpy(&mut p.died_from.0, kb_str, capacity);
            if (p.wizard || p.opts.opt[OPT_CHEAT_LIVE as usize]) && !get_check(ui, Some(c"Die? ")) {
                event_signal(event_bus, EVENT_CHEAT_DEATH);
            } else {
                msgt(
                    p,
                    messages,
                    event_bus,
                    MSG_DEATH as u32,
                    Some(c"You die."),
                    &[],
                );
                event_signal(event_bus, EVENT_MESSAGE_FLUSH);
                p.total_winner = 0;
                p.is_dead = true;
                return;
            }
        }
    }

    if i32::from(p.chp) < warning {
        if old_hp > warning {
            bell(event_bus);
        }
        msgt(
            p,
            messages,
            event_bus,
            MSG_HITPOINT_WARN as u32,
            Some(c"*** LOW HITPOINT WARNING! ***"),
            &[],
        );
        event_signal(event_bus, EVENT_MESSAGE_FLUSH);
    }
}

#[test]
fn player_damage_matches_pinned_c() {
    use crate::base::bitflag::flag_on;
    use crate::base::util::my_strcpy;
    use crate::game::event::event_add_handler;
    use crate::game::message::{message_str, message_type, messages_init, messages_num};
    use crate::list::options::{OPT_CHEAT_LIVE, OPT_USE_SOUND};
    use crate::list::player_timed::{TMD_BLOODLUST, TMD_COUNT};
    use crate::types::event::GameEventType::{
        EVENT_BELL, EVENT_CHEAT_DEATH, EVENT_MESSAGE, EVENT_MESSAGE_FLUSH, EVENT_SOUND,
    };
    use crate::types::event::{GameEventData, GameEventType};
    use crate::types::misc::HostDataId;
    use crate::types::state::Ui;
    use std::cell::RefCell;
    use std::ffi::{CStr, CString};
    use std::fmt::Write as _;

    const DEAD: u8 = 1;
    const REGEN: u8 = 2;
    const WIZARD: u8 = 4;
    const CHEAT: u8 = 8;
    const ACCEPT: u8 = 16;
    const RUNNING: u8 = 32;
    const SOUND: u8 = 64;

    thread_local! {
        static TRACE: RefCell<String> = const { RefCell::new(String::new()) };
    }

    struct Frontend(bool);

    impl Ui for Frontend {
        fn get_check(&mut self, prompt: Option<&CStr>) -> bool {
            let prompt = prompt.unwrap().to_str().unwrap();
            TRACE.with_borrow_mut(|trace| writeln!(trace, "P\t{prompt}\t!").unwrap());
            self.0
        }
    }

    fn record_event(
        event: GameEventType,
        _data: Option<&mut GameEventData>,
        _user: Option<HostDataId>,
    ) {
        TRACE.with_borrow_mut(|trace| writeln!(trace, "E\t{}", event as i32).unwrap());
    }

    let long_cause = CString::new("x".repeat(95)).unwrap();
    let ordinary_cause = c"blunt damage";
    let lava = c"lava";
    let cases = [
        ("zero", 20, 12, 0, 0, RUNNING, 17, ordinary_cause),
        ("negative", 20, 12, -5, 0, REGEN, 17, ordinary_cause),
        (
            "already-dead",
            20,
            12,
            10,
            0,
            DEAD | RUNNING,
            17,
            ordinary_cause,
        ),
        ("exact-zero", 15, 12, 15, 0, 0, 17, ordinary_cause),
        ("equal-warning", 51, 12, 1, 0, 0, 17, ordinary_cause),
        ("new-warning", 51, 12, 2, 0, SOUND, 17, ordinary_cause),
        ("below-warning", 49, 12, 1, 0, 0, 17, ordinary_cause),
        ("old-equals-warning", 50, 12, 1, 0, 0, 17, ordinary_cause),
        ("regen", 85, 12, 6, 0, REGEN, 17, ordinary_cause),
        ("regen-minimum", 85, 5, 6, 0, REGEN, 17, ordinary_cause),
        ("regen-clamp", 85, 2, 20, 0, REGEN, 17, ordinary_cause),
        ("poison", 85, 12, 9, 0, REGEN, 17, c"poison"),
        ("wound", 85, 12, 9, 0, REGEN, 17, c"a fatal wound"),
        ("starvation", 85, 12, 9, 0, REGEN, 17, c"starvation"),
        ("ordinary-death", 4, 12, 5, 0, SOUND, 17, lava),
        ("wizard-accept", 4, 12, 5, 0, WIZARD | ACCEPT, 17, lava),
        ("wizard-decline", 4, 12, 5, 0, WIZARD, 17, lava),
        ("cheat-decline", 4, 12, 5, 0, CHEAT, 17, lava),
        ("bloodlust", 4, 12, 6, 3, 0, 17, lava),
        ("bloodlust-quoted", 4, 12, 6, 3, 0, 0, lava),
        ("bloodlust-overkill", 4, 12, 16, 3, 0, 17, lava),
        ("long-cause", 4, 12, 5, 0, 0, 17, long_cause.as_c_str()),
        (
            "interrupt-running",
            80,
            12,
            5,
            0,
            RUNNING,
            17,
            ordinary_cause,
        ),
    ];
    let mut actual = String::new();
    for (scenario, hp, mana, damage, bloodlust, flags, seed, cause) in cases {
        let mut player = Player {
            lev: 7,
            mhp: 100,
            chp: hp,
            chp_frac: 13,
            msp: mana,
            csp: 1,
            csp_frac: 59,
            total_winner: 1,
            timed: vec![0; TMD_COUNT],
            is_dead: flags & DEAD != 0,
            wizard: flags & WIZARD != 0,
            ..Player::default()
        };
        player.opts.hitpoint_warn = 5;
        player.opts.opt[OPT_CHEAT_LIVE as usize] = flags & CHEAT != 0;
        player.opts.opt[OPT_USE_SOUND as usize] = flags & SOUND != 0;
        if flags & REGEN != 0 {
            flag_on(&mut player.state.pflags, PF_SIZE, PF_COMBAT_REGEN);
        }
        if flags & RUNNING != 0 {
            player.upkeep.running = 4;
            player.upkeep.resting = 3;
        }
        player.timed[TMD_BLOODLUST as usize] = bloodlust;
        let capacity = player.died_from.0.len();
        my_strcpy(&mut player.died_from.0, c"old cause", capacity);
        let mut events = EventBus::default();
        for kind in [
            EVENT_INPUT_FLUSH,
            EVENT_PLAYERMOVED,
            EVENT_MAP,
            EVENT_MESSAGE,
            EVENT_SOUND,
            EVENT_BELL,
            EVENT_MESSAGE_FLUSH,
            EVENT_CHEAT_DEATH,
        ] {
            event_add_handler(&mut events, kind, record_event, None);
        }
        let mut messages = Messages::default();
        messages_init(&mut messages);
        let mut rng = Rng::default();
        rng.rand_value = seed;
        writeln!(actual, "C\t{scenario}").unwrap();
        take_hit(
            &mut rng,
            &mut messages,
            &mut CommandQueue::default(),
            &mut events,
            &mut GameState::default(),
            &mut Frontend(flags & ACCEPT != 0),
            &mut player,
            damage,
            cause,
        );
        actual.push_str(&TRACE.with_borrow_mut(std::mem::take));
        let died_from = CStr::from_bytes_until_nul(&player.died_from.0)
            .unwrap()
            .to_str()
            .unwrap();
        writeln!(
            actual,
            "R\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{died_from}",
            player.chp,
            player.chp_frac,
            player.csp,
            player.csp_frac,
            u8::from(player.is_dead),
            player.total_winner,
            player.upkeep.redraw,
            player.upkeep.update,
            player.upkeep.running,
            player.upkeep.resting,
            rng.rand_value,
        )
        .unwrap();
        for age in (0..messages_num(&messages)).rev() {
            let description = message_str(&messages, age).to_str().unwrap();
            writeln!(
                actual,
                "M\t{}\t{description}\t!",
                message_type(&messages, age)
            )
            .unwrap();
        }
    }
    let expected = include_str!("../../../parity/tests/fixtures/player-damage.tsv");
    for (index, (got, want)) in actual.lines().zip(expected.lines()).enumerate() {
        assert_eq!(got, want, "trace line {}", index + 1);
    }
    assert_eq!(actual, expected);
}

/// Dispatch an attack against the first eligible adjacent monster from a random start.
/// Port of `src/player-util.c:player_attack_random_monster:794-813`.
pub fn player_attack_random_monster(
    context: &mut crate::player::timed::PlayerTimedContext<'_>,
    attack_grid: &mut dyn FnMut(&mut crate::player::timed::PlayerTimedContext<'_>, Loc),
) -> bool {
    use crate::base::types::loc_sum;
    use crate::cave::DDGRID_DDD;
    use crate::mon::predicate::monster_is_camouflaged;

    let start = context.rng.randint0(8) as usize;
    if context.player.timed[TMD_CONFUSED as usize] != 0 {
        return false;
    }
    let Some(cave) = context.state.cave.and_then(|id| context.state.chunk(id)) else {
        return false;
    };

    for offset in 0..8 {
        let grid = loc_sum(context.player.grid, DDGRID_DDD[(start + offset) % 8]);
        if square_monster(cave, grid).is_some_and(|mon| !monster_is_camouflaged(Some(mon))) {
            context.player.upkeep.energy_use = i32::from(context.data.constants.move_energy);
            msg(
                &mut context.state.messages,
                context.events,
                Some(c"You angrily lash out at a nearby foe!"),
                &[],
            );
            attack_grid(context, grid);
            return true;
        }
    }
    false
}

#[test]
fn random_adjacent_attack_matches_pinned_c() {
    use crate::base::bitflag::flag_on;
    use crate::base::types::{loc, loc_sum};
    use crate::cave::square::square_in_bounds;
    use crate::cave::{cave_new, DDGRID_DDD};
    use crate::game::message::{message_str, messages_init, messages_num};
    use crate::list::mon_temp_flags::MFLAG_CAMOUFLAGE;
    use crate::list::player_timed::TMD_MAX;
    use crate::mon::types::MFLAG_SIZE;
    use crate::player::timed::PlayerTimedContext;
    use crate::player::types::PlayerUpkeep;
    use crate::types::misc::{AngbandConstants, MonsterRaceId};
    use std::fmt::Write;

    let expected = include_str!("../../../parity/tests/fixtures/random-adjacent-attack.tsv");
    let mut actual = String::new();
    let mut data = GameData {
        constants: AngbandConstants {
            level_monster_max: 12,
            move_energy: 83,
            ..AngbandConstants::default()
        },
        ..GameData::default()
    };
    let mut rng = Rng::default();
    for row in expected.lines() {
        let mut fields = row.split('\t');
        let seed: u32 = fields.next().unwrap().parse().unwrap();
        let mode: usize = fields.next().unwrap().parse().unwrap();
        let confused: i16 = fields.next().unwrap().parse().unwrap();
        let origin = if mode == 5 { loc(0, 0) } else { loc(2, 2) };
        let mut player = Player {
            grid: origin,
            timed: vec![0; TMD_MAX as usize],
            upkeep: Box::new(PlayerUpkeep {
                energy_use: 37,
                ..PlayerUpkeep::default()
            }),
            ..Player::default()
        };
        player.timed[TMD_CONFUSED as usize] = confused;
        let mut state = GameState::default();
        messages_init(&mut state.messages);
        let cave_id = cave_new(&data, &mut state, 5, 5).unwrap();
        state.cave = Some(cave_id);
        let cave = state.chunk_mut(cave_id).unwrap();
        let mut slot = 1;
        for (index, step) in DDGRID_DDD.iter().take(8).enumerate() {
            let grid = loc_sum(origin, *step);
            if !square_in_bounds(cave, grid) || mode == 0 || (mode == 1 && index != 4) {
                continue;
            }
            let mut monster = Monster {
                race: (mode != 4 || index == 6).then_some(MonsterRaceId(0)),
                grid,
                midx: slot,
                ..Monster::default()
            };
            if mode == 3 || (mode == 2 && index % 2 == 0) {
                flag_on(&mut monster.mflag, MFLAG_SIZE, MFLAG_CAMOUFLAGE);
            }
            cave.monsters[slot as usize] = Some(monster);
            square_set_mon(cave, grid, slot);
            slot += 1;
        }

        let mut commands = CommandQueue::default();
        let mut events = EventBus::default();
        rng.rand_value = seed;
        let mut context = PlayerTimedContext {
            data: &mut data,
            state: &mut state,
            player: &mut player,
            rng: &mut rng,
            commands: &mut commands,
            events: &mut events,
        };
        let mut selected = loc(-1, -1);
        let mut calls = 0;
        let mut energy_at_attack = -1;
        let mut messages_at_attack = 0;
        let result = player_attack_random_monster(&mut context, &mut |context, grid| {
            selected = grid;
            calls += 1;
            energy_at_attack = context.player.upkeep.energy_use;
            messages_at_attack = messages_num(&context.state.messages);
        });
        let count = messages_num(&state.messages);
        let message = if count > 0 {
            message_str(&state.messages, 0).to_str().unwrap()
        } else {
            "-"
        };
        writeln!(
            actual,
            "{seed}\t{mode}\t{confused}\t{}\t{calls}\t{}\t{}\t{energy_at_attack}\t{messages_at_attack}\t{}\t{count}\t{message}\t{}",
            u8::from(result), selected.x, selected.y, player.upkeep.energy_use, rng.randint0(100_000),
        )
        .unwrap();
    }
    assert_eq!(actual, expected);
}

/// Apply the selected over-exertion effects in their roll order.
/// Port of `src/player-util.c:player_over_exert:820-902`.
pub fn player_over_exert(
    context: &mut crate::player::timed::PlayerTimedContext<'_>,
    hooks: &mut dyn crate::player::timed::PlayerTimedHooks,
    ui: &mut dyn crate::types::state::Ui,
    flag: i32,
    chance: i32,
    amount: i32,
) {
    use crate::list::options::OPT_SHOW_DAMAGE;
    use crate::list::player_timed::{TMD_IMAGE, TMD_SCRAMBLE, TMD_SLOW};
    use crate::list::stats::STAT_CON;
    use crate::player::player_stat_dec;
    use crate::player::timed::{player_inc_timed, with_game_messages};
    use crate::types::state::VariadicArg::Signed;

    if chance <= 0 {
        return;
    }
    if flag & PY_EXERT_CON != 0 && context.rng.randint0(100) < chance {
        let permanent = context.rng.randint0(100) < chance / 2 && chance >= 50;
        msg(
            &mut context.state.messages,
            context.events,
            Some(c"You have damaged your health!"),
            &[],
        );
        player_stat_dec(Some(context.player), STAT_CON, permanent);
    }

    for (effect, timer, check_resistance, message) in [
        (
            PY_EXERT_FAINT,
            TMD_PARALYZED,
            false,
            Some(c"You faint from the effort!"),
        ),
        (PY_EXERT_SCRAMBLE, TMD_SCRAMBLE, true, None),
        (
            PY_EXERT_CUT,
            TMD_CUT,
            false,
            Some(c"Wounds appear on your body!"),
        ),
        (PY_EXERT_CONF, TMD_CONFUSED, true, None),
        (PY_EXERT_HALLU, TMD_IMAGE, true, None),
        (
            PY_EXERT_SLOW,
            TMD_SLOW,
            false,
            Some(c"You feel suddenly lethargic."),
        ),
    ] {
        if flag & effect == 0 || context.rng.randint0(100) >= chance {
            continue;
        }
        if let Some(message) = message {
            msg(
                &mut context.state.messages,
                context.events,
                Some(message),
                &[],
            );
        }
        let duration = context.rng.randint1(amount);
        player_inc_timed(
            context,
            hooks,
            timer,
            duration,
            true,
            true,
            check_resistance,
        );
    }

    if flag & PY_EXERT_HP != 0 && context.rng.randint0(100) < chance {
        let damage =
            player_apply_damage_reduction(Some(context.player), context.rng.randint1(amount));
        let show_damage = damage > 0 && context.player.opts.opt[OPT_SHOW_DAMAGE as usize];
        with_game_messages(context, |context, messages| {
            if show_damage {
                msg(
                    messages,
                    context.events,
                    Some(c"You cry out in sudden pain! (%d)"),
                    &[Signed(i64::from(damage))],
                );
            } else {
                msg(
                    messages,
                    context.events,
                    Some(c"You cry out in sudden pain!"),
                    &[],
                );
            }
            take_hit(
                context.rng,
                messages,
                context.commands,
                context.events,
                context.state,
                ui,
                context.player,
                damage,
                c"over-exertion",
            );
        });
    }
}

#[test]
fn player_over_exertion_matches_pinned_c() {
    use crate::base::bitflag::flag_on;
    use crate::data::gamedata::GameSeeds;
    use crate::game::event::event_add_handler;
    use crate::game::message::{message_str, message_type, messages_init, messages_num};
    use crate::list::object_flags::{OF_FREE_ACT, OF_PROT_CONF};
    use crate::list::options::OPT_SHOW_DAMAGE;
    use crate::list::player_timed::{TMD_COUNT, TMD_IMAGE, TMD_SCRAMBLE, TMD_SLOW};
    use crate::player::calcs::PlayerDisplay;
    use crate::player::timed::{LivePlayerTimedHooks, PlayerTimedContext};
    use crate::player::types::{PlayerClassId, PlayerRaceId, PlayerShapeId};
    use crate::types::event::GameEventType::{EVENT_BELL, EVENT_MESSAGE};
    use crate::types::event::{GameEventData, GameEventType};
    use crate::types::misc::HostDataId;
    use crate::types::state::{Paths, Ui};
    use std::cell::RefCell;
    use std::ffi::{CStr, CString};
    use std::fmt::Write as _;
    use std::path::Path;

    thread_local! {
        static TRACE: RefCell<String> = const { RefCell::new(String::new()) };
    }
    fn record_event(kind: GameEventType, _: Option<&mut GameEventData>, _: Option<HostDataId>) {
        TRACE.with_borrow_mut(|text| writeln!(text, "E\t{}", kind as i32).unwrap());
    }
    struct Frontend;
    impl Ui for Frontend {}

    let gamedata = Path::new(env!("CARGO_MANIFEST_DIR")).join("../engine/angband/lib/gamedata");
    let paths = Paths {
        gamedata: CString::new(gamedata.as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let mut data = GameData::load(&paths, GameSeeds::default()).unwrap().0;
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
    let shape = data
        .shapes
        .records
        .iter()
        .position(|shape| shape.name.as_deref() == Some(c"normal"))
        .unwrap();
    let pinned = include_str!("../../../parity/tests/fixtures/player-over-exertion.tsv");
    let mut actual = String::new();
    for row in pinned.lines().filter(|row| row.starts_with("C\t")) {
        let fields: Vec<_> = row.split('\t').collect();
        let ["C", _, flag, chance, amount, seed, hp, modifiers] = fields.as_slice() else {
            panic!("Invalid case {row}");
        };
        let parse = |text: &str| text.parse::<i32>().unwrap();
        let modifiers = parse(modifiers);
        let mut player = Player {
            race: Some(PlayerRaceId(race as u32)),
            r#class: Some(PlayerClassId(class as u32)),
            shape: Some(PlayerShapeId(shape as i32)),
            timed: vec![0; TMD_COUNT],
            obj_k: Some(Box::default()),
            grid: Loc { x: 1, y: 1 },
            lev: 1,
            mhp: 100,
            chp: parse(hp) as i16,
            chp_frac: 13,
            total_winner: 1,
            stat_cur: std::array::from_fn(|index| 11 + index as i16),
            stat_max: std::array::from_fn(|index| 16 + index as i16),
            stat_map: std::array::from_fn(|index| index as i16),
            ..Player::default()
        };
        player.player_hp[0] = 100;
        player.opts.opt[OPT_SHOW_DAMAGE as usize] = modifiers & 1 != 0;
        for (mask, flag) in [(2, OF_FREE_ACT), (4, OF_PROT_CONF)] {
            if modifiers & mask != 0 {
                flag_on(&mut player.state.flags, OF_SIZE, flag);
            }
        }
        if modifiers & 8 != 0 {
            player.state.dam_red = 50;
        }
        if modifiers & 16 != 0 {
            player.state.perc_dam_red = 35;
        }
        if modifiers & 32 != 0 {
            player.timed[TMD_INVULN as usize] = 10;
        }
        let mut state = GameState::default();
        state.cave = crate::cave::cave_new(&data, &mut state, 3, 3);
        player.cave = crate::cave::cave_new(&data, &mut state, 3, 3);
        messages_init(&mut state.messages);
        let mut rng = Rng::default();
        rng.rand_value = seed.parse().unwrap();
        let mut events = EventBus::default();
        for kind in [EVENT_INPUT_FLUSH, EVENT_MESSAGE, EVENT_BELL] {
            event_add_handler(&mut events, kind, record_event, None);
        }
        let mut hooks = LivePlayerTimedHooks::for_timed_table(PlayerDisplay {
            character_generated: false,
            map_is_visible: &|| false,
        });
        writeln!(actual, "{row}").unwrap();
        player_over_exert(
            &mut PlayerTimedContext {
                data: &mut data,
                state: &mut state,
                player: &mut player,
                rng: &mut rng,
                commands: &mut CommandQueue::default(),
                events: &mut events,
            },
            &mut hooks,
            &mut Frontend,
            parse(flag),
            parse(chance),
            parse(amount),
        );
        actual.push_str(&TRACE.with_borrow_mut(std::mem::take));
        let died_from = CStr::from_bytes_until_nul(&player.died_from.0)
            .unwrap()
            .to_str()
            .unwrap();
        writeln!(
            actual,
            "R\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{died_from}\t!",
            player.chp,
            player.chp_frac,
            u8::from(player.is_dead),
            player.total_winner,
            player.upkeep.update,
            player.upkeep.redraw,
            rng.rand_value
        )
        .unwrap();
        actual.push('T');
        for timer in [
            TMD_PARALYZED,
            TMD_SCRAMBLE,
            TMD_CUT,
            TMD_CONFUSED,
            TMD_IMAGE,
            TMD_SLOW,
        ] {
            write!(actual, "\t{}", player.timed[timer as usize]).unwrap();
        }
        actual.push('\n');
        for index in 0..STAT_MAX {
            writeln!(
                actual,
                "S\t{index}\t{}\t{}\t{}",
                player.stat_cur[index], player.stat_max[index], player.stat_map[index]
            )
            .unwrap();
        }
        for index in (0..messages_num(&state.messages)).rev() {
            let kind = message_type(&state.messages, index);
            let message = message_str(&state.messages, index).to_str().unwrap();
            writeln!(actual, "M\t{kind}\t{message}\t!").unwrap();
        }
    }
    for (index, (got, expected)) in actual.lines().zip(pinned.lines()).enumerate() {
        assert_eq!(got, expected, "record {}", index + 1);
    }
    assert_eq!(actual.lines().count(), pinned.lines().count());
}

/// Take care of bookkeeping after moving the player with monster_swap().
///
/// \param p is the player that was moved.
/// \param eval_trap will, if true, cause evaluation (possibly affecting the
/// player) of the traps in the grid.
/// \param is_involuntary will, if true, do appropriate actions (flush the
/// command queue) for a move not expected by the player.
/// Port of `src/player-util.c:player_handle_post_move:1594-1631`.
pub fn player_handle_post_move(
    paths: &crate::types::state::Paths,
    context: &mut crate::player::timed::PlayerTimedContext<'_>,
    messages: &mut crate::types::state::Messages,
    target: &mut crate::types::target::Target,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    timed_hooks: &mut dyn crate::player::timed::PlayerTimedHooks,
    eval_trap: bool,
    is_involuntary: bool,
) {
    use crate::cave::square::{
        square, square_isdisabledtrap, square_isplayertrap, square_isshop, square_know_pile,
    };
    use crate::cave::trap::hit_trap;
    use crate::cave::view::update_view;
    use crate::game::cmd::core::cmdq_flush;
    use crate::game::event::{event_remove_handler_type, event_signal};
    use crate::list::terrain::FEAT_HOME;
    use crate::types::event::GameEventType::{
        EVENT_ENTER_STORE, EVENT_LEAVE_STORE, EVENT_USE_STORE,
    };

    let Some(cave_id) = context.state.cave else {
        return;
    };
    let grid = context.player.grid;
    let (is_shop, feat) = {
        let Some(cave) = context.state.chunk(cave_id) else {
            return;
        };
        let is_shop = square_isshop(context.data, cave, grid);
        let feat = square(cave, grid).map_or(0, |sq| sq.feat);
        (is_shop, feat)
    };

    /* Handle store doors, or notice objects */
    if is_shop {
        if player_is_shapechanged(&context.data.shapes.records, Some(context.player)) {
            if i32::from(feat) != FEAT_HOME {
                crate::game::message::msg(
                    messages,
                    context.events,
                    Some(c"There is a scream and the door slams shut!"),
                    &[],
                );
            }
            return;
        }
        disturb(
            context.commands,
            context.events,
            context.state,
            Some(context.player),
        );
        if is_involuntary {
            cmdq_flush(context.commands);
        }
        event_signal(context.events, EVENT_ENTER_STORE);
        event_remove_handler_type(context.events, EVENT_ENTER_STORE);
        event_signal(context.events, EVENT_USE_STORE);
        event_remove_handler_type(context.events, EVENT_USE_STORE);
        event_signal(context.events, EVENT_LEAVE_STORE);
        event_remove_handler_type(context.events, EVENT_LEAVE_STORE);
    } else {
        if is_involuntary {
            cmdq_flush(context.commands);
        }
        square_know_pile(
            context.data,
            context.state,
            context.player,
            context.rng,
            messages,
            context.events,
            cave_id,
            grid,
            None,
        );
    }

    /* Discover invisible traps, set off visible ones */
    let should_hit_trap = eval_trap
        && context.state.chunk(cave_id).is_some_and(|cave| {
            square_isplayertrap(cave, grid) && !square_isdisabledtrap(cave, grid)
        });
    if should_hit_trap {
        hit_trap(
            paths,
            context,
            messages,
            target,
            ui,
            log,
            timed_hooks,
            grid,
            0,
        );
    }

    /* Update view and search */
    update_view(
        context.data,
        context.state,
        context.rng,
        messages,
        context.events,
        cave_id,
        context.player,
    );
    search(
        context.data,
        context.state,
        context.player,
        context.rng,
        messages,
        context.commands,
        context.events,
    );
}

/// Return true if the player can fire something with a launcher.
///
/// \param p is the player
/// \param show_msg should be set to true if a failure message should be
/// displayed.
/// Port of `src/player-util.c:player_can_fire:1206-1218`.
pub fn player_can_fire(
    slots: &[crate::player::types::EquipSlot],
    messages: &mut Messages,
    event_bus: &mut EventBus,
    p: Option<&Player>,
    show_msg: bool,
) -> bool {
    let Some(player) = p else {
        return false;
    };
    let obj = equipped_item_by_slot_name(slots, player, c"shooting");

    /* Require a usable launcher */
    if obj.is_none() || player.state.ammo_tval == 0 {
        if show_msg {
            msg(
                messages,
                event_bus,
                Some(c"You have nothing to fire with."),
                &[],
            );
        }
        return false;
    }

    true
}

/// Return true if the player can refuel their light source.
///
/// \param p is the player
/// \param show_msg should be set to true if a failure message should be
/// displayed.
/// Port of `src/player-util.c:player_can_refuel:1227-1240`.
pub fn player_can_refuel(
    slots: &[crate::player::types::EquipSlot],
    messages: &mut Messages,
    event_bus: &mut EventBus,
    p: Option<&Player>,
    show_msg: bool,
) -> bool {
    use crate::base::bitflag::flag_has;
    use crate::list::object_flags::OF_TAKES_FUEL;
    use crate::types::misc::OF_SIZE;

    let Some(player) = p else {
        return false;
    };
    if let Some(obj) =
        equipped_item_by_slot_name(slots, player, c"light").and_then(|id| player.gear_object(id))
    {
        if flag_has(&obj.flags, OF_SIZE, OF_TAKES_FUEL) {
            return true;
        }
    }

    if show_msg {
        msg(
            messages,
            event_bus,
            Some(c"Your light cannot be refuelled."),
            &[],
        );
    }

    false
}

/// Prerequisite function for command. See struct cmd_info in ui-input.h and
/// it's use in ui-game.c.
/// Port of `src/player-util.c:player_can_fire_prereq:1278-1281`.
pub fn player_can_fire_prereq(
    slots: &[crate::player::types::EquipSlot],
    player: &Player,
    messages: &mut Messages,
    event_bus: &mut EventBus,
) -> bool {
    player_can_fire(slots, messages, event_bus, Some(player), true)
}

/// Prerequisite function for command. See struct cmd_info in ui-input.h and
/// it's use in ui-game.c.
/// Port of `src/player-util.c:player_can_refuel_prereq:1287-1290`.
pub fn player_can_refuel_prereq(
    slots: &[crate::player::types::EquipSlot],
    player: &Player,
    messages: &mut Messages,
    event_bus: &mut EventBus,
) -> bool {
    player_can_refuel(slots, messages, event_bus, Some(player), true)
}

/// Return true if the player can cast a spell.
///
/// \param p is the player
/// \param show_msg should be set to true if a failure message should be
/// displayed.
/// Port of `src/player-util.c:player_can_cast:1087-1111`.
pub fn player_can_cast(
    game_data: &GameData,
    chunk: &Chunk<Object, Monster>,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    p: Option<&Player>,
    show_msg: bool,
) -> bool {
    use crate::cave::square::square_isseen;
    use crate::list::player_timed::{TMD_BLIND, TMD_CONFUSED};

    let Some(player) = p else {
        return false;
    };
    let total_spells = player
        .class
        .and_then(|id| game_data.classes.records.get(id.0 as usize))
        .map_or(0, |class| class.magic.total_spells);
    if total_spells == 0 {
        if show_msg {
            msg(
                messages,
                event_bus,
                Some(c"You cannot pray or produce magics."),
                &[],
            );
        }
        return false;
    }

    if player.timed[TMD_BLIND as usize] != 0 || !square_isseen(chunk, player.grid) {
        if show_msg {
            msg(messages, event_bus, Some(c"You cannot see!"), &[]);
        }
        return false;
    }

    if player.timed[TMD_CONFUSED as usize] != 0 {
        if show_msg {
            msg(messages, event_bus, Some(c"You are too confused!"), &[]);
        }
        return false;
    }

    true
}

/// Return true if the player can study a spell.
///
/// \param p is the player
/// \param show_msg should be set to true if a failure message should be
/// displayed.
/// Port of `src/player-util.c:player_can_study:1120-1157`.
pub fn player_can_study(
    game_data: &GameData,
    chunk: &Chunk<Object, Monster>,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    p: Option<&Player>,
    show_msg: bool,
) -> bool {
    use crate::base::util::{my_strcat, my_strcpy};
    use crate::player::spell::class_magic_realms;
    use crate::types::state::VariadicArg::Text;

    let Some(player) = p else {
        return false;
    };
    if !player_can_cast(
        game_data,
        chunk,
        messages,
        event_bus,
        Some(player),
        show_msg,
    ) {
        return false;
    }

    if player.upkeep.new_spells == 0 {
        if show_msg {
            let class = player
                .class
                .and_then(|id| game_data.classes.records.get(id.0 as usize))
                .expect("player has a class with magic");
            let mut count = 0i32;
            let realms = class_magic_realms(game_data, class, Some(&mut count));
            let mut buf = [0u8; 120];
            if let Some(first) = realms.first() {
                let noun = game_data.realms[first.0]
                    .spell_noun
                    .as_deref()
                    .unwrap_or(c"");
                my_strcpy(&mut buf, noun, 120);
                my_strcat(&mut buf, c"s", 120);
                let mut remaining = count;
                for realm in realms.iter().skip(1) {
                    remaining -= 1;
                    if remaining != 0 {
                        my_strcat(&mut buf, c", ", 120);
                    } else {
                        my_strcat(&mut buf, c" or ", 120);
                    }
                    let noun = game_data.realms[realm.0]
                        .spell_noun
                        .as_deref()
                        .unwrap_or(c"");
                    my_strcat(&mut buf, noun, 120);
                    my_strcat(&mut buf, c"s", 120);
                }
            }
            let nouns = std::ffi::CStr::from_bytes_until_nul(&buf)
                .unwrap_or(c"")
                .to_owned();
            msg(
                messages,
                event_bus,
                Some(c"You cannot learn any new %s!"),
                &[Text(nouns)],
            );
        }
        return false;
    }

    true
}

/// Prerequisite function for command. See struct cmd_info in ui-input.h and
/// it's use in ui-game.c.
/// Port of `src/player-util.c:player_can_cast_prereq:1246-1249`.
pub fn player_can_cast_prereq(
    game_data: &GameData,
    player: &Player,
    chunk: &Chunk<Object, Monster>,
    messages: &mut Messages,
    event_bus: &mut EventBus,
) -> bool {
    player_can_cast(game_data, chunk, messages, event_bus, Some(player), true)
}

/// Prerequisite function for command. See struct cmd_info in ui-input.h and
/// it's use in ui-game.c.
/// Port of `src/player-util.c:player_can_study_prereq:1255-1258`.
pub fn player_can_study_prereq(
    game_data: &GameData,
    player: &Player,
    chunk: &Chunk<Object, Monster>,
    messages: &mut Messages,
    event_bus: &mut EventBus,
) -> bool {
    player_can_study(game_data, chunk, messages, event_bus, Some(player), true)
}

/// Return true if the player has access to a book that has unlearned spells.
///
/// \param p is the player
/// Port of `src/player-util.c:player_book_has_unlearned_spells:1315-1346`.
pub fn player_book_has_unlearned_spells(
    game_data: &GameData,
    rng: &mut Rng,
    game_state: &mut GameState,
    p: Option<&Player>,
) -> bool {
    use crate::obj::pile::{scan_items, USE_FLOOR, USE_INVEN};
    use crate::obj::util::obj_can_study;
    use crate::player::spell::{player_object_to_book, spell_okay_to_study};
    use crate::types::misc::{ObjectContainer, ObjectRef};

    let Some(player) = p else {
        return false;
    };

    /* Check if the player can learn new spells */
    if player.upkeep.new_spells == 0 {
        return false;
    }

    let item_max =
        usize::from(game_data.constants.pack_size) + usize::from(game_data.constants.floor_size);
    let mut item_list: Vec<Option<ObjectRef>> = vec![None; item_max];

    let has_studiable_spell = |obj: &Object| {
        let Some(book) = player_object_to_book(game_data, Some(player), Some(obj)) else {
            return false;
        };
        (0..book.num_spells as usize).any(|j| {
            book.spells
                .get(j)
                .is_some_and(|spell| spell_okay_to_study(game_data, Some(player), spell.sidx))
        })
    };

    let tester = |obj: &Object| obj_can_study(game_data, player, Some(obj), &has_studiable_spell);

    /* Check through all available books */
    let item_num = scan_items(
        game_data,
        game_state,
        rng,
        &mut item_list,
        item_max,
        player,
        USE_INVEN | USE_FLOOR,
        Some(&tester),
    );

    for slot in item_list.iter().take(item_num.max(0) as usize) {
        let Some(obj_ref) = *slot else {
            continue;
        };
        let obj = match obj_ref.container {
            ObjectContainer::Gear => player.gear_object(obj_ref.id),
            ObjectContainer::KnownGear => player
                .known_gear_slots
                .get(usize::from(obj_ref.id.0))
                .and_then(|entry| entry.as_ref()),
            ObjectContainer::Chunk => game_state
                .cave
                .and_then(|chunk_id| game_state.chunk(chunk_id))
                .and_then(|chunk| chunk.objects.get(obj_ref.id.0 as usize))
                .and_then(|entry| entry.as_ref()),
            ObjectContainer::KnownChunk => player
                .cave
                .and_then(|chunk_id| game_state.chunk(chunk_id))
                .and_then(|chunk| chunk.objects.get(obj_ref.id.0 as usize))
                .and_then(|entry| entry.as_ref()),
            _ => None,
        };
        let Some(book) = player_object_to_book(game_data, Some(player), obj) else {
            continue;
        };

        /* Extract spells */
        for j in 0..book.num_spells as usize {
            if book
                .spells
                .get(j)
                .is_some_and(|spell| spell_okay_to_study(game_data, Some(player), spell.sidx))
            {
                return true;
            }
        }
    }

    false
}

/// Give shapechanged players a choice of returning to normal shape and
/// performing a command, just returning to normal shape without acting, or
/// canceling.
///
/// Returns true if the player wants to proceed with their command.
/// Rust ownership signature.
/// Port of `src/player-util.c:player_get_resume_normal_shape:1022-1043`.
pub fn player_get_resume_normal_shape(
    context: &mut PlayerTimedContext<'_>,
    hooks: &mut dyn PlayerTimedHooks,
    target: &mut Target,
    terminals: &mut Terminals,
    ui: &mut dyn Ui,
    text_hooks: &TextHooks,
    cmd: CmdCode,
) -> bool {
    if !player_is_shapechanged(&context.data.shapes.records, Some(context.player)) {
        // Normal shape players can proceed as usual
        return true;
    }

    let shape_name = context
        .player
        .shape
        .and_then(|id| usize::try_from(id.0).ok())
        .and_then(|index| context.data.shapes.records.get(index))
        .and_then(|shape| shape.name.clone())
        .expect("a changed shape has a name");
    msg(
        &mut context.state.messages,
        context.events,
        Some(c"You cannot do this while in %s form."),
        &[VariadicArg::Text(shape_name)],
    );
    let mut prompt = [0; 100];
    let length = strnfmt(
        &mut prompt,
        100,
        Some(c"Change back and %s (y/n) or (r)eturn to normal? "),
        &[VariadicArg::Text(
            cmd_verb(cmd).expect("a command being performed").to_owned(),
        )],
    );
    let prompt = CStr::from_bytes_with_nul(&prompt[..=length]).expect("formatted prompt string");
    let answer = get_char(
        context.data,
        context.player,
        context.events,
        target,
        context.state,
        terminals,
        ui,
        text_hooks,
        prompt,
        c"yrn",
        3,
        b'n' as i8,
    ) as u8;

    // Change back to normal shape
    if answer == b'y' || answer == b'r' {
        player_resume_normal_shape(context, hooks);
    }

    // Players may only act if they return to normal shape
    answer == b'y'
}

/// Revert to normal shape.
/// Rust ownership signature.
/// Port of `src/player-util.c:player_resume_normal_shape:1048-1060`.
pub fn player_resume_normal_shape(
    context: &mut PlayerTimedContext<'_>,
    hooks: &mut dyn PlayerTimedHooks,
) {
    let shapes = &context.data.shapes.records;
    let normal = lookup_player_shape(
        shapes,
        &mut context.state.messages,
        context.events,
        Some(c"normal"),
    );
    context.player.shape = normal
        .and_then(|found| shapes.iter().position(|shape| std::ptr::eq(shape, found)))
        .map(|index| PlayerShapeId(index as i32));
    msg(
        &mut context.state.messages,
        context.events,
        Some(c"You resume your usual shape."),
        &[],
    );

    // Kill vampire attack
    player_clear_timed(context, hooks, TMD_ATT_VAMP, true, false);

    // Update
    context.player.upkeep.update |= PU_BONUS;
    context.player.upkeep.redraw |= PR_TITLE | PR_MISC;
    hooks.handle_stuff(context);
}

#[cfg(test)]
#[test]
fn resume_shape_prompt_follows_the_c() {
    use std::cell::RefCell;

    use crate::game::message::{message_str, messages_init, messages_num};
    use crate::player::types::{PlayerShape, TimedEffectData, TimedGrade, TimedGradeId};
    use crate::types::misc::{EffectId, Errr, MonsterId};
    use crate::types::state::Rng;
    use crate::ui::term::{term_event_push, term_init};
    use crate::ui::terminals::TerminalId;
    use crate::ui::types::{Keypress, Term, UiEvent, UiEventType};

    thread_local! {
        /// The scripted reply and the prompt row seen while waiting for it.
        static PROMPT: RefCell<(u32, String)> = const { RefCell::new((0, String::new())) };
    }

    fn poll(terminals: &mut Terminals, operation: i32, _value: i32) -> Errr {
        const TERM_XTRA_EVENT: i32 = 1;
        if operation == TERM_XTRA_EVENT {
            let row = terminals.windows[0]
                .as_deref()
                .unwrap()
                .scr
                .as_deref()
                .unwrap();
            let text = row.c[0].iter().filter_map(|&c| char::from_u32(c as u32));
            let code = PROMPT.with_borrow_mut(|prompt| {
                prompt.1 = text.collect();
                prompt.0
            });
            term_event_push(
                terminals,
                Some(&UiEvent::Key(Keypress {
                    r#type: UiEventType::EVT_KBRD,
                    code,
                    mods: 0,
                })),
            );
        }
        0
    }

    struct ScriptedUi;
    impl Ui for ScriptedUi {}

    /// Record the pending upkeep at each call.
    #[derive(Default)]
    struct Hooks(Vec<(u32, u32)>);

    impl PlayerTimedHooks for Hooks {
        fn run_effect(
            &mut self,
            _: &mut PlayerTimedContext<'_>,
            _: EffectId,
            _: crate::obj::source::EffectSource<'static>,
        ) {
        }
        fn handle_stuff(&mut self, context: &mut PlayerTimedContext<'_>) {
            let upkeep = &context.player.upkeep;
            self.0.push((upkeep.update, upkeep.redraw));
        }
        fn learn_flag(&mut self, _: &mut PlayerTimedContext<'_>, _: i32) {}
        fn learn_element(&mut self, _: &mut PlayerTimedContext<'_>, _: i32) {}
        fn smart_learn_flag(
            &mut self,
            _: &mut PlayerTimedContext<'_>,
            _: crate::player::types::ChunkId,
            _: MonsterId,
            _: i32,
        ) {
        }
    }

    struct Outcome {
        proceed: bool,
        shape: i32,
        vamp: i16,
        messages: Vec<String>,
        upkeep: Vec<(u32, u32)>,
        prompt: String,
    }

    fn run(shape: i32, vamp: i16, reply: u8) -> Outcome {
        PROMPT.set((u32::from(reply), String::new()));
        let mut data = GameData::default();
        data.shapes.records = [c"normal", c"bear"]
            .map(|name| PlayerShape {
                name: Some(name.to_owned()),
                ..PlayerShape::default()
            })
            .into();
        data.timed_effects.records = vec![TimedEffectData::default(); TMD_ATT_VAMP as usize + 1];
        data.timed_effects.grades = vec![
            TimedGrade {
                next: Some(TimedGradeId(1)),
                ..TimedGrade::default()
            },
            TimedGrade {
                grade: 1,
                max: 100,
                ..TimedGrade::default()
            },
        ];
        data.timed_effects.records[TMD_ATT_VAMP as usize] = TimedEffectData {
            grade: Some(TimedGradeId(0)),
            on_end: Some(c"vamp ends".to_owned()),
            temp_resist: -1,
            ..TimedEffectData::default()
        };
        let mut player = Player {
            shape: Some(PlayerShapeId(shape)),
            timed: vec![0; TMD_ATT_VAMP as usize + 1],
            ..Player::default()
        };
        player.timed[TMD_ATT_VAMP as usize] = vamp;

        let mut state = GameState::default();
        messages_init(&mut state.messages);
        let mut rng = Rng::default();
        let mut commands = CommandQueue::default();
        let mut events = EventBus::default();
        let mut terminals = Terminals {
            active: Some(TerminalId(0)),
            input_hook: Some(poll),
            ..Terminals::default()
        };
        let mut terminal = Box::<Term>::default();
        assert_eq!(term_init(&state, Some(&mut terminal), 80, 2, 8), 0);
        terminal.active_flag = true;
        terminal.mapped_flag = true;
        terminal.never_bored = true;
        terminals.windows[0] = Some(terminal);

        let mut hooks = Hooks::default();
        let proceed = player_get_resume_normal_shape(
            &mut PlayerTimedContext {
                data: &mut data,
                state: &mut state,
                player: &mut player,
                rng: &mut rng,
                commands: &mut commands,
                events: &mut events,
            },
            &mut hooks,
            &mut Target::default(),
            &mut terminals,
            &mut ScriptedUi,
            &TextHooks::default(),
            CmdCode::CMD_CAST,
        );
        let messages = (0..messages_num(&state.messages))
            .rev()
            .map(|age| {
                message_str(&state.messages, age)
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        Outcome {
            proceed,
            shape: player.shape.unwrap().0,
            vamp: player.timed[TMD_ATT_VAMP as usize],
            messages,
            upkeep: hooks.0,
            prompt: PROMPT.with_borrow(|prompt| prompt.1.trim_end().to_owned()),
        }
    }

    let normal = run(0, 5, b'n');
    assert!(normal.proceed);
    assert_eq!((normal.shape, normal.vamp), (0, 5));
    assert!(normal.messages.is_empty() && normal.prompt.is_empty());

    let refused = "You cannot do this while in bear form.";
    let resumed = "You resume your usual shape.";
    for (reply, proceed, shape) in [(b'y', true, 0), (b'r', false, 0), (b'n', false, 1)] {
        let outcome = run(1, 0, reply);
        assert_eq!((outcome.proceed, outcome.shape), (proceed, shape));
        assert!(outcome.prompt.starts_with("Change back and "));
        assert!(outcome
            .prompt
            .ends_with("(y/n) or (r)eturn to normal? [yrn]"));
        if shape == 0 {
            assert_eq!(outcome.messages, [refused, resumed]);
            // PU_BONUS with PR_TITLE | PR_MISC, processed once.
            assert_eq!(outcome.upkeep, [(1, 3)]);
        } else {
            assert_eq!(outcome.messages, [refused]);
            assert!(outcome.upkeep.is_empty());
        }
    }

    // The vampire attack ends after the shape message.
    let vamp = run(1, 5, b'y');
    assert_eq!(vamp.vamp, 0);
    assert_eq!(vamp.messages, [refused, resumed, "vamp ends"]);
    assert_eq!(vamp.upkeep.len(), 2);
}

/// Win or not, know inventory, home items and history upon death, enter score.
///
/// The caller supplies the time of death the C reads from the clock.
/// Rust ownership signature.
/// Port of `src/player-util.c:death_knowledge:281-318`.
pub fn death_knowledge(
    paths: &Paths,
    game_data: &mut GameData,
    game_state: &mut GameState,
    rng: &mut crate::types::state::Rng,
    messages: &mut Messages,
    command_queue: &mut CommandQueue,
    event_bus: &mut EventBus,
    display: &PlayerDisplay<'_>,
    p: &mut Player,
    build_id: &CStr,
    player_uid: u32,
    death_time: Option<ScoreDate>,
) {
    let home = usize::from(game_data.features[FEAT_HOME as usize].shopnum - 1);

    // Retire in the town in a good state
    if p.total_winner != 0 {
        p.depth = 0;
        let how = CString::new(WINNING_HOW).expect("a score reason holds no NUL");
        let size = p.died_from.0.len();
        my_strcpy(&mut p.died_from.0, &how, size);
        p.exp = p.max_exp;
        p.lev = p.max_lev;
        p.au += 10_000_000;
    }

    learn_all_runes(game_data, game_state, messages, event_bus, p);
    let mut next = p.gear;
    while let Some(id) = next {
        let target = ObjectLocation::Listed(ObjectRef {
            container: ObjectContainer::Gear,
            id,
        });
        object_flavor_aware(game_data, game_state, event_bus, p, target);
        let (obj, known) = p.gear_object_and_known_mut(id).expect("a carried item");
        next = obj.next;
        let known = known.expect("the item's known record");
        known.effect = obj.effect;
        known.activation = obj.activation;
    }

    let mut next = game_state.stores[home].stock;
    while let Some(id) = next {
        let target = ObjectLocation::Stock {
            store: StoreId(home),
            id,
        };
        object_flavor_aware(game_data, game_state, event_bus, p, target);
        let (obj, known) = game_state.stores[home]
            .stock_object_and_known_mut(id)
            .expect("a home item");
        next = obj.next;
        let known = known.expect("the item's known record");
        known.effect = obj.effect;
        known.activation = obj.activation;
    }

    history_unmask_unknown(Some(p));

    // Enter the score
    enter_score(
        paths, game_data, messages, event_bus, game_state, build_id, player_uid, p, death_time,
    );

    // Recalculate bonuses
    p.upkeep.update |= PU_BONUS;
    handle_stuff(
        game_data,
        game_state,
        rng,
        messages,
        command_queue,
        event_bus,
        display,
        p,
    );
}
