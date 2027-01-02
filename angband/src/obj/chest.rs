#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::obj::tval::tval_is_chest;
use std::ffi::CStr;

use crate::obj::types::Object;
use crate::types::state::{GameData, Rng};

/// Read the label for a chest's trap mask or open state.
/// Port of `src/obj-chest.c:chest_trap_name:297-321`.
pub fn chest_trap_name<'a>(game_data: &'a GameData, obj: Option<&'a Object>) -> Option<&'a CStr> {
    let mask = i32::from(obj?.pval);
    match mask {
        -1 => Some(c"unlocked"),
        ..=-2 => Some(c"disarmed"),
        0 => Some(c"empty"),
        _ => {
            let mut matching = game_data
                .chest_traps
                .records
                .iter()
                .filter(|trap| mask & trap.pval != 0);
            let Some(first) = matching.next() else {
                return Some(c"empty");
            };
            if matching.next().is_some() {
                Some(c"multiple traps")
            } else {
                first.name.as_deref()
            }
        }
    }
}

/// Pick a single mask from the ordered prefix.
/// See `src/obj-chest.c:pick_one_chest_trap:359-375`.
fn pick_one_chest_trap(game_data: &GameData, rng: &mut Rng, level: i32) -> i32 {
    let traps = game_data.chest_traps.records.get(1..).unwrap_or_default();
    let count = traps.iter().filter(|trap| trap.level <= level).count();
    // The pinned selector counts eligible records, then indexes the ordered prefix.
    let index = rng.randint0(count as i32) as usize;
    traps.get(index).map_or(0, |trap| trap.pval)
}

/// Choose a trap mask using the chest kind's level and the loaded trap order.
/// Port of `src/obj-chest.c:pick_chest_traps:381-409`.
pub fn pick_chest_traps(game_data: &GameData, rng: &mut Rng, obj: &Object) -> i32 {
    let Some(kind) = obj
        .kind
        .and_then(|id| game_data.object_kinds.records.get(id.0 as usize))
    else {
        return 0;
    };
    let level = kind.level;
    if rng.one_in_(10) {
        return 1;
    }

    let mut mask = pick_one_chest_trap(game_data, rng, level);
    if level > 5 && rng.one_in_(1 + (65 - level) / 10) {
        mask |= pick_one_chest_trap(game_data, rng, level);
    }
    if level > 45 && rng.one_in_(65 - level) {
        mask |= pick_one_chest_trap(game_data, rng, level);
        if rng.one_in_(40) {
            mask |= pick_one_chest_trap(game_data, rng, level);
        }
    }
    mask
}

/// Determine whether this chest has a trap that search can discover.
/// Port of `src/obj-chest.c:is_trapped_chest:326-337`.
pub fn is_trapped_chest(obj: Option<&Object>) -> bool {
    use crate::obj::tval::tval_is_chest;
    obj.is_some_and(|obj| tval_is_chest(Some(obj)) && obj.pval > 1)
}

#[test]
fn trapped_chest_matches_the_pinned_mask_range() {
    use crate::list::tvals::{TV_CHEST, TV_LIGHT};

    assert!(!is_trapped_chest(None));
    let mut obj = Object::default();
    for mask in i16::MIN..=i16::MAX {
        obj.pval = mask;
        obj.tval = TV_CHEST as u8;
        assert_eq!(is_trapped_chest(Some(&obj)), (2..=32767).contains(&mask));
        obj.tval = TV_LIGHT as u8;
        assert!(!is_trapped_chest(Some(&obj)));
    }
}

/// Determine if a chest is locked or trapped
/// Port of `src/obj-chest.c:is_locked_chest:343-350`.
pub fn is_locked_chest(obj: Option<&crate::obj::types::Object>) -> bool {
    // Disarmed or opened chests are not locked
    obj.is_some_and(|obj| tval_is_chest(Some(obj)) && obj.pval > 0)
}

/// Unlock a chest
/// Port of `src/obj-chest.c:unlock_chest:414-417`.
pub fn unlock_chest(obj: Option<&mut crate::obj::types::Object>) {
    let obj = obj.expect("a chest to unlock");
    obj.pval = obj.pval.wrapping_neg();
}

// BEGIN GENERATED SIGNATURE STUBS

/// Determine if a grid contains a chest matching the query type, and
/// return a pointer to the first such chest
/// Port of `src/obj-chest.c:chest_check:423-452`.
pub fn chest_check<'a>(
    game_data: &'a crate::types::state::GameData,
    chunk: &'a crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &'a mut crate::types::state::Rng,
    game_state: &'a mut crate::types::state::GameState,
    p: Option<&'a crate::player::types::Player>,
    grid: crate::types::misc::Loc,
    check_type: crate::types::state::OpaqueChestQuery,
) -> Option<&'a mut crate::obj::types::Object> {
    todo!()
}
/// Return the number of grids holding a chests around (or under) the character.
/// If requested, count only trapped chests.
/// Port of `src/obj-chest.c:count_chests:459-483`.
pub fn count_chests(
    game_data: &crate::types::state::GameData,
    player: &crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &mut crate::types::state::Rng,
    game_state: &mut crate::types::state::GameState,
    grid: Option<&mut crate::types::misc::Loc>,
    check_type: crate::types::state::OpaqueChestQuery,
) -> i32 {
    todo!()
}
/// Chests have traps too.
/// Port of `src/obj-chest.c:chest_trap:545-570`.
pub fn chest_trap(
    game_data: &crate::types::state::GameData,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    obj: Option<&mut crate::obj::types::Object>,
) {
    todo!()
}
/// Attempt to open the given chest at the given location
///
/// Assume there is no monster blocking the destination
///
/// Returns true if repeated commands may continue
/// Port of `src/obj-chest.c:do_cmd_open_chest:580-647`.
pub fn do_cmd_open_chest(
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
    obj: Option<&mut crate::obj::types::Object>,
) -> bool {
    todo!()
}
/// Attempt to disarm the chest at the given location
/// Assume there is no monster blocking the destination
///
/// The calculation of difficulty assumes that there are 6 types of chest
/// trap; if more are added, it will need adjusting.
///
/// Returns true if repeated commands may continue
/// Port of `src/obj-chest.c:do_cmd_disarm_chest:659-730`.
pub fn do_cmd_disarm_chest(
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
    obj: Option<&mut crate::obj::types::Object>,
) -> bool {
    todo!()
}
// END GENERATED SIGNATURE STUBS
