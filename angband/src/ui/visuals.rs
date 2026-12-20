#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

/// Set a color cycle for a monster race. If a matching color cycle cannot be
/// found, the monster race will not be color cycled.
///
/// When this module is set up, we don't know how many monster races there will
/// be, nor is there a maximum permitted number of races. This function will
/// reallocate the \c visuals_color_cycles_by_race table as needed, using its
/// allocation increment. This table is initially created in the module init
/// function.
///
/// \param race The monster race to set the color cycle for.
/// \param group_name The group of the preferred color cycle.
/// \param cycle_name The name of the preferred color cycle.
/// Port of `src/ui-visuals.c:visuals_cycler_set_cycle_for_race:420-457`.
pub fn visuals_cycler_set_cycle_for_race(
    game_state: &crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    race: Option<&crate::mon::types::MonsterRace>,
    group_name: Option<&std::ffi::CStr>,
    cycle_name: Option<&std::ffi::CStr>,
) {
    // M3 has no UI color-cycle table. The C exits on the null table.
}

// BEGIN GENERATED SIGNATURE STUBS

/// Get an attribute for a color cycle in a color cycle group from the module
/// table.
///
/// \param group_name The color cycle group to search.
/// \param cycle_name The color cycle to use.
/// \param frame An arbitrary value used to select which color in the flicker
/// cycle to return.
/// \return An attribute in the color cycle, or \c BASIC_COLORS if an error
/// occurred.
/// Port of `src/ui-visuals.c:visuals_cycler_get_attr_for_frame:384-397`.
pub fn visuals_cycler_get_attr_for_frame(
    game_state: &crate::types::state::GameState,
    group_name: Option<&std::ffi::CStr>,
    cycle_name: Option<&std::ffi::CStr>,
    frame: usize,
) -> u8 {
    todo!()
}
/// Get an attribute from a monster race's color cycle.
///
/// \param race The race to get an attribute for.
/// \param frame An arbitrary value used to select which color in the flicker
/// cycle to return.
/// \return An attribute in the color cycle, or \c BASIC_COLORS if an error
/// occurred.
/// Port of `src/ui-visuals.c:visuals_cycler_get_attr_for_race:468-489`.
pub fn visuals_cycler_get_attr_for_race(
    race: Option<&crate::mon::types::MonsterRace>,
    frame: usize,
) -> u8 {
    todo!()
}
/// Get an attribute for the flicker cycle for a base attribute from the module
/// color table.
///
/// \param selection_attr The attribute used to select which flicker cycle to
/// use.
/// \param frame An arbitrary value used to select which color in the flicker
/// cycle to return.
/// \return An attribute in the flicker cycle, or \c BASIC_COLORS if an error
/// occurred.
/// Port of `src/ui-visuals.c:visuals_flicker_get_attr_for_frame:633-650`.
pub fn visuals_flicker_get_attr_for_frame(
    game_state: &mut crate::types::state::GameState,
    selection_attr: u8,
    frame: usize,
) -> u8 {
    todo!()
}
// END GENERATED SIGNATURE STUBS
