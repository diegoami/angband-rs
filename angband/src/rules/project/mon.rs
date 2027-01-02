#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::bitflag::flag_has;
use crate::base::form::strnfmt;
use crate::cave::map::square_light_spot;
use crate::cave::square::{square, square_isfiery, square_ispassable, square_isprojectable};
use crate::cave::{cave_monster, DDGRID_DDD};
use crate::game::message::msg;
use crate::gen::angles::ANGLE_TO_GRID;
use crate::list::effects::EF_TELEPORT;
use crate::list::mon_message::*;
use crate::list::mon_race_flags::*;
use crate::list::mon_spells::{
    RSF_BR_CHAO, RSF_BR_DARK, RSF_BR_GRAV, RSF_BR_INER, RSF_BR_LIGHT, RSF_BR_NETH, RSF_BR_SHAR,
    RSF_BR_SOUN, RSF_BR_TIME, RSF_BR_WALL,
};
use crate::list::mon_timed::*;
use crate::list::options::OPT_SHOW_DAMAGE;
use crate::list::origins::ORIGIN_DROP_POLY;
use crate::list::player_flags::PF_CHARM;
use crate::list::projections::*;
use crate::list::square_flags::SQUARE_PROJECT;
use crate::mon::lore::{get_lore, lore_learn_flag, lore_learn_spell};
use crate::mon::make::{delete_monster_idx, get_mon_num, place_new_monster};
use crate::mon::msg::{
    add_monster_message, add_monster_message_show_damage, message_pain, message_pain_show_damage,
};
use crate::mon::predicate::{
    monster_has_non_innate_spells, monster_is_camouflaged, monster_is_destroyed,
    monster_is_in_view, monster_is_living, monster_is_nonliving, monster_is_unique,
    monster_is_visible,
};
use crate::mon::r#move::multiply_monster;
use crate::mon::timed::{mon_inc_timed, MON_TMD_FLG_NOTIFY};
use crate::mon::types::{Monster, MonsterGroupInfo, RF_SIZE, RSF_SIZE};
use crate::mon::util::{
    become_aware, mon_take_hit, monster_death, monster_revert_shape, monster_swap, monster_wake,
    update_mon, MonsterTransition,
};
use crate::obj::source::EffectSource;
use crate::player::util::player_handle_post_move;
use crate::rules::effects::{effect_simple, EffectRuntime};
use crate::rules::project::PROJECT_STOP;
use crate::types::cave::Chunk;
use crate::types::misc::{Loc, MonsterId, MonsterRaceId, PF_SIZE};
use std::ffi::CStr;

// `src/project.h`.
const PROJECT_AWARE: i32 = 0x0100;
const PROJECT_SAFE: i32 = 0x0200;
// `src/player-calcs.h`.
const PR_HEALTH: u32 = 0x0000_0200;
const PR_MONSTER: u32 = 0x0020_0000;

fn cave_id(runtime: &EffectRuntime<'_, '_>) -> crate::player::types::ChunkId {
    runtime.context.state.cave.expect("the active dungeon")
}

fn level<'a>(runtime: &'a EffectRuntime<'_, '_>) -> &'a Chunk<crate::obj::types::Object, Monster> {
    runtime
        .context
        .state
        .chunk(cave_id(runtime))
        .expect("the active dungeon")
}

fn monster<'a>(runtime: &'a EffectRuntime<'_, '_>, id: MonsterId) -> &'a Monster {
    cave_monster(level(runtime), i32::from(id.0)).expect("a monster slot")
}

fn monster_mut<'a>(runtime: &'a mut EffectRuntime<'_, '_>, id: MonsterId) -> &'a mut Monster {
    let cave = cave_id(runtime);
    let chunk = runtime
        .context
        .state
        .chunk_mut(cave)
        .expect("the active dungeon");
    chunk.monsters[id.0 as usize]
        .as_mut()
        .expect("a monster slot")
}

fn race_of(runtime: &EffectRuntime<'_, '_>, id: MonsterId) -> MonsterRaceId {
    monster(runtime, id).race.expect("a live monster")
}

fn has_flag(runtime: &EffectRuntime<'_, '_>, id: MonsterId, flag: i32) -> bool {
    let race = race_of(runtime, id).0 as usize;
    flag_has(
        &runtime.context.data.monsters.records[race].flags,
        RF_SIZE,
        flag,
    )
}

fn has_spell(runtime: &EffectRuntime<'_, '_>, id: MonsterId, flag: i32) -> bool {
    let race = race_of(runtime, id).0 as usize;
    flag_has(
        &runtime.context.data.monsters.records[race].spell_flags,
        RSF_SIZE,
        flag,
    )
}

fn learn_flag(runtime: &mut EffectRuntime<'_, '_>, id: MonsterId, flag: i32) {
    let race_id = race_of(runtime, id);
    let context = &mut *runtime.context;
    lore_learn_flag(
        &context.data.constants,
        get_lore(&mut context.state.lore, race_id),
        Some(context.player),
        context.data.monsters.records.get(race_id.0 as usize),
        flag,
    );
}

fn learn_spell(runtime: &mut EffectRuntime<'_, '_>, id: MonsterId, flag: i32) {
    let race_id = race_of(runtime, id);
    let context = &mut *runtime.context;
    let mut table = std::mem::take(&mut context.state.lore);
    lore_learn_spell(
        context.data,
        context.state,
        get_lore(&mut table, race_id),
        Some(context.player),
        context.data.monsters.records.get(race_id.0 as usize),
        flag,
        false,
    );
    context.state.lore = table;
}

fn transition<'a>(runtime: &'a mut EffectRuntime<'_, '_>, id: MonsterId) -> MonsterTransition<'a> {
    let chunk = cave_id(runtime);
    MonsterTransition {
        data: runtime.context.data,
        player: runtime.context.player,
        rng: runtime.context.rng,
        events: runtime.context.events,
        state: runtime.context.state,
        chunk,
        monster: id,
        panel_contains: runtime.panel_contains,
        relocate: &mut *runtime.relocate,
    }
}

fn wake(runtime: &mut EffectRuntime<'_, '_>, id: MonsterId, chance: i32) {
    let chunk = cave_id(runtime);
    let mut transition = MonsterTransition {
        data: runtime.context.data,
        player: runtime.context.player,
        rng: runtime.context.rng,
        events: runtime.context.events,
        state: runtime.context.state,
        chunk,
        monster: id,
        panel_contains: runtime.panel_contains,
        relocate: &mut *runtime.relocate,
    };
    monster_wake(&mut transition, runtime.log, false, chance);
}

fn inc_timed(runtime: &mut EffectRuntime<'_, '_>, id: MonsterId, effect: i32, amount: i32) {
    let chunk = cave_id(runtime);
    let mut transition = MonsterTransition {
        data: runtime.context.data,
        player: runtime.context.player,
        rng: runtime.context.rng,
        events: runtime.context.events,
        state: runtime.context.state,
        chunk,
        monster: id,
        panel_contains: runtime.panel_contains,
        relocate: &mut *runtime.relocate,
    };
    mon_inc_timed(
        &mut transition,
        runtime.log,
        effect,
        amount,
        MON_TMD_FLG_NOTIFY,
        false,
    );
}

/// How a queued monster message is worded.
#[derive(Clone, Copy)]
enum Report {
    /// `add_monster_message`, delayed or not.
    Code(i32, bool),
    /// `add_monster_message_show_damage`.
    CodeDamage(i32, i32),
    /// `message_pain`.
    Pain(i32),
    /// `message_pain_show_damage`.
    PainDamage(i32),
}

fn report(runtime: &mut EffectRuntime<'_, '_>, id: MonsterId, report: Report) {
    let chunk = cave_id(runtime);
    let context = &mut *runtime.context;
    let state = &mut *context.state;
    let mon = crate::types::slots::get(&state.chunks, chunk.0)
        .and_then(|chunk| cave_monster(chunk, i32::from(id.0)))
        .expect("a monster slot");
    let in_panel = (runtime.panel_contains)(mon.grid);
    let upkeep = &mut context.player.upkeep;
    let queue = &mut state.monster_messages;
    match report {
        Report::Code(code, delay) => {
            add_monster_message(upkeep, queue, chunk, mon, in_panel, code, delay);
        }
        Report::CodeDamage(code, dam) => {
            add_monster_message_show_damage(upkeep, queue, chunk, mon, in_panel, code, false, dam);
        }
        Report::Pain(dam) => message_pain(upkeep, queue, chunk, mon, in_panel, dam),
        Report::PainDamage(dam) => {
            message_pain_show_damage(upkeep, queue, chunk, mon, in_panel, dam)
        }
    }
}

fn revert_shape(runtime: &mut EffectRuntime<'_, '_>, id: MonsterId) {
    // Shape changes write through the game state. Keep those messages in order
    // with the rest.
    std::mem::swap(runtime.messages, &mut runtime.context.state.messages);
    monster_revert_shape(&mut transition(runtime, id));
    std::mem::swap(runtime.messages, &mut runtime.context.state.messages);
}

fn delete_monster(runtime: &mut EffectRuntime<'_, '_>, id: MonsterId) {
    let chunk = cave_id(runtime);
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
        chunk,
        id,
    );
}

fn swap_grids(runtime: &mut EffectRuntime<'_, '_>, from: Loc, to: Loc) {
    monster_swap(
        runtime.paths,
        runtime.context,
        runtime.messages,
        runtime.target,
        runtime.ui,
        runtime.log,
        runtime.timed_hooks,
        from,
        to,
    );
    if grid_occupant(runtime, from) < 0 {
        player_handle_post_move(
            runtime.paths,
            runtime.context,
            runtime.messages,
            runtime.target,
            runtime.ui,
            runtime.log,
            runtime.timed_hooks,
            true,
            true,
        );
    }
}

fn grid_occupant(runtime: &EffectRuntime<'_, '_>, grid: Loc) -> i16 {
    square(level(runtime), grid)
        .expect("a grid in the level")
        .mon
}

/// Whether the mover may try to pass whoever stands on the next grid.
fn can_pass(runtime: &EffectRuntime<'_, '_>, grid: Loc, next: Loc) -> bool {
    let there = grid_occupant(runtime, next);
    if there == 0 {
        return true;
    }
    let here = grid_occupant(runtime, grid);
    let records = &runtime.context.data.monsters.records;
    let race_at = |index: i16| &records[race_of(runtime, MonsterId(index)).0 as usize];
    let lev = i32::from(runtime.context.player.lev);
    // A monster is trying to pass.
    if here > 0 {
        let mon = race_at(here);
        if there > 0 {
            // Monsters cannot pass by stronger monsters.
            if race_at(there).mexp > mon.mexp {
                return false;
            }
        } else if lev * 2 > mon.level {
            // Monsters cannot pass by stronger characters.
            return false;
        }
    }
    // The player is trying to pass stronger monsters.
    !(here < 0 && there > 0 && race_at(there).level > lev * 2)
}

/// Thrust the player or a monster away from the source of a projection.
///
/// Monsters and players can be pushed past monsters or players weaker than
/// they are.
/// Rust ownership signature.
/// Port of `src/project-mon.c:thrust_away:87-236`.
pub fn thrust_away(runtime: &mut EffectRuntime<'_, '_>, centre: Loc, target: Loc, grids_away: i32) {
    // The angle (/2) of the line from the centre to the target, or a random one
    // when the two coincide.
    let offset = Loc {
        x: target.x - centre.x + 20,
        y: target.y - centre.y + 20,
    };
    let mut angle = i32::from(ANGLE_TO_GRID[offset.y as usize][offset.x as usize]);
    if angle == 255 {
        angle = (runtime.context.rng.randint0(8) * 45) / 2;
    }

    let mut grid = target;
    let mut i = 0;
    while i < grids_away {
        // Randomize the initial direction.
        let first_d = runtime.context.rng.randint0(8);
        for d in first_d..8 + first_d {
            // Reject angles more than 44 degrees from the desired direction.
            let rejected = match d % 8 {
                0 => !(114..=157).contains(&angle),
                1 => !(23..=66).contains(&angle),
                2 => angle > 21 && angle < 159,
                3 => !(68..=112).contains(&angle),
                4 => !(136..=179).contains(&angle),
                5 => !(91..=134).contains(&angle),
                6 => !(1..=44).contains(&angle),
                _ => !(46..=89).contains(&angle),
            };
            if rejected {
                continue;
            }
            let step = DDGRID_DDD[(d % 8) as usize];
            let next = Loc {
                x: grid.x + step.x,
                y: grid.y + step.y,
            };
            // There's someone there, try to switch places.
            if !can_pass(runtime, grid, next) {
                continue;
            }

            // Check for obstruction.
            let data = &*runtime.context.data;
            if !square_isprojectable(data, level(runtime), next) {
                // Some features allow entrance, but not exit.
                if square_ispassable(data, level(runtime), next) {
                    swap_grids(runtime, grid, next);
                    grid = next;
                    // We can't travel any more.
                    i = grids_away;
                    break;
                } else if d == 8 + first_d - 1 {
                    // There are walls everywhere.
                    if grid_occupant(runtime, grid) < 0 {
                        msg(
                            runtime.messages,
                            runtime.context.events,
                            Some(c"You come to rest next to a wall."),
                            &[],
                        );
                    }
                    i = grids_away;
                }
            } else {
                swap_grids(runtime, grid, next);
                grid = next;
                break;
            }
        }
        i += 1;
    }

    // Special messages for the player.
    if square_isfiery(runtime.context.data, level(runtime), grid)
        && grid_occupant(runtime, grid) < 0
    {
        msg(
            runtime.messages,
            runtime.context.events,
            Some(c"You are thrown into molten lava!"),
            &[],
        );
    }

    // Clear the projection mark.
    let cave = cave_id(runtime);
    let chunk = runtime
        .context
        .state
        .chunk_mut(cave)
        .expect("the active dungeon");
    crate::base::bitflag::flag_off(
        &mut chunk.squares[grid.y as usize][grid.x as usize].info,
        crate::types::cave::SQUARE_SIZE,
        SQUARE_PROJECT,
    );
}

/// `project_monster_handler_context_t`.
struct Hit<'a, 'b> {
    origin: &'a EffectSource<'b>,
    centre: Loc,
    r: i32,
    grid: Loc,
    dam: i32,
    typ: i32,
    seen: bool,
    mon: MonsterId,
    charm: bool,
    obvious: bool,
    skipped: bool,
    do_poly: i32,
    teleport_distance: i32,
    hurt_msg: i32,
    die_msg: i32,
    mon_timed: [i32; MON_TMD_MAX as usize],
}

impl Hit<'_, '_> {
    fn adjust_radius(&self, amount: i32) -> i32 {
        (amount + self.r) / (self.r + 1)
    }

    fn set_timed(&mut self, effect: i32, amount: i32) {
        self.mon_timed[effect as usize] = amount;
    }
}

/// Resist an attack if the monster has the given elemental flag.
fn resist_element(runtime: &mut EffectRuntime<'_, '_>, hit: &mut Hit, flag: i32, factor: i32) {
    if hit.seen {
        learn_flag(runtime, hit.mon, flag);
    }
    if has_flag(runtime, hit.mon, flag) {
        hit.hurt_msg = MON_MSG_RESIST_A_LOT;
        hit.dam /= factor;
    }
}

/// Resist an attack, or be hurt more, if the monster has the given flag.
fn resist_other(
    runtime: &mut EffectRuntime<'_, '_>,
    hit: &mut Hit,
    flag: i32,
    factor: i32,
    reduce: bool,
    message: i32,
) {
    if hit.seen {
        learn_flag(runtime, hit.mon, flag);
    }
    if has_flag(runtime, hit.mon, flag) {
        hit.hurt_msg = message;
        hit.dam *= factor;
        if reduce {
            hit.dam /= runtime.context.rng.randint1(6) + 6;
        }
    }
}

/// Resist with one flag, or be hurt more with another.
fn hurt_immune(
    runtime: &mut EffectRuntime<'_, '_>,
    hit: &mut Hit,
    hurt_flag: i32,
    imm_flag: i32,
    hurt_msg: i32,
    die_msg: i32,
) {
    if hit.seen {
        learn_flag(runtime, hit.mon, imm_flag);
        learn_flag(runtime, hit.mon, hurt_flag);
    }
    if has_flag(runtime, hit.mon, imm_flag) {
        hit.hurt_msg = MON_MSG_RESIST_A_LOT;
        hit.dam /= 9;
    } else if has_flag(runtime, hit.mon, hurt_flag) {
        hit.hurt_msg = hurt_msg;
        hit.die_msg = die_msg;
        hit.dam *= 2;
    }
}

/// Hurt the monster only if it has the flag.
fn hurt_only(
    runtime: &mut EffectRuntime<'_, '_>,
    hit: &mut Hit,
    flag: i32,
    hurt_msg: i32,
    die_msg: i32,
) {
    if hit.seen {
        learn_flag(runtime, hit.mon, flag);
    }
    if has_flag(runtime, hit.mon, flag) {
        hit.hurt_msg = hurt_msg;
        hit.die_msg = die_msg;
    } else {
        hit.dam = 0;
    }
}

/// Resist a breath the monster can make itself.
fn breath(runtime: &mut EffectRuntime<'_, '_>, hit: &mut Hit, flag: i32, factor: i32) {
    if has_spell(runtime, hit.mon, flag) {
        // Learn about breathers through resistance
        if hit.seen {
            learn_spell(runtime, hit.mon, flag);
        }
        hit.hurt_msg = MON_MSG_RESIST;
        hit.dam *= factor;
        hit.dam /= runtime.context.rng.randint1(6) + 6;
    }
}

fn teleport_away(runtime: &mut EffectRuntime<'_, '_>, hit: &mut Hit, flag: i32) {
    if hit.seen {
        learn_flag(runtime, hit.mon, flag);
    }
    if has_flag(runtime, hit.mon, flag) {
        hit.teleport_distance = hit.dam;
        hit.hurt_msg = MON_MSG_DISAPPEAR;
        wake(runtime, hit.mon, 100);
        if hit.seen {
            hit.obvious = true;
        }
    } else {
        hit.skipped = true;
    }
    hit.dam = 0;
}

fn scare(runtime: &mut EffectRuntime<'_, '_>, hit: &mut Hit, flag: i32) {
    if hit.seen {
        learn_flag(runtime, hit.mon, flag);
    }
    if has_flag(runtime, hit.mon, flag) {
        hit.set_timed(MON_TMD_FEAR, hit.adjust_radius(hit.dam));
        wake(runtime, hit.mon, 100);
        if hit.seen {
            hit.obvious = true;
        }
    } else {
        hit.skipped = true;
    }
    hit.dam = 0;
}

fn dispel(runtime: &mut EffectRuntime<'_, '_>, hit: &mut Hit, flag: i32) {
    if hit.seen {
        learn_flag(runtime, hit.mon, flag);
    }
    if has_flag(runtime, hit.mon, flag) {
        hit.hurt_msg = MON_MSG_SHUDDER;
        hit.die_msg = MON_MSG_DISSOLVE;
        if hit.seen {
            hit.obvious = true;
        }
    } else {
        hit.skipped = true;
        hit.dam = 0;
    }
}

fn sleep(runtime: &mut EffectRuntime<'_, '_>, hit: &mut Hit, flag: i32) {
    if hit.seen && flag != 0 {
        learn_flag(runtime, hit.mon, flag);
    }
    if flag != 0 && !has_flag(runtime, hit.mon, flag) {
        hit.skipped = true;
        hit.dam = 0;
    }
    if hit.charm && has_flag(runtime, hit.mon, RF_ANIMAL) {
        hit.dam += hit.dam / 2;
    }
    hit.set_timed(MON_TMD_SLEEP, hit.dam);
    if hit.dam > 0 && hit.seen {
        hit.obvious = true;
    }
    hit.dam = 0;
}

/// Raise the damage of a charming player against animals.
fn charm_animal(runtime: &EffectRuntime<'_, '_>, hit: &mut Hit) {
    if hit.charm && has_flag(runtime, hit.mon, RF_ANIMAL) {
        hit.dam += hit.dam / 2;
    }
}

/// Keep the damage as the power of a timed effect, and do no harm.
fn power_to_timed(runtime: &EffectRuntime<'_, '_>, hit: &mut Hit, effect: i32) {
    charm_animal(runtime, hit);
    hit.set_timed(effect, hit.dam);
    hit.dam = 0;
}

fn no_effect(hit: &mut Hit) {
    hit.skipped = true;
    hit.dam = 0;
}

/// The handler table of `src/project-mon.c:monster_handlers:989-996`.
fn handle(runtime: &mut EffectRuntime<'_, '_>, hit: &mut Hit) {
    let mon = hit.mon;
    match hit.typ {
        PROJ_ACID => resist_element(runtime, hit, RF_IM_ACID, 9),
        PROJ_ELEC => resist_element(runtime, hit, RF_IM_ELEC, 9),
        PROJ_FIRE => hurt_immune(
            runtime,
            hit,
            RF_HURT_FIRE,
            RF_IM_FIRE,
            MON_MSG_CATCH_FIRE,
            MON_MSG_DISINTEGRATES,
        ),
        PROJ_COLD => hurt_immune(
            runtime,
            hit,
            RF_HURT_COLD,
            RF_IM_COLD,
            MON_MSG_BADLY_FROZEN,
            MON_MSG_FREEZE_SHATTER,
        ),
        PROJ_POIS => resist_element(runtime, hit, RF_IM_POIS, 9),
        PROJ_LIGHT => {
            if hit.seen {
                learn_flag(runtime, mon, RF_HURT_LIGHT);
            }
            if has_spell(runtime, mon, RSF_BR_LIGHT) {
                breath(runtime, hit, RSF_BR_LIGHT, 2);
            } else if has_flag(runtime, mon, RF_HURT_LIGHT) {
                hit.hurt_msg = MON_MSG_CRINGE_LIGHT;
                hit.die_msg = MON_MSG_SHRIVEL_LIGHT;
                hit.dam *= 2;
            }
        }
        PROJ_DARK => breath(runtime, hit, RSF_BR_DARK, 2),
        PROJ_SOUND => {
            if runtime.context.rng.one_in_(3) {
                let amount = 5 + runtime.context.rng.randint1(10);
                hit.set_timed(MON_TMD_STUN, hit.adjust_radius(amount));
            }
            breath(runtime, hit, RSF_BR_SOUN, 2);
        }
        PROJ_SHARD => breath(runtime, hit, RSF_BR_SHAR, 3),
        PROJ_NEXUS => {
            resist_other(runtime, hit, RF_IM_NEXUS, 3, true, MON_MSG_RESIST);
            if runtime.context.rng.one_in_(3) {
                // Blink
                hit.teleport_distance = 10;
            } else if runtime.context.rng.one_in_(4) {
                // Teleport
                hit.teleport_distance = 50;
            }
        }
        PROJ_NETHER => {
            if hit.seen {
                learn_flag(runtime, mon, RF_UNDEAD);
                learn_flag(runtime, mon, RF_IM_NETHER);
                if !has_flag(runtime, mon, RF_UNDEAD) {
                    if has_spell(runtime, mon, RSF_BR_NETH) {
                        learn_spell(runtime, mon, RSF_BR_NETH);
                    } else {
                        learn_flag(runtime, mon, RF_EVIL);
                    }
                }
            }
            if has_flag(runtime, mon, RF_UNDEAD) {
                hit.hurt_msg = MON_MSG_IMMUNE;
                hit.dam = 0;
            } else if has_flag(runtime, mon, RF_IM_NETHER) {
                hit.hurt_msg = MON_MSG_RESIST;
                hit.dam *= 3;
                hit.dam /= runtime.context.rng.randint1(6) + 6;
            } else if has_flag(runtime, mon, RF_EVIL) {
                hit.dam /= 2;
                hit.hurt_msg = MON_MSG_RESIST_SOMEWHAT;
            }
        }
        PROJ_CHAOS => {
            // Prevent polymorph on chaos breathers.
            hit.do_poly = i32::from(!has_spell(runtime, mon, RSF_BR_CHAO));
            let amount = 10 + runtime.context.rng.randint1(10);
            hit.set_timed(MON_TMD_CONF, hit.adjust_radius(amount));
            breath(runtime, hit, RSF_BR_CHAO, 3);
            hit.hurt_msg = MON_MSG_NONE;
        }
        PROJ_DISEN => {
            resist_other(runtime, hit, RF_IM_DISEN, 3, true, MON_MSG_RESIST);
            if !has_flag(runtime, mon, RF_IM_DISEN)
                && monster_has_non_innate_spells(
                    &runtime.context.data.monsters.records,
                    Some(monster(runtime, mon)),
                )
            {
                let amount = 5 + runtime.context.rng.randint1(10);
                hit.set_timed(MON_TMD_DISEN, hit.adjust_radius(amount));
            }
        }
        // Zero out the damage because this is an immunity flag.
        PROJ_WATER => resist_other(runtime, hit, RF_IM_WATER, 0, false, MON_MSG_IMMUNE),
        PROJ_ICE => {
            if runtime.context.rng.one_in_(3) {
                let amount = 5 + runtime.context.rng.randint1(10);
                hit.set_timed(MON_TMD_STUN, hit.adjust_radius(amount));
            }
            hurt_immune(
                runtime,
                hit,
                RF_HURT_COLD,
                RF_IM_COLD,
                MON_MSG_BADLY_FROZEN,
                MON_MSG_FREEZE_SHATTER,
            );
        }
        PROJ_GRAVITY => {
            // Higher level monsters can resist the teleportation better
            let level =
                runtime.context.data.monsters.records[race_of(runtime, mon).0 as usize].level;
            if runtime.context.rng.randint1(127) > level {
                hit.teleport_distance = 10;
            }
            // Prevent displacement on gravity breathers.
            if has_spell(runtime, mon, RSF_BR_GRAV) {
                hit.teleport_distance = 0;
            }
            breath(runtime, hit, RSF_BR_GRAV, 3);
        }
        PROJ_INERTIA => breath(runtime, hit, RSF_BR_INER, 3),
        PROJ_FORCE => {
            if runtime.context.rng.one_in_(3) {
                let amount = 5 + runtime.context.rng.randint1(10);
                hit.set_timed(MON_TMD_STUN, hit.adjust_radius(amount));
            }
            breath(runtime, hit, RSF_BR_WALL, 3);
            // Prevent thrusting force breathers.
            if !has_spell(runtime, mon, RSF_BR_WALL) {
                thrust_away(runtime, hit.centre, hit.grid, 3 + hit.dam / 20);
            }
        }
        PROJ_TIME => breath(runtime, hit, RSF_BR_TIME, 3),
        PROJ_PLASMA => resist_other(runtime, hit, RF_IM_PLASMA, 3, true, MON_MSG_RESIST),
        PROJ_HOLY_ORB => resist_other(runtime, hit, RF_EVIL, 2, false, MON_MSG_HIT_HARD),
        PROJ_METEOR | PROJ_MISSILE | PROJ_MANA | PROJ_ARROW => {}
        PROJ_LIGHT_WEAK => hurt_only(
            runtime,
            hit,
            RF_HURT_LIGHT,
            MON_MSG_CRINGE_LIGHT,
            MON_MSG_SHRIVEL_LIGHT,
        ),
        PROJ_KILL_WALL => hurt_only(
            runtime,
            hit,
            RF_HURT_ROCK,
            MON_MSG_LOSE_SKIN,
            MON_MSG_DISSOLVE,
        ),
        PROJ_DARK_WEAK | PROJ_KILL_DOOR | PROJ_KILL_TRAP | PROJ_MAKE_DOOR | PROJ_MAKE_TRAP => {
            no_effect(hit)
        }
        // The damage is the power of the teleport.
        PROJ_AWAY_UNDEAD => teleport_away(runtime, hit, RF_UNDEAD),
        PROJ_AWAY_EVIL => teleport_away(runtime, hit, RF_EVIL),
        PROJ_AWAY_SPIRIT => teleport_away(runtime, hit, RF_SPIRIT),
        PROJ_AWAY_ALL => {
            hit.teleport_distance = hit.dam;
            hit.dam = 0;
            hit.hurt_msg = MON_MSG_DISAPPEAR;
        }
        PROJ_TURN_UNDEAD => scare(runtime, hit, RF_UNDEAD),
        PROJ_TURN_EVIL => scare(runtime, hit, RF_EVIL),
        PROJ_TURN_LIVING => {
            if hit.seen {
                learn_flag(runtime, mon, RF_NONLIVING);
                learn_flag(runtime, mon, RF_UNDEAD);
            }
            if monster_is_living(
                &runtime.context.data.monsters.records,
                Some(monster(runtime, mon)),
            ) {
                hit.set_timed(MON_TMD_FEAR, hit.adjust_radius(hit.dam));
                if hit.seen {
                    hit.obvious = true;
                }
            } else {
                hit.skipped = true;
            }
            hit.dam = 0;
        }
        PROJ_TURN_ALL => {
            hit.set_timed(MON_TMD_FEAR, hit.dam);
            hit.dam = 0;
        }
        PROJ_DISP_UNDEAD => dispel(runtime, hit, RF_UNDEAD),
        PROJ_DISP_EVIL => dispel(runtime, hit, RF_EVIL),
        PROJ_DISP_ALL => {
            hit.hurt_msg = MON_MSG_SHUDDER;
            hit.die_msg = MON_MSG_DISSOLVE;
        }
        PROJ_SLEEP_UNDEAD => sleep(runtime, hit, RF_UNDEAD),
        PROJ_SLEEP_EVIL => sleep(runtime, hit, RF_EVIL),
        PROJ_SLEEP_ALL => sleep(runtime, hit, RF_NONE),
        PROJ_MON_CLONE => {
            // Heal fully and speed up
            let target = monster_mut(runtime, mon);
            target.hp = target.maxhp;
            inc_timed(runtime, mon, MON_TMD_FAST, 50);
            // Attempt to clone.
            let chunk = cave_id(runtime);
            let mut parent = MonsterTransition {
                data: runtime.context.data,
                player: runtime.context.player,
                rng: runtime.context.rng,
                events: runtime.context.events,
                state: runtime.context.state,
                chunk,
                monster: mon,
                panel_contains: runtime.panel_contains,
                relocate: &mut *runtime.relocate,
            };
            if multiply_monster(
                &mut parent,
                runtime.paths,
                runtime.messages,
                runtime.context.commands,
                runtime.log,
            ) && hit.seen
            {
                hit.hurt_msg = MON_MSG_SPAWN;
            }
            hit.dam = 0;
        }
        PROJ_MON_POLY => {
            charm_animal(runtime, hit);
            // Polymorph later
            hit.do_poly = hit.dam;
            hit.dam = 0;
        }
        PROJ_MON_HEAL => {
            let tracked = runtime.context.player.upkeep.health_who == Some(mon);
            let target = monster_mut(runtime, mon);
            target.hp = (i32::from(target.hp) + hit.dam) as i16;
            if target.hp > target.maxhp {
                target.hp = target.maxhp;
            }
            if tracked {
                runtime.context.player.upkeep.redraw |= PR_HEALTH;
            } else {
                hit.hurt_msg = MON_MSG_HEALTHIER;
            }
            hit.dam = 0;
        }
        PROJ_MON_SPEED => {
            hit.set_timed(MON_TMD_FAST, hit.dam);
            hit.dam = 0;
        }
        PROJ_MON_SLOW => power_to_timed(runtime, hit, MON_TMD_SLOW),
        PROJ_MON_CONF => power_to_timed(runtime, hit, MON_TMD_CONF),
        PROJ_MON_HOLD => power_to_timed(runtime, hit, MON_TMD_HOLD),
        PROJ_MON_STUN => power_to_timed(runtime, hit, MON_TMD_STUN),
        PROJ_MON_DRAIN => {
            if hit.seen {
                hit.obvious = true;
                learn_flag(runtime, mon, RF_UNDEAD);
            }
            if monster_is_nonliving(
                &runtime.context.data.monsters.records,
                Some(monster(runtime, mon)),
            ) {
                hit.hurt_msg = MON_MSG_UNAFFECTED;
                hit.obvious = false;
                hit.dam = 0;
            }
        }
        PROJ_MON_CRUSH => {
            if hit.seen {
                hit.obvious = true;
            }
            if i32::from(monster(runtime, mon).hp) >= hit.dam {
                hit.hurt_msg = MON_MSG_UNAFFECTED;
                hit.obvious = false;
                hit.skipped = true;
                hit.dam = 0;
            }
        }
        other => panic!("no monster handler for projection {other}"),
    }
}

fn is_unique(runtime: &EffectRuntime<'_, '_>, id: MonsterId) -> bool {
    monster_is_unique(
        &runtime.context.data.monsters.records,
        Some(monster(runtime, id)),
    )
}

/// Deal damage to a monster from another monster. Returns true if it died.
/// Port of `src/project-mon.c:project_m_monster_attack:1012-1070`.
fn monster_attack(runtime: &mut EffectRuntime<'_, '_>, hit: &Hit) -> bool {
    let mon = hit.mon;
    let mut dam = hit.dam;
    let mut die_msg = hit.die_msg;
    let hurt_msg = hit.hurt_msg;

    // Uniques and arena monsters can only be killed by the player
    if is_unique(runtime, mon) || runtime.context.player.upkeep.arena_level {
        dam = dam.min(i32::from(monster(runtime, mon).hp));
    }

    // Redraw (later) if needed
    if runtime.context.player.upkeep.health_who == Some(mon) {
        runtime.context.player.upkeep.redraw |= PR_HEALTH;
    }

    // Wake the monster up, don't notice the player
    wake(runtime, mon, 0);

    let target = monster_mut(runtime, mon);
    target.hp = (i32::from(target.hp) - dam) as i16;

    if target.hp < 0 {
        // Shapechanged monsters revert on death
        if target.original_race.is_some() {
            revert_shape(runtime, mon);
        }
        if !hit.seen {
            die_msg = MON_MSG_MORIA_DEATH;
        }
        report(runtime, mon, Report::Code(die_msg, false));

        // Generate treasure, and delete the monster
        let chunk = cave_id(runtime);
        let mut dead = MonsterTransition {
            data: runtime.context.data,
            player: runtime.context.player,
            rng: runtime.context.rng,
            events: runtime.context.events,
            state: runtime.context.state,
            chunk,
            monster: mon,
            panel_contains: runtime.panel_contains,
            relocate: &mut *runtime.relocate,
        };
        monster_death(
            &mut dead,
            runtime.paths,
            runtime.messages,
            runtime.context.commands,
            runtime.target,
            runtime.ui,
            runtime.log,
            false,
        );
        delete_monster(runtime, mon);
        return true;
    }
    if !monster_is_camouflaged(Some(monster(runtime, mon))) {
        if hurt_msg != MON_MSG_NONE && hit.seen {
            report(runtime, mon, Report::Code(hurt_msg, false));
        } else if dam > 0 {
            report(runtime, mon, Report::Pain(dam));
        }
    }
    false
}

/// Deal damage to a monster from the player or a trap. Returns true if it died.
/// Port of `src/project-mon.c:project_m_player_attack:1081-1163`.
fn player_attack(runtime: &mut EffectRuntime<'_, '_>, hit: &Hit) -> bool {
    let mon = hit.mon;
    let mut fear = false;
    let mut mon_died = false;
    let dam = hit.dam;
    let mut die_msg = hit.die_msg;
    let hurt_msg = hit.hurt_msg;
    let display_dam = matches!(hit.origin, EffectSource::Player)
        && runtime.context.player.opts.opt[OPT_SHOW_DAMAGE as usize];

    // A monster about to be killed gets its own death message
    if dam > i32::from(monster(runtime, mon).hp) {
        // Shapechanged monsters revert on death
        if monster(runtime, mon).original_race.is_some() {
            revert_shape(runtime, mon);
        }
        if !hit.seen {
            die_msg = MON_MSG_MORIA_DEATH;
        }
        if display_dam {
            report(runtime, mon, Report::CodeDamage(die_msg, dam));
        } else {
            report(runtime, mon, Report::Code(die_msg, false));
        }
    }

    // No damage means the monster is not hit
    if dam != 0 {
        let chunk = cave_id(runtime);
        let mut struck = MonsterTransition {
            data: runtime.context.data,
            player: runtime.context.player,
            rng: runtime.context.rng,
            events: runtime.context.events,
            state: runtime.context.state,
            chunk,
            monster: mon,
            panel_contains: runtime.panel_contains,
            relocate: &mut *runtime.relocate,
        };
        mon_died = mon_take_hit(
            &mut struck,
            runtime.paths,
            runtime.messages,
            runtime.context.commands,
            runtime.target,
            runtime.ui,
            runtime.log,
            runtime.timed_hooks,
            dam,
            &mut fear,
            Some(c""),
        );
    }

    if !mon_died {
        if hit.seen && hurt_msg != MON_MSG_NONE {
            if display_dam {
                report(runtime, mon, Report::CodeDamage(hurt_msg, dam));
            } else {
                report(runtime, mon, Report::Code(hurt_msg, false));
            }
        } else if dam > 0 {
            if display_dam {
                report(runtime, mon, Report::PainDamage(dam));
            } else {
                report(runtime, mon, Report::Pain(dam));
            }
        }
        if hit.seen && fear {
            report(runtime, mon, Report::Code(MON_MSG_FLEE_IN_TERROR, true));
        }
    }
    mon_died
}

/// A nearby race for polymorphing.
/// Port of `src/project-mon.c:poly_race:45-79`.
fn poly_race(
    runtime: &mut EffectRuntime<'_, '_>,
    race: MonsterRaceId,
    current_level: i32,
) -> MonsterRaceId {
    let context = &mut *runtime.context;
    let records = &context.data.monsters.records;
    let old = &records[race.0 as usize];

    // Uniques never polymorph
    if flag_has(&old.flags, RF_SIZE, RF_UNIQUE) {
        return race;
    }

    // Allowable range of "levels" for the resulting monster
    let level = old.level;
    let goal = (current_level + level) / 2 + 5;
    let minlvl = (level - 10).min((level * 3) / 4);
    let mut maxlvl = (level + 10).max((level * 5) / 4);

    // Small chance to allow something really strong
    if context.rng.one_in_(100) {
        maxlvl = 100;
    }

    for _ in 0..1000 {
        let Some(new) = get_mon_num(
            context.data,
            context.rng,
            context.state,
            goal,
            current_level,
            false,
        ) else {
            continue;
        };
        if new == race {
            continue;
        }
        let candidate = &context.data.monsters.records[new.0 as usize];
        if flag_has(&candidate.flags, RF_SIZE, RF_UNIQUE)
            || candidate.level < minlvl
            || candidate.level > maxlvl
            || (flag_has(&candidate.flags, RF_SIZE, RF_FORCE_DEPTH)
                && current_level < candidate.level)
        {
            continue;
        }
        return new;
    }
    race
}

fn copy_source<'a>(origin: &EffectSource<'a>) -> EffectSource<'a> {
    match origin {
        EffectSource::None => EffectSource::None,
        EffectSource::Trap(trap) => EffectSource::Trap(*trap),
        EffectSource::Monster(id) => EffectSource::Monster(*id),
        EffectSource::Player => EffectSource::Player,
        EffectSource::Object(object) => EffectSource::Object(*object),
        EffectSource::ChestTrap(trap) => EffectSource::ChestTrap(*trap),
    }
}

/// Polymorph, teleport or apply timed effects to a surviving monster.
/// Returns the monster now standing for the target, if any.
/// Port of `src/project-mon.c:project_m_apply_side_effects:1174-1264`.
fn apply_side_effects(runtime: &mut EffectRuntime<'_, '_>, hit: &mut Hit) -> Option<MonsterId> {
    let mon = hit.mon;

    if hit.do_poly != 0 {
        // Uniques cannot be polymorphed; nor can an arena monster
        if is_unique(runtime, mon) || runtime.context.player.upkeep.arena_level {
            if hit.seen {
                report(runtime, mon, Report::Code(MON_MSG_UNAFFECTED, false));
            }
            return Some(mon);
        }
        if hit.seen {
            hit.obvious = true;
        }

        // Saving throws depend on damage for direct poly, random for chaos
        let savelvl = if hit.typ == PROJ_MON_POLY {
            runtime.context.rng.randint1(1.max(hit.do_poly - 10)) + 10
        } else {
            runtime.context.rng.randint1(90)
        };
        let race = race_of(runtime, mon);
        if runtime.context.data.monsters.records[race.0 as usize].level > savelvl {
            let message = if hit.typ == PROJ_MON_POLY {
                MON_MSG_MAINTAIN_SHAPE
            } else {
                MON_MSG_UNAFFECTED
            };
            if hit.seen {
                report(runtime, mon, Report::Code(message, false));
            }
            return Some(mon);
        }

        let old = monster(runtime, mon).original_race.unwrap_or(race);
        let depth = i32::from(runtime.context.player.depth);
        let new = poly_race(runtime, old, depth);
        if new == old {
            if hit.seen {
                report(runtime, mon, Report::Code(MON_MSG_UNAFFECTED, false));
            }
            return Some(mon);
        }

        // Report the polymorph before changing the monster
        if hit.seen {
            report(runtime, mon, Report::Code(MON_MSG_CHANGE, false));
        }
        // Delete the old monster, and return a new one
        delete_monster(runtime, mon);
        let chunk = cave_id(runtime);
        place_new_monster(
            runtime.paths,
            runtime.context.data,
            runtime.context.player,
            runtime.context.rng,
            runtime.messages,
            runtime.context.commands,
            runtime.context.events,
            runtime.context.state,
            runtime.log,
            chunk,
            hit.grid,
            new,
            false,
            false,
            MonsterGroupInfo::default(),
            ORIGIN_DROP_POLY as u8,
            false,
        );
        let placed = grid_occupant(runtime, hit.grid);
        let placed = (placed > 0).then_some(MonsterId(placed));
        // Note the appearance of the new one if only it is visible
        if let Some(placed) = placed {
            if !hit.seen && monster_is_visible(Some(monster(runtime, placed))) {
                report(runtime, placed, Report::Code(MON_MSG_APPEAR, false));
            }
        }
        return placed;
    }

    if hit.teleport_distance > 0 {
        let mut dice = [0; 5];
        strnfmt(
            &mut dice,
            5,
            Some(c"%d"),
            &[crate::types::state::VariadicArg::Signed(i64::from(
                hit.teleport_distance,
            ))],
        );
        let dice = CStr::from_bytes_until_nul(&dice).expect("a terminated distance");
        effect_simple(
            runtime,
            EF_TELEPORT,
            copy_source(hit.origin),
            Some(dice),
            0,
            0,
            0,
            hit.grid.y,
            hit.grid.x,
            None,
        );
        // Wake the monster up, don't notice the player
        wake(runtime, mon, 0);
    } else {
        for (effect, &amount) in hit.mon_timed.iter().enumerate() {
            if amount > 0 {
                inc_timed(runtime, mon, effect as i32, amount);
                if hit.seen {
                    hit.obvious = true;
                }
            }
        }
    }
    Some(mon)
}

/// Affect the monster on a grid with a projection.
///
/// `did_hit` reports a monster the projection could affect, and
/// `was_obvious` that the player saw what it did.
/// Rust ownership signature.
/// Port of `src/project-mon.c:project_m:1365-1515`.
pub fn project_m(
    runtime: &mut EffectRuntime<'_, '_>,
    origin: &EffectSource<'_>,
    centre: Loc,
    r: i32,
    grid: Loc,
    dam: i32,
    typ: i32,
    flg: i32,
    did_hit: &mut bool,
    was_obvious: &mut bool,
) {
    *did_hit = false;
    *was_obvious = false;

    // Walls protect monsters
    if !square_ispassable(runtime.context.data, level(runtime), grid) {
        return;
    }
    // No monster here
    let m_idx = grid_occupant(runtime, grid);
    if m_idx <= 0 {
        return;
    }
    let mon = MonsterId(m_idx);
    // Never affect the projector
    if matches!(origin, EffectSource::Monster(source) if *source == mon) {
        return;
    }

    let mut hit = Hit {
        origin,
        centre,
        r,
        grid,
        dam,
        typ,
        seen: false,
        mon,
        charm: matches!(origin, EffectSource::Player)
            && flag_has(&runtime.context.player.state.pflags, PF_SIZE, PF_CHARM),
        obvious: flg & PROJECT_AWARE != 0,
        skipped: false,
        do_poly: 0,
        teleport_distance: 0,
        hurt_msg: MON_MSG_NONE,
        die_msg: MON_MSG_DIE,
        mon_timed: [0; MON_TMD_MAX as usize],
    };

    // See visible monsters
    let target = monster(runtime, mon);
    hit.seen = if monster_is_camouflaged(Some(target)) {
        monster_is_in_view(Some(target))
    } else {
        monster_is_visible(Some(target))
    };

    // Breathers may not blast members of the same race.
    if let EffectSource::Monster(source) = origin {
        if flg & PROJECT_SAFE != 0 {
            let Some(caster) = cave_monster(level(runtime), i32::from(source.0)) else {
                return;
            };
            if caster.race == monster(runtime, mon).race {
                return;
            }
        }
    }

    // Some monsters get "destroyed"
    if monster_is_destroyed(
        &runtime.context.data.monsters.records,
        Some(monster(runtime, mon)),
    ) {
        hit.die_msg = MON_MSG_DESTROYED;
    }

    // Reveal a camouflaged monster if in view and it stopped an effect.
    let target = monster(runtime, mon);
    if flg & PROJECT_STOP != 0
        && monster_is_camouflaged(Some(target))
        && monster_is_in_view(Some(target))
    {
        let chunk = cave_id(runtime);
        become_aware(
            runtime.paths,
            runtime.context.data,
            runtime.context.player,
            runtime.context.rng,
            runtime.messages,
            runtime.context.commands,
            runtime.context.events,
            runtime.context.state,
            runtime.log,
            chunk,
            mon,
        );
        // Reevaluate whether it's seen.
        if monster_is_visible(Some(monster(runtime, mon))) {
            hit.seen = true;
        }
    }

    // Force obviousness for certain types if seen.
    let (obvious, wakes) = {
        let projection = &runtime.context.data.projections[typ as usize];
        (projection.obvious, projection.wake)
    };
    if obvious && hit.seen {
        hit.obvious = true;
    }

    handle(runtime, &mut hit);

    // Wake monster if required
    if wakes {
        wake(runtime, mon, 100);
    }

    // Absolutely no effect
    if hit.skipped {
        return;
    }

    // Apply damage to the monster, based on who did the damage.
    let mon_died = if matches!(origin, EffectSource::Monster(_)) {
        monster_attack(runtime, &hit)
    } else {
        player_attack(runtime, &hit)
    };

    let survivor = if mon_died {
        Some(mon)
    } else {
        apply_side_effects(runtime, &mut hit)
    };

    // Polymorph can occasionally leave no monster.
    if let Some(survivor) = survivor {
        let chunk = cave_id(runtime);
        if !mon_died {
            update_mon(
                runtime.context.data,
                runtime.context.player,
                runtime.context.commands,
                runtime.context.events,
                runtime.context.state,
                survivor,
                chunk,
                false,
            );
        }
        // The C reads the record it holds, which deletion has wiped.
        let (grid, race) = cave_monster(level(runtime), i32::from(survivor.0))
            .filter(|mon| mon.race.is_some())
            .map_or((Loc::default(), None), |mon| (mon.grid, mon.race));

        // Redraw the (possibly new) monster grid
        square_light_spot(
            runtime.context.state,
            runtime.context.player,
            runtime.context.events,
            chunk,
            grid,
        );

        // Update the monster recall window
        if runtime.context.player.upkeep.monster_race == race {
            runtime.context.player.upkeep.redraw |= PR_MONSTER;
        }
    }

    *did_hit = true;
    *was_obvious = hit.obvious;
}
