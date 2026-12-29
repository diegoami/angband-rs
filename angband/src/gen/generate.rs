#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::util::{quit, Quit};
use crate::data::datafile::{
    run_parser, run_parser_with_contextual_finish, FileParseError, FileParser, FileParserContext,
};
use crate::data::dungeon_profile::{
    cleanup_profile, finish_parse_profile, init_parse_profile, run_parse_profile,
};
use crate::data::room_template::{
    cleanup_room, finish_parse_room, init_parse_room, run_parse_room,
};
use crate::data::vault::{cleanup_vault, finish_parse_vault, init_parse_vault, run_parse_vault};
use crate::game::event::event_signal_message;
use crate::types::event::GameEventType;
use crate::types::misc::AngbandConstants;
use crate::types::state::EventBus;
use std::ffi::CStr;

/// Owned data from the three template parsers in `src/generate.c:641-659`.
pub struct TemplateTables {
    pub profiles: Vec<crate::types::misc::CaveProfile>,
    pub rooms: crate::data::room_template::RoomTemplates,
    pub vaults: crate::data::vault::Vaults,
}

/// Port of `src/generate.c:run_template_parser:641-659`.
pub fn run_template_parser(
    constants: &mut AngbandConstants,
    event_bus: &mut EventBus,
    context: &mut FileParserContext<'_>,
) -> Result<TemplateTables, Quit> {
    event_signal_message(
        event_bus,
        GameEventType::EVENT_INITSTATUS,
        0,
        Some("Initializing arrays... (dungeon profiles)"),
    );
    let profiles = run_parser_with_contextual_finish(
        c"dungeon_profile",
        init_parse_profile,
        run_parse_profile,
        context,
        |p, _| finish_parse_profile(p, constants),
    );
    let profiles = finish_template_load(profiles, context, c"Cannot initialize dungeon profiles")?;

    event_signal_message(
        event_bus,
        GameEventType::EVENT_INITSTATUS,
        0,
        Some("Initializing arrays... (room templates)"),
    );
    let room_parser = FileParser {
        name: c"room_template",
        init: init_parse_room,
        run: run_parse_room,
        finish: finish_parse_room,
        cleanup: cleanup_room,
    };
    let rooms = run_parser(&room_parser, context);
    let rooms = finish_template_load(rooms, context, c"Cannot initialize room templates")?;

    event_signal_message(
        event_bus,
        GameEventType::EVENT_INITSTATUS,
        0,
        Some("Initializing arrays... (vaults)"),
    );
    let vaults = run_parser_with_contextual_finish(
        c"vault",
        || init_parse_vault(constants),
        run_parse_vault,
        context,
        |p, _| finish_parse_vault(p),
    );
    let vaults = finish_template_load(vaults, context, c"Cannot initialize vaults")?;
    Ok(TemplateTables {
        profiles,
        rooms,
        vaults,
    })
}

fn finish_template_load<T>(
    result: Result<T, FileParseError>,
    context: &mut FileParserContext<'_>,
    error: &CStr,
) -> Result<T, Quit> {
    match result {
        Ok(data) => Ok(data),
        Err(FileParseError::Parse(_)) => Err(quit(context.log, Some(error))),
        Err(FileParseError::Quit(request)) => Err(request),
    }
}

/// Port of `src/generate.c:cleanup_template_parser:665-670`.
pub fn cleanup_template_parser(data: &mut TemplateTables) {
    cleanup_profile(&mut data.profiles);
    cleanup_room(&mut data.rooms);
    cleanup_vault(&mut data.vaults);
}

/// Locate the first matching profile in the loaded table.
/// Port of `src/generate.c:find_cave_profile:768-781`.
fn find_cave_profile(game_data: &crate::types::state::GameData, name: &CStr) -> Option<usize> {
    game_data
        .cave_profiles
        .iter()
        .take(usize::from(game_data.constants.profile_max))
        .position(|profile| profile.name.as_deref() == Some(name))
}

/// Return the index for a profile name or -1 if the name is absent.
/// Port of `src/generate.c:get_level_profile_index_from_name:1683-1688`.
pub fn get_level_profile_index_from_name(
    game_data: &mut crate::types::state::GameData,
    name: Option<&CStr>,
) -> i32 {
    name.and_then(|name| find_cave_profile(game_data, name))
        .map_or(-1, |index| index as i32)
}

/// Return the name at a valid index in the loaded catalogue.
/// Port of `src/generate.c:get_level_profile_name_from_index:1695-1699`.
pub fn get_level_profile_name_from_index(
    game_data: &crate::types::state::GameData,
    i: i32,
) -> Option<&CStr> {
    let index = usize::try_from(i).ok()?;
    if index >= usize::from(game_data.constants.profile_max) {
        return None;
    }
    game_data.cave_profiles.get(index)?.name.as_deref()
}

// BEGIN GENERATED SIGNATURE STUBS

/// Prepare the level the player is about to enter, either by generating
/// or reloading
///
/// \param p is the current player struct, in practice the global player
/// Port of `src/generate.c:prepare_next_level:1390-1639`.
pub fn prepare_next_level(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    chunk_list: &mut crate::types::state::ChunkList,
    dun: &mut crate::types::state::Dun,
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
) {
    todo!()
}
/// Return the number of room builders available.
/// Port of `src/generate.c:get_room_builder_count:1644-1647`.
pub fn get_room_builder_count() -> i32 {
    todo!()
}
/// Convert the name of a room builder into its index.  Return -1 if the
/// name does not match any of the room builders.
/// Port of `src/generate.c:get_room_builder_index_from_name:1653-1666`.
pub fn get_room_builder_index_from_name(name: Option<&std::ffi::CStr>) -> i32 {
    todo!()
}
/// Get the name of a room builder given its index.  Return NULL if the index
/// is out of bounds (less than one or greater than or equal to
/// get_room_builder_count()).
/// Port of `src/generate.c:get_room_builder_name_from_index:1673-1677`.
pub fn get_room_builder_name_from_index<'a>(i: i32) -> Option<&'a std::ffi::CStr> {
    todo!()
}
// END GENERATED SIGNATURE STUBS
