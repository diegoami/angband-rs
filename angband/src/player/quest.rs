#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::player::types::{Player, Quest};
use crate::types::state::GameData;

/// Copy the quest definitions into private, unstarted player records.
/// Rust ownership signature.
/// Port of `src/player-quest.c:player_quests_reset:157-171`.
pub fn player_quests_reset(game_data: &GameData, p: &mut Player) {
    p.quests = game_data
        .quests
        .iter()
        .map(|quest| Quest {
            name: quest.name.clone(),
            level: quest.level,
            race: quest.race,
            max_num: quest.max_num,
            ..Quest::default()
        })
        .collect();
}

// BEGIN GENERATED SIGNATURE STUBS

/// Check if the given level is a quest level.
/// Port of `src/player-quest.c:is_quest:140-152`.
pub fn is_quest(
    game_data: &crate::types::state::GameData,
    p: Option<&mut crate::player::types::Player>,
    level: i32,
) -> bool {
    todo!()
}
/// Free the player quests
/// Port of `src/player-quest.c:player_quests_free:176-183`.
pub fn player_quests_free(
    game_data: &crate::types::state::GameData,
    p: Option<&mut crate::player::types::Player>,
) {
    todo!()
}
/// Check if this (now dead) monster is a quest monster, and act appropriately
/// Port of `src/player-quest.c:quest_check:219-258`.
pub fn quest_check(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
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
    p: Option<&mut crate::player::types::Player>,
    m: Option<&crate::mon::types::Monster>,
) -> bool {
    todo!()
}
// END GENERATED SIGNATURE STUBS
