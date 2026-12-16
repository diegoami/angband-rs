#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Parsing functions for quest.txt
/// Port of `src/player-quest.c:parse_quest_name:36-46`.
pub fn parse_quest_name(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/player-quest.c:parse_quest_level:48-54`.
pub fn parse_quest_level(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/player-quest.c:parse_quest_race:56-66`.
pub fn parse_quest_race(
    game_data: &mut crate::types::state::GameData,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/player-quest.c:parse_quest_number:68-74`.
pub fn parse_quest_number(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/player-quest.c:init_parse_quest:76-84`.
pub fn init_parse_quest<'a>() -> Option<&'a mut crate::types::state::OpaqueParser> {
    todo!()
}
/// Port of `src/player-quest.c:run_parse_quest:86-88`.
pub fn run_parse_quest(
    paths: &crate::types::state::Paths,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::misc::Errr {
    todo!()
}
/// Port of `src/player-quest.c:finish_parse_quest:90-119`.
pub fn finish_parse_quest(
    game_data: &mut crate::types::state::GameData,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::misc::Errr {
    todo!()
}
/// Port of `src/player-quest.c:cleanup_quest:121-127`.
pub fn cleanup_quest(game_data: &mut crate::types::state::GameData) {
    todo!()
}
/// Check if the given level is a quest level.
/// Port of `src/player-quest.c:is_quest:140-152`.
pub fn is_quest(
    game_data: &mut crate::types::state::GameData,
    p: Option<&mut crate::player::types::Player>,
    level: i32,
) -> bool {
    todo!()
}
/// Copy all the standard quests to the player quest history
/// Port of `src/player-quest.c:player_quests_reset:157-171`.
pub fn player_quests_reset(
    game_data: &mut crate::types::state::GameData,
    p: Option<&mut crate::player::types::Player>,
) {
    todo!()
}
/// Free the player quests
/// Port of `src/player-quest.c:player_quests_free:176-183`.
pub fn player_quests_free(
    game_data: &mut crate::types::state::GameData,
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
