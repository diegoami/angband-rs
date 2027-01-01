#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::bitflag::flag_has;
use crate::base::bitflag::flag_off;
use crate::base::rand::damroll;
use crate::base::types::rand_loc;
use crate::base::util::Log;
use crate::cave::map::expose_to_sun;
use crate::cave::map::square_light_spot;
use crate::cave::square::square_isno_teleport;
use crate::cave::square::square_isvault;
use crate::cave::square::{square_destroy_decoy, square_isempty, square_set_feat};
use crate::cave::square::{
    square_forget, square_hasgoldvein, square_in_bounds_fully, square_memorize,
};
use crate::cave::square::{
    square_is_monster_walkable, square_isdamaging, square_isoccupied, square_ispassable,
    square_isplayertrap, square_isshop, square_iswarded, square_iswebbed,
};
use crate::cave::view::distance;
use crate::cave::DDX;
use crate::cave::DDY;
use crate::cave::{cave_find_decoy, count_neighbors, DDGRID_DDD};
use crate::cave::{cave_monster, cave_monster_max};
use crate::game::cmd::core::cmdq_flush;
use crate::game::input::get_aim_dir;
use crate::game::message::{msg, msgt, sound};
use crate::game::world::is_daytime;
use crate::list::elements::ELEM_NEXUS;
use crate::list::equip_slots::EQUIP_AMULET;
use crate::list::equip_slots::EQUIP_BOW;
use crate::list::equip_slots::EQUIP_LIGHT;
use crate::list::equip_slots::EQUIP_RING;
use crate::list::equip_slots::EQUIP_WEAPON;
use crate::list::message::MSG_DRAIN_STAT;
use crate::list::message::MSG_TELEPORT;
use crate::list::message::MSG_TPLEVEL;
use crate::list::mon_message::MON_MSG_DISAPPEAR;
use crate::list::mon_timed::MON_TMD_SLEEP;
use crate::list::mon_timed::{
    MON_TMD_CONF, MON_TMD_DISEN, MON_TMD_FEAR, MON_TMD_HOLD, MON_TMD_SLOW, MON_TMD_STUN,
};
use crate::list::object_flags::OF_NO_FUEL;
use crate::list::object_flags::OF_NO_TELEPORT;
use crate::list::options::OPT_BIRTH_FORCE_DESCEND;
use crate::list::options::OPT_SHOW_DAMAGE;
use crate::list::player_flags::PF_NO_MANA;
use crate::list::player_timed::{
    TMD_AFRAID, TMD_AMNESIA, TMD_BLIND, TMD_CONFUSED, TMD_PARALYZED, TMD_SLOW,
};
use crate::list::square_flags::SQUARE_PROJECT;
use crate::list::stats::STAT_COUNT;
use crate::list::terrain::{FEAT_GRANITE, FEAT_PASS_RUBBLE, FEAT_RUBBLE};
use crate::mon::desc::{monster_desc, MDESC_CAPITAL, MDESC_COMMA, MDESC_IND_HID, MDESC_PRO_HID};
use crate::mon::make::delete_monster_idx;
use crate::mon::msg::add_monster_message;
use crate::mon::predicate::monster_is_decoyed;
use crate::mon::predicate::monster_is_visible;
use crate::mon::summon::{
    summon_fallback_type, summon_message_type, summon_name_to_idx, summon_specific,
};
use crate::mon::timed::mon_inc_timed;
use crate::mon::types::Monster;
use crate::mon::util::monster_swap;
use crate::mon::util::update_smart_learn;
use crate::mon::util::{monster_wake, MonsterTransition, ShapeRelocation};
use crate::obj::desc::object_desc;
use crate::obj::desc::ODESC_BASE;
use crate::obj::gear::gear_to_label;
use crate::obj::gear::slot_type_is;
use crate::obj::gear::{slot_by_name, slot_object};
use crate::obj::knowledge::equip_learn_flag;
use crate::obj::properties::lookup_obj_property;
use crate::obj::properties::sustain_flag;
use crate::obj::source::EffectSource;
use crate::obj::types::{Object, OBJ_PROPERTY_STAT};
use crate::player::calcs::handle_stuff;
use crate::player::calcs::{update_stuff, PlayerDisplay};
use crate::player::player_stat_dec;
use crate::player::quest::is_quest;
use crate::player::timed::player_inc_timed;
use crate::player::timed::PlayerTimedContext;
use crate::player::util::dungeon_change_level;
use crate::player::util::dungeon_get_next_level;
use crate::player::util::player_handle_post_move;
use crate::player::util::player_resists;
use crate::player::util::{player_apply_damage_reduction, player_of_has, take_hit};
use crate::rules::effects::EffectRuntime;
use crate::rules::project::origin_get_loc;
use crate::rules::target::target_get;
use crate::rules::target::target_okay;
use crate::rules::target::target_set_location;
use crate::types::cave::Chunk;
use crate::types::cave::DIR_TARGET;
use crate::types::cave::SQUARE_SIZE;
use crate::types::misc::OF_SIZE;
use crate::types::misc::{Loc, MonsterId, RandomValue};
use crate::types::state::{GameData, GameState, Messages, Rng, VariadicArg};
use std::ffi::{CStr, CString};

const PU_BONUS: u32 = 0x0000_0001; // src/player-calcs.h

/// Port of `src/effect-handler-general.c:desc_stat:84-91`.
fn desc_stat(data: &GameData, stat: i32, positive: bool) -> Option<&CString> {
    let property = lookup_obj_property(data, OBJ_PROPERTY_STAT as i32, stat)?;
    if positive {
        property.adjective.as_ref()
    } else {
        property.neg_adj.as_ref()
    }
}

/// Resolve the effect's monster target from the acting monster's current slot.
/// A target may be an allocated slot whose monster has no race.
/// Port of `src/effect-handler-general.c:monster_target_monster:96-108`.
pub fn monster_target_monster(
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    origin: &EffectSource<'_>,
) -> Option<MonsterId> {
    let EffectSource::Monster(source) = origin else {
        return None;
    };
    let target = cave_monster(chunk, i32::from(source.0))?.target.midx;
    cave_monster(chunk, target)?;
    i16::try_from(target).ok().map(MonsterId)
}

/// Check whether a square can receive the player or a monster during teleportation.
/// Port of `src/effect-handler-general.c:has_teleport_destination_prereqs:132-157`.
fn has_teleport_destination_prereqs(
    data: &GameData,
    chunk: &Chunk<Object, Monster>,
    grid: Loc,
    is_player_moving: bool,
) -> bool {
    let terrain_allows_mover = if is_player_moving {
        square_ispassable(data, chunk, grid) && !square_isplayertrap(chunk, grid)
    } else {
        square_is_monster_walkable(data, chunk, grid) && !square_iswarded(data, chunk, grid)
    };
    terrain_allows_mover
        && !square_isoccupied(chunk, grid)
        && !square_isdamaging(data, chunk, grid)
        && !square_iswebbed(data, chunk, grid)
        && !square_isshop(data, chunk, grid)
}

#[test]
fn teleport_destination_matches_pinned_c_for_both_movers() {
    use crate::base::bitflag::flag_on;
    use crate::base::types::loc;
    use crate::cave::{cave_new, trap::lookup_trap};
    use crate::data::gamedata::GameSeeds;
    use crate::list::{square_flags::SQUARE_TRAP, trap_flags::TRF_VISIBLE};
    use crate::types::cave::SQUARE_SIZE;
    use crate::types::misc::{ObjectId, TrapKindId, TRF_SIZE};
    use crate::types::state::Paths;
    use crate::types::trap::Trap;
    use std::path::Path;

    let gamedata = Path::new(env!("CARGO_MANIFEST_DIR")).join("../engine/angband/lib/gamedata");
    let user = std::env::temp_dir().join(format!(
        "angband-teleport-destination-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&user).unwrap();
    let paths = Paths {
        gamedata: CString::new(gamedata.as_os_str().as_encoded_bytes()).unwrap(),
        user: CString::new(user.as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let (data, mut state) = GameData::load(&paths, GameSeeds::default()).unwrap();
    std::fs::remove_dir_all(user).unwrap();
    let chunk_id = cave_new(&data, &mut state, 1, 1).unwrap();
    let chunk = state.chunk_mut(chunk_id).unwrap();
    let grid = loc(0, 0);
    chunk.objects[1] = Some(Object {
        oidx: 1,
        grid,
        ..Object::default()
    });

    let vectors = include_str!("../../../parity/tests/fixtures/teleport-destination.tsv");
    assert_eq!(vectors.lines().count(), 26);
    for row in vectors.lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let [name, feature, occupant, object, first_trap, second_trap, reveal, marker, player, monster] =
            fields.as_slice()
        else {
            panic!("invalid teleport destination case {row}");
        };
        let square = &mut chunk.squares[0][0];
        square.feat = feature.parse().unwrap();
        square.mon = occupant.parse().unwrap();
        square.obj = (*object == "1").then_some(ObjectId(1));
        square.info = [0; SQUARE_SIZE];
        square.trap = None;

        let marker = marker.parse().unwrap();
        if marker != 0 {
            flag_on(&mut square.info, SQUARE_SIZE, marker);
        }
        for (description, reveal) in [(*second_trap, false), (*first_trap, *reveal == "1")] {
            if description == "-" {
                continue;
            }
            let description = CString::new(description).unwrap();
            let kind = lookup_trap(&data, Some(&description)).unwrap();
            let mut flags = kind.flags;
            if reveal {
                flag_on(&mut flags, TRF_SIZE, TRF_VISIBLE);
            }
            let trap_index = u8::try_from(kind.tidx).unwrap();
            square.trap = Some(Box::new(Trap {
                t_idx: trap_index,
                kind: Some(TrapKindId(u16::from(trap_index))),
                next: square.trap.take(),
                grid,
                power: 0,
                timeout: 0,
                flags,
            }));
            flag_on(&mut square.info, SQUARE_SIZE, SQUARE_TRAP);
        }

        assert_eq!(
            has_teleport_destination_prereqs(&data, chunk, grid, true),
            *player == "1",
            "player: {name}"
        );
        assert_eq!(
            has_teleport_destination_prereqs(&data, chunk, grid, false),
            *monster == "1",
            "monster: {name}"
        );
    }
}

/// Restore the current stat to its maximum and update the player's bonuses.
/// Port of `src/effect-handler-general.c:effect_handler_RESTORE_STAT:773-798`.
pub fn effect_handler_restore_stat(
    context: &mut PlayerTimedContext<'_>,
    messages: &mut Messages,
    display: &PlayerDisplay<'_>,
    subtype: i32,
    ident: &mut bool,
) -> bool {
    *ident = true;
    if !(0..STAT_COUNT as i32).contains(&subtype) {
        return false;
    }
    let stat = subtype as usize;
    if context.player.stat_cur[stat] == context.player.stat_max[stat] {
        return true;
    }

    context.player.stat_cur[stat] = context.player.stat_max[stat];
    context.player.upkeep.update |= PU_BONUS;
    update_stuff(
        context.data,
        context.state,
        context.rng,
        messages,
        context.commands,
        context.events,
        display,
        context.player,
    );
    let description = desc_stat(context.data, subtype, false)
        .expect("a stat property with a negative adjective")
        .clone();
    msg(
        messages,
        context.events,
        Some(c"You feel less %s."),
        &[VariadicArg::Text(description)],
    );
    true
}

/// Calculate an effect's rolled value or use the current fixed value.
/// Port of `src/effect-handler-general.c:effect_calculate_value:58-79`.
pub fn effect_calculate_value(
    rng: &mut Rng,
    game_state: &GameState,
    value: RandomValue,
    boost: i32,
    use_boost: bool,
) -> i32 {
    if game_state.effect_value_override != 0 {
        return game_state.effect_value_override;
    }
    let rolled = if value.base > 0 || (value.dice > 0 && value.sides > 0) {
        value.base + damroll(rng, value.dice, value.sides)
    } else {
        0
    };
    if use_boost {
        rolled * (100 + boost) / 100
    } else {
        rolled
    }
}

/// Set the fixed value for subsequent effects in a chain.
/// Port of `src/effect-handler-general.c:effect_handler_SET_VALUE:3626-3630`.
pub fn effect_handler_set_value(
    rng: &mut Rng,
    game_state: &mut GameState,
    value: RandomValue,
) -> bool {
    game_state.effect_value_override = effect_calculate_value(rng, game_state, value, 0, false);
    true
}

/// Clear the fixed value so subsequent effects roll again.
/// Port of `src/effect-handler-general.c:effect_handler_CLEAR_VALUE:3636-3640`.
pub fn effect_handler_clear_value(game_state: &mut GameState) -> bool {
    game_state.effect_value_override = 0;
    true
}

/// Detect buried gold around the player.  The height to detect above and below
/// the player is context->y, the width either side of the player context->x.
/// Rust ownership signature.
/// Port of `src/effect-handler-general.c:effect_handler_DETECT_ORE:1523-1575`.
pub fn effect_handler_detect_ore(
    context: &mut PlayerTimedContext<'_>,
    messages: &mut Messages,
    origin: &EffectSource<'_>,
    aware: bool,
    horizontal_extent: i32,
    vertical_extent: i32,
    ident: &mut bool,
) -> bool {
    let Some((cave_id, cave)) = context
        .state
        .cave
        .and_then(|id| context.state.chunk(id).map(|cave| (id, cave)))
    else {
        *ident = true;
        return true;
    };
    let center = context.player.grid;
    let left = center.x.saturating_sub(horizontal_extent).max(0);
    let right = center
        .x
        .saturating_add(horizontal_extent)
        .min(cave.width - 1);
    let top = center.y.saturating_sub(vertical_extent).max(0);
    let bottom = center
        .y
        .saturating_add(vertical_extent)
        .min(cave.height - 1);

    let mut found = false;
    for y in top..bottom {
        for x in left..right {
            let grid = Loc { x, y };
            let cave = context.state.chunk(cave_id).expect("the live cave");
            if !square_in_bounds_fully(cave, grid) {
                continue;
            }
            if square_hasgoldvein(context.data, cave, grid) {
                square_memorize(context.state, context.player, cave_id, grid);
                square_light_spot(context.state, context.player, context.events, cave_id, grid);
                found = true;
            } else if context
                .player
                .cave
                .and_then(|id| context.state.chunk(id))
                .is_some_and(|memory| square_hasgoldvein(context.data, memory, grid))
            {
                square_forget(context.state, context.player, cave_id, grid);
            }
        }
    }

    if !matches!(origin, EffectSource::None) {
        if found {
            msg(
                messages,
                context.events,
                Some(c"You sense the presence of buried treasure!"),
                &[],
            );
        } else if aware {
            msg(
                messages,
                context.events,
                Some(c"You sense no buried treasure."),
                &[],
            );
        }
    }
    *ident = true;
    true
}

/// Wake sleeping monsters within twice the sight radius of the source.
/// Port of `src/effect-handler-general.c:effect_handler_WAKE:2218-2249`.
pub fn effect_handler_wake(
    context: &mut PlayerTimedContext<'_>,
    messages: &mut Messages,
    log: &mut dyn Log,
    origin: &EffectSource<'_>,
    panel_contains: &dyn Fn(Loc) -> bool,
    relocate: &mut ShapeRelocation<'_>,
    ident: &mut bool,
) -> bool {
    let Some((chunk, arena)) = context
        .state
        .cave
        .and_then(|id| context.state.chunk(id).map(|arena| (id, arena)))
    else {
        *ident = true;
        return true;
    };
    let center = origin_get_loc(context.player, arena, origin);
    let radius = i32::from(context.data.constants.max_sight) * 2;
    let end = cave_monster_max(arena).min(i32::from(i16::MAX) + 1);
    let mut woken = false;
    for index in 1..end {
        let Some(monster) = context
            .state
            .chunk(chunk)
            .and_then(|arena| cave_monster(arena, index))
        else {
            continue;
        };
        let dist = distance(center, monster.grid);
        if monster.race.is_none() || dist >= radius || monster.m_timed[MON_TMD_SLEEP as usize] == 0
        {
            continue;
        }

        monster_wake(
            &mut MonsterTransition {
                data: context.data,
                player: context.player,
                rng: context.rng,
                events: context.events,
                state: context.state,
                chunk,
                monster: MonsterId(index as i16),
                panel_contains,
                relocate,
            },
            log,
            false,
            100 - 2 * dist,
        );
        woken = true;
    }
    if woken {
        msg(
            messages,
            context.events,
            Some(c"You hear a sudden stirring in the distance!"),
            &[],
        );
    }
    *ident = true;
    true
}

#[cfg(test)]
mod wake_tests {
    use std::cell::Cell;

    use super::*;
    use crate::base::bitflag::{flag_has, flag_on};
    use crate::base::rand::rand_state_init;
    use crate::cave::cave_new;
    use crate::game::event::event_add_handler;
    use crate::game::message::{message_str, messages_init, messages_num};
    use crate::list::mon_temp_flags::{MFLAG_AWARE, MFLAG_VISIBLE};
    use crate::mon::msg::show_monster_messages;
    use crate::mon::types::{Monster, MonsterLore, MonsterRace, MFLAG_SIZE};
    use crate::obj::source::{
        source_chest_trap, source_monster, source_none, source_object, source_player, source_trap,
    };
    use crate::obj::types::{ChestTrap, ChestTrapId, Object};
    use crate::player::types::Player;
    use crate::types::event::{GameEventData, GameEventType};
    use crate::types::misc::{
        HostDataId, MonsterRaceId, ObjectContainer, ObjectId, ObjectRef, TRF_SIZE,
    };
    use crate::types::state::{CommandQueue, EventBus, GameData};
    use crate::types::trap::Trap;

    struct TestLog;
    impl Log for TestLog {}

    thread_local! {
        static MESSAGE_EVENTS: Cell<u32> = const { Cell::new(0) };
    }

    fn observe_message(_: GameEventType, _: Option<&mut GameEventData>, _: Option<HostDataId>) {
        MESSAGE_EVENTS.set(MESSAGE_EVENTS.get() + 1);
    }

    fn choose_origin<'a>(kind: &str, trap: &'a Trap) -> EffectSource<'a> {
        match kind {
            "none" => source_none(),
            "trap" => source_trap(Some(trap)),
            "player" => source_player(),
            "monster" => source_monster(MonsterId(7)),
            "object" => source_object(Some(ObjectRef {
                container: ObjectContainer::Chunk,
                id: ObjectId(1),
            })),
            "chest" => source_chest_trap(Some(ChestTrapId(1))),
            "empty" => source_monster(MonsterId(3)),
            "zero" => source_monster(MonsterId(0)),
            "negative" => source_monster(MonsterId(-3)),
            _ => panic!("unknown origin: {kind}"),
        }
    }

    fn prepare_cave(sight: u16, awake: bool) -> (GameData, GameState, Player) {
        let mut data = GameData::default();
        data.constants.level_monster_max = 9;
        data.constants.max_sight = sight;
        data.chest_traps.records.resize(2, ChestTrap::default());
        data.monsters.records.push(MonsterRace {
            name: Some(c"Lumen".to_owned()),
            ..MonsterRace::default()
        });
        let mut state = GameState::default();
        state.lore.records.push(MonsterLore::default());
        let chunk = cave_new(&data, &mut state, 55, 55).unwrap();
        state.cave = Some(chunk);
        let arena = state.chunk_mut(chunk).unwrap();
        arena.mon_max = 9;
        arena.objects[1] = Some(Object {
            grid: Loc { x: 50, y: 50 },
            oidx: 1,
            ..Object::default()
        });
        arena.squares[50][50].obj = Some(ObjectId(1));
        for (slot, x, y, sleep, aware) in [
            (1, 39, 20, 5, false),
            (2, 28, 20, 9, false),
            (4, 34, 32, 7, false),
            (5, 20, 21, 0, false),
            (6, 10, 10, 12, true),
            (7, 38, 20, 0, false),
            (8, 40, 20, 8, false),
        ] {
            let mut monster = Monster {
                midx: slot,
                race: Some(MonsterRaceId(0)),
                grid: Loc { x, y },
                ..Monster::default()
            };
            monster.m_timed[MON_TMD_SLEEP as usize] = if awake { 0 } else { sleep };
            flag_on(&mut monster.mflag, MFLAG_SIZE, MFLAG_VISIBLE);
            if aware {
                flag_on(&mut monster.mflag, MFLAG_SIZE, MFLAG_AWARE);
            }
            arena.monsters[slot as usize] = Some(monster);
            arena.squares[y as usize][x as usize].mon = slot as i16;
        }
        let mut player = Player {
            grid: Loc { x: 20, y: 20 },
            ..Player::default()
        };
        player.upkeep.health_who = Some(MonsterId(2));
        player.upkeep.redraw = 8;
        (data, state, player)
    }

    #[test]
    fn effect_origins_and_monster_wake_match_pinned_c() {
        let trap = Trap {
            t_idx: 0,
            kind: None,
            next: None,
            grid: Loc { x: 10, y: 10 },
            power: 0,
            timeout: 0,
            flags: [0; TRF_SIZE],
        };
        for row in include_str!("../../../parity/tests/fixtures/wake-effect.tsv").lines() {
            let (operation, rest) = row.split_once('\t').unwrap();
            let fields: Vec<&str> = rest.split('\t').collect();
            if operation == "origin" {
                let [kind, x, y] = fields.as_slice() else {
                    panic!("invalid origin row {row}")
                };
                let (_, state, player) = prepare_cave(10, false);
                let arena = state.chunk(state.cave.unwrap()).unwrap();
                let expected = Loc {
                    x: x.parse().unwrap(),
                    y: y.parse().unwrap(),
                };
                assert_eq!(
                    origin_get_loc(&player, arena, &choose_origin(kind, &trap)),
                    expected,
                    "{row}"
                );
                continue;
            }

            assert_eq!(operation, "wake", "{row}");
            let [kind, seed, quick, sight, awake, returned, identified, redraw, checkpoint, index, next, count, event_count, message, slots] =
                fields.as_slice()
            else {
                panic!("invalid wake row {row}")
            };
            let (mut data, mut state, mut player) =
                prepare_cave(sight.parse().unwrap(), *awake == "1");
            let mut rng = Rng::default();
            let seed = seed.parse().unwrap();
            rand_state_init(&mut rng, seed);
            rng.rand_value = seed;
            rng.rand_quick = *quick == "1";
            let mut messages = Messages::default();
            messages_init(&mut messages);
            let mut events = EventBus::default();
            MESSAGE_EVENTS.set(0);
            event_add_handler(
                &mut events,
                GameEventType::EVENT_MESSAGE,
                observe_message,
                None,
            );

            let mut ident = false;
            let result = effect_handler_wake(
                &mut PlayerTimedContext {
                    data: &mut data,
                    state: &mut state,
                    player: &mut player,
                    rng: &mut rng,
                    commands: &mut CommandQueue::default(),
                    events: &mut events,
                },
                &mut messages,
                &mut TestLog,
                &choose_origin(kind, &trap),
                &|_| false,
                &mut |_, _, _, _, _, _, _, _| panic!("wake relocated a monster"),
                &mut ident,
            );
            show_monster_messages(
                &data,
                &player,
                &mut messages,
                &mut events,
                &mut state.monster_messages,
            );

            let arena = state.chunk(state.cave.unwrap()).unwrap();
            let actual_slots = (1..cave_monster_max(arena))
                .map(|slot| {
                    let monster = cave_monster(arena, slot).unwrap();
                    let sleep = monster.m_timed[MON_TMD_SLEEP as usize];
                    let aware = i32::from(flag_has(&monster.mflag, MFLAG_SIZE, MFLAG_AWARE));
                    format!("{sleep}:{aware}")
                })
                .collect::<Vec<_>>()
                .join(",");
            assert_eq!(actual_slots, *slots, "{row}");
            assert_eq!(result, *returned == "1", "{row}");
            assert_eq!(ident, *identified == "1", "{row}");
            assert_eq!(
                player.upkeep.redraw,
                redraw.parse::<u32>().unwrap(),
                "{row}"
            );
            assert_eq!(rng.rand_value, checkpoint.parse::<u32>().unwrap(), "{row}");
            assert_eq!(rng.state_i, index.parse::<u32>().unwrap(), "{row}");
            assert_eq!(rng.randint0(100_000), next.parse::<i32>().unwrap(), "{row}");
            assert_eq!(
                messages_num(&messages),
                count.parse::<u16>().unwrap(),
                "{row}"
            );
            assert_eq!(
                MESSAGE_EVENTS.get(),
                event_count.parse::<u32>().unwrap(),
                "{row}"
            );
            assert_eq!(
                message_str(&messages, 0).to_str().unwrap(),
                if *message == "-" { "" } else { message },
                "{row}"
            );
        }
    }
}

#[test]
fn effect_values_match_pinned_c() {
    let mut state = GameState::default();
    let mut rng = Rng::default();
    let mut rows = include_str!("../../../parity/tests/fixtures/effect-values.tsv").lines();
    assert_eq!(
        rows.next(),
        Some("case\top\tbase\tdice\tsides\tboost\tuse_boost\tseed\tresult\thold\trng\tnext")
    );
    for row in rows {
        let (scenario, numbers) = row.split_once('\t').unwrap();
        let numbers: Vec<i64> = numbers
            .split('\t')
            .map(|value| value.parse().unwrap())
            .collect();
        let [operation, base, dice, sides, boost, use_boost, seed, expected, held, checkpoint, next] =
            numbers.as_slice()
        else {
            panic!("Invalid vector {row}");
        };
        rng.rand_value = *seed as u32;
        let value = RandomValue {
            base: *base as i32,
            dice: *dice as i32,
            sides: *sides as i32,
            m_bonus: 0,
        };
        let result = match *operation {
            0 => effect_calculate_value(&mut rng, &state, value, *boost as i32, *use_boost != 0),
            1 => i32::from(effect_handler_set_value(&mut rng, &mut state, value)),
            2 => i32::from(effect_handler_clear_value(&mut state)),
            _ => panic!("Invalid operation in {row}"),
        };
        let state_after = rng.rand_value;
        let next_draw = rng.randint0(100_000);
        assert_eq!(
            (
                i64::from(result),
                i64::from(state.effect_value_override),
                i64::from(state_after),
                i64::from(next_draw),
            ),
            (*expected, *held, *checkpoint, *next),
            "{scenario}"
        );
    }
}

#[test]
fn effect_monster_target_matches_pinned_c_slots_and_rng() {
    use crate::cave::cave_new;
    use crate::obj::source::{
        source_chest_trap, source_monster, source_none, source_object, source_player, source_trap,
    };
    use crate::types::misc::MonsterRaceId;

    let mut data = GameData::default();
    data.constants.level_monster_max = 5;
    let mut state = GameState::default();
    let level = cave_new(&data, &mut state, 1, 1).unwrap();
    state.cave = Some(level);
    let arena = state.chunk_mut(level).unwrap();
    arena.mon_max = 5;
    for index in [1, 2, 4] {
        let monster = arena.monsters[index].as_mut().unwrap();
        monster.midx = index as i32;
        monster.race = Some(MonsterRaceId(0));
    }

    let vectors = include_str!("../../../parity/tests/fixtures/live-effect-monster-target.tsv");
    assert_eq!(vectors.lines().count(), 14);
    for row in vectors.lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let [name, origin, source, target, slot, live, checkpoint, next] = fields.as_slice() else {
            panic!("invalid effect monster target vector: {row}");
        };
        arena.monsters[1].as_mut().unwrap().target.midx = target.parse().unwrap();
        let origin = match *origin {
            "0" => source_none(),
            "1" => source_trap(None),
            "2" => source_player(),
            "3" => source_monster(MonsterId(source.parse().unwrap())),
            "4" => source_object(None),
            "5" => source_chest_trap(None),
            _ => panic!("invalid effect source: {origin}"),
        };
        let mut rng = Rng::default();
        rng.rand_value = 386_719;

        let selected = monster_target_monster(arena, &origin);
        let has_race = selected
            .and_then(|id| cave_monster(arena, i32::from(id.0)))
            .is_some_and(|monster| monster.race.is_some());
        let actual = (
            selected.map_or(0, |id| id.0),
            i32::from(has_race),
            rng.rand_value,
            rng.randint0(100_000),
        );
        let expected = (
            slot.parse().unwrap(),
            live.parse().unwrap(),
            checkpoint.parse().unwrap(),
            next.parse().unwrap(),
        );
        assert_eq!(actual, expected, "{name}");
    }
}

/// Teleport player or monster up to context->value.base grids away.
///
/// If no spaces are readily available, the distance may increase.
/// Try very hard to move the player/monster at least a quarter that distance.
/// Setting context->subtype allows monsters to teleport the player away.
/// Setting context->y and context->x treats them as y and x coordinates
/// and teleports the monster from that grid.
/// Port of `src/effect-handler-general.c:effect_handler_TELEPORT:2520-2706`.
pub fn effect_handler_teleport(
    runtime: &mut EffectRuntime<'_, '_>,
    origin: &EffectSource<'_>,
    value: RandomValue,
    mut start: Loc,
    subtype: i32,
    ident: &mut bool,
) -> bool {
    use crate::base::bitflag::flag_off;
    use crate::cave::cave_find_decoy;
    use crate::cave::square::{
        square_destroy_decoy, square_isno_teleport, square_isseen, square_isvault,
    };
    use crate::game::message::sound;
    use crate::list::message::{MSG_TELEPORT, MSG_TPOTHER};
    use crate::list::mon_message::MON_MSG_BRIEF_PUZZLE;
    use crate::list::object_flags::OF_NO_TELEPORT;
    use crate::list::square_flags::SQUARE_PROJECT;
    use crate::mon::msg::add_monster_message;
    use crate::mon::util::monster_swap;
    use crate::obj::knowledge::equip_learn_flag;
    use crate::player::util::{player_handle_post_move, player_of_has};
    use crate::rules::target::{target_able, target_get_monster, target_set_monster};
    use crate::types::cave::SQUARE_SIZE;

    let mut dis = value.base + damroll(runtime.context.rng, value.dice, value.sides);
    let perc = value.m_bonus;
    let max_dim = i32::from(
        runtime
            .context
            .data
            .constants
            .dungeon_wid
            .max(runtime.context.data.constants.dungeon_hgt),
    );
    let mut current_score = 2 * max_dim;
    let mut only_vault_grids_possible = true;
    let mut spots: Vec<Loc> = Vec::new();

    let is_player = !matches!(origin, EffectSource::Monster(_)) || subtype != 0;

    *ident = true;

    /* No teleporting in arena levels */
    if runtime.context.player.upkeep.arena_level {
        return true;
    }

    let Some(cave_id) = runtime.context.state.cave else {
        return true;
    };

    let t_mon = runtime
        .context
        .state
        .chunk(cave_id)
        .and_then(|cave| monster_target_monster(cave, origin));

    /* Establish the coordinates to teleport from, if we don't know already */
    if start.x != 0 || start.y != 0 {
        /* We're good */
    } else if let Some(target_id) = t_mon {
        /* Monster targeting another monster */
        if let Some(cave) = runtime.context.state.chunk(cave_id) {
            if let Some(mon) = cave_monster(cave, i32::from(target_id.0)) {
                start = mon.grid;
            }
        }
    } else if is_player {
        /* Decoys get destroyed */
        let decoy = runtime
            .context
            .state
            .chunk(cave_id)
            .map_or(Loc::default(), cave_find_decoy);
        if (decoy.x != 0 || decoy.y != 0) && subtype != 0 {
            square_destroy_decoy(
                runtime.context.data,
                runtime.context.state,
                runtime.context.player,
                runtime.messages,
                runtime.context.events,
                cave_id,
                decoy,
            );
            return true;
        }

        start = runtime.context.player.grid;

        /* Check for a no teleport grid */
        let no_tele_grid = runtime
            .context
            .state
            .chunk(cave_id)
            .is_some_and(|cave| square_isno_teleport(cave, start));
        if no_tele_grid && (dis > 10 || dis == 0) {
            msg(
                runtime.messages,
                runtime.context.events,
                Some(c"Teleportation forbidden!"),
                &[],
            );
            return true;
        }

        /* Check for a no teleport curse */
        if player_of_has(Some(runtime.context.player), OF_NO_TELEPORT) {
            equip_learn_flag(
                runtime.context.data,
                runtime.context.state,
                runtime.messages,
                runtime.context.events,
                runtime.context.player,
                OF_NO_TELEPORT,
            );
            msg(
                runtime.messages,
                runtime.context.events,
                Some(c"Teleportation forbidden!"),
                &[],
            );
            return true;
        }
    } else {
        let EffectSource::Monster(source_id) = origin else {
            return false;
        };
        let Some(cave) = runtime.context.state.chunk(cave_id) else {
            return false;
        };
        let Some(mon) = cave_monster(cave, i32::from(source_id.0)) else {
            return false;
        };
        start = mon.grid;
    }

    let (cave_height, cave_width) = {
        let Some(cave) = runtime.context.state.chunk(cave_id) else {
            return true;
        };
        (cave.height, cave.width)
    };

    /* Percentage of the largest cardinal distance to an edge */
    if perc != 0 {
        let vertical = start.y.max(cave_height - start.y);
        let horizontal = start.x.max(cave_width - start.x);
        dis = (vertical.max(horizontal) * perc) / 100;
    }

    /*
     * Randomise the distance a little, besides what is allowed by the dice
     */
    if runtime.context.rng.one_in_(2) {
        dis -= runtime.context.rng.randint0(dis / 4);
    } else {
        dis += runtime.context.rng.randint0(dis / 4);
    }

    /* Make a list of the best grids, scoring by how good an approximation
     * the distance from the start is to the distance we want */
    if let Some(cave) = runtime.context.state.chunk(cave_id) {
        for y in 1..(cave.height - 1) {
            for x in 1..(cave.width - 1) {
                let grid = Loc { x, y };
                let d = distance(grid, start);
                let score = (d - dis).abs();

                /* Must move */
                if d == 0 {
                    continue;
                }

                if !has_teleport_destination_prereqs(runtime.context.data, cave, grid, is_player) {
                    continue;
                }

                /* No teleporting into vaults and such, unless there's no choice */
                if square_isvault(cave, grid) {
                    if !only_vault_grids_possible {
                        continue;
                    }
                } else {
                    /* Just starting to consider non-vault grids, so reset score */
                    if only_vault_grids_possible {
                        current_score = 2 * max_dim;
                    }
                    only_vault_grids_possible = false;
                }

                /* Do we have better spots already? */
                if score > current_score {
                    continue;
                }

                /* If improving start a new list, otherwise extend the old one */
                if score < current_score {
                    current_score = score;
                    spots.clear();
                }
                spots.push(grid);
            }
        }
    }

    /* Report failure (very unlikely) */
    if spots.is_empty() {
        if is_player {
            msg(
                runtime.messages,
                runtime.context.events,
                Some(c"Failed to find teleport destination!"),
                &[],
            );
        } else if let EffectSource::Monster(source_id) = origin {
            let state = &mut *runtime.context.state;
            let mon_opt = state
                .chunks
                .get(cave_id.0)
                .and_then(|c| c.as_ref())
                .and_then(|cave| {
                    let mon = cave_monster(cave, i32::from(source_id.0))?;
                    square_isseen(cave, mon.grid).then_some(mon)
                });
            if let Some(mon) = mon_opt {
                add_monster_message(
                    &mut runtime.context.player.upkeep,
                    &mut state.monster_messages,
                    cave_id,
                    mon,
                    (runtime.panel_contains)(mon.grid),
                    MON_MSG_BRIEF_PUZZLE,
                    true,
                );
            }
        }
        return true;
    }

    /* Pick a spot (preserving C's head-prepended linked-list order) */
    let pick = runtime.context.rng.randint0(spots.len() as i32) as usize;
    let dest = spots[spots.len() - 1 - pick];

    /* Sound */
    sound(
        runtime.context.player,
        runtime.context.events,
        if is_player { MSG_TELEPORT } else { MSG_TPOTHER },
    );

    /* Move player or monster */
    monster_swap(
        runtime.paths,
        runtime.context,
        runtime.messages,
        runtime.target,
        runtime.ui,
        runtime.log,
        runtime.timed_hooks,
        start,
        dest,
    );
    if is_player {
        player_handle_post_move(
            runtime.paths,
            runtime.context,
            runtime.messages,
            runtime.target,
            runtime.ui,
            runtime.log,
            runtime.timed_hooks,
            true,
            matches!(origin, EffectSource::Monster(_)),
        );
    }

    /* Clear any projection marker to prevent double processing */
    if let Some(sq) = runtime
        .context
        .state
        .chunk_mut(cave_id)
        .and_then(|c| c.squares.get_mut(dest.y as usize))
        .and_then(|row| row.get_mut(dest.x as usize))
    {
        flag_off(&mut sq.info, SQUARE_SIZE, SQUARE_PROJECT);
    }

    /* Clear monster target if it's no longer visible */
    let able = runtime
        .context
        .state
        .chunk(cave_id)
        .and_then(|cave| target_get_monster(cave, runtime.target))
        .is_some_and(|mon| {
            target_able(
                runtime.context.data,
                runtime.context.player,
                runtime.context.state,
                cave_id,
                Some(mon),
            )
        });
    if !able {
        target_set_monster(
            runtime.context.data,
            runtime.context.player,
            runtime.context.state,
            cave_id,
            runtime.target,
            None,
        );
    }

    /* Lots of updates after monster_swap */
    runtime.timed_hooks.handle_stuff(runtime.context);

    true
}

/// Player upkeep requests these effects make (`src/player-calcs.h`).
const PU_UPDATE_VIEW: u32 = 0x0000_0020;
const PU_MONSTERS: u32 = 0x0000_0040;
const PR_MANA: u32 = 0x0000_0080;
const PR_HEALTH: u32 = 0x0000_0200;
const PR_EQUIP: u32 = 0x0008_0000;
const PR_MONLIST: u32 = 0x0080_0000;
const PR_ITEMLIST: u32 = 0x0100_0000;
/// `src/mon-desc.h`: MDESC_STANDARD.
const MDESC_STANDARD: i32 = MDESC_CAPITAL | MDESC_IND_HID | MDESC_PRO_HID | MDESC_COMMA;

/// Drain some light from the player's light source, if possible.
/// Rust ownership signature.
/// Port of `src/effect-handler-general.c:effect_handler_DRAIN_LIGHT:1837-1860`.
pub fn effect_handler_drain_light(
    runtime: &mut EffectRuntime<'_, '_>,
    value: RandomValue,
    ident: &mut bool,
) -> bool {
    let context = &mut *runtime.context;
    let drain = effect_calculate_value(context.rng, context.state, value, 0, false);
    let blind = context.player.timed[TMD_BLIND as usize] != 0;
    let light_slot = slot_by_name(&context.data.bodies.slots, context.player, c"light");
    let Some(id) = slot_object(&context.data.bodies.slots, context.player, light_slot) else {
        return true;
    };
    let (obj, _) = context
        .player
        .gear_object_and_known_mut(id)
        .expect("the equipped light");
    if !flag_has(&obj.flags, OF_SIZE, OF_NO_FUEL) && obj.timeout > 0 {
        // Reduce fuel
        obj.timeout = (i32::from(obj.timeout) - drain) as i16;
        if obj.timeout < 1 {
            obj.timeout = 1;
        }

        // Notice
        if !blind {
            msg(
                runtime.messages,
                context.events,
                Some(c"Your light dims."),
                &[],
            );
            *ident = true;
        }

        // Redraw stuff
        context.player.upkeep.redraw |= PR_EQUIP;
    }
    true
}

/// Drain mana from the player, healing the caster.
/// Rust ownership signature.
/// Port of `src/effect-handler-general.c:effect_handler_DRAIN_MANA:1866-1937`.
pub fn effect_handler_drain_mana(
    runtime: &mut EffectRuntime<'_, '_>,
    origin: &EffectSource<'_>,
    value: RandomValue,
    ident: &mut bool,
) -> bool {
    let mut drain =
        effect_calculate_value(runtime.context.rng, runtime.context.state, value, 0, false);
    let cave_id = runtime.context.state.cave.expect("the active dungeon");
    let monster = match origin {
        EffectSource::Trap(_) => None,
        EffectSource::Monster(id) => Some(*id),
        _ => panic!("only a monster or a trap drains mana"),
    };
    let cave = runtime
        .context
        .state
        .chunk(cave_id)
        .expect("the active dungeon");
    let t_mon = monster_target_monster(cave, origin);
    let decoy = cave_find_decoy(cave);
    *ident = true;

    // Get the monster name (or "it")
    let mut m_name = [0; 80];
    if let Some(id) = monster {
        let mon = cave_monster(cave, i32::from(id.0));
        let in_panel = mon.is_some_and(|mon| (runtime.panel_contains)(mon.grid));
        monster_desc(
            &runtime.context.data.monsters.records,
            in_panel,
            &mut m_name,
            80,
            mon,
            MDESC_STANDARD,
        );
    }

    // Target is another monster - disenchant it
    if let Some(target) = t_mon {
        mon_inc_timed(
            &mut MonsterTransition {
                data: runtime.context.data,
                player: runtime.context.player,
                rng: runtime.context.rng,
                events: runtime.context.events,
                state: runtime.context.state,
                chunk: cave_id,
                monster: target,
                panel_contains: runtime.panel_contains,
                relocate: runtime.relocate,
            },
            runtime.log,
            MON_TMD_DISEN,
            drain.max(0),
            0,
            false,
        );
        return true;
    }

    // Target was a decoy - destroy it
    if decoy.y != 0 && decoy.x != 0 {
        square_destroy_decoy(
            runtime.context.data,
            runtime.context.state,
            runtime.context.player,
            runtime.messages,
            runtime.context.events,
            cave_id,
            decoy,
        );
        return true;
    }

    // The player has no mana
    if runtime.context.player.csp == 0 {
        msg(
            runtime.messages,
            runtime.context.events,
            Some(c"The draining fails."),
            &[],
        );
        if let Some(id) = monster {
            update_smart_learn(
                runtime.context.data,
                runtime.context.state,
                runtime.context.rng,
                runtime.messages,
                runtime.context.events,
                runtime.context.player,
                cave_id,
                id,
                0,
                PF_NO_MANA,
                -1,
            );
        }
        return true;
    }

    // Drain the given amount if the player has that much, or all of it
    let player = &mut *runtime.context.player;
    if drain >= i32::from(player.csp) {
        drain = i32::from(player.csp);
        player.csp = 0;
        player.csp_frac = 0;
    } else {
        player.csp = (i32::from(player.csp) - drain) as i16;
    }

    // Heal the monster
    if let Some(id) = monster {
        let cave = runtime
            .context
            .state
            .chunk_mut(cave_id)
            .expect("the active dungeon");
        let index = usize::try_from(id.0).expect("a live monster slot");
        let mon = cave.monsters[index].as_mut().expect("the draining monster");
        if mon.hp < mon.maxhp {
            mon.hp = (i32::from(mon.hp) + 6 * drain).min(i32::from(mon.maxhp)) as i16;

            // Redraw (later) if needed
            let tracked = player.upkeep.health_who == Some(id);
            if tracked {
                player.upkeep.redraw |= PR_HEALTH;
            }

            // Special message
            if monster_is_visible(Some(mon)) {
                let name = CStr::from_bytes_until_nul(&m_name).expect("a terminated name");
                msg(
                    runtime.messages,
                    runtime.context.events,
                    Some(c"%s appears healthier."),
                    &[VariadicArg::Text(name.to_owned())],
                );
            }
        }
    }

    // Redraw mana
    player.upkeep.redraw |= PR_MANA;
    true
}

/// Drain a stat temporarily. The stat index is the effect's subtype.
/// Rust ownership signature.
/// Port of `src/effect-handler-general.c:effect_handler_DRAIN_STAT:711-753`.
pub fn effect_handler_drain_stat(
    runtime: &mut EffectRuntime<'_, '_>,
    value: RandomValue,
    subtype: i32,
    ident: &mut bool,
) -> bool {
    let flag = sustain_flag(subtype);

    // Bounds check
    if flag < 0 {
        return false;
    }

    // ID
    *ident = true;

    let context = &mut *runtime.context;
    let stat_name = |data: &GameData| {
        desc_stat(data, subtype, false)
            .expect("a loaded stat property")
            .clone()
    };

    // Sustain
    if player_of_has(Some(context.player), flag) {
        // Notice effect
        equip_learn_flag(
            context.data,
            context.state,
            runtime.messages,
            context.events,
            context.player,
            flag,
        );

        // Message
        msg(
            runtime.messages,
            context.events,
            Some(c"You feel very %s for a moment, but the feeling passes."),
            &[VariadicArg::Text(stat_name(context.data))],
        );
        return true;
    }

    // Attempt to reduce the stat
    if player_stat_dec(Some(context.player), subtype, false) {
        let dam = effect_calculate_value(context.rng, context.state, value, 0, false);
        let dam = player_apply_damage_reduction(Some(context.player), dam);

        // Notice effect
        equip_learn_flag(
            context.data,
            context.state,
            runtime.messages,
            context.events,
            context.player,
            flag,
        );

        // Message
        let dam_text = if dam > 0 && context.player.opts.opt[OPT_SHOW_DAMAGE as usize] {
            CString::new(format!(" ({dam})")).expect("digits hold no NUL")
        } else {
            CString::default()
        };
        msgt(
            context.player,
            runtime.messages,
            context.events,
            MSG_DRAIN_STAT as u32,
            Some(c"You feel very %s.%s"),
            &[
                VariadicArg::Text(stat_name(context.data)),
                VariadicArg::Text(dam_text),
            ],
        );
        take_hit(
            context.rng,
            runtime.messages,
            context.commands,
            context.events,
            context.state,
            runtime.ui,
            context.player,
            dam,
            c"stat drain",
        );
    }

    true
}

/// Create a granite wall on the grid of the trap which caused the effect.
/// Rust ownership signature.
/// Port of `src/effect-handler-general.c:effect_handler_GRANITE:3611-3621`.
pub fn effect_handler_granite(
    runtime: &mut EffectRuntime<'_, '_>,
    origin: &EffectSource<'_>,
) -> bool {
    let EffectSource::Trap(Some(trap)) = origin else {
        panic!("only a trap raises granite");
    };
    let grid = trap.grid;
    let context = &mut *runtime.context;
    let cave_id = context.state.cave.expect("the active dungeon");
    square_set_feat(
        context.data,
        context.player,
        context.rng,
        runtime.messages,
        context.events,
        context.state,
        cave_id,
        grid,
        FEAT_GRANITE,
    );
    let daytime = is_daytime(context.data, context.state);
    let cave = context
        .state
        .chunk_mut(cave_id)
        .expect("the active dungeon");
    if cave.depth == 0 {
        expose_to_sun(context.data, cave, grid, daytime);
    }

    context.player.upkeep.update |= PU_UPDATE_VIEW | PU_MONSTERS;
    context.player.upkeep.redraw |= PR_MONLIST | PR_ITEMLIST;
    true
}

/// Cause up to three grids around the player to fill with rubble.
/// Rust ownership signature.
/// Port of `src/effect-handler-general.c:effect_handler_RUBBLE:3555-3605`.
pub fn effect_handler_rubble(runtime: &mut EffectRuntime<'_, '_>, ident: &mut bool) -> bool {
    let context = &mut *runtime.context;
    let cave_id = context.state.cave.expect("the active dungeon");

    // First work out how many grids to fill, limited to those available
    let mut rubble_grids = context.rng.randint1(3);
    let cave = context.state.chunk(cave_id).expect("the active dungeon");
    let open_grids = count_neighbors(
        None,
        cave,
        context.player.grid,
        &|c, grid| square_isempty(context.data, c, grid),
        false,
    );
    rubble_grids = rubble_grids.min(open_grids);

    // Avoid infinite loops
    let mut iterations = 0;
    while rubble_grids > 0 && iterations < 10 {
        // Look around the player
        for offset in DDGRID_DDD.iter().take(8) {
            // Extract adjacent (legal) location
            let grid = Loc {
                x: context.player.grid.x + offset.x,
                y: context.player.grid.y + offset.y,
            };
            let cave = context.state.chunk(cave_id).expect("the active dungeon");
            if !square_in_bounds_fully(cave, grid) || !square_isempty(context.data, cave, grid) {
                continue;
            }

            if context.rng.one_in_(3) {
                let feat = if context.rng.one_in_(2) {
                    FEAT_PASS_RUBBLE
                } else {
                    FEAT_RUBBLE
                };
                square_set_feat(
                    context.data,
                    context.player,
                    context.rng,
                    runtime.messages,
                    context.events,
                    context.state,
                    cave_id,
                    grid,
                    feat,
                );
                let daytime = is_daytime(context.data, context.state);
                let cave = context
                    .state
                    .chunk_mut(cave_id)
                    .expect("the active dungeon");
                if cave.depth == 0 {
                    expose_to_sun(context.data, cave, grid, daytime);
                }
                rubble_grids -= 1;
            }
        }
        iterations += 1;
    }

    *ident = true;

    // Fully update the visuals
    context.player.upkeep.update |= PU_UPDATE_VIEW | PU_MONSTERS;

    // Redraw monster list
    context.player.upkeep.redraw |= PR_MONLIST | PR_ITEMLIST;
    true
}

/// Raise a player timer. `extension` replaces the amount for an active timer.
fn raise_player_timer(
    runtime: &mut EffectRuntime<'_, '_>,
    origin: &EffectSource<'_>,
    amount: i32,
    subtype: i32,
    extension: i32,
    aware: bool,
    check: bool,
) {
    let active = runtime.context.player.timed[subtype as usize] != 0;
    let amount = if !active || extension == 0 {
        amount.max(0)
    } else {
        extension
    };
    let can_disturb = !matches!(origin, EffectSource::Player) || !aware;
    // The timed transition reports through the game state's messages.
    std::mem::swap(&mut runtime.context.state.messages, runtime.messages);
    player_inc_timed(
        runtime.context,
        runtime.timed_hooks,
        subtype,
        amount,
        true,
        can_disturb,
        check,
    );
    std::mem::swap(&mut runtime.context.state.messages, runtime.messages);
}

/// Extend a player timer, or a monster's when one targets another.
/// Rust ownership signature.
/// Port of `src/effect-handler-general.c:effect_handler_TIMED_INC:600-663`.
pub fn effect_handler_timed_inc(
    runtime: &mut EffectRuntime<'_, '_>,
    origin: &EffectSource<'_>,
    value: RandomValue,
    subtype: i32,
    other: i32,
    aware: bool,
    ident: &mut bool,
) -> bool {
    let amount =
        effect_calculate_value(runtime.context.rng, runtime.context.state, value, 0, false);
    let cave_id = runtime.context.state.cave.expect("the active dungeon");
    let cave = runtime
        .context
        .state
        .chunk(cave_id)
        .expect("the active dungeon");
    let t_mon = monster_target_monster(cave, origin);
    let decoy = cave_find_decoy(cave);
    let monster_turn = cave.mon_current > 0;
    *ident = true;

    // Destroy decoy if it's a monster attack
    if monster_turn && decoy.y != 0 && decoy.x != 0 {
        square_destroy_decoy(
            runtime.context.data,
            runtime.context.state,
            runtime.context.player,
            runtime.messages,
            runtime.context.events,
            cave_id,
            decoy,
        );
        return true;
    }

    // Check for monster targeting another monster
    if let Some(target) = t_mon {
        // Will do until monster and player timed effects are fused
        let effect = match subtype {
            TMD_CONFUSED => Some(MON_TMD_CONF),
            TMD_SLOW => Some(MON_TMD_SLOW),
            TMD_PARALYZED => Some(MON_TMD_HOLD),
            TMD_BLIND => Some(MON_TMD_STUN),
            TMD_AFRAID => Some(MON_TMD_FEAR),
            TMD_AMNESIA => Some(MON_TMD_SLEEP),
            _ => None,
        };
        if let Some(effect) = effect {
            mon_inc_timed(
                &mut MonsterTransition {
                    data: runtime.context.data,
                    player: runtime.context.player,
                    rng: runtime.context.rng,
                    events: runtime.context.events,
                    state: runtime.context.state,
                    chunk: cave_id,
                    monster: target,
                    panel_contains: runtime.panel_contains,
                    relocate: runtime.relocate,
                },
                runtime.log,
                effect,
                amount.max(0),
                0,
                false,
            );
        }
        return true;
    }

    raise_player_timer(runtime, origin, amount, subtype, other, aware, true);
    true
}

/// Extend a player timer which no resistance stops.
/// Rust ownership signature.
/// Port of `src/effect-handler-general.c:effect_handler_TIMED_INC_NO_RES:668-682`.
pub fn effect_handler_timed_inc_no_res(
    runtime: &mut EffectRuntime<'_, '_>,
    origin: &EffectSource<'_>,
    value: RandomValue,
    subtype: i32,
    other: i32,
    aware: bool,
    ident: &mut bool,
) -> bool {
    let amount =
        effect_calculate_value(runtime.context.rng, runtime.context.state, value, 0, false);
    raise_player_timer(runtime, origin, amount, subtype, other, aware, false);
    *ident = true;
    true
}

/// Summon monsters near the summoner or the player.
/// Rust ownership signature.
/// Port of `src/effect-handler-general.c:effect_handler_SUMMON:1862-1949`.
pub fn effect_handler_summon(
    runtime: &mut EffectRuntime<'_, '_>,
    origin: &EffectSource<'_>,
    value: RandomValue,
    subtype: i32,
    other: i32,
    ident: &mut bool,
) -> bool {
    let mut summon_max =
        effect_calculate_value(runtime.context.rng, runtime.context.state, value, 0, false);
    let message_type = summon_message_type(runtime.context.data, subtype);
    let fallback = summon_fallback_type(runtime.context.data, subtype);
    let mut count = 0;

    sound(runtime.context.player, runtime.context.events, message_type);

    // No summoning in arena levels
    if runtime.context.player.upkeep.arena_level {
        return true;
    }

    let cave_id = runtime.context.state.cave.expect("the active dungeon");
    // Monster summon
    if let EffectSource::Monster(id) = origin {
        let chunk = runtime
            .context
            .state
            .chunk(cave_id)
            .expect("the active dungeon");
        let mon = cave_monster(chunk, i32::from(id.0)).expect("the summoner");
        let grid = mon.grid;
        let race =
            &runtime.context.data.monsters.records[mon.race.expect("a live summoner").0 as usize];
        let (rlev, base) = (race.level, race.base);

        // Set the kin_base if necessary
        if subtype == summon_name_to_idx(&runtime.context.data.summons.records, Some(c"KIN")) {
            runtime.context.state.kin_base = base;
        }

        // Continue summoning until we reach the current dungeon level
        let mut val = 0;
        let mut summon_of = |runtime: &mut EffectRuntime<'_, '_>, kind: i32| {
            let mut attempts = 0;
            while val < i32::from(runtime.context.player.depth) * rlev && attempts < summon_max {
                let level = summon_specific(runtime, grid, rlev + other, kind, false, false);
                val += level * level;
                // Count the attempt in case no monsters were available
                attempts += 1;
                if val > 0 {
                    count += 1;
                }
            }
            count
        };
        // If the summon failed and there's a fallback type, use that
        if summon_of(runtime, subtype) == 0 && fallback >= 0 {
            summon_of(runtime, fallback);
        }

        // Summoner failed
        if count == 0 {
            msg(
                runtime.messages,
                runtime.context.events,
                Some(c"But nothing comes."),
                &[],
            );
        }
    } else {
        // If not a monster summon, it's simple
        while summon_max != 0 {
            let call = runtime.context.rng.one_in_(4);
            let grid = runtime.context.player.grid;
            let level = i32::from(runtime.context.player.depth) + other;
            count += summon_specific(runtime, grid, level, subtype, true, call);
            summon_max -= 1;
        }
    }

    // Identify
    *ident = true;

    // Message for the blind
    if count != 0 && runtime.context.player.timed[TMD_BLIND as usize] != 0 {
        let what = if count > 1 {
            c"many things"
        } else {
            c"something"
        };
        msgt(
            runtime.context.player,
            runtime.messages,
            runtime.context.events,
            message_type as u32,
            Some(c"You hear %s appear nearby."),
            &[VariadicArg::Text(what.to_owned())],
        );
    }

    true
}

/// Teleport the player or a monster to a grid, or next to it.
/// Rust ownership signature.
/// Port of `src/effect-handler-general.c:effect_handler_TELEPORT_TO:2558-2690`.
pub fn effect_handler_teleport_to(
    runtime: &mut EffectRuntime<'_, '_>,
    origin: &EffectSource<'_>,
    subtype: i32,
    y: i32,
    x: i32,
    ident: &mut bool,
) -> bool {
    let cave_id = runtime.context.state.cave.expect("the active dungeon");
    let cave = runtime
        .context
        .state
        .chunk(cave_id)
        .expect("the active dungeon");
    let t_mon = monster_target_monster(cave, origin);
    let mut dis = 0;
    let mut ctr = 0;
    let mut dim_door = false;
    let mut player_moves = false;

    *ident = true;

    // No teleporting in arena levels
    if runtime.context.player.upkeep.arena_level {
        return true;
    }

    let mon_grid = match origin {
        EffectSource::Monster(id) => Some(
            cave_monster(cave, i32::from(id.0))
                .expect("the casting monster")
                .grid,
        ),
        _ => None,
    };
    let decoyed = match origin {
        EffectSource::Monster(id) => monster_is_decoyed(
            runtime.context.data,
            cave,
            cave_monster(cave, i32::from(id.0)),
        ),
        _ => false,
    };

    // Where are we coming from?
    let start = if let Some(target) = t_mon {
        // Monster being teleported
        cave_monster(cave, i32::from(target.0))
            .expect("the target monster")
            .grid
    } else if subtype != 0 {
        let Some(grid) = mon_grid else {
            msg(
                runtime.messages,
                runtime.context.events,
                Some(c"Bug: TELEPORT_TO:SELF effect used that is not cast by a monster."),
                &[],
            );
            return true;
        };
        // Monster teleporting to the player
        grid
    } else {
        // Targeted decoys get destroyed
        if decoyed {
            let decoy = cave_find_decoy(cave);
            square_destroy_decoy(
                runtime.context.data,
                runtime.context.state,
                runtime.context.player,
                runtime.messages,
                runtime.context.events,
                cave_id,
                decoy,
            );
            return true;
        }

        // Player being teleported
        player_moves = true;
        let start = runtime.context.player.grid;

        // Check for a no teleport grid
        if square_isno_teleport(cave, start) {
            msg(
                runtime.messages,
                runtime.context.events,
                Some(c"Teleportation forbidden!"),
                &[],
            );
            return true;
        }

        // Check for a no teleport curse
        if player_of_has(Some(runtime.context.player), OF_NO_TELEPORT) {
            equip_learn_flag(
                runtime.context.data,
                runtime.context.state,
                runtime.messages,
                runtime.context.events,
                runtime.context.player,
                OF_NO_TELEPORT,
            );
            msg(
                runtime.messages,
                runtime.context.events,
                Some(c"Teleportation forbidden!"),
                &[],
            );
            return true;
        }
        start
    };

    // Where are we going?
    let aim = if y != 0 && x != 0 {
        // Effect was given co-ordinates
        Loc { x, y }
    } else if let Some(grid) = mon_grid {
        // Spell cast by monster
        if subtype != 0 {
            // Monster teleporting to player
            dis = 2;
            runtime.context.player.grid
        } else {
            // Player being teleported to monster
            grid
        }
    } else {
        // Player choice
        let mut dir = DIR_TARGET;
        loop {
            if !get_aim_dir(runtime.ui, Some(&mut dir)) {
                return false;
            }
            if dir != DIR_TARGET
                || target_okay(
                    runtime.context.data,
                    runtime.context.player,
                    runtime.context.state,
                    cave_id,
                    runtime.target,
                )
            {
                break;
            }
        }
        let mut aim = Loc::default();
        if dir == DIR_TARGET {
            target_get(runtime.target, Some(&mut aim));
        } else {
            aim = Loc {
                x: start.x + i32::from(DDX[dir as usize]),
                y: start.y + i32::from(DDY[dir as usize]),
            };
        }

        // Randomise the landing a bit if it's a vault
        let cave = runtime
            .context
            .state
            .chunk(cave_id)
            .expect("the active dungeon");
        if square_isvault(cave, aim) {
            dis = 10;
        }
        dim_door = true;
        aim
    };

    // Find a usable location
    let land = loop {
        // Pick a nearby legal location
        let land = loop {
            let land = rand_loc(runtime.context.rng, aim, dis, dis);
            let cave = runtime
                .context
                .state
                .chunk(cave_id)
                .expect("the active dungeon");
            if square_in_bounds_fully(cave, land) {
                break land;
            }
        };

        let cave = runtime
            .context
            .state
            .chunk(cave_id)
            .expect("the active dungeon");
        if has_teleport_destination_prereqs(runtime.context.data, cave, land, player_moves) {
            break land;
        }

        // Occasionally advance the distance
        ctr += 1;
        if ctr > 4 * dis * dis + 4 * dis + 1 {
            ctr = 0;
            dis += 1;
        }
    };

    // Sound
    sound(runtime.context.player, runtime.context.events, MSG_TELEPORT);

    // Move player or monster
    monster_swap(
        runtime.paths,
        runtime.context,
        runtime.messages,
        runtime.target,
        runtime.ui,
        runtime.log,
        runtime.timed_hooks,
        start,
        land,
    );
    if player_moves {
        player_handle_post_move(
            runtime.paths,
            runtime.context,
            runtime.messages,
            runtime.target,
            runtime.ui,
            runtime.log,
            runtime.timed_hooks,
            true,
            matches!(origin, EffectSource::Monster(_)),
        );
    }

    let cave = runtime
        .context
        .state
        .chunk_mut(cave_id)
        .expect("the active dungeon");
    // Cancel target if necessary
    if dim_door {
        target_set_location(cave, runtime.target, 0, 0);
    }

    // Clear any projection marker to prevent double processing
    flag_off(
        &mut cave.squares[land.y as usize][land.x as usize].info,
        SQUARE_SIZE,
        SQUARE_PROJECT,
    );

    // Lots of updates after monster_swap
    let map_is_visible = || true;
    let display = PlayerDisplay {
        character_generated: true,
        map_is_visible: &map_is_visible,
    };
    handle_stuff(
        runtime.context.data,
        runtime.context.state,
        runtime.context.rng,
        runtime.messages,
        runtime.context.commands,
        runtime.context.events,
        &display,
        runtime.context.player,
    );
    true
}

/// Teleport the player one level up or down, or remove a targeted monster.
/// Rust ownership signature.
/// Port of `src/effect-handler-general.c:effect_handler_TELEPORT_LEVEL:2696-2797`.
pub fn effect_handler_teleport_level(
    runtime: &mut EffectRuntime<'_, '_>,
    origin: &EffectSource<'_>,
    ident: &mut bool,
) -> bool {
    let cave_id = runtime.context.state.cave.expect("the active dungeon");
    let max_depth = i32::from(runtime.context.player.max_depth);
    let mut target_depth = dungeon_get_next_level(
        runtime.context.data,
        Some(runtime.context.player),
        max_depth,
        1,
    );
    let cave = runtime
        .context
        .state
        .chunk(cave_id)
        .expect("the active dungeon");
    let t_mon = monster_target_monster(cave, origin);
    let decoy = cave_find_decoy(cave);
    let grid = runtime.context.player.grid;
    let no_teleport_grid = square_isno_teleport(cave, grid);

    *ident = true;

    // No teleporting in arena levels
    if runtime.context.player.upkeep.arena_level {
        return true;
    }

    // Check for monster targeting another monster
    if let Some(target) = t_mon {
        // Monster is just gone
        let state = &mut *runtime.context.state;
        if let Some(mon) = state
            .chunks
            .get(cave_id.0)
            .and_then(|c| c.as_ref())
            .and_then(|cave| cave_monster(cave, i32::from(target.0)))
        {
            add_monster_message(
                &mut runtime.context.player.upkeep,
                &mut state.monster_messages,
                cave_id,
                mon,
                (runtime.panel_contains)(mon.grid),
                MON_MSG_DISAPPEAR,
                false,
            );
        }
        delete_monster_idx(
            runtime.paths,
            runtime.context.data,
            runtime.context.player,
            runtime.context.rng,
            runtime.messages,
            runtime.context.commands,
            runtime.context.events,
            runtime.target,
            runtime.context.state,
            runtime.ui,
            runtime.log,
            cave_id,
            target,
        );
        return true;
    }

    // Targeted decoys get destroyed
    if decoy.y != 0 && decoy.x != 0 {
        square_destroy_decoy(
            runtime.context.data,
            runtime.context.state,
            runtime.context.player,
            runtime.messages,
            runtime.context.events,
            cave_id,
            decoy,
        );
        return true;
    }

    // Check for a no teleport grid
    if no_teleport_grid {
        msg(
            runtime.messages,
            runtime.context.events,
            Some(c"Teleportation forbidden!"),
            &[],
        );
        return true;
    }

    // Check for a no teleport curse
    if player_of_has(Some(runtime.context.player), OF_NO_TELEPORT) {
        equip_learn_flag(
            runtime.context.data,
            runtime.context.state,
            runtime.messages,
            runtime.context.events,
            runtime.context.player,
            OF_NO_TELEPORT,
        );
        msg(
            runtime.messages,
            runtime.context.events,
            Some(c"Teleportation forbidden!"),
            &[],
        );
        return true;
    }

    // Resist hostile teleport
    if matches!(origin, EffectSource::Monster(_))
        && player_resists(Some(runtime.context.player), ELEM_NEXUS)
    {
        msg(
            runtime.messages,
            runtime.context.events,
            Some(c"You resist the effect!"),
            &[],
        );
        return true;
    }

    let data = &mut *runtime.context.data;
    let player = &mut *runtime.context.player;
    let depth = i32::from(player.depth);
    let force_descend = player.opts.opt[OPT_BIRTH_FORCE_DESCEND as usize];
    let mut up = !(force_descend || depth == 0);
    let mut down = true;

    // No forcing player down to quest levels if they can't leave
    if !up && is_quest(data, Some(player), target_depth) {
        down = false;
    }

    // Can't leave quest levels or go down deeper than the dungeon
    if is_quest(data, Some(player), depth) || depth >= i32::from(data.constants.max_depth) - 1 {
        down = false;
    }

    // Determine up/down if not already done
    if up && down {
        if runtime.context.rng.randint0(100) < 50 {
            up = false;
        } else {
            down = false;
        }
    }

    if !up && !down {
        msg(
            runtime.messages,
            runtime.context.events,
            Some(c"Nothing happens."),
            &[],
        );
        return true;
    }

    // Now change level. The command queue is flushed so the character does not
    // lose an action on first entering the new level.
    let text = if up {
        c"You rise up through the ceiling."
    } else {
        c"You sink through the floor."
    };
    msgt(
        runtime.context.player,
        runtime.messages,
        runtime.context.events,
        MSG_TPLEVEL as u32,
        Some(text),
        &[],
    );
    cmdq_flush(runtime.context.commands);
    let (from, step) = if up {
        (depth, -1)
    } else if force_descend {
        (max_depth, 1)
    } else {
        (depth, 1)
    };
    target_depth = dungeon_get_next_level(
        runtime.context.data,
        Some(runtime.context.player),
        from,
        step,
    );
    let mut daycount = runtime.context.state.daycount;
    dungeon_change_level(
        runtime.context.data,
        runtime.context.state,
        runtime.context.player,
        runtime.context.rng,
        runtime.messages,
        runtime.context.events,
        runtime.log,
        &mut daycount,
        target_depth,
    )
    .expect("store upkeep on the way to town");
    runtime.context.state.daycount = daycount;
    true
}

/// Disenchant a random item the player has equipped.
/// Rust ownership signature.
/// Port of `src/effect-handler-general.c:effect_handler_DISENCHANT:2016-2112`.
pub fn effect_handler_disenchant(runtime: &mut EffectRuntime<'_, '_>, ident: &mut bool) -> bool {
    let context = &mut *runtime.context;
    let slots = &context.data.bodies.slots;
    let body_count = i32::from(context.player.body.count);
    let is =
        |slot: i32, kind: i32| slot_type_is(context.data, slots, Some(context.player), slot, kind);
    // Ignore rings, amulets and lights
    let open =
        |slot: i32| !is(slot, EQUIP_RING) && !is(slot, EQUIP_AMULET) && !is(slot, EQUIP_LIGHT);

    // Count slots
    let mut count = (0..body_count).filter(|&slot| open(slot)).count() as i32;

    // Pick one at random
    let mut chosen = -1;
    for slot in (0..body_count).rev() {
        if !open(slot) {
            continue;
        }
        let pick = context.rng.one_in_(count);
        count -= 1;
        if pick {
            chosen = slot;
            break;
        }
    }
    let weapon = chosen >= 0 && (is(chosen, EQUIP_WEAPON) || is(chosen, EQUIP_BOW));

    // Notice
    *ident = true;

    // No item, nothing happens
    let Some(id) = slot_object(slots, context.player, chosen) else {
        return true;
    };

    // Nothing to disenchant
    let obj = context.player.gear_object(id).expect("equipped gear");
    if obj.to_h <= 0 && obj.to_d <= 0 && obj.to_a <= 0 {
        return true;
    }
    let artifact = obj.artifact.is_some();
    let single = obj.number == 1;

    // Describe the object
    let known = obj
        .known
        .and_then(|known| context.player.known_gear_slots[usize::from(known.0)].as_ref());
    let mut o_name = [0; 80];
    object_desc(
        context.data,
        context.state,
        &mut o_name,
        80,
        Some(obj),
        known,
        ODESC_BASE,
        Some(context.player),
    );
    let o_name = CStr::from_bytes_until_nul(&o_name)
        .expect("a terminated object name")
        .to_owned();
    let label = i64::from(gear_to_label(context.data, context.player, id) as u8);

    // Artifacts have a 60% chance to resist
    if artifact && context.rng.randint0(100) < 60 {
        msg(
            runtime.messages,
            context.events,
            Some(c"Your %s (%c) resist%s disenchantment!"),
            &[
                VariadicArg::Text(o_name),
                VariadicArg::Signed(label),
                VariadicArg::Text(if single { c"s" } else { c"" }.to_owned()),
            ],
        );
        return true;
    }

    // Apply disenchantment, depending on which kind of equipment
    let rng = &mut *context.rng;
    let mut wear = |value: &mut i16| {
        if *value > 0 {
            *value -= 1;
        }
        if *value > 5 && rng.randint0(100) < 20 {
            *value -= 1;
        }
    };
    let (obj, known) = context
        .player
        .gear_object_and_known_mut(id)
        .expect("equipped gear");
    let known = known.expect("the item's known record");
    if weapon {
        wear(&mut obj.to_h);
        known.to_h = obj.to_h;
        wear(&mut obj.to_d);
        known.to_d = obj.to_d;
    } else {
        wear(&mut obj.to_a);
        known.to_a = obj.to_a;
    }

    msg(
        runtime.messages,
        context.events,
        Some(c"Your %s (%c) %s disenchanted!"),
        &[
            VariadicArg::Text(o_name),
            VariadicArg::Signed(label),
            VariadicArg::Text(if single { c"was" } else { c"were" }.to_owned()),
        ],
    );

    // Recalculate bonuses
    context.player.upkeep.update |= PU_BONUS;

    // Window stuff
    context.player.upkeep.redraw |= PR_EQUIP;
    true
}

// BEGIN GENERATED SIGNATURE STUBS

/// Selects items that have at least one removable curse.
/// Port of `src/effect-handler-general.c:item_tester_uncursable:162-174`.
pub fn item_tester_uncursable(
    game_data: &crate::types::state::GameData,
    obj: Option<&crate::obj::types::Object>,
) -> bool {
    todo!()
}
/// Selects items that have at least one unknown rune.
/// Port of `src/effect-handler-general.c:item_tester_unknown:247-250`.
pub fn item_tester_unknown(
    game_data: &crate::types::state::GameData,
    obj: Option<&crate::obj::types::Object>,
) -> bool {
    todo!()
}
/// Dummy effect, to tell the effect code to pick one of the next
/// context->value.base + damroll(context->value.dice, context->value.sides)
/// effects at random.
/// Port of `src/effect-handler-general.c:effect_handler_RANDOM:493-496`.
pub fn effect_handler_random(
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Feed the player, or set their satiety level.
/// Port of `src/effect-handler-general.c:effect_handler_NOURISH:501-534`.
pub fn effect_handler_nourish(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Port of `src/effect-handler-general.c:effect_handler_CRUNCH:536-544`.
pub fn effect_handler_crunch(
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Cure a player status condition.
/// Port of `src/effect-handler-general.c:effect_handler_CURE:549-556`.
pub fn effect_handler_cure(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Set a (positive or negative) player status condition.
/// Port of `src/effect-handler-general.c:effect_handler_TIMED_SET:561-569`.
pub fn effect_handler_timed_set(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Extend a (positive or negative) monster status condition.
/// Port of `src/effect-handler-general.c:effect_handler_MON_TIMED_INC:667-680`.
pub fn effect_handler_mon_timed_inc(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Reduce a (positive or negative) player status condition.
/// If context->other is set, decrease by the current value / context->other
/// Port of `src/effect-handler-general.c:effect_handler_TIMED_DEC:686-695`.
pub fn effect_handler_timed_dec(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Create a glyph.
/// Port of `src/effect-handler-general.c:effect_handler_GLYPH:700-727`.
pub fn effect_handler_glyph(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Create a web.
/// Port of `src/effect-handler-general.c:effect_handler_WEB:732-768`.
pub fn effect_handler_web(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Lose a stat point permanently, in a stat other than the one specified
/// in context->subtype.
/// Port of `src/effect-handler-general.c:effect_handler_LOSE_RANDOM_STAT:852-869`.
pub fn effect_handler_lose_random_stat(
    game_data: &crate::types::state::GameData,
    player: &crate::player::types::Player,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Gain a stat point.  The stat index is context->subtype.
/// Port of `src/effect-handler-general.c:effect_handler_GAIN_STAT:875-888`.
pub fn effect_handler_gain_stat(
    game_data: &crate::types::state::GameData,
    player: &crate::player::types::Player,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Restores any drained experience
/// Port of `src/effect-handler-general.c:effect_handler_RESTORE_EXP:893-910`.
pub fn effect_handler_restore_exp(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Note the divisor of 2, a slight hack to simplify food description
/// Port of `src/effect-handler-general.c:effect_handler_GAIN_EXP:913-923`.
pub fn effect_handler_gain_exp(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Port of `src/effect-handler-general.c:effect_handler_RESTORE_MANA:1029-1046`.
pub fn effect_handler_restore_mana(
    player: &mut crate::player::types::Player,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &crate::types::state::GameState,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Attempt to uncurse an object
/// Port of `src/effect-handler-general.c:effect_handler_REMOVE_CURSE:1051-1088`.
pub fn effect_handler_remove_curse(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Set word of recall as appropriate
/// Port of `src/effect-handler-general.c:effect_handler_RECALL:1093-1161`.
pub fn effect_handler_recall(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    chunk_list: &mut crate::types::state::ChunkList,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Port of `src/effect-handler-general.c:effect_handler_DEEP_DESCENT:1163-1182`.
pub fn effect_handler_deep_descent(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Port of `src/effect-handler-general.c:effect_handler_ALTER_REALITY:1184-1192`.
pub fn effect_handler_alter_reality(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Map an area around a point, usually the player.
/// The height to map above and below the player is context->y,
/// the width either side of the player context->x.
/// For player level dependent areas, we use the hack of applying value dice
/// and sides as the height and width.
/// Port of `src/effect-handler-general.c:effect_handler_MAP_AREA:1201-1277`.
pub fn effect_handler_map_area(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Map an area around the recently detected monsters.
/// The height to map above and below each monster is context->y,
/// the width either side of each monster context->x.
/// For player level dependent areas, we use the hack of applying value dice
/// and sides as the height and width.
/// Port of `src/effect-handler-general.c:effect_handler_READ_MINDS:1286-1315`.
pub fn effect_handler_read_minds(
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Detect traps around the player.  The height to detect above and below the
/// player is context->y, the width either side of the player context->x.
/// Port of `src/effect-handler-general.c:effect_handler_DETECT_TRAPS:1321-1396`.
pub fn effect_handler_detect_traps(
    paths: &crate::types::state::Paths,
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Detect doors around the player.  The height to detect above and below the
/// player is context->y, the width either side of the player context->x.
/// Port of `src/effect-handler-general.c:effect_handler_DETECT_DOORS:1402-1465`.
pub fn effect_handler_detect_doors(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Detect stairs around the player.  The height to detect above and below the
/// player is context->y, the width either side of the player context->x.
/// Port of `src/effect-handler-general.c:effect_handler_DETECT_STAIRS:1471-1516`.
pub fn effect_handler_detect_stairs(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Sense money on the floor around the player.
/// Port of `src/effect-handler-general.c:effect_handler_SENSE_GOLD:1686-1698`.
pub fn effect_handler_sense_gold(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Detect money on the floor around the player.
/// Port of `src/effect-handler-general.c:effect_handler_DETECT_GOLD:1703-1715`.
pub fn effect_handler_detect_gold(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Help effect_handler_SENSE_OBJECTS() and effect_handler_DETECT_OBJECTS():
/// negate tval_is_money().
/// Port of `src/effect-handler-general.c:tval_is_not_money:1721-1724`.
pub fn tval_is_not_money(o: Option<&crate::obj::types::Object>) -> bool {
    todo!()
}
/// Sense objects which are not money around the player.
/// Port of `src/effect-handler-general.c:effect_handler_SENSE_OBJECTS:1729-1745`.
pub fn effect_handler_sense_objects(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Detect objects which are not money around the player.
/// Port of `src/effect-handler-general.c:effect_handler_DETECT_OBJECTS:1750-1765`.
pub fn effect_handler_detect_objects(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Detect living monsters around the player.  The height to detect above and
/// below the player is context->y.  The width to either side of the player is
/// context->x.
/// Port of `src/effect-handler-general.c:effect_handler_DETECT_LIVING_MONSTERS:1832-1843`.
pub fn effect_handler_detect_living_monsters(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Detect visible monsters around the player; note that this means monsters
/// which are in principle visible, not monsters the player can currently see.
///
/// The height to detect above and below the player is context->y.  The width
/// to either side of the player is context->x.
/// Port of `src/effect-handler-general.c:effect_handler_DETECT_VISIBLE_MONSTERS:1853-1865`.
pub fn effect_handler_detect_visible_monsters(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Detect invisible monsters around the player.  The height to detect above and
/// below the player is context->y.  The width to either side of the player is
/// context->x.
/// Port of `src/effect-handler-general.c:effect_handler_DETECT_INVISIBLE_MONSTERS:1873-1885`.
pub fn effect_handler_detect_invisible_monsters(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Detect monsters susceptible to fear around the player.  The height to detect
/// above and below the player is context->y.  The width to either side of
/// the player is context->x.
/// Port of `src/effect-handler-general.c:effect_handler_DETECT_FEARFUL_MONSTERS:1892-1903`.
pub fn effect_handler_detect_fearful_monsters(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Detect evil monsters around the player.  The height to detect above and
/// below the player is context->y.  The width to either side of the player
/// is context->x.
/// Port of `src/effect-handler-general.c:effect_handler_DETECT_EVIL:1910-1921`.
pub fn effect_handler_detect_evil(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Detect monsters possessing a spirit around the player.
/// The height to detect above and below the player is context->y.  The
/// width to either side of the player is context->x.
/// Port of `src/effect-handler-general.c:effect_handler_DETECT_SOUL:1928-1939`.
pub fn effect_handler_detect_soul(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Identify an unknown rune of an item.
/// Port of `src/effect-handler-general.c:effect_handler_IDENTIFY:1944-1968`.
pub fn effect_handler_identify(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Create stairs at the player location
/// Port of `src/effect-handler-general.c:effect_handler_CREATE_STAIRS:1974-2011`.
pub fn effect_handler_create_stairs(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    chunk_list: &mut crate::types::state::ChunkList,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Enchant an item (in the inventory or on the floor)
/// Note that armour, to hit or to dam is controlled by context->subtype
///
/// Work on incorporating enchant_spell() has been postponed...NRM
/// Port of `src/effect-handler-general.c:effect_handler_ENCHANT:2108-2132`.
pub fn effect_handler_enchant(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Recharge a wand or staff from the pack or on the floor.  Recharge strength
/// is context->value.base.
///
/// It is harder to recharge high level, and highly charged wands.
/// Port of `src/effect-handler-general.c:effect_handler_RECHARGE:2140-2205`.
pub fn effect_handler_recharge(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Port of `src/effect-handler-general.c:effect_handler_ACQUIRE:2207-2213`.
pub fn effect_handler_acquire(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Delete all non-unique monsters of a given "type" from the level
/// -------
/// Warning - this function assumes that the entered monster symbol is an ASCII
/// character, which may not be true in the future - NRM
/// -------
/// Port of `src/effect-handler-general.c:effect_handler_BANISH:2350-2408`.
pub fn effect_handler_banish(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Delete all nearby (non-unique) monsters.  The radius of effect is
/// context->radius if passed, otherwise the player view radius.
/// Port of `src/effect-handler-general.c:effect_handler_MASS_BANISH:2414-2459`.
pub fn effect_handler_mass_banish(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Probe nearby monsters
/// Port of `src/effect-handler-general.c:effect_handler_PROBE:2464-2509`.
pub fn effect_handler_probe(
    game_data: &crate::types::state::GameData,
    player: &crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    lore: &mut crate::types::state::Lore,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Port of `src/effect-handler-general.c:effect_handler_LIGHT_LEVEL:3016-3024`.
pub fn effect_handler_light_level(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Port of `src/effect-handler-general.c:effect_handler_DARKEN_LEVEL:3026-3034`.
pub fn effect_handler_darken_level(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Call light around the player
/// Port of `src/effect-handler-general.c:effect_handler_LIGHT_AREA:3039-3051`.
pub fn effect_handler_light_area(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Call darkness around the player or target monster
/// Port of `src/effect-handler-general.c:effect_handler_DARKEN_AREA:3057-3111`.
pub fn effect_handler_darken_area(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Curse the player's armor
/// Port of `src/effect-handler-general.c:effect_handler_CURSE_ARMOR:3116-3174`.
pub fn effect_handler_curse_armor(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Curse the player's weapon
/// Port of `src/effect-handler-general.c:effect_handler_CURSE_WEAPON:3180-3240`.
pub fn effect_handler_curse_weapon(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Brand the current weapon
/// Port of `src/effect-handler-general.c:effect_handler_BRAND_WEAPON:3246-3258`.
pub fn effect_handler_brand_weapon(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Brand some (non-magical) ammo
/// Port of `src/effect-handler-general.c:effect_handler_BRAND_AMMO:3264-3292`.
pub fn effect_handler_brand_ammo(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Enchant some (non-magical) bolts
/// Port of `src/effect-handler-general.c:effect_handler_BRAND_BOLTS:3297-3322`.
pub fn effect_handler_brand_bolts(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Turn a staff into arrows
/// Port of `src/effect-handler-general.c:effect_handler_CREATE_ARROWS:3328-3378`.
pub fn effect_handler_create_arrows(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Draw energy from a magical device
/// Port of `src/effect-handler-general.c:effect_handler_TAP_DEVICE:3383-3457`.
pub fn effect_handler_tap_device(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Perform a player shapechange
/// Port of `src/effect-handler-general.c:effect_handler_SHAPECHANGE:3462-3487`.
pub fn effect_handler_shapechange(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Take control of a monster
/// Port of `src/effect-handler-general.c:effect_handler_COMMAND:3492-3524`.
pub fn effect_handler_command(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// One Ring activation
/// Port of `src/effect-handler-general.c:effect_handler_BIZARRE:3529-3606`.
pub fn effect_handler_bizarre(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Dummy effect, to tell the effect code to pick one of the next
/// context->value.base + damroll(context->value.dice, context->value.sides)
/// effects at the player's selection or, if the effect wasn't initiated by
/// the player, at random.
/// Port of `src/effect-handler-general.c:effect_handler_SELECT:3614-3617`.
pub fn effect_handler_select(
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Scramble the player's stats.  This is only intended for use by the
/// timed effect, TMD_SCRAMBLE.  Other effect chains wanting to incur a
/// scrambling effect should use TIMED_INC:SCRAMBLE or TIMED_INC_NO_RES:SCRAMBLE.
/// Port of `src/effect-handler-general.c:effect_handler_SCRAMBLE_STATS:3647-3651`.
pub fn effect_handler_scramble_stats(
    player: &crate::player::types::Player,
    rng: &mut crate::types::state::Rng,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Unscramble the player's stats.  This is only intended for use by the
/// timed effect, TMD_SCRAMBLE.  Other effect chains wanting to undo a
/// scrambling effect should use CURE:SCRAMBLE (or perhaps TIMED_DEC:SCRAMBLE
/// to merely reduce the duration of an existing scramble effect).
/// Port of `src/effect-handler-general.c:effect_handler_UNSCRAMBLE_STATS:3659-3663`.
pub fn effect_handler_unscramble_stats(
    player: &crate::player::types::Player,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
// END GENERATED SIGNATURE STUBS
