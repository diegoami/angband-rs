//!
//! \file list-elements.h
//! \brief Elements used in spells and other attacks.
//!
//!
//! The `ELEM` entries and their argument order match the C at the pin.
//! The index constants use the C consumer's prefix and any fixed offset.

/// Number of `ELEM` entries in `list-elements.h`.
pub const ELEM_COUNT: usize = 25;

/// Invoke a macro on every C entry, in file order and with the same arguments.
#[macro_export]
macro_rules! list_elements_entries {
    ($m:ident) => {
        $m!(ACID);
        $m!(ELEC);
        $m!(FIRE);
        $m!(COLD);
        $m!(POIS);
        $m!(LIGHT);
        $m!(DARK);
        $m!(SOUND);
        $m!(SHARD);
        $m!(NEXUS);
        $m!(NETHER);
        $m!(CHAOS);
        $m!(DISEN);
        $m!(WATER);
        $m!(ICE);
        $m!(GRAVITY);
        $m!(INERTIA);
        $m!(FORCE);
        $m!(TIME);
        $m!(PLASMA);
        $m!(METEOR);
        $m!(MISSILE);
        $m!(MANA);
        $m!(HOLY_ORB);
        $m!(ARROW);
    };
}

/// C `ELEM` value 0 from `list-elements.h` (including any enum prefix).
pub const ELEM_ACID: i32 = 0;
/// C `ELEM` value 1 from `list-elements.h` (including any enum prefix).
pub const ELEM_ELEC: i32 = 1;
/// C `ELEM` value 2 from `list-elements.h` (including any enum prefix).
pub const ELEM_FIRE: i32 = 2;
/// C `ELEM` value 3 from `list-elements.h` (including any enum prefix).
pub const ELEM_COLD: i32 = 3;
/// C `ELEM` value 4 from `list-elements.h` (including any enum prefix).
pub const ELEM_POIS: i32 = 4;
/// C `ELEM` value 5 from `list-elements.h` (including any enum prefix).
pub const ELEM_LIGHT: i32 = 5;
/// C `ELEM` value 6 from `list-elements.h` (including any enum prefix).
pub const ELEM_DARK: i32 = 6;
/// C `ELEM` value 7 from `list-elements.h` (including any enum prefix).
pub const ELEM_SOUND: i32 = 7;
/// C `ELEM` value 8 from `list-elements.h` (including any enum prefix).
pub const ELEM_SHARD: i32 = 8;
/// C `ELEM` value 9 from `list-elements.h` (including any enum prefix).
pub const ELEM_NEXUS: i32 = 9;
/// C `ELEM` value 10 from `list-elements.h` (including any enum prefix).
pub const ELEM_NETHER: i32 = 10;
/// C `ELEM` value 11 from `list-elements.h` (including any enum prefix).
pub const ELEM_CHAOS: i32 = 11;
/// C `ELEM` value 12 from `list-elements.h` (including any enum prefix).
pub const ELEM_DISEN: i32 = 12;
/// C `ELEM` value 13 from `list-elements.h` (including any enum prefix).
pub const ELEM_WATER: i32 = 13;
/// C `ELEM` value 14 from `list-elements.h` (including any enum prefix).
pub const ELEM_ICE: i32 = 14;
/// C `ELEM` value 15 from `list-elements.h` (including any enum prefix).
pub const ELEM_GRAVITY: i32 = 15;
/// C `ELEM` value 16 from `list-elements.h` (including any enum prefix).
pub const ELEM_INERTIA: i32 = 16;
/// C `ELEM` value 17 from `list-elements.h` (including any enum prefix).
pub const ELEM_FORCE: i32 = 17;
/// C `ELEM` value 18 from `list-elements.h` (including any enum prefix).
pub const ELEM_TIME: i32 = 18;
/// C `ELEM` value 19 from `list-elements.h` (including any enum prefix).
pub const ELEM_PLASMA: i32 = 19;
/// C `ELEM` value 20 from `list-elements.h` (including any enum prefix).
pub const ELEM_METEOR: i32 = 20;
/// C `ELEM` value 21 from `list-elements.h` (including any enum prefix).
pub const ELEM_MISSILE: i32 = 21;
/// C `ELEM` value 22 from `list-elements.h` (including any enum prefix).
pub const ELEM_MANA: i32 = 22;
/// C `ELEM` value 23 from `list-elements.h` (including any enum prefix).
pub const ELEM_HOLY_ORB: i32 = 23;
/// C `ELEM` value 24 from `list-elements.h` (including any enum prefix).
pub const ELEM_ARROW: i32 = 24;
pub const ELEM_MAX: i32 = 25;
