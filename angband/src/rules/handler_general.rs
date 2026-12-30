#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::rand::damroll;
use crate::types::misc::RandomValue;
use crate::types::state::{GameState, Rng};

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

// BEGIN GENERATED SIGNATURE STUBS

/// Check for monster targeting another monster
/// Port of `src/effect-handler-general.c:monster_target_monster:96-108`.
pub fn monster_target_monster<'a>(
    chunk: &'a crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    context: Option<&'a mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> Option<&'a mut crate::mon::types::Monster> {
    todo!()
}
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
/// Extend a (positive or negative) player status condition.
/// If context->other is set, increase by that amount if the player already
/// has the status
/// Port of `src/effect-handler-general.c:effect_handler_TIMED_INC:576-640`.
pub fn effect_handler_timed_inc(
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
/// Extend a (positive or negative) player status condition unresistably.
/// If context->other is set, increase by that amount if the player already
/// has the status
/// Port of `src/effect-handler-general.c:effect_handler_TIMED_INC_NO_RES:647-662`.
pub fn effect_handler_timed_inc_no_res(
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
/// Restore a stat; the stat index is context->subtype
/// Port of `src/effect-handler-general.c:effect_handler_RESTORE_STAT:773-798`.
pub fn effect_handler_restore_stat(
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
/// Drain a stat temporarily.  The stat index is context->subtype.
/// Port of `src/effect-handler-general.c:effect_handler_DRAIN_STAT:803-846`.
pub fn effect_handler_drain_stat(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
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
/// Drain some light from the player's light source, if possible
/// Port of `src/effect-handler-general.c:effect_handler_DRAIN_LIGHT:928-951`.
pub fn effect_handler_drain_light(
    player: &mut crate::player::types::Player,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &crate::types::state::GameState,
    context: Option<&mut crate::types::state::OpaqueEffectHandlerContextT>,
) -> bool {
    todo!()
}
/// Drain mana from the player, healing the caster.
/// Port of `src/effect-handler-general.c:effect_handler_DRAIN_MANA:956-1027`.
pub fn effect_handler_drain_mana(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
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
/// Detect buried gold around the player.  The height to detect above and below
/// the player is context->y, the width either side of the player context->x.
/// Port of `src/effect-handler-general.c:effect_handler_DETECT_ORE:1523-1575`.
pub fn effect_handler_detect_ore(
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
/// Apply disenchantment to the player's stuff.
/// Port of `src/effect-handler-general.c:effect_handler_DISENCHANT:2016-2100`.
pub fn effect_handler_disenchant(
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
/// Wake up all monsters in line of sight
/// Port of `src/effect-handler-general.c:effect_handler_WAKE:2218-2249`.
pub fn effect_handler_wake(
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
/// Summon context->value monsters of context->subtype type.
/// Port of `src/effect-handler-general.c:effect_handler_SUMMON:2254-2341`.
pub fn effect_handler_summon(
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
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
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
/// Teleport player or monster up to context->value.base grids away.
///
/// If no spaces are readily available, the distance may increase.
/// Try very hard to move the player/monster at least a quarter that distance.
/// Setting context->subtype allows monsters to teleport the player away.
/// Setting context->y and context->x treats them as y and x coordinates
/// and teleports the monster from that grid.
/// Port of `src/effect-handler-general.c:effect_handler_TELEPORT:2520-2706`.
pub fn effect_handler_teleport(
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
/// Teleport player or target monster to a grid near the given location
/// Setting context->y and context->x treats them as y and x coordinates
/// Setting context->subtype allows monsters to teleport toward the player.
///
/// This function is slightly obsessive about correctness.
/// This function allows teleporting into vaults (!)
/// Port of `src/effect-handler-general.c:effect_handler_TELEPORT_TO:2716-2842`.
pub fn effect_handler_teleport_to(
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
/// Teleport the player one level up or down (random when legal)
/// Port of `src/effect-handler-general.c:effect_handler_TELEPORT_LEVEL:2847-2945`.
pub fn effect_handler_teleport_level(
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
/// The rubble effect
///
/// This causes rubble to fall into empty squares.
/// Port of `src/effect-handler-general.c:effect_handler_RUBBLE:2952-3002`.
pub fn effect_handler_rubble(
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
/// Port of `src/effect-handler-general.c:effect_handler_GRANITE:3004-3014`.
pub fn effect_handler_granite(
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
