//! Generated C signature frame; see docs/STUBS.md.
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]
#![allow(dead_code, unused_variables)]

pub mod state;

// BEGIN GENERATED SIGNATURE STUBS

/// Usage:
///
/// angband -mstats -- [-q] [-r] [-nNNNN] [-s]
///
/// -q      Quiet mode (turn off progress messages)
/// -r      Turn on randarts
/// -nNNNN  Make NNNN runs through the dungeon (default: 1)
/// -s      Turn on no-selling
/// -Cname  Use name, case-insensitive, as the player's class.  When not set,
/// the player's class is the first class in lib/gamedata/class.txt.
/// -Rname  Use name, case-insensitive, as the player's race.  When not set,
/// the player's race is the first race in lib/gamedata/p_race.txt.
/// Port of `src/main-stats.c:init_stats:1970-2004`.
pub fn init_stats(
    game_state: &mut crate::state::GameState,
    terminals: &mut crate::state::Terminals,
    argc: i32,
    argv: Option<&mut Option<&mut std::ffi::CStr>>,
) -> angband::types::misc::Errr {
    todo!()
}
// END GENERATED SIGNATURE STUBS
