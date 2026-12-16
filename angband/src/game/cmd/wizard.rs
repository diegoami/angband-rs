#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Acquire some good or great objects and drop them near the player
/// (CMD_WIZ_ACQUIRE).  Can take the number of objects to acquire from the
/// argument, "quantity", of type number in cmd.  Can take whether to get good
/// or great objects from the argument, "choice", of type choice in cmd:  a
/// non-zero value for that will select great objects.
/// Port of `src/cmd-wizard.c:do_cmd_wiz_acquire:395-413`.
pub fn do_cmd_wiz_acquire(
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
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Advance the player to level 50 with max stats and other bonuses
/// (CMD_WIZ_ADVANCE).  Takes no arguments from cmd.
/// Port of `src/cmd-wizard.c:do_cmd_wiz_advance:420-448`.
pub fn do_cmd_wiz_advance(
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
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Banish nearby monsters (CMD_WIZ_BANISH).  Can take the range of the effect
/// from the argument, "range", of type number in cmd.
/// Port of `src/cmd-wizard.c:do_cmd_wiz_banish:455-480`.
pub fn do_cmd_wiz_banish(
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
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Change the quantity of an item (CMD_WIZ_CHANGE_ITEM_QUANTITY).  Can take
/// the item to modify from the argument, "item", of type item in cmd.  Can
/// take the new amount from the argument, "quantity", of type number in cmd.
/// Takes whether to update player information from the argument, "update",
/// of type choice in cmd.
/// Port of `src/cmd-wizard.c:do_cmd_wiz_change_item_quantity:490-580`.
pub fn do_cmd_wiz_change_item_quantity(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Generate levels and collect statistics about those with disconnected areas
/// and those where the player is disconnected from stairs
/// (CMD_WIZ_COLLECT_DISCONNECT_STATS).  Can take the number of simulations
/// from the argument, "quantity", of type number in cmd.  Can take whether to
/// stop if a disconnected level is found from the argument, "choice", of type
/// choice in cmd (a nonzero value means stop).
/// Port of `src/cmd-wizard.c:do_cmd_wiz_collect_disconnect_stats:591-618`.
pub fn do_cmd_wiz_collect_disconnect_stats(
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Generate levels and collect statistics about the included objects and
/// monsters (CMD_WIZ_COLLECT_OBJ_MON_STATS).  Can take the number of
/// simulations from the argument, "quantity", of type number in cmd.  Can take
/// the type of simulation (diving (1), clearing (2), or clearing with randart
/// regeneration (3)) from the argument, "choice", of type choice in cmd.
/// Port of `src/cmd-wizard.c:do_cmd_wiz_collect_obj_mon_stats:628-666`.
pub fn do_cmd_wiz_collect_obj_mon_stats(
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Generate several pits and collect statistics about the types of monsters
/// used (CMD_WIZ_COLLECT_PIT_STATS).  Can take the number of simulations from
/// the argument, "quantity", of type number in cmd.  Can take the depth to use
/// for the simulations from the argument, "depth", of type number in cmd.  Can
/// take the type of pit (pit (1), nest (2), or other (3)) from the argument,
/// "choice", of type choice in cmd.
/// Port of `src/cmd-wizard.c:do_cmd_wiz_collect_pit_stats:677-727`.
pub fn do_cmd_wiz_collect_pit_stats(
    player: &crate::player::types::Player,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Create all artifacts and drop them near the player
/// (CMD_WIZ_CREATE_ALL_ARTIFACT).  Takes no arguments from cmd.
/// Port of `src/cmd-wizard.c:do_cmd_wiz_create_all_artifact:734-744`.
pub fn do_cmd_wiz_create_all_artifact(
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
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Create all artifacts of a given tval and drop them near the player
/// (CMD_WIZ_CREATE_ALL_ARTIFACT_FROM_TVAL).  Can take the tval to use from
/// the argument, "tval", of type number in cmd.
/// Port of `src/cmd-wizard.c:do_cmd_wiz_create_all_artifact_from_tval:752-779`.
pub fn do_cmd_wiz_create_all_artifact_from_tval(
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
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Create one of each kind of ordinary object and drop them near the player
/// (CMD_WIZ_CREATE_ALL_OBJ).  Takes no arguments from cmd.
/// Port of `src/cmd-wizard.c:do_cmd_wiz_create_all_obj:786-800`.
pub fn do_cmd_wiz_create_all_obj(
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
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Create one of each kind of object from a tval and drop them near the player
/// (CMD_WIZ_CREATE_ALL_OBJ_FROM_TVAL).  Can take the tval to use from the
/// argument, "tval", of type number in cmd.  Can take whether to create instant
/// artifacts from the argument, "choice", of type choice in cmd.
/// Port of `src/cmd-wizard.c:do_cmd_wiz_create_all_obj_from_tval:809-841`.
pub fn do_cmd_wiz_create_all_obj_from_tval(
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
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Create a specified artifact (CMD_WIZ_CREATE_ARTIFACT).  Can take the index
/// of the artifact to create from the argument, "index", of type number in cmd.
/// Port of `src/cmd-wizard.c:do_cmd_wiz_create_artifact:848-871`.
pub fn do_cmd_wiz_create_artifact(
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
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Create an object of a given kind and drop it near the player
/// (CMD_WIZ_CREATE_OBJ).  Can take the index of the kind of object from the
/// argument, "index", of type number in cmd.
/// Port of `src/cmd-wizard.c:do_cmd_wiz_create_obj:879-902`.
pub fn do_cmd_wiz_create_obj(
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
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Create a trap at the player's position (CMD_WIZ_CREATE_TRAP).  Can take
/// the type of trap to generate from the argument, "index", of type number
/// in cmd.
/// Port of `src/cmd-wizard.c:do_cmd_wiz_create_trap:910-940`.
pub fn do_cmd_wiz_create_trap(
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
    log: &mut dyn crate::types::state::Log,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Instantly cure the player of everything (CMD_WIZ_CURE_ALL).  Takes no
/// arguments from cmd.
/// Port of `src/cmd-wizard.c:do_cmd_wiz_cure_all:947-998`.
pub fn do_cmd_wiz_cure_all(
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
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Change a curse on an item (CMD_WIZ_CURSE_ITEM).  Can take the item to use
/// from the argument, "item", of type item.  Can take the index of the curse
/// to use from the argument, "index", of type number.  Can take the power of
/// the curse from the argument, "power", of type number.  Using a power of
/// zero will remove a curse.  Takes whether to update player information
/// from the argument, "update", of type choice; when update is zero, something
/// else, presumably do_cmd_wiz_play_item(), handles the update.
/// Port of `src/cmd-wizard.c:do_cmd_wiz_curse_item:1010-1067`.
pub fn do_cmd_wiz_curse_item(
    game_data: &mut crate::types::state::GameData,
    player: &crate::player::types::Player,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Detect everything nearby (CMD_WIZ_DETECT_ALL_LOCAL).  Takes no arguments
/// from cmd.
/// Port of `src/cmd-wizard.c:do_cmd_wiz_detect_all_local:1074-1090`.
pub fn do_cmd_wiz_detect_all_local(
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Detect all monsters (CMD_WIZ_DETECT_ALL_MONSTERS).  Takes no arguments
/// from cmd.
/// Port of `src/cmd-wizard.c:do_cmd_wiz_detect_all_monsters:1097-1103`.
pub fn do_cmd_wiz_detect_all_monsters(
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Dump a map of the current level as an HTML file (CMD_WIZ_DUMP_LEVEL_MAP).
/// Takes no arguments from cmd.
///
/// Bugs:
/// The path and title could be passed through arguments of type string on the
/// command.  That, however, is problematic because there's nothing to say how
/// the lifetime of the string should be handled (does it need to be freed at
/// all, should it be freed here which would break the option to repeat the
/// command, or should it be freed within cmd-core.c as part of managing the
/// lifecycle for the command).
/// Port of `src/cmd-wizard.c:do_cmd_wiz_dump_level_map:1118-1136`.
pub fn do_cmd_wiz_dump_level_map(
    game_data: &mut crate::types::state::GameData,
    player: &crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Edit the player's amount of experience (CMD_WIZ_EDIT_PLAYER_EXP).  Takes
/// no arguments from cmd.
/// Port of `src/cmd-wizard.c:do_cmd_wiz_edit_player_exp:1143-1168`.
pub fn do_cmd_wiz_edit_player_exp(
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
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Edit the player's amount of gold (CMD_WIZ_EDIT_PLAYER_GOLD).  Takes no
/// arguments from cmd.
/// Port of `src/cmd-wizard.c:do_cmd_wiz_edit_player_gold:1175-1200`.
pub fn do_cmd_wiz_edit_player_gold(
    player: &mut crate::player::types::Player,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Start editing the player (CMD_WIZ_EDIT_PLAYER_START).  Takes no arguments
/// from cmd.  Because of the use of static state (edit_player_state), this is
/// not reentrant.
/// Port of `src/cmd-wizard.c:do_cmd_wiz_edit_player_start:1208-1245`.
pub fn do_cmd_wiz_edit_player_start(
    command_queue: &mut crate::types::state::CommandQueue,
    game_state: &mut crate::types::state::GameState,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Edit one of the player's statistics (CMD_WIZ_EDIT_PLAYER_STAT).  Takes
/// the index of the statistic to edit from the argument, "choice", of type
/// choice in the command.
/// Port of `src/cmd-wizard.c:do_cmd_wiz_edit_player_stat:1253-1302`.
pub fn do_cmd_wiz_edit_player_stat(
    player: &mut crate::player::types::Player,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Hit all monsters in the player's line of sight (CMD_WIZ_HIT_ALL_LOS).  Takes
/// no arguments from cmd.
/// Port of `src/cmd-wizard.c:do_cmd_wiz_hit_all_los:1309-1313`.
pub fn do_cmd_wiz_hit_all_los(
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Increase the player's experience by a given amount (CMD_WIZ_INCREASE_EXP).
/// Can take the amount from the argument, "quantity", of type number in cmd.
/// Port of `src/cmd-wizard.c:do_cmd_wiz_increase_exp:1320-1331`.
pub fn do_cmd_wiz_increase_exp(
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
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Go to any level, optionally choosing the level generation algorithm
/// (CMD_WIZ_JUMP_LEVEL).  Can take the level to jump to from the argument,
/// "level", of type number in cmd.  Can take whether to choose the generation
/// algorithm from the argument, "choice", of type choice in cmd.
///
/// Bugs:
/// Because choose_profile() prompts for the generation algorithm, it is not
/// stored in the command and the prompt will be repeated if the command is
/// repeated.
/// Port of `src/cmd-wizard.c:do_cmd_wiz_jump_level:1345-1384`.
pub fn do_cmd_wiz_jump_level(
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
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Make the player aware of all object kinds up to a given level
/// (CMD_WIZ_LEARN_OBJECT_KINDS).  Can take the level from the argument,
/// "level", of type number in cmd.
/// Port of `src/cmd-wizard.c:do_cmd_wiz_learn_object_kinds:1392-1417`.
pub fn do_cmd_wiz_learn_object_kinds(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Map the area near the player (CMD_WIZ_MAGIC_MAP).  Takes no arguments from
/// cmd.
/// Port of `src/cmd-wizard.c:do_cmd_wiz_magic_map:1424-1427`.
pub fn do_cmd_wiz_magic_map(
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Is a helper function passed by do_cmd_wiz_peek_noise_scent() to
/// wiz_hack_map() in order to peek at the noise.
///
/// \param c is the chunk to access for data.
/// \param closure is a pointer to an integer with the desired noise level.
/// \param grid is the location in the chunk.
/// \param show is dereferenced and set to true if grid has the desired noise.
/// Otherwise, it is dereferenced and set to false.
/// \param color is dereferenced and set to the color to use if *show is set
/// to true.  Otherwise, it is not dereferenced.
/// Port of `src/cmd-wizard.c:wiz_hack_map_peek_noise:1442-1451`.
pub fn wiz_hack_map_peek_noise(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    closure: Option<&mut dyn std::any::Any>,
    grid: crate::types::misc::Loc,
    show: Option<&mut bool>,
    color: Option<&mut u8>,
) {
    todo!()
}
/// Is a helper function passed by do_cmd_wiz_peek_noise_scent() to
/// wiz_hack_map() in order to peek at the scent.
///
/// \param c is the chunk to access for data.
/// \param closure is a pointer to an integer with the desired scent level.
/// \param grid is the location in the chunk.
/// \param show is dereferenced and set to true if grid has the desired scent.
/// Otherwise, it is dereferenced and set to false.
/// \param color is dereferenced and set to the color to use if *show is set
/// to true.  Otherwise, it is not dereferenced.
/// Port of `src/cmd-wizard.c:wiz_hack_map_peek_scent:1466-1475`.
pub fn wiz_hack_map_peek_scent(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    closure: Option<&mut dyn std::any::Any>,
    grid: crate::types::misc::Loc,
    show: Option<&mut bool>,
    color: Option<&mut u8>,
) {
    todo!()
}
/// Display in sequence the squares at n grids from the player, as measured by
/// the noise and scent algorithms; n goes from 1 to the maximum flow depth
/// (CMD_WIZ_PEEK_NOISE_SCENT).  Takes no arguments from cmd.
/// Port of `src/cmd-wizard.c:do_cmd_wiz_peek_noise_scent:1483-1510`.
pub fn do_cmd_wiz_peek_noise_scent(
    game_data: &crate::types::state::GameData,
    player: &crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Perform an effect (CMD_WIZ_PERFORM_EFFECT).  Takes no arguments from cmd.
///
/// Bugs:
/// If the command is repeated, it prompts again for all the effect's parameters.
/// The number of parameters currently exceeds CMD_MAX_ARGS so a one-to-one
/// mapping for storing the parameters as arguments in the command would require
/// increasing CMD_MAX_ARGS.  Otherwise, the parameters would have to be
/// multiplexed into the available arguments to store them in the command.  The
/// handling of the lifetime of string arguments for commands is also awkward
/// which would also hamper storing the effect's parameters in the command.
/// Port of `src/cmd-wizard.c:do_cmd_wiz_perform_effect:1525-1581`.
pub fn do_cmd_wiz_perform_effect(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Play with an item (CMD_WIZ_PLAY_ITEM).  Can take the item to play with
/// from the argument, "item", of type item in cmd.  Uses the arguments,
/// "original_item" (of type item), "all_prop" (of type choice), and "changed"
/// (of type choice), internally for a session of playing with the same object.
///
/// Things that can be done are:
/// - output statistics via CMD_WIZ_STAT_ITEM
/// - reroll item via CMD_WIZ_REROLL_ITEM
/// - change properties via CMD_WIZ_TWEAK_ITEM
/// - change a curse via CMD_WIZ_CURSE_ITEM
/// - change the number of items via CMD_WIZ_CHANGE_ITEM_QUANTITY
/// Port of `src/cmd-wizard.c:do_cmd_wiz_play_item:1597-1865`.
pub fn do_cmd_wiz_play_item(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Push objects from a selected grid (CMD_WIZ_PUSH_OBJECT).  Can take the
/// location from the argument, "point", of type point in cmd.
/// Port of `src/cmd-wizard.c:do_cmd_wiz_push_object:1872-1880`.
pub fn do_cmd_wiz_push_object(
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
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Is a helper function passed by do_cmd_wiz_query_feature() to wiz_hack_map().
///
/// \param c is the chunk to access for data.
/// \param closure is a pointer to a struct wiz_query_feature_closure cast to a
/// pointer to void.  Selects the terrain shown.
/// \param grid is the location in the chunk.
/// \param show is dereferenced and set to true if grid contains one of the
/// types of terrain selected by closure.  Otherwise, it is dereferenced and
/// set to false.
/// \param color is dereferenced and set to the color to use if *show is set
/// to true.  Otherwise, it is not dereferenced.
/// Port of `src/cmd-wizard.c:wiz_hack_map_query_feature:1902-1922`.
pub fn wiz_hack_map_query_feature(
    game_data: &crate::types::state::GameData,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    closure: Option<&mut dyn std::any::Any>,
    grid: crate::types::misc::Loc,
    show: Option<&mut bool>,
    color: Option<&mut u8>,
) {
    todo!()
}
/// Redraw the visible portion of the map to highlight certain terrain
/// (CMD_WIZ_QUERY_FEATURE).  Can take the terrain to highlight from the
/// argument, "choice", of type choice in cmd.  This function will need
/// to be changed if the terrain types change.
/// Port of `src/cmd-wizard.c:do_cmd_wiz_query_feature:1931-2067`.
pub fn do_cmd_wiz_query_feature(
    game_data: &crate::types::state::GameData,
    player: &crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    ui: &mut dyn crate::types::state::Ui,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Is a helper function passed by do_cmd_wiz_query_square_flag() to
/// wiz_hack_map().
///
/// \param c is the chunk to access for data.
/// \param closure is a pointer to the int with the flag to highlight.
/// \param grid is the location in the chunk.
/// \param show is dereferenced and set to true if the grid has the flag.
/// Otherwise, it is dereferenced and set to false.
/// \param color is dereferenced and set to the color to use if *show is set
/// to true.  Otherwise, it is not dereferenced.
/// Port of `src/cmd-wizard.c:wiz_hack_map_query_square_flag:2082-2096`.
pub fn wiz_hack_map_query_square_flag(
    game_data: &crate::types::state::GameData,
    player: &crate::player::types::Player,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    closure: Option<&mut dyn std::any::Any>,
    grid: crate::types::misc::Loc,
    show: Option<&mut bool>,
    color: Option<&mut u8>,
) {
    todo!()
}
/// Redraw the visible portion of the map to highlight squares with a given
/// flag (CMD_WIZ_QUERY_SQUARE_FLAG).  Can take the flag to highlight from the
/// argument, "choice", of type choice in cmd.  This function will need to
/// be changed if list-square-flags.h changes.
/// Port of `src/cmd-wizard.c:do_cmd_wiz_query_square_flag:2105-2142`.
pub fn do_cmd_wiz_query_square_flag(
    game_data: &crate::types::state::GameData,
    player: &crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    event_bus: &mut crate::types::state::EventBus,
    ui: &mut dyn crate::types::state::Ui,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Quit without saving (CMD_WIZ_QUIT_NO_SAVE).  Takes no arguments from cmd.
/// Port of `src/cmd-wizard.c:do_cmd_wiz_quit_no_save:2148-2151`.
pub fn do_cmd_wiz_quit_no_save(
    log: &mut dyn crate::types::state::Log,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Make the player fully aware of a monster race's attributes
/// (CMD_WIZ_RECALL_MONSTER).  Can take the race from the argument, "index", of
/// type number in cmd.  If that index is -1, make the player aware of all
/// races.
/// Port of `src/cmd-wizard.c:do_cmd_wiz_recall_monster:2160-2207`.
pub fn do_cmd_wiz_recall_monster(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    lore: &mut crate::types::state::Lore,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Rerate the player's hit points (CMD_WIZ_RERATE).  Takes no arguments from
/// cmd.
/// Port of `src/cmd-wizard.c:do_cmd_wiz_rerate:2214-2249`.
pub fn do_cmd_wiz_rerate(
    player: &mut crate::player::types::Player,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Reroll an item (CMD_WIZ_REROLL_ITEM).  Can take the item to use from
/// the argument, "item", of type item in cmd.  Can take the type of roll
/// to use from the argument, "choice", of type choice in cmd:  0 means set
/// good and great to false for the roll, 1 means set good to true and great
/// to false for the roll, and 2 means set good and great to true for the roll.
/// Port of `src/cmd-wizard.c:do_cmd_wiz_reroll_item:2259-2363`.
pub fn do_cmd_wiz_reroll_item(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Port of `src/cmd-wizard.c:do_cmd_wiz_stat_item:2391-2567`.
pub fn do_cmd_wiz_stat_item(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Summon a specific monster (CMD_WIZ_SUMMON_NAMED).  Can take the index
/// of the monster to summon from the argument, "index", of type number in cmd.
/// Port of `src/cmd-wizard.c:do_cmd_wiz_summon_named:2574-2626`.
pub fn do_cmd_wiz_summon_named(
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
    log: &mut dyn crate::types::state::Log,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Summon random monsters near the player (CMD_WIZ_SUMMON_RANDOM).  Can take
/// the number to summon from the argument, "quantity", of type number in cmd.
/// Port of `src/cmd-wizard.c:do_cmd_wiz_summon_random:2633-2647`.
pub fn do_cmd_wiz_summon_random(
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Teleport the player randomly with a given approximate range
/// (CMD_WIZ_TELEPORT_RANDOM).  Can take the range from the argument, "range",
/// of type number in cmd.
/// Port of `src/cmd-wizard.c:do_cmd_wiz_teleport_random:2655-2670`.
pub fn do_cmd_wiz_teleport_random(
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Teleport to the requested position (CMD_WIZ_TELEPORT_TO).  Can take the
/// position from the argument, "point", of type point in cmd.
/// Port of `src/cmd-wizard.c:do_cmd_wiz_teleport_to:2677-2693`.
pub fn do_cmd_wiz_teleport_to(
    game_data: &crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Tweak an item:  make it ego or artifact, give values for modifiers, to_a,
/// to_h, or to_d.  Can take the item to modify from the argument, "item", of
/// type item in cmd.  Takes whether to update player information from the
/// argument, "update", of type choice in cmd.
/// Port of `src/cmd-wizard.c:do_cmd_wiz_tweak_item:2702-2855`.
pub fn do_cmd_wiz_tweak_item(
    game_data: &mut crate::types::state::GameData,
    player: &crate::player::types::Player,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Make the player ignorant of a monster race's attributes
/// (CMD_WIZ_WIPE_RECALL).  Can take the race from the argument, "index", of
/// type number in cmd.  If that index is -1, make the player ignorant of all
/// races.
/// Port of `src/cmd-wizard.c:do_cmd_wiz_wipe_recall:2864-2911`.
pub fn do_cmd_wiz_wipe_recall(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    lore: &mut crate::types::state::Lore,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Wizard light the level (CMD_WIZ_WIZARD_LIGHT).  Takes no arguments from cmd.
/// Port of `src/cmd-wizard.c:do_cmd_wiz_wizard_light:2917-2920`.
pub fn do_cmd_wiz_wizard_light(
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
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
