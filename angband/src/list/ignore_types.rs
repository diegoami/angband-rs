//!
//! \file list-ignore-types.h
//! \brief types of object used for ignoring by quality or ego
//!
//!
//! The `ITYPE` entries and their argument order match the C at the pin.
//! The index constants use the C consumer's prefix and any fixed offset.

/// Number of `ITYPE` entries in `list-ignore-types.h`.
pub const ITYPE_COUNT: usize = 27;

/// Invoke a macro on every C entry, in file order and with the same arguments.
#[macro_export]
macro_rules! list_ignore_types_entries {
    ($m:ident) => {
        $m!(NONE, "");
        $m!(SHARP, "Sharp Melee Weapons");
        $m!(BLUNT, "Blunt Melee Weapons");
        $m!(GREAT, "Great Weapons");
        $m!(SLING, "Slings");
        $m!(BOW, "Bows");
        $m!(CROSSBOW, "Crossbows");
        $m!(SHOT, "Shots and Pebbles");
        $m!(ARROW, "Arrows");
        $m!(BOLT, "Bolts");
        $m!(ROBE, "Robes");
        $m!(BODY_ARMOR, "Body Armor");
        $m!(BASIC_DRAGON_ARMOR, "Basic Dragon Scale Mail");
        $m!(MULTI_DRAGON_ARMOR, "Multi-Hued Dragon Scale Mail");
        $m!(HIGH_DRAGON_ARMOR, "High Dragon Scale Mail");
        $m!(BALANCE_DRAGON_ARMOR, "Balance Dragon Scale Mail");
        $m!(POWER_DRAGON_ARMOR, "Power Dragon Scale Mail");
        $m!(CLOAK, "Cloaks");
        $m!(ELVEN_CLOAK, "Elven Cloaks");
        $m!(SHIELD, "Shields");
        $m!(HEADGEAR, "Headgear");
        $m!(HANDGEAR, "Handgear");
        $m!(FEET, "Footgear");
        $m!(DIGGER, "Diggers");
        $m!(RING, "Rings");
        $m!(AMULET, "Amulets");
        $m!(LIGHT, "Lights");
    };
}

/// C `ITYPE` value 0 from `list-ignore-types.h` (including any enum prefix).
pub const ITYPE_NONE: i32 = 0;
/// C `ITYPE` value 1 from `list-ignore-types.h` (including any enum prefix).
pub const ITYPE_SHARP: i32 = 1;
/// C `ITYPE` value 2 from `list-ignore-types.h` (including any enum prefix).
pub const ITYPE_BLUNT: i32 = 2;
/// C `ITYPE` value 3 from `list-ignore-types.h` (including any enum prefix).
pub const ITYPE_GREAT: i32 = 3;
/// C `ITYPE` value 4 from `list-ignore-types.h` (including any enum prefix).
pub const ITYPE_SLING: i32 = 4;
/// C `ITYPE` value 5 from `list-ignore-types.h` (including any enum prefix).
pub const ITYPE_BOW: i32 = 5;
/// C `ITYPE` value 6 from `list-ignore-types.h` (including any enum prefix).
pub const ITYPE_CROSSBOW: i32 = 6;
/// C `ITYPE` value 7 from `list-ignore-types.h` (including any enum prefix).
pub const ITYPE_SHOT: i32 = 7;
/// C `ITYPE` value 8 from `list-ignore-types.h` (including any enum prefix).
pub const ITYPE_ARROW: i32 = 8;
/// C `ITYPE` value 9 from `list-ignore-types.h` (including any enum prefix).
pub const ITYPE_BOLT: i32 = 9;
/// C `ITYPE` value 10 from `list-ignore-types.h` (including any enum prefix).
pub const ITYPE_ROBE: i32 = 10;
/// C `ITYPE` value 11 from `list-ignore-types.h` (including any enum prefix).
pub const ITYPE_BODY_ARMOR: i32 = 11;
/// C `ITYPE` value 12 from `list-ignore-types.h` (including any enum prefix).
pub const ITYPE_BASIC_DRAGON_ARMOR: i32 = 12;
/// C `ITYPE` value 13 from `list-ignore-types.h` (including any enum prefix).
pub const ITYPE_MULTI_DRAGON_ARMOR: i32 = 13;
/// C `ITYPE` value 14 from `list-ignore-types.h` (including any enum prefix).
pub const ITYPE_HIGH_DRAGON_ARMOR: i32 = 14;
/// C `ITYPE` value 15 from `list-ignore-types.h` (including any enum prefix).
pub const ITYPE_BALANCE_DRAGON_ARMOR: i32 = 15;
/// C `ITYPE` value 16 from `list-ignore-types.h` (including any enum prefix).
pub const ITYPE_POWER_DRAGON_ARMOR: i32 = 16;
/// C `ITYPE` value 17 from `list-ignore-types.h` (including any enum prefix).
pub const ITYPE_CLOAK: i32 = 17;
/// C `ITYPE` value 18 from `list-ignore-types.h` (including any enum prefix).
pub const ITYPE_ELVEN_CLOAK: i32 = 18;
/// C `ITYPE` value 19 from `list-ignore-types.h` (including any enum prefix).
pub const ITYPE_SHIELD: i32 = 19;
/// C `ITYPE` value 20 from `list-ignore-types.h` (including any enum prefix).
pub const ITYPE_HEADGEAR: i32 = 20;
/// C `ITYPE` value 21 from `list-ignore-types.h` (including any enum prefix).
pub const ITYPE_HANDGEAR: i32 = 21;
/// C `ITYPE` value 22 from `list-ignore-types.h` (including any enum prefix).
pub const ITYPE_FEET: i32 = 22;
/// C `ITYPE` value 23 from `list-ignore-types.h` (including any enum prefix).
pub const ITYPE_DIGGER: i32 = 23;
/// C `ITYPE` value 24 from `list-ignore-types.h` (including any enum prefix).
pub const ITYPE_RING: i32 = 24;
/// C `ITYPE` value 25 from `list-ignore-types.h` (including any enum prefix).
pub const ITYPE_AMULET: i32 = 25;
/// C `ITYPE` value 26 from `list-ignore-types.h` (including any enum prefix).
pub const ITYPE_LIGHT: i32 = 26;
pub const ITYPE_MAX: i32 = 27;
