//!
//! \file list-object-modifiers.h
//! \brief object modifiers (plusses and minuses) for all objects
//!
//! Changing modifier order will break savefiles. Modifiers
//! below start from 5 on line 11, so a modifier's sequence number is its line
//! number minus 6.
//!
//! Modifier properties are defined in lib/gamedata/object_property.txt
//!
//!
//! The `OBJ_MOD` entries and their argument order match the C at the pin.
//! The index constants use the C consumer's prefix and any fixed offset.

/// Number of `OBJ_MOD` entries in `list-object-modifiers.h`.
pub const OBJ_MOD_COUNT: usize = 11;

/// Invoke a macro on every C entry, in file order and with the same arguments.
#[macro_export]
macro_rules! list_object_modifiers_entries {
    ($m:ident) => {
        $m!(STEALTH);
        $m!(SEARCH);
        $m!(INFRA);
        $m!(TUNNEL);
        $m!(SPEED);
        $m!(BLOWS);
        $m!(SHOTS);
        $m!(MIGHT);
        $m!(LIGHT);
        $m!(DAM_RED);
        $m!(MOVES);
    };
}

pub const OBJ_MOD_STR: i32 = 0;
pub const OBJ_MOD_INT: i32 = 1;
pub const OBJ_MOD_WIS: i32 = 2;
pub const OBJ_MOD_DEX: i32 = 3;
pub const OBJ_MOD_CON: i32 = 4;
/// C `OBJ_MOD` value 5 from `list-object-modifiers.h` (including any enum prefix).
pub const OBJ_MOD_STEALTH: i32 = 5;
/// C `OBJ_MOD` value 6 from `list-object-modifiers.h` (including any enum prefix).
pub const OBJ_MOD_SEARCH: i32 = 6;
/// C `OBJ_MOD` value 7 from `list-object-modifiers.h` (including any enum prefix).
pub const OBJ_MOD_INFRA: i32 = 7;
/// C `OBJ_MOD` value 8 from `list-object-modifiers.h` (including any enum prefix).
pub const OBJ_MOD_TUNNEL: i32 = 8;
/// C `OBJ_MOD` value 9 from `list-object-modifiers.h` (including any enum prefix).
pub const OBJ_MOD_SPEED: i32 = 9;
/// C `OBJ_MOD` value 10 from `list-object-modifiers.h` (including any enum prefix).
pub const OBJ_MOD_BLOWS: i32 = 10;
/// C `OBJ_MOD` value 11 from `list-object-modifiers.h` (including any enum prefix).
pub const OBJ_MOD_SHOTS: i32 = 11;
/// C `OBJ_MOD` value 12 from `list-object-modifiers.h` (including any enum prefix).
pub const OBJ_MOD_MIGHT: i32 = 12;
/// C `OBJ_MOD` value 13 from `list-object-modifiers.h` (including any enum prefix).
pub const OBJ_MOD_LIGHT: i32 = 13;
/// C `OBJ_MOD` value 14 from `list-object-modifiers.h` (including any enum prefix).
pub const OBJ_MOD_DAM_RED: i32 = 14;
/// C `OBJ_MOD` value 15 from `list-object-modifiers.h` (including any enum prefix).
pub const OBJ_MOD_MOVES: i32 = 15;
pub const OBJ_MOD_MAX: i32 = 16;
