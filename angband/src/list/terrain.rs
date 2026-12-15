//!
//! \file list-terrain.h
//! \brief List the terrain (feature) types that can appear
//!
//! These are how the code and data files refer to terrain.  Any changes will
//! break savefiles.  Note that the terrain code is stored as an unsigned 8-bit
//! integer so there can be at most 256 types of terrain.  Flags below start
//! from zero on line 13, so a terrain's sequence number is its line number
//! minus 13.
//!
//!
//! The `FEAT` entries and their argument order match the C at the pin.
//! The index constants use the C consumer's prefix and any fixed offset.

/// Number of `FEAT` entries in `list-terrain.h`.
pub const FEAT_COUNT: usize = 25;

/// Invoke a macro on every C entry, in file order and with the same arguments.
#[macro_export]
macro_rules! list_terrain_entries {
    ($m:ident) => {
        $m!(NONE);
        $m!(FLOOR);
        $m!(CLOSED);
        $m!(OPEN);
        $m!(BROKEN);
        $m!(LESS);
        $m!(MORE);
        $m!(STORE_GENERAL);
        $m!(STORE_ARMOR);
        $m!(STORE_WEAPON);
        $m!(STORE_BOOK);
        $m!(STORE_ALCHEMY);
        $m!(STORE_MAGIC);
        $m!(STORE_BLACK);
        $m!(HOME);
        $m!(SECRET);
        $m!(RUBBLE);
        $m!(MAGMA);
        $m!(QUARTZ);
        $m!(MAGMA_K);
        $m!(QUARTZ_K);
        $m!(GRANITE);
        $m!(PERM);
        $m!(LAVA);
        $m!(PASS_RUBBLE);
    };
}

/// C `FEAT` value 0 from `list-terrain.h` (including any enum prefix).
pub const FEAT_NONE: i32 = 0;
/// C `FEAT` value 1 from `list-terrain.h` (including any enum prefix).
pub const FEAT_FLOOR: i32 = 1;
/// C `FEAT` value 2 from `list-terrain.h` (including any enum prefix).
pub const FEAT_CLOSED: i32 = 2;
/// C `FEAT` value 3 from `list-terrain.h` (including any enum prefix).
pub const FEAT_OPEN: i32 = 3;
/// C `FEAT` value 4 from `list-terrain.h` (including any enum prefix).
pub const FEAT_BROKEN: i32 = 4;
/// C `FEAT` value 5 from `list-terrain.h` (including any enum prefix).
pub const FEAT_LESS: i32 = 5;
/// C `FEAT` value 6 from `list-terrain.h` (including any enum prefix).
pub const FEAT_MORE: i32 = 6;
/// C `FEAT` value 7 from `list-terrain.h` (including any enum prefix).
pub const FEAT_STORE_GENERAL: i32 = 7;
/// C `FEAT` value 8 from `list-terrain.h` (including any enum prefix).
pub const FEAT_STORE_ARMOR: i32 = 8;
/// C `FEAT` value 9 from `list-terrain.h` (including any enum prefix).
pub const FEAT_STORE_WEAPON: i32 = 9;
/// C `FEAT` value 10 from `list-terrain.h` (including any enum prefix).
pub const FEAT_STORE_BOOK: i32 = 10;
/// C `FEAT` value 11 from `list-terrain.h` (including any enum prefix).
pub const FEAT_STORE_ALCHEMY: i32 = 11;
/// C `FEAT` value 12 from `list-terrain.h` (including any enum prefix).
pub const FEAT_STORE_MAGIC: i32 = 12;
/// C `FEAT` value 13 from `list-terrain.h` (including any enum prefix).
pub const FEAT_STORE_BLACK: i32 = 13;
/// C `FEAT` value 14 from `list-terrain.h` (including any enum prefix).
pub const FEAT_HOME: i32 = 14;
/// C `FEAT` value 15 from `list-terrain.h` (including any enum prefix).
pub const FEAT_SECRET: i32 = 15;
/// C `FEAT` value 16 from `list-terrain.h` (including any enum prefix).
pub const FEAT_RUBBLE: i32 = 16;
/// C `FEAT` value 17 from `list-terrain.h` (including any enum prefix).
pub const FEAT_MAGMA: i32 = 17;
/// C `FEAT` value 18 from `list-terrain.h` (including any enum prefix).
pub const FEAT_QUARTZ: i32 = 18;
/// C `FEAT` value 19 from `list-terrain.h` (including any enum prefix).
pub const FEAT_MAGMA_K: i32 = 19;
/// C `FEAT` value 20 from `list-terrain.h` (including any enum prefix).
pub const FEAT_QUARTZ_K: i32 = 20;
/// C `FEAT` value 21 from `list-terrain.h` (including any enum prefix).
pub const FEAT_GRANITE: i32 = 21;
/// C `FEAT` value 22 from `list-terrain.h` (including any enum prefix).
pub const FEAT_PERM: i32 = 22;
/// C `FEAT` value 23 from `list-terrain.h` (including any enum prefix).
pub const FEAT_LAVA: i32 = 23;
/// C `FEAT` value 24 from `list-terrain.h` (including any enum prefix).
pub const FEAT_PASS_RUBBLE: i32 = 24;
pub const FEAT_MAX: i32 = 25;
