//!
//! \file list-equip-slots.h
//! \brief types of slot for equipment
//!
//! Fields:
//! slot - The index name of the slot
//! acid_v - whether equipment in the slot needs checking for acid damage
//! name - whether the actual item name is mentioned when things happen to it
//! mention - description for when the slot is mentioned briefly
//! heavy describe - description for when the slot item is too heavy
//! describe - description for when the slot is described at length
//!
//!
//! The `EQUIP` entries and their argument order match the C at the pin.
//! The index constants use the C consumer's prefix and any fixed offset.

/// Number of `EQUIP` entries in `list-equip-slots.h`.
pub const EQUIP_COUNT: usize = 12;

/// Invoke a macro on every C entry, in file order and with the same arguments.
#[macro_export]
macro_rules! list_equip_slots_entries {
    ($m:ident) => {
        $m!(NONE, false, false, "", "", "");
        $m!(
            WEAPON,
            false,
            false,
            "Wielding",
            "just lifting",
            "attacking monsters with"
        );
        $m!(
            BOW,
            false,
            false,
            "Shooting",
            "just holding",
            "shooting missiles with"
        );
        $m!(RING, false, true, "On %s", "", "wearing on your %s");
        $m!(
            AMULET,
            false,
            true,
            "Around %s",
            "",
            "wearing around your %s"
        );
        $m!(
            LIGHT,
            false,
            false,
            "Light source",
            "",
            "using to light your way"
        );
        $m!(BODY_ARMOR, true, true, "On %s", "", "wearing on your %s");
        $m!(CLOAK, true, true, "On %s", "", "wearing on your %s");
        $m!(SHIELD, true, true, "On %s", "", "wearing on your %s");
        $m!(HAT, true, true, "On %s", "", "wearing on your %s");
        $m!(GLOVES, true, true, "On %s", "", "wearing on your %s");
        $m!(BOOTS, true, true, "On %s", "", "wearing on your %s");
    };
}

/// C `EQUIP` value 0 from `list-equip-slots.h` (including any enum prefix).
pub const EQUIP_NONE: i32 = 0;
/// C `EQUIP` value 1 from `list-equip-slots.h` (including any enum prefix).
pub const EQUIP_WEAPON: i32 = 1;
/// C `EQUIP` value 2 from `list-equip-slots.h` (including any enum prefix).
pub const EQUIP_BOW: i32 = 2;
/// C `EQUIP` value 3 from `list-equip-slots.h` (including any enum prefix).
pub const EQUIP_RING: i32 = 3;
/// C `EQUIP` value 4 from `list-equip-slots.h` (including any enum prefix).
pub const EQUIP_AMULET: i32 = 4;
/// C `EQUIP` value 5 from `list-equip-slots.h` (including any enum prefix).
pub const EQUIP_LIGHT: i32 = 5;
/// C `EQUIP` value 6 from `list-equip-slots.h` (including any enum prefix).
pub const EQUIP_BODY_ARMOR: i32 = 6;
/// C `EQUIP` value 7 from `list-equip-slots.h` (including any enum prefix).
pub const EQUIP_CLOAK: i32 = 7;
/// C `EQUIP` value 8 from `list-equip-slots.h` (including any enum prefix).
pub const EQUIP_SHIELD: i32 = 8;
/// C `EQUIP` value 9 from `list-equip-slots.h` (including any enum prefix).
pub const EQUIP_HAT: i32 = 9;
/// C `EQUIP` value 10 from `list-equip-slots.h` (including any enum prefix).
pub const EQUIP_GLOVES: i32 = 10;
/// C `EQUIP` value 11 from `list-equip-slots.h` (including any enum prefix).
pub const EQUIP_BOOTS: i32 = 11;
pub const EQUIP_MAX: i32 = 12;
