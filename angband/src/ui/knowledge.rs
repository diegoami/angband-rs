#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::mon::types::MonsterRace;
use crate::types::state::GameData;

/// Compare spoiler races by depth and experience. Equal keys are kept in input
/// order by the caller's stable sort, matching the pinned C spoiler output.
/// Port of `src/ui-knowledge.c:cmp_monsters:4352-4355`.
/// Port of `src/ui-knowledge.c:cmp_level:4319-4328` and `src/ui-knowledge.c:cmp_mexp:4306-4317`.
pub fn cmp_monsters(a: &MonsterRace, b: &MonsterRace) -> i32 {
    (a.level, a.mexp).cmp(&(b.level, b.mexp)) as i32
}

/// Return the named, non-sentinel race slots in extended spoiler order.
/// Race selection and sort in `src/wiz-spoil.c:spoil_mon_info:669-681`.
pub fn monster_spoiler_order(game_data: &GameData) -> Vec<usize> {
    let records = &game_data.monsters.records;
    let mut order: Vec<usize> = records
        .iter()
        .enumerate()
        .take(usize::from(game_data.constants.r_max))
        .skip(1)
        .filter_map(|(index, race)| race.name.as_ref().map(|_| index))
        .collect();
    order.sort_by(|&a, &b| cmp_monsters(&records[a], &records[b]).cmp(&0));
    order
}

// BEGIN GENERATED SIGNATURE STUBS

/// Display known objects
/// Port of `src/ui-knowledge.c:textui_browse_object_knowledge:2139-2168`.
pub fn textui_browse_object_knowledge(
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
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    name: Option<&std::ffi::CStr>,
    row: i32,
) {
    todo!()
}
/// Port of `src/ui-knowledge.c:textui_knowledge_init:3710-3736`.
pub fn textui_knowledge_init(
    paths: &crate::types::state::Paths,
    game_data: &crate::types::state::GameData,
    stores: &mut crate::types::state::Stores,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
) {
    todo!()
}
/// Port of `src/ui-knowledge.c:textui_knowledge_cleanup:3739-3744`.
pub fn textui_knowledge_cleanup(game_state: &mut crate::types::state::GameState) {
    todo!()
}
/// Display the "player knowledge" menu, greying out items that won't display
/// anything.
/// Port of `src/ui-knowledge.c:textui_browse_knowledge:3751-3808`.
pub fn textui_browse_knowledge(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    chunk_list: &mut crate::types::state::ChunkList,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
) {
    todo!()
}
/// Recall the most recent message
/// Port of `src/ui-knowledge.c:do_cmd_message_one:3819-3823`.
pub fn do_cmd_message_one(
    messages: &mut crate::types::state::Messages,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
) {
    todo!()
}
/// Show previous messages to the user
///
/// The screen format uses line 0 and 23 for headers and prompts,
/// skips line 1 and 22, and uses line 2 thru 21 for old messages.
///
/// This command shows you which commands you are viewing, and allows
/// you to "search" for strings in the recall.
///
/// Note that messages may be longer than 80 characters, but they are
/// displayed using "infinite" length, with a special sub-command to
/// "slide" the virtual display to the left or right.
///
/// Attempt to only highlight the matching portions of the string.
/// Port of `src/ui-knowledge.c:do_cmd_messages:3841-4015`.
pub fn do_cmd_messages(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
) {
    todo!()
}
/// Display inventory
/// Port of `src/ui-knowledge.c:do_cmd_inven:4025-4065`.
pub fn do_cmd_inven(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
) {
    todo!()
}
/// Display equipment
/// Port of `src/ui-knowledge.c:do_cmd_equip:4071-4114`.
pub fn do_cmd_equip(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
) {
    todo!()
}
/// Display equipment
/// Port of `src/ui-knowledge.c:do_cmd_quiver:4120-4163`.
pub fn do_cmd_quiver(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
) {
    todo!()
}
/// Look command
/// Port of `src/ui-knowledge.c:do_cmd_look:4169-4176`.
pub fn do_cmd_look(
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
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
) {
    todo!()
}
/// Allow the player to examine other sectors on the map
/// Port of `src/ui-knowledge.c:do_cmd_locate:4182-4306`.
pub fn do_cmd_locate(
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
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
) {
    todo!()
}
/// Identify a character, allow recall of monsters
///
/// Several "special" responses recall "multiple" monsters:
/// ^A (all monsters)
/// ^U (all unique monsters)
/// ^N (all non-unique monsters)
///
/// The responses may be sorted in several ways, see below.
///
/// Note that the player ghosts are ignored, since they do not exist.
/// Port of `src/ui-knowledge.c:do_cmd_query_symbol:4467-4626`.
pub fn do_cmd_query_symbol(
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
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
) {
    todo!()
}
/// Centers the map on the player
/// Port of `src/ui-knowledge.c:do_cmd_center_map:4631-4634`.
pub fn do_cmd_center_map(
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    game_state: &crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
) {
    todo!()
}
/// Display the main-screen monster list.
/// Port of `src/ui-knowledge.c:do_cmd_monlist:4641-4650`.
pub fn do_cmd_monlist(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
) {
    todo!()
}
/// Display the main-screen item list.
/// Port of `src/ui-knowledge.c:do_cmd_itemlist:4656-4665`.
pub fn do_cmd_itemlist(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &mut crate::types::state::Rng,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
