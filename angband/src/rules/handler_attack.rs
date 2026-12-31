#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::rand::{damroll, Rng};
use crate::game::message::{msg, Messages};
use crate::player::types::Player;
use crate::types::misc::RandomValue;
use crate::types::state::EventBus;

const PR_HP: u32 = 0x0000_0040;

/// Heal a percentage of the player's wounds, subject to a rolled minimum.
/// Port of `src/effect-handler-attack.c:effect_handler_HEAL_HP:201-249`.
pub fn effect_handler_heal_hp(
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    value: RandomValue,
    ident: &mut bool,
) -> bool {
    *ident = true;
    if player.chp >= player.mhp {
        return true;
    }

    let wounds = i32::from(player.mhp) - i32::from(player.chp);
    let percentage = wounds * value.m_bonus / 100;
    let minimum = value.base + damroll(rng, value.dice, value.sides);
    let amount = percentage.max(minimum);
    if amount <= 0 {
        return true;
    }

    player.chp = (i32::from(player.chp) + amount) as i16;
    if player.chp >= player.mhp {
        player.chp = player.mhp;
        player.chp_frac = 0;
    }
    player.upkeep.redraw |= PR_HP;

    let message = match amount {
        1..=4 => c"You feel a little better.",
        5..=14 => c"You feel better.",
        15..=34 => c"You feel much better.",
        _ => c"You feel very good.",
    };
    msg(messages, event_bus, Some(message), &[]);
    true
}

#[test]
fn player_healing_effect_matches_pinned_c() {
    use crate::base::rand::rand_state_init;
    use crate::game::event::event_add_handler;
    use crate::game::message::{message_str, messages_init, messages_num};
    use crate::types::event::{GameEventData, GameEventType};
    use crate::types::misc::HostDataId;
    use std::cell::Cell;

    thread_local! {
        static MESSAGE_EVENTS: Cell<u32> = const { Cell::new(0) };
    }

    fn observe_message(_: GameEventType, _: Option<&mut GameEventData>, _: Option<HostDataId>) {
        MESSAGE_EVENTS.set(MESSAGE_EVENTS.get() + 1);
    }

    let mut cases =
        include_str!("../../../parity/tests/fixtures/player-healing-effect.tsv").lines();
    assert_eq!(
        cases.next(),
        Some(concat!(
            "case\tseed\thp\tmax\tfraction\tredraw\tident\tbase\tdice\tsides\tbonus\treturned\t",
            "out_hp\tout_fraction\tout_redraw\tout_ident\tmessages\tevents\tnext\tmessage",
        )),
    );
    for row in cases {
        let fields: Vec<&str> = row.split('\t').collect();
        let [name, seed, hp, maximum, fraction, redraw, ident, base, dice, sides, bonus, returned, out_hp, out_fraction, out_redraw, out_ident, message_count, event_count, next, message] =
            fields.as_slice()
        else {
            panic!("invalid healing fixture row {row}");
        };
        let mut player = Player {
            chp: hp.parse().unwrap(),
            mhp: maximum.parse().unwrap(),
            chp_frac: fraction.parse().unwrap(),
            ..Player::default()
        };
        player.upkeep.redraw = redraw.parse().unwrap();
        let mut rng = Rng::default();
        rand_state_init(&mut rng, seed.parse().unwrap());
        rng.rand_quick = false;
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
        let value = RandomValue {
            base: base.parse().unwrap(),
            dice: dice.parse().unwrap(),
            sides: sides.parse().unwrap(),
            m_bonus: bonus.parse().unwrap(),
        };
        let mut identified = *ident == "1";
        let result = effect_handler_heal_hp(
            &mut player,
            &mut rng,
            &mut messages,
            &mut events,
            value,
            &mut identified,
        );
        assert_eq!(result, *returned == "1", "{name}");
        assert_eq!(player.chp, out_hp.parse::<i16>().unwrap(), "{name}");
        assert_eq!(
            player.chp_frac,
            out_fraction.parse::<u16>().unwrap(),
            "{name}"
        );
        assert_eq!(
            player.upkeep.redraw,
            out_redraw.parse::<u32>().unwrap(),
            "{name}"
        );
        assert_eq!(identified, *out_ident == "1", "{name}");
        let count = messages_num(&messages);
        assert_eq!(count, message_count.parse::<u16>().unwrap(), "{name}");
        assert_eq!(
            MESSAGE_EVENTS.get(),
            event_count.parse::<u32>().unwrap(),
            "{name}"
        );
        let output = if count == 0 {
            "-"
        } else {
            message_str(&messages, 0).to_str().unwrap()
        };
        assert_eq!(output, *message, "{name}");
        assert_eq!(
            rng.randint0(100_000),
            next.parse::<i32>().unwrap(),
            "{name}"
        );
    }
}

fn resolve_source_object<'a>(
    game_state: &'a crate::types::state::GameState,
    player: &'a crate::player::types::Player,
    object_ref: crate::types::misc::ObjectRef,
) -> (
    Option<&'a crate::obj::types::Object>,
    Option<&'a crate::obj::types::Object>,
) {
    use crate::types::misc::ObjectContainer;
    use crate::types::slots;

    let idx = usize::from(object_ref.id.0);
    match object_ref.container {
        ObjectContainer::Chunk => {
            let chunk = game_state
                .cave
                .and_then(|cave_id| game_state.chunk(cave_id));
            let obj = chunk.and_then(|c| slots::get(&c.objects, idx));
            let known = obj
                .and_then(|o| o.known)
                .and_then(|k| player.cave.and_then(|id| game_state.chunk(id)?.object(k)));
            (obj, known)
        }
        ObjectContainer::KnownChunk => {
            let obj = player
                .cave
                .and_then(|cave_id| game_state.chunk(cave_id))
                .and_then(|k| slots::get(&k.objects, idx));
            (obj, obj)
        }
        ObjectContainer::Gear => {
            let obj = player.gear_object(object_ref.id);
            let known = obj
                .and_then(|o| o.known)
                .and_then(|k| slots::get(&player.known_gear_slots, usize::from(k.0)));
            (obj, known)
        }
        ObjectContainer::KnownGear => {
            let obj = slots::get(&player.known_gear_slots, idx);
            (obj, obj)
        }
        ObjectContainer::Stock | ObjectContainer::KnownStock => (None, None),
    }
}

/// Deal damage from the current monster or trap to the player
/// Port of `src/effect-handler-attack.c:effect_handler_DAMAGE:458-538`.
pub fn effect_handler_damage(
    runtime: &mut crate::rules::effects::EffectRuntime<'_, '_>,
    origin: &crate::obj::source::EffectSource<'_>,
    value: RandomValue,
    message: Option<&std::ffi::CStr>,
    ident: &mut bool,
) -> bool {
    use crate::base::form::strnfmt;
    use crate::base::util::{is_a_vowel, my_strcpy};
    use crate::cave::square::square_destroy_decoy;
    use crate::cave::{cave_find_decoy, cave_monster};
    use crate::list::mon_message::{MON_MSG_DIE, MON_MSG_NONE};
    use crate::list::options::OPT_SHOW_DAMAGE;
    use crate::mon::desc::{monster_desc, MDESC_IND_VIS, MDESC_SHOW};
    use crate::mon::util::{mon_take_nonplayer_hit, MonsterTransition};
    use crate::obj::desc::{object_desc, ODESC_BASE, ODESC_PREFIX};
    use crate::obj::source::EffectSource;
    use crate::player::util::{player_apply_damage_reduction, take_hit};
    use crate::rules::handler_general::{effect_calculate_value, monster_target_monster};
    use crate::types::state::VariadicArg;
    use std::ffi::{CStr, CString};

    let mut dam =
        effect_calculate_value(runtime.context.rng, runtime.context.state, value, 0, false);
    let mut killer = [0u8; 80];
    let killer_len = killer.len();

    /* Always ID */
    *ident = true;

    match origin {
        EffectSource::Monster(source_id) => {
            let Some(cave_id) = runtime.context.state.cave else {
                return false;
            };
            let (t_mon, decoy) = {
                let Some(cave) = runtime.context.state.chunk(cave_id) else {
                    return false;
                };
                (monster_target_monster(cave, origin), cave_find_decoy(cave))
            };

            /* Damage another monster */
            if let Some(target_mon) = t_mon {
                let mut transition = MonsterTransition {
                    data: runtime.context.data,
                    player: runtime.context.player,
                    rng: runtime.context.rng,
                    events: runtime.context.events,
                    state: runtime.context.state,
                    chunk: cave_id,
                    monster: target_mon,
                    panel_contains: runtime.panel_contains,
                    relocate: runtime.relocate,
                };
                mon_take_nonplayer_hit(
                    &mut transition,
                    runtime.paths,
                    runtime.messages,
                    runtime.context.commands,
                    runtime.target,
                    runtime.ui,
                    runtime.log,
                    dam,
                    MON_MSG_NONE,
                    MON_MSG_DIE,
                );
                return true;
            }

            /* Destroy a decoy */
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

            let Some(cave) = runtime.context.state.chunk(cave_id) else {
                return false;
            };
            let mon = cave_monster(cave, i32::from(source_id.0));
            let in_panel = mon.is_some_and(|m| (runtime.panel_contains)(m.grid));
            monster_desc(
                &runtime.context.data.monsters.records,
                in_panel,
                &mut killer,
                killer_len,
                mon,
                MDESC_SHOW | MDESC_IND_VIS,
            );
        }

        EffectSource::Trap(trap) => {
            let desc = trap
                .and_then(|t| t.kind)
                .and_then(|id| runtime.context.data.traps.records.get(id.0 as usize))
                .and_then(|kind| kind.desc.as_deref())
                .unwrap_or(c"");
            let first = desc.to_bytes().first().copied().unwrap_or(0);
            let article = if is_a_vowel(i32::from(first)) {
                c"an "
            } else {
                c"a "
            };
            strnfmt(
                &mut killer,
                killer_len,
                Some(c"%s%s"),
                &[
                    VariadicArg::Text(CString::from(article)),
                    VariadicArg::Text(CString::from(desc)),
                ],
            );
        }

        EffectSource::Object(object_ref) => {
            /* Must be a cursed weapon */
            if let Some(obj_ref) = *object_ref {
                let (obj, known) =
                    resolve_source_object(runtime.context.state, runtime.context.player, obj_ref);
                object_desc(
                    runtime.context.data,
                    runtime.context.state,
                    &mut killer,
                    killer_len,
                    obj,
                    known,
                    ODESC_PREFIX | ODESC_BASE,
                    Some(runtime.context.player),
                );
            }
        }

        EffectSource::ChestTrap(chest_trap_id) => {
            let msg_death = chest_trap_id
                .and_then(|id| runtime.context.data.chest_traps.records.get(id.0))
                .and_then(|ct| ct.msg_death.as_deref())
                .unwrap_or(c"");
            strnfmt(
                &mut killer,
                killer_len,
                Some(c"%s"),
                &[VariadicArg::Text(CString::from(msg_death))],
            );
        }

        EffectSource::Player => {
            if let Some(text) = message {
                my_strcpy(&mut killer, text, killer_len);
            } else {
                my_strcpy(&mut killer, c"yourself", killer_len);
            }
        }

        EffectSource::None => {
            my_strcpy(&mut killer, c"a bug", killer_len);
        }
    }

    /* Hit the player */
    dam = player_apply_damage_reduction(Some(runtime.context.player), dam);
    if dam != 0 && runtime.context.player.opts.opt[OPT_SHOW_DAMAGE as usize] {
        msg(
            runtime.messages,
            runtime.context.events,
            Some(c"You take %d damage."),
            &[VariadicArg::Signed(i64::from(dam))],
        );
    }
    let killer_cstr = CStr::from_bytes_until_nul(&killer).unwrap_or(c"");
    take_hit(
        runtime.context.rng,
        runtime.messages,
        runtime.context.commands,
        runtime.context.events,
        runtime.context.state,
        runtime.ui,
        runtime.context.player,
        dam,
        killer_cstr,
    );

    true
}

/// The destruction effect
///
/// This effect "deletes" monsters (instead of killing them).
///
/// This is always an effect centred on the player; it is similar to the
/// earthquake effect.
/// Port of `src/effect-handler-attack.c:effect_handler_DESTRUCTION:1169-1274`.
pub fn effect_handler_destruction(
    runtime: &mut crate::rules::effects::EffectRuntime<'_, '_>,
    radius: i32,
    subtype: i32,
    ident: &mut bool,
) -> bool {
    use crate::base::bitflag::flag_off;
    use crate::cave::map::square_light_spot;
    use crate::cave::square::{
        square_destroy, square_excise_all_imagined, square_excise_pile, square_forget,
        square_in_bounds_fully, square_isbright, square_isperm, square_isstairs, square_object,
    };
    use crate::cave::trap::square_remove_all_traps;
    use crate::cave::view::distance;
    use crate::list::elements::{ELEM_DARK, ELEM_LIGHT};
    use crate::list::options::OPT_BIRTH_LOSE_ARTS;
    use crate::list::player_timed::TMD_BLIND;
    use crate::list::square_flags::{SQUARE_GLOW, SQUARE_ROOM, SQUARE_SEEN, SQUARE_VAULT};
    use crate::mon::make::delete_monster;
    use crate::obj::knowledge::equip_learn_element;
    use crate::obj::util::{mark_artifact_created, obj_is_known_artifact};
    use crate::player::history::history_lose_artifact;
    use crate::player::timed::player_inc_timed;
    use crate::player::util::player_resists;
    use crate::types::cave::SQUARE_SIZE;
    use crate::types::misc::Loc;

    const PU_UPDATE_VIEW: u32 = 0x0000_0020;
    const PU_MONSTERS: u32 = 0x0000_0040;
    const PR_MONLIST: u32 = 0x0080_0000;
    const PR_ITEMLIST: u32 = 0x0100_0000;

    let py = runtime.context.player.grid.y;
    let px = runtime.context.player.grid.x;

    *ident = true;

    /* No effect in town or arena */
    if runtime.context.player.depth == 0 || runtime.context.player.upkeep.arena_level {
        msg(
            runtime.messages,
            runtime.context.events,
            Some(c"The ground shakes for a moment."),
            &[],
        );
        return true;
    }

    let Some(cave_id) = runtime.context.state.cave else {
        return true;
    };
    let p_cave_id = runtime.context.player.cave;

    /* Big area of effect */
    for y in (py - radius)..=(py + radius) {
        for x in (px - radius)..=(px + radius) {
            let grid = Loc { x, y };

            /* Skip illegal grids */
            let in_bounds = runtime
                .context
                .state
                .chunk(cave_id)
                .is_some_and(|c| square_in_bounds_fully(c, grid));
            if !in_bounds {
                continue;
            }

            /* Stay in the circle of death */
            if distance(Loc { x: px, y: py }, grid) > radius {
                continue;
            }

            /* Lose room and vault */
            let is_bright = runtime
                .context
                .state
                .chunk(cave_id)
                .is_some_and(|c| square_isbright(runtime.context.data, c, grid));
            if let Some(sq) = runtime
                .context
                .state
                .chunk_mut(cave_id)
                .and_then(|c| c.squares.get_mut(grid.y as usize))
                .and_then(|row| row.get_mut(grid.x as usize))
            {
                flag_off(&mut sq.info, SQUARE_SIZE, SQUARE_ROOM);
                flag_off(&mut sq.info, SQUARE_SIZE, SQUARE_VAULT);

                /* Forget completely */
                if !is_bright {
                    flag_off(&mut sq.info, SQUARE_SIZE, SQUARE_GLOW);
                }
                flag_off(&mut sq.info, SQUARE_SIZE, SQUARE_SEEN);
            }
            square_forget(runtime.context.state, runtime.context.player, cave_id, grid);
            if let Some(known_id) = p_cave_id {
                square_remove_all_traps(
                    runtime.context.state,
                    runtime.context.player,
                    runtime.context.events,
                    known_id,
                    grid,
                );
            }
            square_light_spot(
                runtime.context.state,
                runtime.context.player,
                runtime.context.events,
                cave_id,
                grid,
            );

            /* Deal with player later */
            if grid == runtime.context.player.grid {
                continue;
            }

            /* Delete the monster (if any) */
            delete_monster(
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
                grid,
            );

            /* Don't remove stairs */
            let is_stairs = runtime
                .context
                .state
                .chunk(cave_id)
                .is_some_and(|c| square_isstairs(runtime.context.data, c, grid));
            if is_stairs {
                continue;
            }

            /* Destroy any grid that isn't a permanent wall */
            let is_perm = runtime
                .context
                .state
                .chunk(cave_id)
                .is_some_and(|c| square_isperm(runtime.context.data, c, grid));
            if !is_perm {
                /* Deal with artifacts */
                let mut artifact_losses = Vec::new();
                if let Some(cave) = runtime.context.state.chunk(cave_id) {
                    let known_chunk = p_cave_id.and_then(|id| runtime.context.state.chunk(id));
                    let mut next = square_object(cave, grid);
                    while let Some(obj_id) = next {
                        let Some(obj) = cave.object(obj_id) else {
                            break;
                        };
                        if let Some(art_id) = obj.artifact {
                            let known_obj =
                                known_chunk.and_then(|kc| obj.known.and_then(|kid| kc.object(kid)));
                            let lost = runtime.context.player.opts.opt
                                [OPT_BIRTH_LOSE_ARTS as usize]
                                || obj_is_known_artifact(Some(obj), known_obj);
                            artifact_losses.push((art_id, lost));
                        }
                        next = obj.next;
                    }
                }
                for (art_id, lost) in artifact_losses {
                    if lost {
                        let art = runtime
                            .context
                            .data
                            .artifacts
                            .records
                            .get(art_id.0 as usize)
                            .cloned();
                        history_lose_artifact(
                            runtime.context.data,
                            runtime.context.rng,
                            runtime.messages,
                            runtime.context.events,
                            runtime.context.state,
                            Some(runtime.context.player),
                            art.as_ref(),
                        );
                        mark_artifact_created(
                            &mut runtime.context.state.artifact_upkeep,
                            art.as_ref(),
                            true,
                        );
                    } else {
                        let art = runtime
                            .context
                            .data
                            .artifacts
                            .records
                            .get(art_id.0 as usize);
                        mark_artifact_created(
                            &mut runtime.context.state.artifact_upkeep,
                            art,
                            false,
                        );
                    }
                }

                /* Delete objects */
                if let Some(known_id) = p_cave_id {
                    square_excise_all_imagined(
                        runtime.context.state,
                        runtime.context.player,
                        known_id,
                        cave_id,
                        grid,
                    );
                    square_excise_pile(
                        runtime.context.state,
                        runtime.context.player,
                        known_id,
                        grid,
                    );
                }
                square_excise_pile(runtime.context.state, runtime.context.player, cave_id, grid);
                square_destroy(
                    runtime.context.data,
                    runtime.context.player,
                    runtime.context.rng,
                    runtime.messages,
                    runtime.context.events,
                    runtime.context.state,
                    cave_id,
                    grid,
                );
            }
        }
    }

    /* Player is affected */
    if subtype == ELEM_LIGHT {
        msg(
            runtime.messages,
            runtime.context.events,
            Some(c"There is a searing blast of light!"),
            &[],
        );
        equip_learn_element(
            runtime.context.data,
            runtime.context.state,
            runtime.messages,
            runtime.context.events,
            runtime.context.player,
            ELEM_LIGHT,
        );
        if !player_resists(Some(runtime.context.player), ELEM_LIGHT) {
            let duration = 10 + runtime.context.rng.randint1(10);
            player_inc_timed(
                runtime.context,
                runtime.timed_hooks,
                TMD_BLIND,
                duration,
                true,
                true,
                true,
            );
        }
    } else if subtype == ELEM_DARK {
        msg(
            runtime.messages,
            runtime.context.events,
            Some(c"Darkness seems to crush you!"),
            &[],
        );
        equip_learn_element(
            runtime.context.data,
            runtime.context.state,
            runtime.messages,
            runtime.context.events,
            runtime.context.player,
            ELEM_DARK,
        );
        if !player_resists(Some(runtime.context.player), ELEM_DARK) {
            let duration = 10 + runtime.context.rng.randint1(10);
            player_inc_timed(
                runtime.context,
                runtime.timed_hooks,
                TMD_BLIND,
                duration,
                true,
                true,
                true,
            );
        }
    }

    /* Fully update the visuals */
    runtime.context.player.upkeep.update |= PU_UPDATE_VIEW | PU_MONSTERS;

    /* Redraw monster list */
    runtime.context.player.upkeep.redraw |= PR_MONLIST | PR_ITEMLIST;

    true
}

// BEGIN GENERATED SIGNATURE STUBS

/// Cast a bolt spell
/// Stop if we hit a monster, as a bolt
/// Affect monsters (not grids or objects)
/// Port of `src/effect-handler-attack.c:effect_handler_BOLT:127-136`.
pub fn effect_handler_bolt(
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
/// Cast a beam spell
/// Pass through monsters, as a beam
/// Affect monsters (not grids or objects)
/// Port of `src/effect-handler-attack.c:effect_handler_BEAM:143-152`.
pub fn effect_handler_beam(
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
/// Cast a bolt spell, or rarely, a beam spell
/// context->other is used as any adjustment to the regular beam chance
/// Port of `src/effect-handler-attack.c:effect_handler_BOLT_OR_BEAM:158-166`.
pub fn effect_handler_bolt_or_beam(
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
/// Cast a line spell
/// Pass through monsters, as a beam
/// Affect monsters and grids (not objects)
/// Port of `src/effect-handler-attack.c:effect_handler_LINE:173-180`.
pub fn effect_handler_line(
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
/// Cast an alter spell
/// Affect objects and grids (not monsters)
/// Port of `src/effect-handler-attack.c:effect_handler_ALTER:186-192`.
pub fn effect_handler_alter(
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
/// Monster self-healing.
/// Port of `src/effect-handler-attack.c:effect_handler_MON_HEAL_HP:254-306`.
pub fn effect_handler_mon_heal_hp(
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
/// Monster healing of kin.
/// Port of `src/effect-handler-attack.c:effect_handler_MON_HEAL_KIN:311-360`.
pub fn effect_handler_mon_heal_kin(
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
/// Cast a bolt spell
/// Stop if we hit a monster, as a bolt
/// Affect monsters (not grids or objects)
/// Like BOLT, but only identifies on noticing an effect
/// Port of `src/effect-handler-attack.c:effect_handler_BOLT_STATUS:368-375`.
pub fn effect_handler_bolt_status(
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
/// Cast a bolt spell
/// Stop if we hit a monster, as a bolt
/// Affect monsters (not grids or objects)
/// The same as BOLT_STATUS, but done as a separate function to aid descriptions
/// Port of `src/effect-handler-attack.c:effect_handler_BOLT_STATUS_DAM:383-390`.
pub fn effect_handler_bolt_status_dam(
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
/// Cast a bolt spell
/// Stop if we hit a monster, as a bolt
/// Affect monsters (not grids or objects)
/// Notice stuff based on awareness of the effect
/// Port of `src/effect-handler-attack.c:effect_handler_BOLT_AWARE:398-406`.
pub fn effect_handler_bolt_aware(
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
/// Affect adjacent grids (radius 1 ball attack)
/// Port of `src/effect-handler-attack.c:effect_handler_TOUCH:411-440`.
pub fn effect_handler_touch(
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
/// Affect adjacent grids (radius 1 ball attack)
/// Notice stuff based on awareness of the effect
/// Port of `src/effect-handler-attack.c:effect_handler_TOUCH_AWARE:446-453`.
pub fn effect_handler_touch_aware(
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
/// Project from the player's grid at the player, with full intensity out to
/// its radius
/// Affect the player (even when player-cast), grids, objects, and monsters
/// Port of `src/effect-handler-attack.c:effect_handler_SPOT:545-564`.
pub fn effect_handler_spot(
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
/// Project from the player's grid, act as a ball, with full intensity out as
/// far as the given diameter
/// Affect grids, objects, and monsters
/// Port of `src/effect-handler-attack.c:effect_handler_SPHERE:571-586`.
pub fn effect_handler_sphere(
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
/// Cast a ball spell
/// Stop if we hit a monster or the player, act as a ball
/// Allow target mode to pass over monsters
/// Affect grids, objects, and monsters
/// Port of `src/effect-handler-attack.c:effect_handler_BALL:594-673`.
pub fn effect_handler_ball(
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
/// Breathe an element, in a cone from the breather
/// Affect grids, objects, and monsters
/// context->subtype is element, context->other degrees of arc
/// If context->radius is set it is radius of breath, but it usually isn't
/// Port of `src/effect-handler-attack.c:effect_handler_BREATH:681-772`.
pub fn effect_handler_breath(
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
/// Cast an arc-shaped spell.  This is nothing more than a sphere spell
/// centered on the caster with a value for degrees_of_arc (how many degrees
/// wide the arc is) that is not 360, essentially the same as a breath.
/// The direction given will be the center of the arc, which travels outwards
/// from the caster to a distance given by rad. -LM-
///
/// Because all arcs start out as being one grid wide, arc spells with a
/// value for degrees_of_arc less than (roughly) 60 do not dissipate as
/// quickly.
///
/// Affect grids, objects, and monsters
/// context->subtype is element, context->radius radius,
/// context->other degrees of arc (minimum 20)
/// Port of `src/effect-handler-attack.c:effect_handler_ARC:789-841`.
pub fn effect_handler_arc(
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
/// Cast an defined length beam spell.
///
/// Affect grids, objects, and monsters
/// context->subtype is element, context->radius radius
/// context->other allows an added radius of 1 every time the player level
/// increases by a multiple of context->other, and will only take effect for
/// player spells
/// Port of `src/effect-handler-attack.c:effect_handler_SHORT_BEAM:852-892`.
pub fn effect_handler_short_beam(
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
/// Crack a whip, or spit at the player; actually just a finite length beam
/// Affect grids, objects, and monsters
/// context->radius is length of beam
/// Port of `src/effect-handler-attack.c:effect_handler_LASH:899-966`.
pub fn effect_handler_lash(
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
/// Cast multiple non-jumping ball spells at the same target.
///
/// Targets absolute coordinates instead of a specific monster, so that
/// the death of the monster doesn't change the target's location.
/// Port of `src/effect-handler-attack.c:effect_handler_SWARM:974-996`.
pub fn effect_handler_swarm(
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
/// Strike the target with a ball from above
/// Port of `src/effect-handler-attack.c:effect_handler_STRIKE:1001-1025`.
pub fn effect_handler_strike(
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
/// Cast a line spell in every direction
/// Stop if we hit a monster, act as a ball
/// Affect grids, objects, and monsters
/// Port of `src/effect-handler-attack.c:effect_handler_STAR:1032-1055`.
pub fn effect_handler_star(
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
/// Cast a ball spell in every direction
/// Stop if we hit a monster, act as a ball
/// Affect grids, objects, and monsters
/// Port of `src/effect-handler-attack.c:effect_handler_STAR_BALL:1062-1080`.
pub fn effect_handler_star_ball(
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
/// Apply a "project()" directly to all viewable monsters.  If context->other is
/// set, the effect damage boost is applied.  This is a hack - NRM
///
/// Note that affected monsters are NOT auto-tracked by this usage.
/// Port of `src/effect-handler-attack.c:effect_handler_PROJECT_LOS:1088-1117`.
pub fn effect_handler_project_los(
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
/// Just like PROJECT_LOS except the player's awareness of an object using
/// this effect is relevant.
///
/// Note that affected monsters are NOT auto-tracked by this usage.
/// Port of `src/effect-handler-attack.c:effect_handler_PROJECT_LOS_AWARE:1125-1159`.
pub fn effect_handler_project_los_aware(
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
/// Induce an earthquake of the radius context->radius centred on the instigator.
///
/// This will turn some walls into floors and some floors into walls.
///
/// The player will take damage and jump into a safe grid if possible,
/// otherwise, he will tunnel through the rubble instantaneously.
///
/// Monsters will take damage, and jump into a safe grid if possible,
/// otherwise they will be buried in the rubble, disappearing from
/// the level in the same way that they do when banished.
///
/// Note that players and monsters (except eaters of walls and passers
/// through walls) will never occupy the same grid as a wall (or door).
/// Rust ownership signature.
/// Port of `src/effect-handler-attack.c:effect_handler_EARTHQUAKE:1291-1612`.
pub fn effect_handler_earthquake(
    runtime: &mut crate::rules::effects::EffectRuntime<'_, '_>,
    origin: &crate::obj::source::EffectSource<'_>,
    radius: i32,
    subtype: i32,
    ident: &mut bool,
) -> bool {
    todo!()
}
/// Draw energy from a nearby undead
/// Port of `src/effect-handler-attack.c:effect_handler_TAP_UNLIFE:1617-1662`.
pub fn effect_handler_tap_unlife(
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
/// Curse a monster for direct damage
/// Port of `src/effect-handler-attack.c:effect_handler_CURSE:1667-1707`.
pub fn effect_handler_curse(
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
/// Jump next to a living monster and draw hitpoints and nourishment from it
/// Port of `src/effect-handler-attack.c:effect_handler_JUMP_AND_BITE:1712-1781`.
pub fn effect_handler_jump_and_bite(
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
/// Move up to 4 spaces then do melee blows.
/// Could vary the length of the move without much work.
/// Port of `src/effect-handler-attack.c:effect_handler_MOVE_ATTACK:1787-1854`.
pub fn effect_handler_move_attack(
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
/// Enter single combat with an enemy
/// Port of `src/effect-handler-attack.c:effect_handler_SINGLE_COMBAT:1859-1906`.
pub fn effect_handler_single_combat(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Port of `src/effect-handler-attack.c:effect_handler_MELEE_BLOWS:1909-1955`.
pub fn effect_handler_melee_blows(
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
/// Port of `src/effect-handler-attack.c:effect_handler_SWEEP:1957-1978`.
pub fn effect_handler_sweep(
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
/// The "wonder" effect.
///
/// This spell should become more useful (more
/// controlled) as the player gains experience levels.
/// Thus, add 1/5 of the player's level to the die roll.
/// This eliminates the worst effects later on, while
/// keeping the results quite random.  It also allows
/// some potent effects only at high level
/// Port of `src/effect-handler-attack.c:effect_handler_WONDER:1990-2129`.
pub fn effect_handler_wonder(
    player: &crate::player::types::Player,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
// END GENERATED SIGNATURE STUBS
