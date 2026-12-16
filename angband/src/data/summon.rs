#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// ------------------------------------------------------------------------
/// Initialize monster summon types
/// ------------------------------------------------------------------------
/// Port of `src/mon-summon.c:parse_summon_name:63-71`.
pub fn parse_summon_name(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/mon-summon.c:parse_summon_message_type:73-86`.
pub fn parse_summon_message_type(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/mon-summon.c:parse_summon_unique:88-97`.
pub fn parse_summon_unique(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/mon-summon.c:parse_summon_base:99-113`.
pub fn parse_summon_base(
    game_data: &crate::types::state::GameData,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/mon-summon.c:parse_summon_race_flag:115-128`.
pub fn parse_summon_race_flag(
    game_data: &crate::types::state::GameData,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/mon-summon.c:parse_summon_fallback:130-135`.
pub fn parse_summon_fallback(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/mon-summon.c:parse_summon_desc:137-142`.
pub fn parse_summon_desc(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::state::OpaqueParserError {
    todo!()
}
/// Port of `src/mon-summon.c:init_parse_summon:146-158`.
pub fn init_parse_summon<'a>() -> Option<&'a mut crate::types::state::OpaqueParser> {
    todo!()
}
/// Port of `src/mon-summon.c:run_parse_summon:160-162`.
pub fn run_parse_summon(
    paths: &crate::types::state::Paths,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::misc::Errr {
    todo!()
}
/// Port of `src/mon-summon.c:finish_parse_summon:164-196`.
pub fn finish_parse_summon(
    game_data: &mut crate::types::state::GameData,
    p: Option<&mut crate::types::state::OpaqueParser>,
) -> crate::types::misc::Errr {
    todo!()
}
/// Port of `src/mon-summon.c:cleanup_summon:198-213`.
pub fn cleanup_summon(game_data: &mut crate::types::state::GameData) {
    todo!()
}
/// Lookup function to translate names of summons to indices
/// Port of `src/mon-summon.c:summon_name_to_idx:227-237`.
pub fn summon_name_to_idx(
    game_data: &crate::types::state::GameData,
    name: Option<&std::ffi::CStr>,
) -> i32 {
    todo!()
}
/// The message type for a particular summon
/// Port of `src/mon-summon.c:summon_message_type:242-245`.
pub fn summon_message_type(game_data: &crate::types::state::GameData, summon_type: i32) -> i32 {
    todo!()
}
/// The fallback type for a particular summon
/// Port of `src/mon-summon.c:summon_fallback_type:250-253`.
pub fn summon_fallback_type(game_data: &crate::types::state::GameData, summon_type: i32) -> i32 {
    todo!()
}
/// The description for a particular summon
/// Port of `src/mon-summon.c:summon_desc:258-264`.
pub fn summon_desc(
    game_data: &crate::types::state::GameData,
    r#type: i32,
) -> Option<&std::ffi::CStr> {
    todo!()
}
/// Decide if a monster race is "okay" to summon.
///
/// Compares the given monster to the monster type specified by
/// summon_specific_type. Returns true if the monster is eligible to
/// be summoned, false otherwise.
/// Port of `src/mon-summon.c:summon_specific_okay:273-303`.
pub fn summon_specific_okay(
    game_data: &mut crate::types::state::GameData,
    race: Option<&mut crate::mon::types::MonsterRace>,
) -> bool {
    todo!()
}
/// Places a monster (of the specified "type") near the given
/// location.  Return the siummoned monster's level iff a monster was
/// actually summoned.
///
/// We will attempt to place the monster up to 10 times before giving up.
///
/// This function takes the "monster level"
/// of the summoning monster as a parameter, and use that, along with
/// the current dungeon level, to help determine the level of the
/// desired monster.  Note that this is an upper bound, and also
/// tends to "prefer" monsters of that level.  Currently, we use
/// the average of the dungeon and monster levels, and then add
/// five to allow slight increases in monster power.
///
/// Note that we use the new "monster allocation table" creation code
/// to restrict the "get_mon_num()" function to the set of "legal"
/// monsters, making this function much faster and more reliable.
///
/// Note that this function may not succeed, though this is very rare.
/// Port of `src/mon-summon.c:summon_specific:402-483`.
pub fn summon_specific(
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
    grid: crate::types::misc::Loc,
    lev: i32,
    r#type: i32,
    delay: bool,
    call: bool,
) -> i32 {
    todo!()
}
/// Select a race for a monster shapechange from its possible summons
/// Port of `src/mon-summon.c:select_shape:488-505`.
pub fn select_shape<'a>(
    game_data: &'a mut crate::types::state::GameData,
    player: &'a crate::player::types::Player,
    rng: &'a mut crate::types::state::Rng,
    game_state: &'a mut crate::types::state::GameState,
    mon: Option<&'a mut crate::mon::types::Monster>,
    r#type: i32,
) -> Option<&'a mut crate::mon::types::MonsterRace> {
    todo!()
}
// END GENERATED SIGNATURE STUBS
