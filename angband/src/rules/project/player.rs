#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::bitflag::flag_has;
use crate::base::form::strnfmt;
use crate::base::rand::{damroll, randcalc};
use crate::base::util::my_strcpy;
use crate::cave::cave_monster;
use crate::cave::square::{square_destroy_decoy, square_isdecoyed, square_isplayer};
use crate::game::message::msg;
use crate::list::effects::{
    EF_DISENCHANT, EF_DRAIN_STAT, EF_TELEPORT, EF_TELEPORT_LEVEL, EF_TELEPORT_TO,
};
use crate::list::elements::*;
use crate::list::object_flags::{OF_HOLD_LIFE, OF_PROT_STUN};
use crate::list::options::OPT_SHOW_DAMAGE;
use crate::list::player_flags::PF_UNLIGHT;
use crate::list::player_timed::{
    TMD_AMNESIA, TMD_BLIND, TMD_CONFUSED, TMD_CUT, TMD_IMAGE, TMD_POISONED, TMD_SCRAMBLE, TMD_SLOW,
    TMD_STUN,
};
use crate::list::projections::*;
use crate::list::stats::{STAT_CON, STAT_COUNT, STAT_DEX, STAT_INT, STAT_STR, STAT_WIS};
use crate::mon::desc::{monster_desc, MDESC_IND_VIS, MDESC_SHOW};
use crate::mon::predicate::monster_is_visible;
use crate::mon::types::Monster;
use crate::mon::util::update_smart_learn;
use crate::obj::desc::{object_desc, ODESC_BASE, ODESC_PREFIX};
use crate::obj::gear::minus_ac;
use crate::obj::knowledge::equip_learn_element;
use crate::obj::knowledge::equip_learn_flag;
use crate::obj::source::{source_none, EffectSource};
use crate::obj::types::Object;
use crate::player::calcs::PlayerDisplay;
use crate::player::timed::{player_inc_check, player_inc_timed};
use crate::player::types::Player;
use crate::player::types::SKILL_SAVE;
use crate::player::util::{
    disturb, player_apply_damage_reduction, player_is_immune, player_of_has, player_resists,
    take_hit,
};
use crate::player::{player_exp_lose, player_stat_dec};
use crate::rules::effects::{effect_simple, EffectRuntime};
use crate::rules::project::mon::thrust_away;
use crate::rules::project::obj::inven_damage;
use crate::types::cave::Chunk;
use crate::types::misc::{Aspect, Loc, ObjectContainer, PF_SIZE};
use crate::types::state::{EventBus, GameData, GameState, Messages, Rng, Stores, VariadicArg};
use std::ffi::{CStr, CString};

/// Adjust projection damage using resistance, vulnerability, and acid armour.
/// Port of `src/project-player.c:adjust_dam:48-98`.
pub fn adjust_dam(
    game_data: &mut GameData,
    chunk: &Chunk<Object, Monster>,
    stores: &mut Stores,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    p: Option<&mut Player>,
    r#type: i32,
    dam: i32,
    dam_aspect: Aspect,
    resist: i32,
    actual: bool,
) -> i32 {
    adjust_dam_live(
        game_data, rng, messages, event_bus, game_state, p, r#type, dam, dam_aspect, resist, actual,
    )
}

/// Adjust incoming damage while allowing the caller to use the active cave in game state.
pub(crate) fn adjust_dam_live(
    game_data: &mut GameData,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    mut p: Option<&mut Player>,
    r#type: i32,
    mut dam: i32,
    dam_aspect: Aspect,
    mut resist: i32,
    actual: bool,
) -> i32 {
    if let Some(player) = p.as_deref_mut().filter(|player| player.race.is_some()) {
        let element = if r#type == PROJ_ICE {
            PROJ_COLD
        } else {
            r#type
        };
        resist = player
            .state
            .el_info
            .get(element as usize)
            .map_or(0, |info| i32::from(info.res_level));
        if actual {
            equip_learn_element(game_data, game_state, messages, event_bus, player, element);
        }
    }
    if resist == 3 {
        return 0;
    }
    if r#type == PROJ_ACID && minus_ac(game_data, rng, messages, event_bus, game_state, p) {
        dam = (dam + 1) / 2;
    }
    if resist == -1 {
        return dam * 4 / 3;
    }

    let projection = &game_data.projections[r#type as usize];
    // The highest denominator yields the lowest damage, and vice versa.
    let denominator_aspect = match dam_aspect {
        Aspect::MINIMISE => Aspect::MAXIMISE,
        Aspect::MAXIMISE => Aspect::MINIMISE,
        other => other,
    };
    let denominator = randcalc(rng, projection.denominator, 0, denominator_aspect);
    if denominator != 0 {
        for _ in 0..resist {
            dam = dam * projection.numerator / denominator;
        }
    }
    dam
}

/// `src/player-calcs.h`: PR_MANA.
const PR_MANA: u32 = 0x0000_0080;
/// `src/mon-desc.h`: MDESC_DIED_FROM.
const MDESC_DIED_FROM: i32 = MDESC_SHOW | MDESC_IND_VIS;

fn say(runtime: &mut EffectRuntime<'_, '_>, text: &CStr, args: &[VariadicArg]) {
    msg(runtime.messages, runtime.context.events, Some(text), args);
}

/// Raise a player timer with notice and disturbance.
fn raise_timer(runtime: &mut EffectRuntime<'_, '_>, idx: i32, v: i32, check: bool) -> bool {
    // The timed transition reports through the game state's messages.
    std::mem::swap(&mut runtime.context.state.messages, runtime.messages);
    let result = player_inc_timed(
        runtime.context,
        runtime.timed_hooks,
        idx,
        v,
        true,
        true,
        check,
    );
    std::mem::swap(&mut runtime.context.state.messages, runtime.messages);
    result
}

/// Whether a timer could be raised, without teaching monster lore.
fn could_raise_timer(runtime: &mut EffectRuntime<'_, '_>, idx: i32) -> bool {
    std::mem::swap(&mut runtime.context.state.messages, runtime.messages);
    let result = player_inc_check(runtime.context, runtime.timed_hooks, idx, false);
    std::mem::swap(&mut runtime.context.state.messages, runtime.messages);
    result
}

fn learn_flag(runtime: &mut EffectRuntime<'_, '_>, flag: i32) {
    equip_learn_flag(
        runtime.context.data,
        runtime.context.state,
        runtime.messages,
        runtime.context.events,
        runtime.context.player,
        flag,
    );
}

fn has_flag(runtime: &EffectRuntime<'_, '_>, flag: i32) -> bool {
    player_of_has(Some(runtime.context.player), flag)
}

fn resists(runtime: &EffectRuntime<'_, '_>, element: i32) -> bool {
    player_resists(Some(runtime.context.player), element)
}

fn immune(runtime: &EffectRuntime<'_, '_>, element: i32) -> bool {
    player_is_immune(Some(runtime.context.player), element)
}

/// Report and return true if the player resists the element.
fn resisted(runtime: &mut EffectRuntime<'_, '_>, element: i32) -> bool {
    let resisted = resists(runtime, element);
    if resisted {
        say(runtime, c"You resist the effect!", &[]);
    }
    resisted
}

fn damage_items(runtime: &mut EffectRuntime<'_, '_>, element: i32, percent: i32) {
    let context = &mut *runtime.context;
    inven_damage(
        runtime.paths,
        context.data,
        context.rng,
        runtime.messages,
        context.commands,
        context.events,
        context.state,
        runtime.log,
        Some(context.player),
        element,
        percent,
    );
}

fn lose_experience(runtime: &mut EffectRuntime<'_, '_>, amount: i32) {
    let map_is_visible = || true;
    let display = PlayerDisplay {
        character_generated: true,
        map_is_visible: &map_is_visible,
    };
    let context = &mut *runtime.context;
    player_exp_lose(
        context.data,
        context.state,
        context.rng,
        runtime.messages,
        context.commands,
        context.events,
        &display,
        context.player,
        amount,
        false,
    );
}

fn injure(runtime: &mut EffectRuntime<'_, '_>, dam: i32, killer: &CStr) {
    let context = &mut *runtime.context;
    take_hit(
        context.rng,
        runtime.messages,
        context.commands,
        context.events,
        context.state,
        runtime.ui,
        context.player,
        dam,
        killer,
    );
}

fn trigger(
    runtime: &mut EffectRuntime<'_, '_>,
    index: i32,
    origin: EffectSource<'_>,
    dice: &CStr,
    subtype: i32,
    at: Loc,
    ident: Option<&mut bool>,
) {
    effect_simple(
        runtime,
        index,
        origin,
        Some(dice),
        subtype,
        0,
        0,
        at.y,
        at.x,
        ident,
    );
}

/// The same source again, for an effect raised by this projection.
fn reborrow<'a>(origin: &EffectSource<'a>) -> EffectSource<'a> {
    match origin {
        EffectSource::None => EffectSource::None,
        EffectSource::Trap(trap) => EffectSource::Trap(*trap),
        EffectSource::Monster(id) => EffectSource::Monster(*id),
        EffectSource::Player => EffectSource::Player,
        EffectSource::Object(object) => EffectSource::Object(*object),
        EffectSource::ChestTrap(trap) => EffectSource::ChestTrap(*trap),
    }
}

/// Drain stats at random.
/// Port of `src/project-player.c:project_player_drain_stats:111-131`.
fn project_player_drain_stats(runtime: &mut EffectRuntime<'_, '_>, num: i32) {
    for _ in 0..num {
        let (stat, act) = match runtime.context.rng.randint1(5) {
            1 => (STAT_STR, c"strong"),
            2 => (STAT_INT, c"bright"),
            3 => (STAT_WIS, c"wise"),
            4 => (STAT_DEX, c"agile"),
            _ => (STAT_CON, c"hale"),
        };
        say(
            runtime,
            c"You're not as %s as you used to be...",
            &[VariadicArg::Text(act.to_owned())],
        );
        player_stat_dec(Some(runtime.context.player), stat, false);
    }
}

/// The inputs the C handlers read (`project_player_handler_context_t`).
struct PlayerHit<'a, 'o> {
    origin: &'a EffectSource<'o>,
    centre: Loc,
    grid: Loc,
    dam: i32,
    power: i32,
    obvious: bool,
}

fn stun(runtime: &mut EffectRuntime<'_, '_>, sides: i32) {
    if !has_flag(runtime, OF_PROT_STUN) {
        let duration = (5 + runtime.context.rng.randint1(sides)).min(35);
        raise_timer(runtime, TMD_STUN, duration, true);
    } else {
        learn_flag(runtime, OF_PROT_STUN);
    }
}

/// Confusion for strong unresisted light or sound.
fn daze(runtime: &mut EffectRuntime<'_, '_>, dam: i32, text: &CStr) {
    if dam > 300 {
        // Check for resistance before issuing a message.
        if could_raise_timer(runtime, TMD_CONFUSED) {
            say(runtime, text, &[]);
        }
        let duration = 2 + runtime.context.rng.randint1(dam / 100);
        raise_timer(runtime, TMD_CONFUSED, duration, true);
    }
}

fn steal_life(runtime: &mut EffectRuntime<'_, '_>, dam: i32, text: &CStr) {
    if has_flag(runtime, OF_HOLD_LIFE) {
        learn_flag(runtime, OF_HOLD_LIFE);
    } else {
        say(runtime, text, &[]);
        lose_experience(runtime, dam);
    }
}

fn drain_one(runtime: &mut EffectRuntime<'_, '_>, stat: i32, obvious: &mut bool) {
    trigger(
        runtime,
        EF_DRAIN_STAT,
        source_none(),
        c"0",
        stat,
        Loc::default(),
        Some(obvious),
    );
}

/// Apply the side effects of one projection type, returning any extra damage.
/// Ports of the `project_player_handler_*` functions,
/// `src/project-player.c:148-775`.
fn player_handler(
    runtime: &mut EffectRuntime<'_, '_>,
    typ: i32,
    hit: &mut PlayerHit<'_, '_>,
) -> i32 {
    let dam = hit.dam;
    match typ {
        PROJ_ACID => {
            if !immune(runtime, ELEM_ACID) {
                damage_items(runtime, PROJ_ACID, (dam * 5).min(300));
            }
        }
        PROJ_ELEC => {
            if !immune(runtime, ELEM_ELEC) {
                damage_items(runtime, PROJ_ELEC, (dam * 5).min(300));
            }
        }
        PROJ_FIRE => {
            if immune(runtime, ELEM_FIRE) {
                return 0;
            }
            damage_items(runtime, PROJ_FIRE, (dam * 5).min(300));

            // Occasional side-effects for powerful fire attacks
            if hit.power >= 80 {
                if runtime.context.rng.randint0(dam) > 500 {
                    say(runtime, c"The intense heat saps you.", &[]);
                    drain_one(runtime, STAT_STR, &mut hit.obvious);
                }
                if runtime.context.rng.randint0(dam) > 500 {
                    let duration = runtime.context.rng.randint1(dam / 100);
                    if raise_timer(runtime, TMD_BLIND, duration, true) {
                        say(runtime, c"Your eyes fill with smoke!", &[]);
                    }
                }
                if runtime.context.rng.randint0(dam) > 500 {
                    let duration = runtime.context.rng.randint1(dam / 10);
                    if raise_timer(runtime, TMD_POISONED, duration, true) {
                        say(runtime, c"You are assailed by poisonous fumes!", &[]);
                    }
                }
            }
        }
        PROJ_COLD => {
            if immune(runtime, ELEM_COLD) {
                return 0;
            }
            damage_items(runtime, PROJ_COLD, (dam * 5).min(300));

            // Occasional side-effects for powerful cold attacks
            if hit.power >= 80 {
                if runtime.context.rng.randint0(dam) > 500 {
                    say(runtime, c"The cold seeps into your bones.", &[]);
                    drain_one(runtime, STAT_DEX, &mut hit.obvious);
                }
                if runtime.context.rng.randint0(dam) > 500 {
                    steal_life(runtime, dam, c"The cold withers your life force!");
                }
            }
        }
        PROJ_POIS => {
            let mut xtra = 0;
            let duration = 10 + runtime.context.rng.randint1(dam);
            if !raise_timer(runtime, TMD_POISONED, duration, true) {
                say(runtime, c"You resist the effect!", &[]);
            }

            // Occasional side-effects for powerful poison attacks
            if hit.power >= 60 {
                if runtime.context.rng.randint0(dam) > 200 && !immune(runtime, ELEM_ACID) {
                    let dam = dam / 5;
                    say(runtime, c"The venom stings your skin!", &[]);
                    damage_items(runtime, PROJ_ACID, dam);
                    let resist = i32::from(
                        runtime.context.player.state.el_info[PROJ_ACID as usize].res_level,
                    );
                    let context = &mut *runtime.context;
                    xtra += adjust_dam_live(
                        context.data,
                        context.rng,
                        runtime.messages,
                        context.events,
                        context.state,
                        Some(context.player),
                        PROJ_ACID,
                        dam,
                        Aspect::RANDOMISE,
                        resist,
                        true,
                    );
                }
                if runtime.context.rng.randint0(dam) > 200 {
                    say(runtime, c"The stench sickens you.", &[]);
                    drain_one(runtime, STAT_CON, &mut hit.obvious);
                }
            }
            return xtra;
        }
        PROJ_LIGHT => {
            if resisted(runtime, ELEM_LIGHT) {
                return 0;
            }
            let duration = 2 + runtime.context.rng.randint1(5);
            raise_timer(runtime, TMD_BLIND, duration, true);
            daze(runtime, dam, c"You are dazzled!");
        }
        PROJ_DARK => {
            if resisted(runtime, ELEM_DARK) {
                return 0;
            }
            let duration = 2 + runtime.context.rng.randint1(5);
            raise_timer(runtime, TMD_BLIND, duration, true);

            // Unresisted dark from powerful monsters is bad news
            if hit.power >= 70 {
                // Life draining
                if runtime.context.rng.randint0(dam) > 100 {
                    steal_life(runtime, dam, c"The darkness steals your life force!");
                }

                // Slowing
                if runtime.context.rng.randint0(dam) > 200 {
                    say(
                        runtime,
                        c"You feel unsure of yourself in the darkness.",
                        &[],
                    );
                    raise_timer(runtime, TMD_SLOW, dam / 100, false);
                }

                // Amnesia
                if runtime.context.rng.randint0(dam) > 300 {
                    say(runtime, c"Darkness penetrates your mind!", &[]);
                    raise_timer(runtime, TMD_AMNESIA, dam / 100, false);
                }
            }
        }
        PROJ_SOUND => {
            if resisted(runtime, ELEM_SOUND) {
                return 0;
            }
            stun(runtime, dam / 3);
            daze(runtime, dam, c"The noise disorients you.");
        }
        PROJ_SHARD => {
            if resisted(runtime, ELEM_SHARD) {
                return 0;
            }
            // Cuts
            let duration = runtime.context.rng.randint1(dam);
            raise_timer(runtime, TMD_CUT, duration, false);
        }
        PROJ_NEXUS => {
            let mon_grid = match hit.origin {
                EffectSource::Monster(id) => runtime
                    .context
                    .state
                    .cave
                    .and_then(|c| runtime.context.state.chunk(c))
                    .and_then(|cave| cave_monster(cave, i32::from(id.0)))
                    .map(|mon| mon.grid),
                _ => None,
            };
            if resisted(runtime, ELEM_NEXUS) {
                return 0;
            }

            // Stat swap
            if runtime.context.rng.randint0(100) < runtime.context.player.state.skills[SKILL_SAVE] {
                say(runtime, c"You avoid the effect!", &[]);
            } else {
                let duration = runtime.context.rng.randint0(20) + 20;
                raise_timer(runtime, TMD_SCRAMBLE, duration, true);
            }

            // The draw comes before the test for a monster, as in the C.
            let beside = runtime.context.rng.one_in_(3);
            if let (true, Some(grid)) = (beside, mon_grid) {
                // Teleport to
                trigger(
                    runtime,
                    EF_TELEPORT_TO,
                    reborrow(hit.origin),
                    c"0",
                    0,
                    grid,
                    None,
                );
            } else if runtime.context.rng.one_in_(4) {
                // Teleport level
                if runtime.context.rng.randint0(100)
                    < runtime.context.player.state.skills[SKILL_SAVE]
                {
                    say(runtime, c"You avoid the effect!", &[]);
                    return 0;
                }
                trigger(
                    runtime,
                    EF_TELEPORT_LEVEL,
                    reborrow(hit.origin),
                    c"0",
                    0,
                    Loc::default(),
                    None,
                );
            } else {
                // Teleport
                trigger(
                    runtime,
                    EF_TELEPORT,
                    reborrow(hit.origin),
                    c"200",
                    1,
                    Loc::default(),
                    None,
                );
            }
        }
        PROJ_NETHER => {
            let percent = i32::from(runtime.context.data.constants.life_drain_percent);
            let drain = 200 + (runtime.context.player.exp / 100) * percent;

            if resists(runtime, ELEM_NETHER) || has_flag(runtime, OF_HOLD_LIFE) {
                say(runtime, c"You resist the effect!", &[]);
                learn_flag(runtime, OF_HOLD_LIFE);
                return 0;
            }

            // Life draining
            say(runtime, c"You feel your life force draining away!", &[]);
            lose_experience(runtime, drain);

            // Powerful nether attacks have further side-effects
            if hit.power >= 80 {
                // Mana loss
                if runtime.context.rng.randint0(dam) > 100 && runtime.context.player.msp != 0 {
                    say(runtime, c"Your mind is dulled.", &[]);
                    let player = &mut *runtime.context.player;
                    player.csp =
                        (i32::from(player.csp) - i32::from(player.csp).min(dam / 10)) as i16;
                    player.upkeep.redraw |= PR_MANA;
                }

                // Loss of energy
                if runtime.context.rng.randint0(dam) > 200 {
                    say(runtime, c"Your energy is sapped!", &[]);
                    runtime.context.player.energy = 0;
                }
            }
        }
        PROJ_CHAOS => {
            if resisted(runtime, ELEM_CHAOS) {
                return 0;
            }

            // Hallucination
            let duration = runtime.context.rng.randint1(10);
            raise_timer(runtime, TMD_IMAGE, duration, false);

            // Confusion
            let duration = 10 + runtime.context.rng.randint0(20);
            raise_timer(runtime, TMD_CONFUSED, duration, true);

            // Life draining
            if !has_flag(runtime, OF_HOLD_LIFE) {
                let percent = i32::from(runtime.context.data.constants.life_drain_percent);
                let drain = ((runtime.context.player.exp * 3) / (100 * 2)) * percent;
                say(runtime, c"You feel your life force draining away!", &[]);
                lose_experience(runtime, drain);
            } else {
                learn_flag(runtime, OF_HOLD_LIFE);
            }
        }
        PROJ_DISEN => {
            if resisted(runtime, ELEM_DISEN) {
                return 0;
            }
            // Disenchant gear
            trigger(
                runtime,
                EF_DISENCHANT,
                reborrow(hit.origin),
                c"0",
                0,
                Loc::default(),
                None,
            );
        }
        PROJ_WATER => {
            // Confusion
            let duration = 5 + runtime.context.rng.randint1(5);
            raise_timer(runtime, TMD_CONFUSED, duration, true);

            // Stun
            let duration = runtime.context.rng.randint1(40);
            raise_timer(runtime, TMD_STUN, duration, true);
        }
        PROJ_ICE => {
            if !immune(runtime, ELEM_COLD) {
                damage_items(runtime, PROJ_COLD, (dam * 5).min(300));
            }

            // Cuts
            if !resists(runtime, ELEM_SHARD) {
                let duration = damroll(runtime.context.rng, 5, 8);
                raise_timer(runtime, TMD_CUT, duration, false);
            } else {
                say(runtime, c"You resist the effect!", &[]);
            }

            // Stun
            let duration = runtime.context.rng.randint1(15);
            raise_timer(runtime, TMD_STUN, duration, true);
        }
        PROJ_GRAVITY => {
            say(runtime, c"Gravity warps around you.", &[]);

            // Blink
            if runtime.context.rng.randint1(127) > i32::from(runtime.context.player.lev) {
                trigger(
                    runtime,
                    EF_TELEPORT,
                    reborrow(hit.origin),
                    c"5",
                    1,
                    Loc::default(),
                    None,
                );
            }

            // Slow
            let duration = 4 + runtime.context.rng.randint0(4);
            raise_timer(runtime, TMD_SLOW, duration, false);

            // Stun
            stun(runtime, dam / 3);
        }
        PROJ_INERTIA => {
            // Slow
            let duration = 4 + runtime.context.rng.randint0(4);
            raise_timer(runtime, TMD_SLOW, duration, false);
        }
        PROJ_FORCE => {
            // Stun
            let duration = runtime.context.rng.randint1(20);
            raise_timer(runtime, TMD_STUN, duration, true);

            // Thrust player away.
            thrust_away(runtime, hit.centre, hit.grid, 3 + dam / 20);
        }
        PROJ_TIME => {
            if runtime.context.rng.one_in_(2) {
                // Life draining
                let percent = i32::from(runtime.context.data.constants.life_drain_percent);
                let drain = 100 + (runtime.context.player.exp / 100) * percent;
                say(runtime, c"You feel your life force draining away!", &[]);
                lose_experience(runtime, drain);
            } else if !runtime.context.rng.one_in_(5) {
                // Drain some stats
                project_player_drain_stats(runtime, 2);
            } else {
                // Drain all stats
                say(runtime, c"You're not as powerful as you used to be...", &[]);
                for stat in 0..STAT_COUNT as i32 {
                    player_stat_dec(Some(runtime.context.player), stat, false);
                }
            }
        }
        PROJ_PLASMA => {
            // Stun
            stun(runtime, dam * 3 / 4);
        }
        PROJ_DARK_WEAK => {
            if resists(runtime, ELEM_DARK) {
                if !flag_has(&runtime.context.player.state.pflags, PF_SIZE, PF_UNLIGHT) {
                    say(runtime, c"You resist the effect!", &[]);
                }
                return 0;
            }
            let duration = 3 + runtime.context.rng.randint1(5);
            raise_timer(runtime, TMD_BLIND, duration, true);
        }
        // Every other type has no side effect on the player.
        _ => {}
    }
    0
}

/// Name the source for the death record.
/// `None` when a self-inflicted projection may not touch the player.
fn killer_name(
    runtime: &mut EffectRuntime<'_, '_>,
    origin: &EffectSource<'_>,
    typ: i32,
    to_self: bool,
    seen: &mut bool,
) -> Option<CString> {
    let mut killer = [0u8; 80];
    let size = killer.len();
    match origin {
        // Don't affect projector unless explicitly allowed
        EffectSource::Player => {
            if !to_self {
                return None;
            }
            my_strcpy(&mut killer, c"yourself", size);
        }
        EffectSource::Monster(id) => {
            let cave_id = runtime.context.state.cave.expect("the active dungeon");
            let cave = runtime
                .context
                .state
                .chunk(cave_id)
                .expect("the active dungeon");
            let mon = cave_monster(cave, i32::from(id.0));

            // Check it is visible
            if !monster_is_visible(mon) {
                *seen = false;
            }

            // Get the monster's real name
            let in_panel = mon.is_some_and(|mon| (runtime.panel_contains)(mon.grid));
            monster_desc(
                &runtime.context.data.monsters.records,
                in_panel,
                &mut killer,
                size,
                mon,
                MDESC_DIED_FROM,
            );

            // Monster sees what is going on
            update_smart_learn(
                runtime.context.data,
                runtime.context.state,
                runtime.context.rng,
                runtime.messages,
                runtime.context.events,
                runtime.context.player,
                cave_id,
                *id,
                0,
                0,
                typ,
            );
        }
        EffectSource::Trap(trap) => {
            let kind = trap.and_then(|trap| trap.kind).expect("a loaded trap kind");
            let desc = runtime.context.data.traps.records[kind.0 as usize]
                .desc
                .clone()
                .expect("a trap description");
            strnfmt(&mut killer, size, Some(c"a %s"), &[VariadicArg::Text(desc)]);
        }
        EffectSource::Object(object) => {
            let object = object.expect("a source object");
            let context = &mut *runtime.context;
            let (real, known) = match object.container {
                ObjectContainer::Gear => {
                    let real = context
                        .player
                        .gear_object(object.id)
                        .expect("a carried item");
                    let known = real
                        .known
                        .and_then(|id| context.player.known_gear_slots[usize::from(id.0)].as_ref());
                    (real, known)
                }
                ObjectContainer::Chunk => {
                    let cave = context.state.cave.expect("the active dungeon");
                    let real = context
                        .state
                        .chunk(cave)
                        .and_then(|chunk| chunk.object(object.id))
                        .expect("a floor item");
                    let known = real.known.and_then(|id| {
                        context
                            .player
                            .cave
                            .and_then(|known| context.state.chunk(known))
                            .and_then(|chunk| chunk.object(id))
                    });
                    (real, known)
                }
                _ => panic!("a source object is carried or on the floor"),
            };
            object_desc(
                context.data,
                context.state,
                &mut killer,
                size,
                Some(real),
                known,
                ODESC_PREFIX | ODESC_BASE,
                Some(context.player),
            );
        }
        EffectSource::ChestTrap(trap) => {
            let id = trap.expect("a chest trap");
            // A trap without a death message formats as empty, as in the C.
            let death = runtime.context.data.chest_traps.records[id.0]
                .msg_death
                .clone()
                .unwrap_or_default();
            strnfmt(&mut killer, size, Some(c"%s"), &[VariadicArg::Text(death)]);
        }
        EffectSource::None => {
            my_strcpy(&mut killer, c"a bug", size);
        }
    }
    Some(
        CStr::from_bytes_until_nul(&killer)
            .expect("a terminated killer name")
            .to_owned(),
    )
}

/// Called from project() to affect the player.
///
/// Called for projections with the PROJECT_PLAY flag set, which includes
/// bolt, beam, ball and breath effects. `dam` is already reduced for the
/// distance `r` from `centre`; `power` is a monster origin's spell power;
/// `to_self` lets the player's own projection affect them.
///
/// Returns whether the effects were obvious.
/// Rust ownership signature.
/// Port of `src/project-player.c:project_p:795-932`.
pub fn project_p(
    runtime: &mut EffectRuntime<'_, '_>,
    origin: &EffectSource<'_>,
    centre: Loc,
    r: i32,
    grid: Loc,
    dam: i32,
    typ: i32,
    power: i32,
    to_self: bool,
) -> bool {
    let mut seen = runtime.context.player.timed[TMD_BLIND as usize] == 0;
    let res_level = if typ < ELEM_MAX {
        i32::from(runtime.context.player.state.el_info[typ as usize].res_level)
    } else {
        0
    };
    let cave_id = runtime.context.state.cave.expect("the active dungeon");

    // Decoy has been hit
    let cave = runtime
        .context
        .state
        .chunk(cave_id)
        .expect("the active dungeon");
    if square_isdecoyed(runtime.context.data, cave, grid) && dam != 0 {
        square_destroy_decoy(
            runtime.context.data,
            runtime.context.state,
            runtime.context.player,
            runtime.messages,
            runtime.context.events,
            cave_id,
            grid,
        );
    }

    // No player here
    let cave = runtime
        .context
        .state
        .chunk(cave_id)
        .expect("the active dungeon");
    if !square_isplayer(cave, grid) {
        return false;
    }

    let Some(killer) = killer_name(runtime, origin, typ, to_self, &mut seen) else {
        return false;
    };

    // Let player know what is going on
    if !seen {
        let blind_desc = runtime.context.data.projections[typ as usize]
            .blind_desc
            .clone()
            .unwrap_or_default();
        say(
            runtime,
            c"You are hit by %s!",
            &[VariadicArg::Text(blind_desc)],
        );
    }

    // Adjust damage for resistance, immunity or vulnerability, and apply it
    let context = &mut *runtime.context;
    let mut dam = adjust_dam_live(
        context.data,
        context.rng,
        runtime.messages,
        context.events,
        context.state,
        Some(context.player),
        typ,
        dam,
        Aspect::RANDOMISE,
        res_level,
        true,
    );
    let show_damage = runtime.context.player.opts.opt[OPT_SHOW_DAMAGE as usize];
    if dam != 0 {
        // Self-inflicted damage is scaled down
        if to_self {
            dam /= 10;
        }
        // The player's damage reduction does not affect the side effects, so
        // `dam` stays unmodified.
        let reduced = player_apply_damage_reduction(Some(runtime.context.player), dam);
        if reduced > 0 && show_damage {
            say(
                runtime,
                c"You take %d damage.",
                &[VariadicArg::Signed(i64::from(reduced))],
            );
        }
        injure(runtime, reduced, &killer);
    }

    // Handle side effects, possibly including extra damage
    let mut hit = PlayerHit {
        origin,
        centre,
        grid,
        dam,
        power,
        obvious: true,
    };
    if !runtime.context.player.is_dead {
        let xtra = player_handler(runtime, typ, &mut hit);
        let xtra = player_apply_damage_reduction(Some(runtime.context.player), xtra);
        if xtra > 0 && runtime.context.player.opts.opt[OPT_SHOW_DAMAGE as usize] {
            say(
                runtime,
                c"You take an extra %d damage.",
                &[VariadicArg::Signed(i64::from(xtra))],
            );
        }
        injure(runtime, xtra, &killer);
    }

    // Disturb
    let context = &mut *runtime.context;
    disturb(
        context.commands,
        context.events,
        context.state,
        Some(context.player),
    );

    // Return "Anything seen?"
    hit.obvious
}
