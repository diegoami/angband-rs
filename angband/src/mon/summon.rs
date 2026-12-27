#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::data::summon::SummonTable;
use crate::mon::types::{MonsterRace, SummonId};
use crate::types::misc::{MonsterBaseId, MonsterRaceId};
use crate::types::state::{GameData, GameState, Rng};

/// Port of `src/mon-summon.c:summon_name_to_idx:227-237`.
pub fn summon_name_to_idx(
    summons: &[crate::mon::types::Summon],
    name: Option<&std::ffi::CStr>,
) -> i32 {
    let Some(name) = name else {
        return -1;
    };
    summons
        .iter()
        .position(|summon| {
            summon
                .name
                .as_ref()
                .is_some_and(|candidate| candidate.as_bytes() == name.to_bytes())
        })
        .map_or(-1, |index| index as i32)
}

/// The description for a particular summon
/// Port of `src/mon-summon.c:summon_desc:258-264`.
pub fn summon_desc(
    game_data: &crate::types::state::GameData,
    r#type: i32,
) -> Option<&std::ffi::CStr> {
    game_data
        .summons
        .records
        .get(r#type as usize)?
        .desc
        .as_deref()
}

// BEGIN GENERATED SIGNATURE STUBS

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
/// Decide if a monster race is "okay" to summon.
///
/// Compares the given monster to the monster type specified by
/// summon_specific_type. Returns true if the monster is eligible to
/// be summoned, false otherwise.
/// Rust ownership signature.
/// Port of `src/mon-summon.c:summon_specific_okay:273-303`.
pub fn summon_specific_okay(
    summons: &SummonTable,
    summon: SummonId,
    kin_base: Option<MonsterBaseId>,
    race: &MonsterRace,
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
/// Rust ownership signature.
/// Port of `src/mon-summon.c:select_shape:488-505`.
pub fn select_shape(
    game_data: &GameData,
    rng: &mut Rng,
    game_state: &mut GameState,
    depth: i32,
    summon: SummonId,
    kin_base: Option<MonsterBaseId>,
    seasonal_allowed: bool,
) -> Option<MonsterRaceId> {
    todo!()
}
// END GENERATED SIGNATURE STUBS
