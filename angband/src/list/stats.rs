//!
//! \file src/list-stats.h
//! \brief player stats
//!
//! Changing stat order or making new ones will break savefiles. Stats
//! below start from 0 on line 14, so a stat's sequence number is its line
//! number minus 14.
//!
//! Each stat has a matching sustain in src/list-object-flags.h, which should
//! be at the same index in that file as the stat in this file.
//!
//! Stat properties are defined in lib/gamedata/object_property.txt
//!
//!
//! The `STAT` entries and their argument order match the C at the pin.
//! The index constants use the C consumer's prefix and any fixed offset.

/// Number of `STAT` entries in `list-stats.h`.
pub const STAT_COUNT: usize = 5;

/// Invoke a macro on every C entry, in file order and with the same arguments.
#[macro_export]
macro_rules! list_stats_entries {
    ($m:ident) => {
        $m!(STR);
        $m!(INT);
        $m!(WIS);
        $m!(DEX);
        $m!(CON);
    };
}

/// C `STAT` value 0 from `list-stats.h` (including any enum prefix).
pub const STAT_STR: i32 = 0;
/// C `STAT` value 1 from `list-stats.h` (including any enum prefix).
pub const STAT_INT: i32 = 1;
/// C `STAT` value 2 from `list-stats.h` (including any enum prefix).
pub const STAT_WIS: i32 = 2;
/// C `STAT` value 3 from `list-stats.h` (including any enum prefix).
pub const STAT_DEX: i32 = 3;
/// C `STAT` value 4 from `list-stats.h` (including any enum prefix).
pub const STAT_CON: i32 = 4;
pub const STAT_MAX: i32 = 5;
