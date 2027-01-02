#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::cave::square::{square_delete_object, square_isseen, square_object};
use crate::game::cmd::core::cmd_disable_repeat_floor_item;
use crate::game::message::{msg, msgt};
use crate::list::elements::{
    ELEM_ACID, ELEM_COLD, ELEM_ELEC, ELEM_FIRE, ELEM_FORCE, ELEM_ICE, ELEM_SHARD, ELEM_SOUND,
};
use crate::list::message::MSG_DESTROY;
use crate::list::projections::{
    PROJ_ACID, PROJ_COLD, PROJ_ELEC, PROJ_FIRE, PROJ_FORCE, PROJ_ICE, PROJ_KILL_TRAP, PROJ_MANA,
    PROJ_METEOR, PROJ_PLASMA, PROJ_SHARD, PROJ_SOUND,
};
use crate::mon::util::become_aware;
use crate::obj::chest::{is_locked_chest, unlock_chest};
use crate::obj::desc::{object_desc, ODESC_BASE};
use crate::obj::ignore::ignore_item_ok;
use crate::obj::source::EffectSource;
use crate::obj::types::{Object, EL_INFO_HATES, EL_INFO_IGNORE};
use crate::player::types::Player;
use crate::rules::effects::EffectRuntime;
use crate::types::misc::{Loc, MonsterId, ObjectContainer, ObjectRef};
use crate::types::slots;
use crate::types::state::{GameState, VariadicArg};
use std::ffi::CStr;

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

/// What a projection does to one object
/// (`src/project-obj.c:project_object_handler_context_t:174-187`).
#[derive(Default)]
struct ObjectEffect {
    do_kill: bool,
    ignore: bool,
    note_kill: Option<&'static CStr>,
}

/// Destroy an object which hates the element, unless it ignores it.
/// Port of `src/project-obj.c:project_object_elemental:204-215`.
fn project_object_elemental(
    effect: &mut ObjectEffect,
    obj: &Object,
    element: i32,
    singular_verb: &'static CStr,
    plural_verb: &'static CStr,
) {
    let flags = i32::from(obj.el_info[element as usize].flags);
    if flags & EL_INFO_HATES != 0 {
        effect.do_kill = true;
        effect.note_kill = Some(if obj.number == 1 {
            singular_verb
        } else {
            plural_verb
        });
        effect.ignore = flags & EL_INFO_IGNORE != 0;
    }
}

/// The object handler of each projection type which destroys objects.
/// The other types leave objects alone, except KILL_TRAP, which unlocks chests.
/// Ports of `src/project-obj.c:project_object_handler_*:217-330`.
fn object_effect(obj: &Object, typ: i32) -> ObjectEffect {
    let mut effect = ObjectEffect::default();
    let mut elemental = |element, singular, plural| {
        project_object_elemental(&mut effect, obj, element, singular, plural);
    };
    let burns = (c"burns up", c"burn up");
    let shatters = (c"shatters", c"shatter");
    let destroyed = (c"is destroyed", c"are destroyed");
    match typ {
        PROJ_ACID => elemental(ELEM_ACID, c"melts", c"melt"),
        PROJ_ELEC => elemental(ELEM_ELEC, destroyed.0, destroyed.1),
        PROJ_FIRE => elemental(ELEM_FIRE, burns.0, burns.1),
        PROJ_COLD => elemental(ELEM_COLD, shatters.0, shatters.1),
        PROJ_SOUND => elemental(ELEM_SOUND, shatters.0, shatters.1),
        PROJ_SHARD => elemental(ELEM_SHARD, shatters.0, shatters.1),
        PROJ_ICE => elemental(ELEM_ICE, shatters.0, shatters.1),
        PROJ_FORCE => elemental(ELEM_FORCE, shatters.0, shatters.1),
        PROJ_PLASMA => {
            elemental(ELEM_FIRE, burns.0, burns.1);
            elemental(ELEM_ELEC, destroyed.0, destroyed.1);
        }
        PROJ_METEOR => {
            elemental(ELEM_FIRE, burns.0, burns.1);
            elemental(ELEM_COLD, shatters.0, shatters.1);
        }
        PROJ_MANA => {
            effect.do_kill = true;
            effect.note_kill = Some(if obj.number == 1 {
                destroyed.0
            } else {
                destroyed.1
            });
        }
        _ => {}
    }
    effect
}

/// The player's remembered record of a floor object.
fn remembered<'a>(state: &'a GameState, player: &Player, obj: &Object) -> Option<&'a Object> {
    state.chunk(player.cave?)?.object(obj.known?)
}

/// Affect the objects on a grid. Returns whether anything was seen.
/// `protected` is an object the projection leaves alone, typically its source.
/// Rust ownership signature.
/// Port of `src/project-obj.c:project_o:509-593`.
pub fn project_o(
    runtime: &mut EffectRuntime<'_, '_>,
    origin: &EffectSource<'_>,
    centre: Loc,
    r: i32,
    grid: Loc,
    dam: i32,
    typ: i32,
    protected: Option<ObjectRef>,
) -> bool {
    let context = &mut *runtime.context;
    let cave_id = context.state.cave.expect("the active dungeon");
    let mut next = context
        .state
        .chunk(cave_id)
        .and_then(|cave| square_object(cave, grid));
    let mut obvious = false;
    let mut o_name = [0; 80];

    // Scan all objects in the grid
    while let Some(id) = next {
        let cave = context.state.chunk(cave_id).expect("the active dungeon");
        let obj = cave.object(id).expect("a floor object");
        next = obj.next;
        let effect = object_effect(obj, typ);

        // Unlock chests; they are noticed only if locked
        if typ == PROJ_KILL_TRAP && is_locked_chest(Some(obj)) {
            let cave = context
                .state
                .chunk_mut(cave_id)
                .expect("the active dungeon");
            let obj = slots::get_mut(&mut cave.objects, usize::from(id.0)).expect("the chest");
            unlock_chest(Some(obj));
            let (pval, known) = (obj.pval, obj.known);
            let cave = context.state.chunk(cave_id).expect("the active dungeon");
            let obj = cave.object(id).expect("the chest");
            if let Some(known) = known.filter(|_| {
                !ignore_item_ok(
                    context.data,
                    context.state,
                    Some(context.player),
                    Some(obj),
                    remembered(context.state, context.player, obj),
                )
            }) {
                let known_cave = context.player.cave.expect("the player's chunk");
                let known_cave = context
                    .state
                    .chunk_mut(known_cave)
                    .expect("the remembered dungeon");
                let index = usize::from(known.0);
                slots::get_mut(&mut known_cave.objects, index)
                    .expect("the remembered chest")
                    .pval = pval;
                msg(runtime.messages, context.events, Some(c"Click!"), &[]);
                obvious = true;
            }
        }

        let protected_here = protected.is_some_and(|protected| {
            protected.container == ObjectContainer::Chunk && protected.id == id
        });
        if !effect.do_kill || protected_here {
            continue;
        }

        // Effect observed
        let cave = context.state.chunk(cave_id).expect("the active dungeon");
        let obj = cave.object(id).expect("a floor object");
        let known = remembered(context.state, context.player, obj);
        let shown = known.is_some()
            && !ignore_item_ok(
                context.data,
                context.state,
                Some(context.player),
                Some(obj),
                known,
            );
        if shown && square_isseen(cave, grid) {
            obvious = true;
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
        }
        let name = || {
            CStr::from_bytes_until_nul(&o_name)
                .expect("a terminated object name")
                .to_owned()
        };

        // Artifacts, and other objects, get to resist
        if obj.artifact.is_some() || effect.ignore {
            // Observe the resist
            if obvious && shown {
                let verb = if obj.number == 1 { c"is" } else { c"are" };
                msg(
                    runtime.messages,
                    context.events,
                    Some(c"The %s %s unaffected!"),
                    &[
                        VariadicArg::Text(name()),
                        VariadicArg::Text(verb.to_owned()),
                    ],
                );
            }
        } else if obj.mimicking_m_idx != 0 {
            // Reveal mimics
            if obvious {
                let monster = MonsterId(obj.mimicking_m_idx);
                become_aware(
                    runtime.paths,
                    context.data,
                    context.player,
                    context.rng,
                    runtime.messages,
                    context.commands,
                    context.events,
                    context.state,
                    runtime.log,
                    cave_id,
                    monster,
                );
            }
        } else {
            // Describe if needed
            if let Some(note) = effect.note_kill.filter(|_| obvious && shown) {
                msgt(
                    context.player,
                    runtime.messages,
                    context.events,
                    MSG_DESTROY as u32,
                    Some(c"The %s %s!"),
                    &[
                        VariadicArg::Text(name()),
                        VariadicArg::Text(note.to_owned()),
                    ],
                );
            }

            // Prevent command repetition, if necessary.
            if grid == context.player.grid {
                cmd_disable_repeat_floor_item(context.commands, context.state);
            }

            // Delete the object
            square_delete_object(
                context.data,
                context.state,
                context.player,
                context.rng,
                runtime.messages,
                context.events,
                cave_id,
                grid,
                id,
                true,
                true,
            );
        }
    }

    // Return "Anything seen?"
    obvious
}
