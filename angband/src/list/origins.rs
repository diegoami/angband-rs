//!
//! \file list-origins.h
//! \brief List of object origins
//!
//!
//! The `ORIGIN` entries and their argument order match the C at the pin.
//! The index constants use the C consumer's prefix and any fixed offset.

/// Number of `ORIGIN` entries in `list-origins.h`.
pub const ORIGIN_COUNT: usize = 26;

/// Invoke a macro on every C entry, in file order and with the same arguments.
#[macro_export]
macro_rules! list_origins_entries {
    ($m:ident) => {
        $m!(NONE, -1, "");
        $m!(FLOOR, 1, "Found lying on the floor %s");
        $m!(CHEST, 1, "Taken from a chest found %s");
        $m!(SPECIAL, 1, "Found lying on the floor of a special room %s");
        $m!(PIT, 1, "Found lying on the floor in a pit %s");
        $m!(VAULT, 1, "Found lying on the floor in a vault %s");
        $m!(LABYRINTH, 1, "Found lying on the floor of a labyrinth %s");
        $m!(CAVERN, 1, "Found lying on the floor of a cavern %s");
        $m!(RUBBLE, 1, "Found under some rubble %s");
        $m!(MIXED, -1, "");
        $m!(DROP, 2, "Dropped by %s %s");
        $m!(DROP_SPECIAL, 2, "Dropped by %s %s");
        $m!(DROP_PIT, 2, "Dropped by %s %s");
        $m!(DROP_VAULT, 2, "Dropped by %s %s");
        $m!(STATS, -1, "");
        $m!(ACQUIRE, 1, "Conjured forth by magic %s");
        $m!(STORE, 0, "Bought from a store");
        $m!(STOLEN, -1, "");
        $m!(BIRTH, 0, "An inheritance from your family");
        $m!(CHEAT, 0, "Created by debug option");
        $m!(DROP_BREED, 2, "Dropped by %s %s");
        $m!(DROP_SUMMON, 2, "Dropped by %s %s");
        $m!(DROP_UNKNOWN, 1, "Dropped by an unknown monster %s");
        $m!(DROP_POLY, 2, "Dropped by %s %s");
        $m!(DROP_MIMIC, 2, "Dropped by %s %s");
        $m!(DROP_WIZARD, 2, "Dropped by %s %s");
    };
}

/// C `ORIGIN` value 0 from `list-origins.h` (including any enum prefix).
pub const ORIGIN_NONE: i32 = 0;
/// C `ORIGIN` value 1 from `list-origins.h` (including any enum prefix).
pub const ORIGIN_FLOOR: i32 = 1;
/// C `ORIGIN` value 2 from `list-origins.h` (including any enum prefix).
pub const ORIGIN_CHEST: i32 = 2;
/// C `ORIGIN` value 3 from `list-origins.h` (including any enum prefix).
pub const ORIGIN_SPECIAL: i32 = 3;
/// C `ORIGIN` value 4 from `list-origins.h` (including any enum prefix).
pub const ORIGIN_PIT: i32 = 4;
/// C `ORIGIN` value 5 from `list-origins.h` (including any enum prefix).
pub const ORIGIN_VAULT: i32 = 5;
/// C `ORIGIN` value 6 from `list-origins.h` (including any enum prefix).
pub const ORIGIN_LABYRINTH: i32 = 6;
/// C `ORIGIN` value 7 from `list-origins.h` (including any enum prefix).
pub const ORIGIN_CAVERN: i32 = 7;
/// C `ORIGIN` value 8 from `list-origins.h` (including any enum prefix).
pub const ORIGIN_RUBBLE: i32 = 8;
/// C `ORIGIN` value 9 from `list-origins.h` (including any enum prefix).
pub const ORIGIN_MIXED: i32 = 9;
/// C `ORIGIN` value 10 from `list-origins.h` (including any enum prefix).
pub const ORIGIN_DROP: i32 = 10;
/// C `ORIGIN` value 11 from `list-origins.h` (including any enum prefix).
pub const ORIGIN_DROP_SPECIAL: i32 = 11;
/// C `ORIGIN` value 12 from `list-origins.h` (including any enum prefix).
pub const ORIGIN_DROP_PIT: i32 = 12;
/// C `ORIGIN` value 13 from `list-origins.h` (including any enum prefix).
pub const ORIGIN_DROP_VAULT: i32 = 13;
/// C `ORIGIN` value 14 from `list-origins.h` (including any enum prefix).
pub const ORIGIN_STATS: i32 = 14;
/// C `ORIGIN` value 15 from `list-origins.h` (including any enum prefix).
pub const ORIGIN_ACQUIRE: i32 = 15;
/// C `ORIGIN` value 16 from `list-origins.h` (including any enum prefix).
pub const ORIGIN_STORE: i32 = 16;
/// C `ORIGIN` value 17 from `list-origins.h` (including any enum prefix).
pub const ORIGIN_STOLEN: i32 = 17;
/// C `ORIGIN` value 18 from `list-origins.h` (including any enum prefix).
pub const ORIGIN_BIRTH: i32 = 18;
/// C `ORIGIN` value 19 from `list-origins.h` (including any enum prefix).
pub const ORIGIN_CHEAT: i32 = 19;
/// C `ORIGIN` value 20 from `list-origins.h` (including any enum prefix).
pub const ORIGIN_DROP_BREED: i32 = 20;
/// C `ORIGIN` value 21 from `list-origins.h` (including any enum prefix).
pub const ORIGIN_DROP_SUMMON: i32 = 21;
/// C `ORIGIN` value 22 from `list-origins.h` (including any enum prefix).
pub const ORIGIN_DROP_UNKNOWN: i32 = 22;
/// C `ORIGIN` value 23 from `list-origins.h` (including any enum prefix).
pub const ORIGIN_DROP_POLY: i32 = 23;
/// C `ORIGIN` value 24 from `list-origins.h` (including any enum prefix).
pub const ORIGIN_DROP_MIMIC: i32 = 24;
/// C `ORIGIN` value 25 from `list-origins.h` (including any enum prefix).
pub const ORIGIN_DROP_WIZARD: i32 = 25;
pub const ORIGIN_MAX: i32 = 26;
