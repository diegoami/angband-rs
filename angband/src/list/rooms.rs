//!
//! \file list-rooms.h
//! \brief matches dungeon room names to their building functions
//!
//! Fields:
//! name: name as appears in edit files
//! rows: Maximum number of rows (for vaults)
//! cols: Maximum number of columns (for vaults)
//! builder: name of room building function (with build_ prepended)
//!
//!
//! The `ROOM` entries and their argument order match the C at the pin.
//! The index constants use the C consumer's prefix and any fixed offset.

/// Number of `ROOM` entries in `list-rooms.h`.
pub const ROOM_COUNT: usize = 19;

/// Invoke a macro on every C entry, in file order and with the same arguments.
#[macro_export]
macro_rules! list_rooms_entries {
    ($m:ident) => {
        $m!("staircase room", 0, 0, staircase);
        $m!("simple room", 0, 0, simple);
        $m!("moria room", 0, 0, moria);
        $m!("large room", 0, 0, large);
        $m!("crossed room", 0, 0, crossed);
        $m!("circular room", 0, 0, circular);
        $m!("overlap room", 0, 0, overlap);
        $m!("room template", 11, 33, template);
        $m!("Interesting room", 40, 50, interesting);
        $m!("monster pit", 0, 0, pit);
        $m!("monster nest", 0, 0, nest);
        $m!("huge room", 0, 0, huge);
        $m!("room of chambers", 0, 0, room_of_chambers);
        $m!("Lesser vault", 22, 22, lesser_vault);
        $m!("Medium vault", 22, 33, medium_vault);
        $m!("Greater vault", 44, 66, greater_vault);
        $m!("Lesser vault (new)", 22, 22, lesser_new_vault);
        $m!("Medium vault (new)", 22, 33, medium_new_vault);
        $m!("Greater vault (new)", 44, 66, greater_new_vault);
    };
}
