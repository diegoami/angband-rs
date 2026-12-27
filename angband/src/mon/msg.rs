#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::mon::types::Monster;
use crate::player::types::{ChunkId, Player, PlayerUpkeep};
use crate::types::misc::{MonsterId, MonsterRaceId};
use crate::types::state::{EventBus, GameData, Messages};

const MAX_STORED_MON_MSG: usize = 200;
const MAX_STORED_MON_CODES: usize = 400;

/// Pending race messages and duplicate history for one game.
///
/// The queues retain insertion order and are cleared together after a flush.
/// Storage for `src/mon-msg.c:63-66`.
#[derive(Default)]
pub struct MonsterMessageQueue {
    pending: Vec<MonsterRaceMessage>,
    history: Vec<MonsterMessageHistoryEntry>,
}

/// A pending message keyed by race, visibility, code and whether it has damage.
/// Record for `src/mon-msg.c:45-53`.
struct MonsterRaceMessage {
    race: MonsterRaceId,
    offscreen: bool,
    invisible: bool,
    code: i32,
    count: i32,
    delay: MonsterMessageDelay,
    damage: Option<i32>,
}

/// Flush order from `src/mon-msg.c:what_delay:238-245`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum MonsterMessageDelay {
    Immediate,
    Deferred,
    Death,
}

/// The C history compares monster addresses. The chunk and slot identify the
/// same location in the Rust arenas. Record for `src/mon-msg.c:58-61`.
#[derive(Clone, Copy, PartialEq, Eq)]
struct MonsterMessageHistoryEntry {
    chunk: ChunkId,
    monster: MonsterId,
    code: i32,
}

#[test]
fn pending_messages_and_duplicate_history_belong_to_one_game() {
    use crate::types::state::GameState;

    let mut game = GameState::default();
    let other_game = GameState::default();
    game.monster_messages.pending.push(MonsterRaceMessage {
        race: MonsterRaceId(2),
        offscreen: false,
        invisible: false,
        code: 1,
        count: 1,
        delay: MonsterMessageDelay::Immediate,
        damage: Some(0),
    });
    let entry = MonsterMessageHistoryEntry {
        chunk: ChunkId(0),
        monster: MonsterId(1),
        code: 1,
    };
    game.monster_messages.history.push(entry);

    assert!(other_game.monster_messages.pending.is_empty());
    assert!(other_game.monster_messages.history.is_empty());
    assert!(game.monster_messages.history.contains(&entry));
    assert!(!game
        .monster_messages
        .history
        .contains(&MonsterMessageHistoryEntry {
            chunk: ChunkId(1),
            ..entry
        }));
    assert_eq!(game.monster_messages.pending[0].damage, Some(0));
}

// BEGIN GENERATED SIGNATURE STUBS

/// Adds to the message queue a message describing a monster's reaction
/// to damage.
/// Rust ownership signature.
/// Port of `src/mon-msg.c:message_pain:123-126`.
pub fn message_pain(
    upkeep: &mut PlayerUpkeep,
    queue: &mut MonsterMessageQueue,
    chunk: ChunkId,
    mon: &Monster,
    in_panel: bool,
    dam: i32,
) {
    todo!()
}
/// Adds to the message queue a message describing a monster's reaction
/// to damage which also includes a numerical indication of the damage amount.
/// Rust ownership signature.
/// Port of `src/mon-msg.c:message_pain_show_damage:132-141`.
pub fn message_pain_show_damage(
    upkeep: &mut PlayerUpkeep,
    queue: &mut MonsterMessageQueue,
    chunk: ChunkId,
    mon: &Monster,
    in_panel: bool,
    dam: i32,
) {
    todo!()
}
/// Stack a codified message for the given monster race.
///
/// Return true on success.
/// Rust ownership signature.
/// Port of `src/mon-msg.c:add_monster_message:252-280`.
pub fn add_monster_message(
    upkeep: &mut PlayerUpkeep,
    queue: &mut MonsterMessageQueue,
    chunk: ChunkId,
    mon: &Monster,
    in_panel: bool,
    msg_code: i32,
    delay: bool,
) -> bool {
    todo!()
}
/// Stack a codified message with a numerical damage notification for the
/// given monster race.
///
/// Return true on success.
/// Rust ownership signature.
/// Port of `src/mon-msg.c:add_monster_message_show_damage:288-315`.
pub fn add_monster_message_show_damage(
    upkeep: &mut PlayerUpkeep,
    queue: &mut MonsterMessageQueue,
    chunk: ChunkId,
    mon: &Monster,
    in_panel: bool,
    msg_code: i32,
    delay: bool,
    damage: i32,
) -> bool {
    todo!()
}
/// Show and then cler all stacked monster messages.
/// Rust ownership signature.
/// Port of `src/mon-msg.c:show_monster_messages:511-526`.
pub fn show_monster_messages(
    game_data: &GameData,
    player: &Player,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    queue: &mut MonsterMessageQueue,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
