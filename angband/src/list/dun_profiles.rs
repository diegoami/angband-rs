//!
//! \file list-dun-profiles.h
//! \brief matches dungeon profile names to their building functions
//!
//!
//! The `DUN` entries and their argument order match the C at the pin.
//! The index constants use the C consumer's prefix and any fixed offset.

/// Number of `DUN` entries in `list-dun-profiles.h`.
pub const DUN_COUNT: usize = 9;

/// Invoke a macro on every C entry, in file order and with the same arguments.
#[macro_export]
macro_rules! list_dun_profiles_entries {
    ($m:ident) => {
        $m!("town", town);
        $m!("modified", modified);
        $m!("moria", moria);
        $m!("lair", lair);
        $m!("gauntlet", gauntlet);
        $m!("hard centre", hard_centre);
        $m!("labyrinth", labyrinth);
        $m!("cavern", cavern);
        $m!("classic", classic);
    };
}
