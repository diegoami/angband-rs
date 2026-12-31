#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::rand::randcalc;
use crate::list::projections::{PROJ_ACID, PROJ_COLD, PROJ_ICE};
use crate::mon::types::Monster;
use crate::obj::gear::minus_ac;
use crate::obj::knowledge::equip_learn_element;
use crate::obj::types::Object;
use crate::player::types::Player;
use crate::types::cave::Chunk;
use crate::types::misc::Aspect;
use crate::types::state::{EventBus, GameData, GameState, Messages, Rng, Stores};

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

// BEGIN GENERATED SIGNATURE STUBS

/// Called from project() to affect the player
///
/// Called for projections with the PROJECT_PLAY flag set, which includes
/// bolt, beam, ball and breath effects.
///
/// \param origin describes what generated the projection
/// \param centre is the location of the centre of projection; it may be
/// different than origin_get_loc(origin).
/// \param r is the distance from the centre of the effect
/// \param grid is the coordinates of the grid being handled
/// \param dam is the "damage" from the effect at distance r from the centre
/// \param typ is the projection (PROJ_) type
/// \param power is, if the origin of the projection is a monster, the spell
/// power of that monster
/// \param self will, if true, allows the caster of a projection to be affected
/// by the projection.  If self is false, the caster of the projection is not
/// affected by the projection.
/// \return whether the effects were obvious
///
/// If "r" is non-zero, then the blast was centered elsewhere; the damage
/// is reduced in project() before being passed in here.  This can happen if a
/// monster breathes at the player and hits a wall instead.
///
/// We assume the player is aware of some effect, and always return "true".
/// Port of `src/project-player.c:project_p:795-932`.
pub fn project_p(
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
    origin: crate::types::state::OpaqueSource,
    centre: crate::types::misc::Loc,
    r: i32,
    grid: crate::types::misc::Loc,
    dam: i32,
    typ: i32,
    power: i32,
    self_arg: bool,
) -> bool {
    todo!()
}
// END GENERATED SIGNATURE STUBS
