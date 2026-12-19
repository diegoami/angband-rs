#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

/// Port of `src/mon-timed.c:mon_timed_name_to_idx:61-69`.
pub fn mon_timed_name_to_idx(name: Option<&std::ffi::CStr>) -> i32 {
    use crate::list::mon_timed::{MON_TMD_COUNT, MON_TMD_MAX};

    const NAMES: [&str; MON_TMD_COUNT] = {
        let mut names = [""; MON_TMD_COUNT];
        let mut index = 0;
        macro_rules! add_name {
            ($name:ident, $($metadata:tt)*) => {
                names[index] = stringify!($name);
                index += 1;
            };
        }
        crate::list_mon_timed_entries!(add_name);
        assert!(index == MON_TMD_COUNT);
        names
    };
    let Some(name) = name else {
        return -1;
    };
    NAMES[..MON_TMD_MAX as usize]
        .iter()
        .position(|candidate| name.to_bytes() == candidate.as_bytes())
        .map_or(-1, |index| index as i32)
}

#[test]
fn monster_timed_name_lookup_matches_the_pinned_list() {
    use crate::list::mon_timed::{MON_TMD_CHANGED, MON_TMD_SLEEP};

    assert_eq!(mon_timed_name_to_idx(Some(c"SLEEP")), MON_TMD_SLEEP);
    assert_eq!(mon_timed_name_to_idx(Some(c"CHANGED")), MON_TMD_CHANGED);
    assert_eq!(mon_timed_name_to_idx(Some(c"sleep")), -1);
    assert_eq!(mon_timed_name_to_idx(Some(c"MAX")), -1);
}

// BEGIN GENERATED SIGNATURE STUBS

/// Increases the timed effect `effect_type` by `timer`.
///
/// Calculates the new timer, then passes that to mon_set_timed().
/// Note that each effect has a maximum number of turns it can be active for.
/// If this function would put an effect timer over that cap, it sets it for
/// that cap instead.
///
/// Returns true if the monster's timer changed.
/// Port of `src/mon-timed.c:mon_inc_timed:243-279`.
pub fn mon_inc_timed(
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
    mon: Option<&mut crate::mon::types::Monster>,
    effect_type: i32,
    timer: i32,
    flag: i32,
) -> bool {
    todo!()
}
/// Decreases the timed effect `effect_type` by `timer`.
///
/// Calculates the new timer, then passes that to mon_set_timed().
/// If a timer would be set to a negative number, it is set to 0 instead.
/// Note that decreasing a timed effect should never fail.
///
/// Returns true if the monster's timer changed.
/// Port of `src/mon-timed.c:mon_dec_timed:290-302`.
pub fn mon_dec_timed(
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
    mon: Option<&mut crate::mon::types::Monster>,
    effect_type: i32,
    timer: i32,
    flag: i32,
) -> bool {
    todo!()
}
/// Clears the timed effect `effect_type`.
///
/// Returns true if the monster's timer was changed.
/// Port of `src/mon-timed.c:mon_clear_timed:309-319`.
pub fn mon_clear_timed(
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
    mon: Option<&mut crate::mon::types::Monster>,
    effect_type: i32,
    flag: i32,
) -> bool {
    todo!()
}
/// The level at which an effect is affecting a monster.
/// Levels range from 0 (unaffected) to 5 (maximum effect).
/// Port of `src/mon-timed.c:monster_effect_level:325-330`.
pub fn monster_effect_level(mon: Option<&crate::mon::types::Monster>, effect_type: i32) -> i32 {
    todo!()
}
// END GENERATED SIGNATURE STUBS
