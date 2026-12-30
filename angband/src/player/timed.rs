#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use std::ffi::CStr;

use crate::base::bitflag::{flag_has, flag_union};
use crate::base::util::my_strcpy;
use crate::cave::cave_monster;
use crate::data::player_timed::{
    TimedTable, TMD_FAIL_FLAG_OBJECT, TMD_FAIL_FLAG_PLAYER, TMD_FAIL_FLAG_RESIST,
    TMD_FAIL_FLAG_TIMED_EFFECT, TMD_FAIL_FLAG_VULN, TMD_FLAG_COMPLETE_REST, TMD_FLAG_NONSTACKING,
};
use crate::game::message::{msg, msgt};
use crate::list::effects::{
    EF_CLEAR_VALUE, EF_SCRAMBLE_STATS, EF_SET_VALUE, EF_TIMED_INC_NO_RES, EF_UNSCRAMBLE_STATS,
};
use crate::list::message::MSG_RECOVER;
use crate::list::object_flags::OF_NONE;
use crate::list::player_timed::TMD_MAX;
use crate::mon::util::update_smart_learn;
use crate::obj::desc::{object_desc, object_kind_name};
use crate::obj::gear::{equipped_item_by_slot_name, slot_object};
use crate::obj::knowledge::{equip_learn_element, equip_learn_flag};
use crate::obj::source::EffectSource;
use crate::obj::util::format_custom_message;
use crate::player::calcs::{handle_stuff, PlayerDisplay};
use crate::player::player_flags;
use crate::player::types::{ChunkId, Player, PlayerState};
use crate::player::types::{TimedGrade, TimedGradeId};
use crate::player::util::{
    disturb, player_fix_scramble, player_is_immune, player_of_has, player_scramble_stats,
};
use crate::rules::handler_general::{
    effect_calculate_value, effect_handler_clear_value, effect_handler_set_value,
};
use crate::types::misc::{EffectId, MonsterId};
use crate::types::misc::{OF_SIZE, PF_SIZE};
use crate::types::slots;
use crate::types::state::{CommandQueue, EventBus, GameData, GameState, Messages, Rng};

/// The mutable game and player inputs used by timed effects.
pub struct PlayerTimedContext<'a> {
    pub data: &'a mut GameData,
    pub state: &'a mut GameState,
    pub player: &'a mut Player,
    pub rng: &'a mut Rng,
    pub commands: &'a mut CommandQueue,
    pub events: &'a mut EventBus,
}

/// Operations outside the timed-effect module that execute during a transition.
pub trait PlayerTimedHooks {
    /// Dispatch an onset or expiry chain from the player timed-effect table.
    /// The player's timer still holds its prior value during the call.
    fn run_effect(
        &mut self,
        context: &mut PlayerTimedContext<'_>,
        effect: EffectId,
        source: EffectSource<'static>,
    );

    /// Process pending player updates after the new duration and flags are set.
    fn handle_stuff(&mut self, context: &mut PlayerTimedContext<'_>);

    /// Expose the object property tested by a live resistance check.
    fn learn_flag(&mut self, context: &mut PlayerTimedContext<'_>, flag: i32);

    /// Expose the elemental property tested by a live resistance check.
    fn learn_element(&mut self, context: &mut PlayerTimedContext<'_>, element: i32);

    /// Let the acting monster learn about the tested object flag.
    fn smart_learn_flag(
        &mut self,
        context: &mut PlayerTimedContext<'_>,
        chunk: ChunkId,
        monster: MonsterId,
        flag: i32,
    );
}

/// Bind timed transitions to equipment learning, monster learning, and player upkeep.
/// Use the built-in handlers for the pinned table or supply an effect interpreter.
pub struct LivePlayerTimedHooks<'a, F> {
    display: PlayerDisplay<'a>,
    dispatch_effect: Option<F>,
}

impl<'a, F> LivePlayerTimedHooks<'a, F>
where
    F: FnMut(&mut PlayerTimedContext<'_>, EffectId, EffectSource<'static>),
{
    pub fn new(display: PlayerDisplay<'a>, dispatch_effect: F) -> Self {
        Self {
            display,
            dispatch_effect: Some(dispatch_effect),
        }
    }
}

type TimedEffectDispatch = fn(&mut PlayerTimedContext<'_>, EffectId, EffectSource<'static>);

impl<'a> LivePlayerTimedHooks<'a, TimedEffectDispatch> {
    /// Execute the onset and expiry effects used by the pinned player timed table.
    pub fn for_timed_table(display: PlayerDisplay<'a>) -> Self {
        Self {
            display,
            dispatch_effect: None,
        }
    }
}

// Lend the timed transition's log to routines that take an explicit log
// argument. They must use that argument while the log is out of the state.
pub(super) fn with_game_messages(
    context: &mut PlayerTimedContext<'_>,
    operation: impl FnOnce(&mut PlayerTimedContext<'_>, &mut Messages),
) {
    let mut messages = std::mem::take(&mut context.state.messages);
    operation(context, &mut messages);
    context.state.messages = messages;
}

impl<F> PlayerTimedHooks for LivePlayerTimedHooks<'_, F>
where
    F: FnMut(&mut PlayerTimedContext<'_>, EffectId, EffectSource<'static>),
{
    fn run_effect(
        &mut self,
        context: &mut PlayerTimedContext<'_>,
        effect: EffectId,
        source: EffectSource<'static>,
    ) {
        if let Some(dispatch_effect) = self.dispatch_effect.as_mut() {
            dispatch_effect(context, effect, source);
        } else {
            run_timed_table_effects(context, self, effect, source);
        }
    }

    fn handle_stuff(&mut self, context: &mut PlayerTimedContext<'_>) {
        with_game_messages(context, |context, messages| {
            handle_stuff(
                context.data,
                context.state,
                context.rng,
                messages,
                context.commands,
                context.events,
                &self.display,
                context.player,
            );
        });
    }

    fn learn_flag(&mut self, context: &mut PlayerTimedContext<'_>, flag: i32) {
        with_game_messages(context, |context, messages| {
            equip_learn_flag(
                context.data,
                context.state,
                messages,
                context.events,
                context.player,
                flag,
            );
        });
    }

    fn learn_element(&mut self, context: &mut PlayerTimedContext<'_>, element: i32) {
        with_game_messages(context, |context, messages| {
            equip_learn_element(
                context.data,
                context.state,
                messages,
                context.events,
                context.player,
                element,
            );
        });
    }

    fn smart_learn_flag(
        &mut self,
        context: &mut PlayerTimedContext<'_>,
        chunk: ChunkId,
        monster: MonsterId,
        flag: i32,
    ) {
        with_game_messages(context, |context, messages| {
            update_smart_learn(
                context.data,
                context.state,
                context.rng,
                messages,
                context.events,
                context.player,
                chunk,
                monster,
                flag,
                0,
                -1,
            );
        });
    }
}

/// Dispatch the effects used by the pinned timer table with `aware` true.
/// `src/effects.c:effect_do:382-507` and
/// `src/effect-handler-general.c:effect_handler_TIMED_INC_NO_RES:647-662`,
/// `effect_handler_SCRAMBLE_STATS:3647-3651` and
/// `effect_handler_UNSCRAMBLE_STATS:3659-3663`.
fn run_timed_table_effects(
    context: &mut PlayerTimedContext<'_>,
    hooks: &mut dyn PlayerTimedHooks,
    first: EffectId,
    source: EffectSource<'static>,
) {
    let mut identified = false;
    execute_timed_effects(
        context,
        hooks,
        first,
        source,
        &mut identified,
        // A timed hook has no effect menu. The C input wrapper selects at random in this case.
        |_, _, _| -2,
    )
    .expect("a valid timed effect chain");
}

fn execute_timed_effects(
    context: &mut PlayerTimedContext<'_>,
    hooks: &mut dyn PlayerTimedHooks,
    first: EffectId,
    source: EffectSource<'static>,
    identified: &mut bool,
    select: impl FnMut(&crate::rules::effects::EffectStore, Option<EffectId>, i32) -> i32,
) -> Option<bool> {
    use crate::list::effects::{EF_RANDOM, EF_SELECT};
    use crate::rules::effects::{execute_effect_sequence, EffectChainSource};

    let player_source = matches!(source, EffectSource::Player);
    execute_effect_sequence(
        context,
        EffectChainSource::Loaded(|data| &data.timed_effects.effects),
        Some(first),
        player_source,
        identified,
        select,
        |context, effect, value, identified| {
            match i32::from(effect.index) {
                EF_SET_VALUE => {
                    effect_handler_set_value(context.rng, context.state, value);
                }
                EF_CLEAR_VALUE => {
                    effect_handler_clear_value(context.state);
                }
                EF_TIMED_INC_NO_RES => {
                    let amount =
                        effect_calculate_value(context.rng, context.state, value, 0, false);
                    let index = effect.subtype;
                    let increase =
                        if context.player.timed[timed_index(index)] == 0 || effect.other == 0 {
                            amount.max(0)
                        } else {
                            effect.other
                        };
                    player_inc_timed(context, hooks, index, increase, true, !player_source, false);
                    *identified = true;
                }
                EF_SCRAMBLE_STATS => player_scramble_stats(context.rng, Some(context.player)),
                EF_UNSCRAMBLE_STATS => player_fix_scramble(Some(context.player)),
                EF_RANDOM | EF_SELECT => (),
                index => panic!("effect {index} requires an effect interpreter"),
            }
            true
        },
    )
}

/// Port of `src/player-timed.c:timed_name_to_idx:69-78`.
pub fn timed_name_to_idx(name: Option<&std::ffi::CStr>) -> i32 {
    use crate::list::player_timed::TMD_COUNT;

    const NAMES: [&str; TMD_COUNT] = {
        let mut names = [""; TMD_COUNT];
        let mut index = 0;
        macro_rules! add_name {
            ($name:ident, $($metadata:tt)*) => {
                names[index] = stringify!($name);
                index += 1;
            };
        }
        crate::list_player_timed_entries!(add_name);
        assert!(index == TMD_COUNT);
        names
    };
    let Some(name) = name else {
        return -1;
    };
    NAMES
        .iter()
        .position(|candidate| name.to_bytes().eq_ignore_ascii_case(candidate.as_bytes()))
        .map_or(-1, |index| index as i32)
}

/// Return true if the player timed effect matches the given string
/// Port of `src/player-timed.c:player_timed_grade_eq:736-747`.
pub fn player_timed_grade_eq(
    table: &crate::data::player_timed::TimedTable,
    p: &crate::player::types::Player,
    idx: i32,
    r#match: Option<&std::ffi::CStr>,
) -> bool {
    let duration = i32::from(p.timed[idx as usize]);
    if duration == 0 {
        return false;
    }
    let mut grade = table.records[idx as usize]
        .grade
        .expect("active timed effect grade");
    while duration > table.grades[grade.0].max {
        grade = table.grades[grade.0]
            .next
            .expect("timed duration exceeds grade maximum");
    }
    table.grades[grade.0]
        .name
        .as_deref()
        .is_some_and(|name| Some(name) == r#match)
}

fn timed_index(idx: i32) -> usize {
    assert!((0..TMD_MAX).contains(&idx));
    idx as usize
}

fn grade_at(table: &TimedTable, grade: TimedGradeId, duration: i32) -> &TimedGrade {
    let mut current = &table.grades[grade.0];
    while duration > current.max {
        let Some(next) = current.next else {
            break;
        };
        current = &table.grades[next.0];
    }
    current
}

/// Check intrinsic and equipment flags without the temporary effect bonuses.
/// Port of `src/player-timed.c:player_of_has_not_timed:749-765`.
fn player_of_has_not_timed(data: &GameData, player: &Player, flag: i32) -> bool {
    let mut flags = [0; OF_SIZE];
    player_flags(data, player, &mut flags);
    for slot in 0..i32::from(player.body.count) {
        if let Some(object) =
            slot_object(&data.bodies.slots, player, slot).and_then(|id| player.gear_object(id))
        {
            flag_union(&mut flags, &object.flags, OF_SIZE);
        }
    }
    flag_has(&flags, OF_SIZE, flag)
}

fn timed_message(context: &mut PlayerTimedContext<'_>, message: &CStr, kind: i32) {
    let player = &*context.player;
    let weapon = equipped_item_by_slot_name(&context.data.bodies.slots, player, c"weapon")
        .and_then(|id| player.gear_object(id));
    let known = weapon
        .and_then(|object| object.known)
        .and_then(|id| slots::get(&player.known_gear_slots, usize::from(id.0)));

    let mut name = [0; 1024];
    let weapon_kind = weapon
        .and_then(|object| object.kind)
        .and_then(|id| context.data.object_kinds.records.get(id.0 as usize));
    object_kind_name(context.data, &mut name, 1024, weapon_kind, true);
    let name = CStr::from_bytes_until_nul(&name).expect("object kind name");

    let text = format_custom_message(
        weapon,
        Some(message),
        Some(player),
        &mut |buf, object, mode, player| {
            object_desc(
                context.data,
                context.state,
                buf,
                buf.len(),
                object,
                known,
                mode,
                player,
            )
        },
        &mut |buf, _| {
            my_strcpy(buf, name, buf.len());
        },
    );
    if let Some(text) = text {
        msgt(
            player,
            &mut context.state.messages,
            context.events,
            kind as u32,
            Some(c"%s"),
            &[crate::types::state::VariadicArg::Text(text)],
        );
    }
}

/// Set a duration and return whether the player was notified.
/// Port of `src/player-timed.c:player_set_timed:789-913`.
pub fn player_set_timed(
    context: &mut PlayerTimedContext<'_>,
    hooks: &mut dyn PlayerTimedHooks,
    idx: i32,
    v: i32,
    mut notify: bool,
    can_disturb: bool,
) -> bool {
    const PR_STATUS: u32 = 0x0000_2000;

    let index = timed_index(idx);
    let player = &*context.player;
    let current = i32::from(player.timed[index]);
    let table = &context.data.timed_effects;
    let effect = &table.records[index];
    let v = v.max(effect.lower_bound);
    if current == v {
        return false;
    }

    let first = effect.grade.expect("timed-effect grades");
    let new_grade = grade_at(table, first, v);
    let v = v.min(new_grade.max);
    if current == v {
        return false;
    }
    let old_grade = grade_at(table, first, current);

    let known_immune = effect.temp_resist != -1
        && player
            .obj_k
            .as_ref()
            .is_some_and(|known| known.el_info[effect.temp_resist as usize].res_level != 0)
        && player_is_immune(Some(player), effect.temp_resist);
    let known_flag = effect.oflag_syn
        && effect.oflag_dup != OF_NONE
        && player
            .obj_k
            .as_ref()
            .is_some_and(|known| flag_has(&known.flags, OF_SIZE, effect.oflag_dup))
        && player_of_has_not_timed(context.data, player, effect.oflag_dup);
    if known_immune || known_flag {
        notify = false;
    }

    let (message, kind) = if new_grade.grade > old_grade.grade {
        notify = true;
        (new_grade.up_msg.as_ref(), effect.msgt)
    } else if new_grade.grade < old_grade.grade && new_grade.down_msg.is_some() {
        notify = true;
        (new_grade.down_msg.as_ref(), effect.msgt)
    } else if notify && v == 0 {
        (effect.on_end.as_ref(), MSG_RECOVER)
    } else if notify && current > v {
        (effect.on_decrease.as_ref(), effect.msgt)
    } else if notify && current < v {
        (effect.on_increase.as_ref(), effect.msgt)
    } else {
        (None, effect.msgt)
    };
    let message = message.cloned();
    let chain = if v > 0 && current == 0 {
        effect.on_begin_effect
    } else if v == 0 {
        effect.on_end_effect
    } else {
        None
    };
    let update = effect.flag_update;
    let redraw = effect.flag_redraw;

    if let Some(message) = message {
        timed_message(context, &message, kind);
    }
    if let Some(chain) = chain {
        let origin = if can_disturb {
            EffectSource::None
        } else {
            EffectSource::Player
        };
        hooks.run_effect(context, chain, origin);
    }
    context.player.timed[index] = v as i16;

    if notify {
        if can_disturb {
            disturb(
                context.commands,
                context.events,
                context.state,
                Some(context.player),
            );
        }
        context.player.upkeep.update |= update;
        context.player.upkeep.redraw |= PR_STATUS | redraw;
        hooks.handle_stuff(context);
    }
    notify
}

fn timed_failure_prevents(player: &Player, state: &PlayerState, code: i32, property: i32) -> bool {
    match code {
        TMD_FAIL_FLAG_OBJECT => flag_has(&state.flags, OF_SIZE, property),
        TMD_FAIL_FLAG_RESIST | TMD_FAIL_FLAG_VULN => {
            assert!((0..crate::list::elements::ELEM_MAX).contains(&property));
            let level = state.el_info[property as usize].res_level;
            if code == TMD_FAIL_FLAG_RESIST {
                level > 0
            } else {
                level < 0
            }
        }
        TMD_FAIL_FLAG_PLAYER => flag_has(&state.pflags, PF_SIZE, property),
        TMD_FAIL_FLAG_TIMED_EFFECT => player.timed[timed_index(property)] != 0,
        _ => panic!("unknown timed-effect failure code {code}"),
    }
}

/// Check whether a timed effect can increase using the player's known protections.
pub fn player_inc_check_lore(table: &TimedTable, player: &Player, idx: i32) -> bool {
    let mut failure = table.records[timed_index(idx)].fail;
    while let Some(id) = failure {
        let entry = &table.failures[id.0];
        if timed_failure_prevents(player, &player.known_state, entry.code, entry.idx) {
            return false;
        }
        failure = entry.next;
    }
    true
}

/// Check the failure rules, with learning enabled only for live checks.
/// Port of `src/player-timed.c:player_inc_check:925-1031`.
pub fn player_inc_check(
    context: &mut PlayerTimedContext<'_>,
    hooks: &mut dyn PlayerTimedHooks,
    idx: i32,
    lore: bool,
) -> bool {
    if lore {
        return player_inc_check_lore(&context.data.timed_effects, context.player, idx);
    }
    let index = timed_index(idx);
    let mut failure = context.data.timed_effects.records[index].fail;
    while let Some(id) = failure {
        let entry = &context.data.timed_effects.failures[id.0];
        let (code, property) = (entry.code, entry.idx);
        failure = entry.next;
        let prevented = match code {
            TMD_FAIL_FLAG_OBJECT => {
                let actor = context.state.cave.and_then(|id| {
                    let chunk = context.state.chunk(id)?;
                    let index = i16::try_from(chunk.mon_current).ok()?;
                    cave_monster(chunk, i32::from(index))?.race?;
                    Some((id, MonsterId(index)))
                });
                hooks.learn_flag(context, property);
                if let Some((chunk, actor)) = actor {
                    hooks.smart_learn_flag(context, chunk, actor, property);
                }
                let resisted = player_of_has(Some(context.player), property);
                if resisted && actor.is_some() {
                    msg(
                        &mut context.state.messages,
                        context.events,
                        Some(c"You resist the effect!"),
                        &[],
                    );
                }
                resisted
            }
            TMD_FAIL_FLAG_RESIST | TMD_FAIL_FLAG_VULN => {
                assert!((0..crate::list::elements::ELEM_MAX).contains(&property));
                hooks.learn_element(context, property);
                timed_failure_prevents(context.player, &context.player.state, code, property)
            }
            _ => timed_failure_prevents(context.player, &context.player.state, code, property),
        };
        if prevented {
            return false;
        }
    }
    true
}

/// Increase a duration after optional resistance and nonstacking checks.
/// Port of `src/player-timed.c:player_inc_timed:1052-1075`.
pub fn player_inc_timed(
    context: &mut PlayerTimedContext<'_>,
    hooks: &mut dyn PlayerTimedHooks,
    idx: i32,
    v: i32,
    notify: bool,
    can_disturb: bool,
    check: bool,
) -> bool {
    let index = timed_index(idx);
    if check && !player_inc_check(context, hooks, idx, false) {
        return false;
    }
    let current = i32::from(context.player.timed[index]);
    if context.data.timed_effects.records[index].flags & TMD_FLAG_NONSTACKING != 0 && current > 0 {
        return false;
    }
    player_set_timed(
        context,
        hooks,
        idx,
        current.saturating_add(v),
        notify,
        can_disturb,
    )
}

/// Decrease a duration and force notification when it reaches zero.
/// Port of `src/player-timed.c:player_dec_timed:1095-1108`.
pub fn player_dec_timed(
    context: &mut PlayerTimedContext<'_>,
    hooks: &mut dyn PlayerTimedHooks,
    idx: i32,
    v: i32,
    notify: bool,
    can_disturb: bool,
) -> bool {
    let remaining = i32::from(context.player.timed[timed_index(idx)]).saturating_sub(v);
    player_set_timed(
        context,
        hooks,
        idx,
        remaining,
        notify || remaining <= 0,
        can_disturb,
    )
}

/// Clear a duration using the usual grade and notification rules.
/// Port of `src/player-timed.c:player_clear_timed:1125-1132`.
pub fn player_clear_timed(
    context: &mut PlayerTimedContext<'_>,
    hooks: &mut dyn PlayerTimedHooks,
    idx: i32,
    notify: bool,
    can_disturb: bool,
) -> bool {
    player_set_timed(context, hooks, idx, 0, notify, can_disturb)
}

/// Check whether an active effect keeps complete rest from ending.
/// Port of `src/player-timed.c:player_timed_continues_rest:1142-1153`.
pub fn player_timed_continues_rest(game_data: &GameData, p: Option<&Player>) -> bool {
    p.is_some_and(|player| {
        player
            .timed
            .iter()
            .zip(&game_data.timed_effects.records)
            .any(|(&duration, effect)| duration != 0 && effect.flags & TMD_FLAG_COMPLETE_REST != 0)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::base::bitflag::{flag_off, flag_on};
    use crate::base::rand::rand_state_init;
    use crate::cave::cave_new;
    use crate::game::message::{message_str, message_type, messages_init};
    use crate::list::elements::ELEM_FIRE;
    use crate::list::message::{MSG_GENERIC, MSG_SPEED};
    use crate::list::mon_race_flags::RF_SMART;
    use crate::list::object_flags::OF_FREE_ACT;
    use crate::list::options::OPT_BIRTH_AI_LEARN;
    use crate::list::player_timed::{TMD_BLIND, TMD_FAST, TMD_PARALYZED, TMD_STUN};
    use crate::list::stats::STAT_CON;
    use crate::list::tvals::{TV_MAX, TV_SWORD};
    use crate::mon::types::{Monster, MonsterRace, RF_SIZE};
    use crate::obj::knowledge::init_rune;
    use crate::obj::types::{
        ObjProperty, Object, ObjectKind, OBJ_PROPERTY_FLAG, OFID_WIELD, OFT_PROT,
    };
    use crate::player::types::{
        EquipSlot, EquipSlotId, PlayerBody, TimedEffectData, TimedFailure, TimedFailureId,
    };
    use crate::types::misc::{MonsterRaceId, ObjectId, ObjectKindId};
    use crate::types::projection::Projection;

    #[derive(Debug, PartialEq, Eq)]
    enum Observation {
        Effect(EffectId, bool, i16),
        Update(i16, u32, u32, i32),
        Flag(i32),
        Element(i32),
        Smart(ChunkId, MonsterId, i32),
    }

    #[derive(Default)]
    struct RecordingHooks(Vec<Observation>);

    impl PlayerTimedHooks for RecordingHooks {
        fn run_effect(
            &mut self,
            context: &mut PlayerTimedContext<'_>,
            effect: EffectId,
            source: EffectSource<'static>,
        ) {
            let expected = if effect == EffectId(0) {
                c"lower"
            } else {
                c"done"
            };
            assert_eq!(message_str(&context.state.messages, 0), expected);
            self.0.push(Observation::Effect(
                effect,
                matches!(source, EffectSource::Player),
                context.player.timed[TMD_STUN as usize],
            ));
        }

        fn handle_stuff(&mut self, context: &mut PlayerTimedContext<'_>) {
            self.0.push(Observation::Update(
                context.player.timed[TMD_STUN as usize],
                context.player.upkeep.update,
                context.player.upkeep.redraw,
                context.player.upkeep.resting,
            ));
        }

        fn learn_flag(&mut self, _: &mut PlayerTimedContext<'_>, flag: i32) {
            self.0.push(Observation::Flag(flag));
        }

        fn learn_element(&mut self, _: &mut PlayerTimedContext<'_>, element: i32) {
            self.0.push(Observation::Element(element));
        }

        fn smart_learn_flag(
            &mut self,
            _: &mut PlayerTimedContext<'_>,
            chunk: ChunkId,
            monster: MonsterId,
            flag: i32,
        ) {
            self.0.push(Observation::Smart(chunk, monster, flag));
        }
    }

    #[derive(Default)]
    struct Fixture {
        data: GameData,
        state: GameState,
        player: Player,
        rng: Rng,
        commands: CommandQueue,
        events: EventBus,
    }

    impl Fixture {
        fn new() -> Self {
            let mut fixture = Self::default();
            fixture.player.timed = vec![0; TMD_MAX as usize];
            fixture.data.timed_effects.records = vec![TimedEffectData::default(); TMD_MAX as usize];
            fixture.data.timed_effects.grades = vec![
                TimedGrade {
                    next: Some(TimedGradeId(1)),
                    ..TimedGrade::default()
                },
                TimedGrade {
                    grade: 1,
                    max: 5,
                    name: Some(c"lower".to_owned()),
                    up_msg: Some(c"lower".to_owned()),
                    next: Some(TimedGradeId(2)),
                    ..TimedGrade::default()
                },
                TimedGrade {
                    grade: 2,
                    max: 12,
                    name: Some(c"upper".to_owned()),
                    up_msg: Some(c"upper".to_owned()),
                    ..TimedGrade::default()
                },
            ];
            fixture.data.timed_effects.records[TMD_STUN as usize] = TimedEffectData {
                grade: Some(TimedGradeId(0)),
                on_begin_effect: Some(EffectId(0)),
                on_end_effect: Some(EffectId(1)),
                on_end: Some(c"done".to_owned()),
                on_increase: Some(c"add".to_owned()),
                on_decrease: Some(c"less".to_owned()),
                flags: TMD_FLAG_COMPLETE_REST,
                flag_redraw: 0x0001_0000,
                flag_update: 2,
                msgt: MSG_GENERIC,
                temp_resist: -1,
                ..TimedEffectData::default()
            };
            messages_init(&mut fixture.state.messages);
            fixture
        }

        fn context(&mut self) -> PlayerTimedContext<'_> {
            PlayerTimedContext {
                data: &mut self.data,
                state: &mut self.state,
                player: &mut self.player,
                rng: &mut self.rng,
                commands: &mut self.commands,
                events: &mut self.events,
            }
        }
    }

    #[test]
    fn timed_effect_chain_holds_and_clears_the_shared_value() {
        use crate::base::dice::{dice_new, dice_parse_string};
        use crate::obj::types::Effect;

        let mut fixture = Fixture::new();
        fixture.data.timed_effects.records[TMD_STUN as usize].on_begin_effect = None;
        let store = &mut fixture.data.timed_effects.effects;
        let mut next = None;
        for (index, expression) in [
            (EF_SET_VALUE, Some(c"5")),
            (EF_TIMED_INC_NO_RES, Some(c"2")),
            (EF_CLEAR_VALUE, None),
            (EF_TIMED_INC_NO_RES, Some(c"3")),
        ]
        .into_iter()
        .rev()
        {
            let dice = expression.map(|expression| {
                let mut dice = dice_new();
                assert!(dice_parse_string(Some(&mut dice), Some(expression)));
                store.insert_dice(dice)
            });
            next = store.insert_effect(Effect {
                index: index as u16,
                subtype: TMD_STUN,
                next,
                dice,
                ..Effect::default()
            });
        }
        run_timed_table_effects(
            &mut fixture.context(),
            &mut RecordingHooks::default(),
            next.unwrap(),
            EffectSource::None,
        );
        assert_eq!(fixture.player.timed[TMD_STUN as usize], 8);
        assert_eq!(fixture.state.effect_value_override, 0);
    }

    #[test]
    fn live_timed_effect_choices_match_pinned_c() {
        use crate::base::dice::{dice_new, dice_parse_string};
        use crate::list::effects::{EF_RANDOM, EF_SELECT};
        use crate::obj::types::Effect;

        let ordinary = [
            (EF_SET_VALUE, Some(c"5")),
            (EF_TIMED_INC_NO_RES, Some(c"2")),
            (EF_CLEAR_VALUE, None),
            (EF_TIMED_INC_NO_RES, Some(c"3")),
        ];
        let random = [
            (EF_RANDOM, Some(c"2")),
            (EF_TIMED_INC_NO_RES, Some(c"1+d3")),
            (EF_TIMED_INC_NO_RES, Some(c"4")),
            (EF_TIMED_INC_NO_RES, Some(c"2")),
        ];
        let mut select = random;
        select[0].0 = EF_SELECT;
        let zero = [
            (EF_TIMED_INC_NO_RES, Some(c"2")),
            (EF_RANDOM, None),
            (EF_TIMED_INC_NO_RES, Some(c"4")),
        ];
        let short = [(EF_RANDOM, Some(c"3")), (EF_TIMED_INC_NO_RES, Some(c"4"))];
        let inherited = [
            (EF_RANDOM, Some(c"1+d2")),
            (EF_TIMED_INC_NO_RES, None),
            (EF_TIMED_INC_NO_RES, None),
            (EF_TIMED_INC_NO_RES, None),
        ];
        let cancel_after = [
            (EF_TIMED_INC_NO_RES, Some(c"3")),
            (EF_SELECT, Some(c"2")),
            (EF_TIMED_INC_NO_RES, Some(c"1")),
            (EF_TIMED_INC_NO_RES, Some(c"2")),
        ];
        let nested = [
            (EF_RANDOM, Some(c"2")),
            (EF_RANDOM, Some(c"2")),
            (EF_TIMED_INC_NO_RES, Some(c"4")),
            (EF_TIMED_INC_NO_RES, Some(c"2")),
        ];
        let cases: &[&[(i32, Option<&CStr>)]] = &[
            &ordinary,
            &random,
            &select,
            &select,
            &select,
            &select,
            &zero,
            &short,
            &inherited,
            &select,
            &cancel_after,
            &nested,
        ];
        let mut rows =
            include_str!("../../../parity/tests/fixtures/timed-effect-sequencing.tsv").lines();
        assert_eq!(
            rows.next(),
            Some("mode\tseed\tcompleted\tidentified\tstun\tprompts\tnext_rng")
        );
        for (mode, &steps) in cases.iter().enumerate() {
            for seed in [1, 2, 17, 47, 123, 837] {
                let mut fixture = Fixture::new();
                let data = &mut fixture.data.timed_effects;
                data.records[TMD_STUN as usize].on_begin_effect = None;
                data.records[TMD_STUN as usize].on_end_effect = None;
                let mut next = None;
                for &(index, expression) in steps.iter().rev() {
                    let dice = expression.map(|expression| {
                        let mut dice = dice_new();
                        assert!(dice_parse_string(Some(&mut dice), Some(expression)));
                        data.effects.insert_dice(dice)
                    });
                    next = data.effects.insert_effect(Effect {
                        index: index as u16,
                        subtype: TMD_STUN,
                        next,
                        dice,
                        ..Effect::default()
                    });
                }
                fixture.rng.rand_quick = true;
                fixture.rng.rand_value = seed;
                let source = if mode == 9 {
                    EffectSource::None
                } else {
                    EffectSource::Player
                };
                let first = next.unwrap();
                let mut identified = false;
                let mut prompts = 0;
                let completed = execute_timed_effects(
                    &mut fixture.context(),
                    &mut RecordingHooks::default(),
                    first,
                    source,
                    &mut identified,
                    |store, first, count| {
                        assert!(first.and_then(|id| store.effect(id)).is_some());
                        assert_eq!(count, 2);
                        if matches!(mode, 3..=5 | 9 | 10) {
                            prompts += 1;
                            match mode {
                                3 => 0,
                                5 => -2,
                                _ => -1,
                            }
                        } else {
                            -2
                        }
                    },
                )
                .unwrap();
                let stun = fixture.player.timed[TMD_STUN as usize];
                let next_draw = fixture.rng.randint0(100_000);
                let row = format!(
                    "{mode}\t{seed}\t{}\t{}\t{stun}\t{prompts}\t{next_draw}",
                    u8::from(completed),
                    u8::from(identified),
                );
                assert_eq!(Some(row.as_str()), rows.next());

                if mode == 2 {
                    fixture.player.timed[TMD_STUN as usize] = 0;
                    fixture.rng.rand_value = seed;
                    run_timed_table_effects(
                        &mut fixture.context(),
                        &mut RecordingHooks::default(),
                        first,
                        EffectSource::Player,
                    );
                    assert_eq!(fixture.player.timed[TMD_STUN as usize], stun);
                    assert_eq!(fixture.rng.randint0(100_000), next_draw);
                }
            }
        }
        assert_eq!(rows.next(), None);
    }

    #[test]
    fn live_timed_hooks_preserve_equipment_and_monster_learning_order() {
        let mut fixture = Fixture::new();
        let context = &mut fixture.context();
        context.data.constants.level_monster_max = 2;
        let chunk = cave_new(context.data, context.state, 3, 3).unwrap();
        context.state.cave = Some(chunk);
        let arena = context.state.chunk_mut(chunk).unwrap();
        arena.mon_current = 1;
        arena.monsters[1] = Some(Monster {
            race: Some(MonsterRaceId(0)),
            ..Monster::default()
        });
        let mut observer = MonsterRace::default();
        flag_on(&mut observer.flags, RF_SIZE, RF_SMART);
        context.data.monsters.records.push(observer);
        context.player.opts.opt[OPT_BIRTH_AI_LEARN as usize] = true;
        rand_state_init(context.rng, 1);
        context.rng.rand_quick = false;

        context.data.object_kinds.records.push(ObjectKind {
            tval: TV_SWORD,
            aware: true,
            name: Some(c"sword".to_owned()),
            ..ObjectKind::default()
        });
        context.data.object_properties.records.push(ObjProperty {
            next: None,
            r#type: OBJ_PROPERTY_FLAG as i32,
            subtype: OFT_PROT as i32,
            id_type: OFID_WIELD as i32,
            index: OF_FREE_ACT,
            power: 0,
            mult: 0,
            type_mult: [0; TV_MAX as usize],
            name: Some(c"free action".to_owned()),
            adjective: None,
            neg_adj: None,
            msg: Some(c"Observed {name}.".to_owned()),
            desc: None,
        });
        context
            .data
            .projections
            .resize_with(ELEM_FIRE as usize + 1, Projection::default);
        context.data.projections[ELEM_FIRE as usize].name = Some(c"fire".to_owned());
        context.state.runes = init_rune(context.data);
        let mut sword = Object {
            kind: Some(ObjectKindId(0)),
            known: Some(ObjectId(0)),
            tval: TV_SWORD as u8,
            number: 1,
            to_h: 1,
            ..Object::default()
        };
        flag_on(&mut sword.flags, OF_SIZE, OF_FREE_ACT);
        sword.el_info[ELEM_FIRE as usize].res_level = 1;
        context.player.gear_slots = vec![None, Some(sword)];
        context.player.known_gear_slots = vec![Some(Object {
            kind: Some(ObjectKindId(0)),
            tval: TV_SWORD as u8,
            number: 1,
            ..Object::default()
        })];
        context.data.bodies.slots.push(EquipSlot {
            obj: Some(ObjectId(1)),
            ..EquipSlot::default()
        });
        context.player.body = PlayerBody {
            count: 1,
            slots: Some(EquipSlotId(0)),
            ..PlayerBody::default()
        };
        context.player.obj_k = Some(Box::default());
        flag_on(&mut context.player.state.flags, OF_SIZE, OF_FREE_ACT);
        context.player.state.el_info[ELEM_FIRE as usize].res_level = 1;
        context.data.timed_effects.records[TMD_PARALYZED as usize].fail = Some(TimedFailureId(0));
        context.data.timed_effects.records[TMD_BLIND as usize].fail = Some(TimedFailureId(1));
        context.data.timed_effects.failures = vec![
            TimedFailure {
                code: TMD_FAIL_FLAG_OBJECT,
                idx: OF_FREE_ACT,
                next: None,
            },
            TimedFailure {
                code: TMD_FAIL_FLAG_RESIST,
                idx: ELEM_FIRE,
                next: None,
            },
        ];
        let mut hooks = LivePlayerTimedHooks::new(
            PlayerDisplay {
                character_generated: false,
                map_is_visible: &|| false,
            },
            |_, _, _| panic!("a resisted timer cannot dispatch an effect"),
        );
        msg(
            &mut context.state.messages,
            context.events,
            Some(c"Earlier message."),
            &[],
        );

        // The initialized C probe binds free action, paralysis, and smart learning.
        assert!(!player_inc_timed(
            context,
            &mut hooks,
            TMD_PARALYZED,
            10,
            true,
            true,
            true
        ));
        let messages = &context.state.messages;
        assert_eq!(context.player.timed[TMD_PARALYZED as usize], 0);
        assert!(flag_has(
            &context.player.obj_k.as_ref().unwrap().flags,
            OF_SIZE,
            OF_FREE_ACT
        ));
        let observer = cave_monster(context.state.chunk(chunk).unwrap(), 1).unwrap();
        assert!(flag_has(&observer.known_pstate.flags, OF_SIZE, OF_FREE_ACT));
        assert_eq!(context.rng.state_i, 31);
        assert_eq!(message_str(messages, 0), c"You resist the effect!");
        assert_eq!(
            message_str(messages, 1),
            c"You have learned the rune of free action."
        );
        assert_eq!(message_str(messages, 2), c"Observed sword.");
        assert_eq!(message_str(messages, 3), c"Earlier message.");

        // A separate synthetic rule exercises elemental learning through the same binding.
        assert!(!player_inc_check(context, &mut hooks, TMD_BLIND, false));
        assert_eq!(
            context.player.obj_k.as_ref().unwrap().el_info[ELEM_FIRE as usize].res_level,
            1
        );
        assert_eq!(context.rng.state_i, 31);
        assert_eq!(
            message_str(&context.state.messages, 0),
            c"You have learned the rune of resist fire."
        );
        assert_eq!(
            message_str(&context.state.messages, 1),
            c"Your sword glows."
        );
        assert_eq!(
            message_str(&context.state.messages, 2),
            c"You resist the effect!"
        );
    }

    #[test]
    fn live_timed_hooks_dispatch_before_upkeep() {
        let mut fixture = Fixture::new();
        let context = &mut fixture.context();
        let record = &mut context.data.timed_effects.records[TMD_FAST as usize];
        *record = TimedEffectData {
            grade: Some(TimedGradeId(0)),
            // The pinned haste case has no chain. Add one to exercise the binding.
            on_begin_effect: Some(EffectId(7)),
            msgt: MSG_SPEED,
            temp_resist: -1,
            ..TimedEffectData::default()
        };
        let grade = &mut context.data.timed_effects.grades[1];
        grade.up_msg = Some(c"You feel yourself moving faster!".to_owned());
        grade.max = 10000;
        grade.next = None;
        context.player.lev = 1;
        context.player.player_hp[0] = 18;
        context.player.state.stat_ind[STAT_CON as usize] = 15;
        context.player.mhp = 4;
        context.player.chp = 4;
        context.player.upkeep.update = 0x0000_0004; // PU_HP in player-calcs.h
        let mut hooks = LivePlayerTimedHooks::new(
            PlayerDisplay {
                character_generated: true,
                map_is_visible: &|| true,
            },
            |context, effect, source| {
                assert_eq!(effect, EffectId(7));
                assert!(matches!(source, EffectSource::Player));
                assert_eq!(context.player.timed[TMD_FAST as usize], 0);
                assert_eq!(context.player.mhp, 4);
                assert_eq!(
                    message_str(&context.state.messages, 0),
                    c"You feel yourself moving faster!"
                );
                msg(
                    &mut context.state.messages,
                    context.events,
                    Some(c"Dispatched effect."),
                    &[],
                );
            },
        );

        assert!(player_set_timed(
            context, &mut hooks, TMD_FAST, 2, true, false
        ));
        // Pending HP is consumed just as in the pinned C probe.
        assert_eq!(context.player.timed[TMD_FAST as usize], 2);
        assert_eq!((context.player.mhp, context.player.chp), (19, 4));
        assert_eq!(context.player.upkeep.update, 0);
        assert_eq!(context.player.upkeep.redraw, 0);
        assert_eq!(
            message_str(&context.state.messages, 0),
            c"Dispatched effect."
        );
        assert_eq!(message_type(&context.state.messages, 1), MSG_SPEED as u16);
    }

    #[test]
    fn player_timers_follow_the_pinned_grade_and_effect_order() {
        let mut fixture = Fixture::new();
        fixture.player.upkeep.resting = 15;
        let mut hooks = RecordingHooks::default();
        let mut context = fixture.context();

        // Mechanical grade and notification cases from src/tests/player/timed.c.
        // The synthetic C probe recorded the old timer during each effect and
        // the new timer and flags when updates ran.
        assert!(player_set_timed(
            &mut context,
            &mut hooks,
            TMD_STUN,
            2,
            false,
            false
        ));
        assert!(player_timed_grade_eq(
            &context.data.timed_effects,
            context.player,
            TMD_STUN,
            Some(c"lower"),
        ));
        assert!(player_timed_continues_rest(
            context.data,
            Some(context.player)
        ));
        assert!(!player_inc_timed(
            &mut context,
            &mut hooks,
            TMD_STUN,
            1,
            false,
            true,
            false
        ));
        assert_eq!(context.player.timed[TMD_STUN as usize], 3);
        assert!(player_inc_timed(
            &mut context,
            &mut hooks,
            TMD_STUN,
            30,
            true,
            true,
            false
        ));
        assert_eq!(context.player.timed[TMD_STUN as usize], 12);
        assert!(!player_inc_timed(
            &mut context,
            &mut hooks,
            TMD_STUN,
            1,
            true,
            true,
            false
        ));
        assert_eq!(message_str(&context.state.messages, 0), c"upper");
        assert!(!player_dec_timed(
            &mut context,
            &mut hooks,
            TMD_STUN,
            8,
            false,
            true
        ));
        assert_eq!(context.player.timed[TMD_STUN as usize], 4);
        assert!(player_dec_timed(
            &mut context,
            &mut hooks,
            TMD_STUN,
            8,
            false,
            true
        ));
        assert!(!player_timed_continues_rest(
            context.data,
            Some(context.player)
        ));
        assert!(!player_clear_timed(
            &mut context,
            &mut hooks,
            TMD_STUN,
            true,
            true
        ));
        assert_eq!(message_str(&context.state.messages, 0), c"done");
        assert_eq!(message_type(&context.state.messages, 0), MSG_RECOVER as u16);
        assert_eq!(
            hooks.0,
            [
                Observation::Effect(EffectId(0), true, 0),
                Observation::Update(2, 2, 0x0001_2000, 15),
                Observation::Update(12, 2, 0x0001_a000, 0),
                Observation::Effect(EffectId(1), false, 4),
                Observation::Update(0, 2, 0x0001_a000, 0),
            ]
        );
    }

    #[test]
    fn player_timed_resistance_uses_live_or_known_values_in_pinned_order() {
        let mut fixture = Fixture::new();
        let mut hooks = RecordingHooks::default();
        let context = &mut fixture.context();
        context.data.constants.level_monster_max = 2;
        let chunk = cave_new(context.data, context.state, 3, 3).unwrap();
        context.state.cave = Some(chunk);
        let arena = context.state.chunk_mut(chunk).unwrap();
        arena.mon_current = 1;
        arena.monsters[1] = Some(Monster {
            race: Some(MonsterRaceId(0)),
            ..Monster::default()
        });
        let table = &mut context.data.timed_effects;
        table.records[TMD_STUN as usize].fail = Some(TimedFailureId(0));
        table.failures = vec![
            TimedFailure {
                code: TMD_FAIL_FLAG_OBJECT,
                idx: OF_FREE_ACT,
                next: Some(TimedFailureId(1)),
            },
            TimedFailure {
                code: TMD_FAIL_FLAG_RESIST,
                idx: ELEM_FIRE,
                next: Some(TimedFailureId(2)),
            },
            TimedFailure {
                code: TMD_FAIL_FLAG_TIMED_EFFECT,
                idx: TMD_BLIND,
                next: None,
            },
        ];
        let learned_flag = || {
            [
                Observation::Flag(OF_FREE_ACT),
                Observation::Smart(chunk, MonsterId(1), OF_FREE_ACT),
            ]
        };

        flag_on(&mut context.player.state.flags, OF_SIZE, OF_FREE_ACT);
        assert!(!player_inc_check(context, &mut hooks, TMD_STUN, false));
        assert_eq!(hooks.0, learned_flag());
        assert_eq!(
            message_str(&context.state.messages, 0),
            c"You resist the effect!"
        );
        hooks.0.clear();
        assert!(player_inc_check(context, &mut hooks, TMD_STUN, true));
        assert!(hooks.0.is_empty());

        flag_off(&mut context.player.state.flags, OF_SIZE, OF_FREE_ACT);
        context.player.state.el_info[ELEM_FIRE as usize].res_level = 1;
        assert!(!player_inc_check(context, &mut hooks, TMD_STUN, false));
        assert_eq!(&hooks.0[..2], &learned_flag());
        assert_eq!(hooks.0[2], Observation::Element(ELEM_FIRE));
        hooks.0.clear();
        context.player.known_state.el_info[ELEM_FIRE as usize].res_level = 1;
        assert!(!player_inc_check(context, &mut hooks, TMD_STUN, true));
        assert!(hooks.0.is_empty());

        context.player.state.el_info[ELEM_FIRE as usize].res_level = 0;
        context.player.timed[TMD_STUN as usize] = 3;
        context.data.timed_effects.records[TMD_STUN as usize].flags |= TMD_FLAG_NONSTACKING;
        assert!(!player_inc_timed(
            context, &mut hooks, TMD_STUN, 2, true, true, true
        ));
        assert_eq!(context.player.timed[TMD_STUN as usize], 3);
        assert_eq!(&hooks.0[..2], &learned_flag());
        assert_eq!(hooks.0[2], Observation::Element(ELEM_FIRE));

        hooks.0.clear();
        context.player.known_state.el_info[ELEM_FIRE as usize].res_level = 0;
        context.player.timed[TMD_BLIND as usize] = 1;
        assert!(!player_inc_check(context, &mut hooks, TMD_STUN, true));
        assert!(hooks.0.is_empty());
    }

    #[test]
    fn known_immunity_suppresses_only_requested_notifications() {
        let mut fixture = Fixture::new();
        let mut hooks = RecordingHooks::default();
        let context = &mut fixture.context();
        context.data.timed_effects.records[TMD_STUN as usize].temp_resist = ELEM_FIRE;
        let mut known = Object::default();
        known.el_info[ELEM_FIRE as usize].res_level = 1;
        context.player.obj_k = Some(Box::new(known));
        context.player.state.el_info[ELEM_FIRE as usize].res_level = 3;
        context.player.timed[TMD_STUN as usize] = 2;

        assert!(!player_set_timed(
            context, &mut hooks, TMD_STUN, 3, true, false
        ));
        assert!(hooks.0.is_empty());
        assert_eq!(context.player.timed[TMD_STUN as usize], 3);
        assert!(player_set_timed(
            context, &mut hooks, TMD_STUN, 7, false, false
        ));
        assert_eq!(message_str(&context.state.messages, 0), c"upper");
        assert_eq!(hooks.0, [Observation::Update(7, 2, 0x0001_2000, 0)]);
    }
}
