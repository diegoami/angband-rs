#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

/// Destroys a type of item on a given percent chance.
/// The chance 'cperc' is in hundredths of a percent (1-in-10000)
/// Note that missiles are no longer necessarily all destroyed
///
/// Returns number of items destroyed.
/// Port of `src/project-obj.c:inven_damage:42-167`.
pub fn inven_damage(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::player::types::Player>,
    r#type: i32,
    cperc: i32,
) -> i32 {
    use crate::game::message::msgt;
    use crate::list::message::MSG_DESTROY;
    use crate::obj::desc::{object_desc, ODESC_BASE};
    use crate::obj::gear::{gear_object_for_use, gear_to_label, object_is_equipped};
    use crate::obj::tval::{tval_is_ammo, tval_is_armor, tval_is_rod, tval_is_weapon};
    use crate::obj::types::{EL_INFO_HATES, EL_INFO_IGNORE};
    use crate::types::state::VariadicArg::{Signed, Text};
    use std::ffi::CStr;

    // src/player-calcs.h:PU_BONUS:36 and PR_EQUIP:70.
    const PU_BONUS: u32 = 0x0000_0001;
    const PR_EQUIP: u32 = 0x0008_0000;

    let Some(player) = p else {
        return 0;
    };
    if cperc <= 0 {
        return 0;
    }
    let element = r#type as usize;
    let mut destroyed = 0;
    let mut next = player.gear;
    while let Some((id, item)) = next.and_then(|id| player.gear_object(id).map(|item| (id, item))) {
        next = item.next;
        if object_is_equipped(&game_data.bodies.slots, &player.body, id) || item.artifact.is_some()
        {
            continue;
        }
        let Some(info) = item.el_info.get(element) else {
            continue;
        };
        let flags = i32::from(info.flags);
        if flags & EL_INFO_HATES == 0 || flags & EL_INFO_IGNORE != 0 {
            continue;
        }

        let weapon = tval_is_weapon(Some(item)) && !tval_is_ammo(Some(item));
        let armor = tval_is_armor(Some(item));
        let damaged = weapon || armor;
        let number = i32::from(item.number);
        let amount = if damaged {
            if rng.randint0(10_000) >= cperc {
                continue;
            }
            let learned = player.obj_k.as_deref().expect("learned object properties");
            let (knows_ac, knows_hit, knows_damage) =
                (learned.to_a != 0, learned.to_h != 0, learned.to_d != 0);
            let (item, known) = player
                .gear_object_and_known_mut(id)
                .expect("a listed gear item");
            let known = known.expect("remembered gear");
            if weapon {
                item.to_h = item.to_h.wrapping_sub(1);
                item.to_d = item.to_d.wrapping_sub(1);
                if knows_hit {
                    known.to_h = item.to_h;
                }
                if knows_damage {
                    known.to_d = item.to_d;
                }
            } else {
                item.to_a = item.to_a.wrapping_sub(1);
                if knows_ac {
                    known.to_a = item.to_a;
                }
            }
            player.upkeep.update |= PU_BONUS;
            player.upkeep.redraw |= PR_EQUIP;
            number
        } else {
            let chance = if tval_is_rod(Some(item)) {
                cperc / 4
            } else {
                cperc
            };
            (0..number)
                .filter(|_| rng.randint0(10_000) < chance)
                .count() as i32
        };

        if amount == 0 {
            continue;
        }
        let item = player.gear_object(id).expect("a listed gear item");
        let known = item
            .known
            .and_then(|known| player.known_gear_slots[usize::from(known.0)].as_ref());
        let mut name = [0; 80];
        let name_size = name.len();
        object_desc(
            game_data,
            game_state,
            &mut name,
            name_size,
            Some(item),
            known,
            ODESC_BASE,
            Some(player),
        );
        let name = CStr::from_bytes_until_nul(&name).expect("a terminated gear description");
        let prefix = match (number, amount) {
            (1, _) => c"Y",
            (number, amount) if number == amount => c"All of y",
            (_, 1) => c"One of y",
            _ => c"Some of y",
        };
        let verb = if amount > 1 { c"were" } else { c"was" };
        let fate = if damaged { c"damaged" } else { c"destroyed" };
        msgt(
            player,
            messages,
            event_bus,
            MSG_DESTROY as u32,
            Some(c"%sour %s (%c) %s %s!"),
            &[
                Text(prefix.into()),
                Text(name.into()),
                Signed(i64::from(gear_to_label(game_data, player, id))),
                Text(verb.into()),
                Text(fate.into()),
            ],
        );

        if damaged {
            // The pinned loop retries a damaged item before advancing its link.
            next = Some(id);
            continue;
        }
        let mut none_left = false;
        gear_object_for_use(
            game_data,
            game_state,
            command_queue,
            messages,
            event_bus,
            player,
            id,
            amount,
            false,
            &mut none_left,
        );
        destroyed += amount;
    }
    destroyed
}

// BEGIN GENERATED SIGNATURE STUBS

/// Called from project() to affect objects
///
/// Called for projections with the PROJECT_ITEM flag set, which includes
/// beam, ball and breath effects.
///
/// \param origin describes what generated the projection
/// \param centre is the location of the centre of the projection; it may be
/// different than origin_get_loc(origin)
/// \param r is the distance from the centre of the effect
/// \param grid is the coordinates of the grid being handled
/// \param dam is the "damage" from the effect at distance r from the centre
/// \param typ is the projection (PROJ_) type
/// \param protected_obj is an object that should not be affected by the
/// projection, typically the object that created it
/// \return whether the effects were obvious
///
/// Note that this function determines if the player can see anything that
/// happens by taking into account: blindness, line-of-sight, and illumination.
///
/// Effects on objects which are memorized but not in view are also seen.
/// Port of `src/project-obj.c:project_o:509-593`.
pub fn project_o(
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
    log: &mut dyn crate::types::state::Log,
    origin: crate::types::state::OpaqueSource,
    centre: crate::types::misc::Loc,
    r: i32,
    grid: crate::types::misc::Loc,
    dam: i32,
    typ: i32,
    protected_obj: Option<&crate::obj::types::Object>,
) -> bool {
    todo!()
}
// END GENERATED SIGNATURE STUBS
