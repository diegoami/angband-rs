#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// USE_STATS
/// Port of `src/wiz-stats.c:stats_are_enabled:3856-3860`.
pub fn stats_are_enabled(
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
) -> bool {
    todo!()
}
/// Port of `src/wiz-stats.c:stats_collect:3862-3864`.
pub fn stats_collect(nsim: i32, simtype: i32) {
    todo!()
}
/// Port of `src/wiz-stats.c:disconnect_stats:3866-3868`.
pub fn disconnect_stats(nsim: i32, stop_on_disconnect: bool) {
    todo!()
}
/// Port of `src/wiz-stats.c:pit_stats:3870-3872`.
pub fn pit_stats(nsim: i32, pittype: i32, depth_min: i32, depth_max: i32) {
    todo!()
}
/// Visit all grids in a chunk and report requested counts.
/// \param c Is the chunk to use.
/// \param gpreds Is a n_gpred element array.  For each element in the array,
/// the in_vault_count, in_room_count, and in_other_count fields are set to
/// zero at the start of this function.  Then for each grid in the chunk where
/// the pred field evaluates to be true, the following is done: if
/// square_isvault() is also true for that grid, in_vault_count is incremented;
/// if square_isvault() is not true but square_isroom() is true for that grid,
/// in_room_count is incremented; if both square_isvault() and square_isroom()
/// ar false for that grid, in_other_count is incremented.
/// \param n_gpred Is the number of elements in gpreds.
/// \param npreds Is a n_npred element array.  For each element in the array,
/// all elmeents of vault_histogram, room_histogram, and other_histogram are
/// set to zero as the start of this function.  Then for each grid in the chunk
/// where the pred field evaluates to be true, count the number of immediate
/// neighbors where the neigh field evaluates to be true.  If square_isvault()
/// is true for the grid, increment the vault_histogram element corresponding to
/// that count; if square_isvault() is not true but square_isroom() is true for
/// the grid, increment the room_histogram element correspoding to that count;
/// if both square_isvault() and square_isroom() are false for the grid,
/// increment the other_histogram element corresponding to that count.
/// \param n_npred Is the number of elements in npreds.
/// Port of `src/wiz-stats.c:stat_grid_counter:3899-3978`.
pub fn stat_grid_counter(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    gpreds: Option<&mut crate::types::state::OpaqueGridCounterPred>,
    n_gpred: i32,
    npreds: Option<&mut crate::types::state::OpaqueNeighborCounterPred>,
    n_npred: i32,
) {
    todo!()
}
/// Use stat_grid_counter() to get the grid counts and immediate neighborhood
/// characteristics most likely to be useful for assessing map quality and
/// balance.
/// \param c Is the chunk to use.
/// \param counts Is a three element array of the count structures.  The first
/// element will hold the count of the features in vaults.  The second element
/// will hold the count of the features in rooms that are not also vaults.  The
/// third element will hold the count of features that are neither in vaults nor
/// rooms.  For all three, the traversable_neighbor_histogram field has the
/// histogram of the number of immediate neighbors that are fairly easily
/// traversed by the player (square_ispassable(), square_isdoor(), or
/// square_isrubble()) for all easily traversable grids in the respective
/// category (vault, room, other).  For the other category, that's a measure of
/// how often corridors bend, intersect, or bunch up into wide corridors.
/// Port of `src/wiz-stats.c:stat_grid_counter_simple:4028-4106`.
pub fn stat_grid_counter_simple(
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    counts: Option<&mut crate::types::state::OpaqueGridCounts>,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
