//!
//! \file list-trap-flags.h
//! \brief trap properties
//!
//! Adjusting these flags does not break savefiles. Flags below start from 1
//! on line 13, so a flag's sequence number is its line number minus 12.
//!
//!
//!
//!
//! The `TRF` entries and their argument order match the C at the pin.
//! The index constants use the C consumer's prefix and any fixed offset.

/// Number of `TRF` entries in `list-trap-flags.h`.
pub const TRF_COUNT: usize = 15;

/// Invoke a macro on every C entry, in file order and with the same arguments.
#[macro_export]
macro_rules! list_trap_flags_entries {
    ($m:ident) => {
        $m!(NONE, "");
        $m!(GLYPH, "Is a glyph");
        $m!(TRAP, "Is a player trap");
        $m!(VISIBLE, "Is visible");
        $m!(INVISIBLE, "Is invisible");
        $m!(FLOOR, "Can be set on a floor");
        $m!(DOWN, "Takes the player down a level");
        $m!(PIT, "Moves the player onto the trap");
        $m!(ONETIME, "Disappears after being activated");
        $m!(
            MAGICAL,
            "Has magical activation (absence of this flag means physical)"
        );
        $m!(
            SAVE_THROW,
            "Allows a save from all effects by standard saving throw"
        );
        $m!(SAVE_ARMOR, "Allows a save from all effects due to AC");
        $m!(LOCK, "Is a door lock");
        $m!(DELAY, "Has a delayed effect");
        $m!(WEB, "Is a web");
    };
}

/// C `TRF` value 0 from `list-trap-flags.h` (including any enum prefix).
pub const TRF_NONE: i32 = 0;
/// C `TRF` value 1 from `list-trap-flags.h` (including any enum prefix).
pub const TRF_GLYPH: i32 = 1;
/// C `TRF` value 2 from `list-trap-flags.h` (including any enum prefix).
pub const TRF_TRAP: i32 = 2;
/// C `TRF` value 3 from `list-trap-flags.h` (including any enum prefix).
pub const TRF_VISIBLE: i32 = 3;
/// C `TRF` value 4 from `list-trap-flags.h` (including any enum prefix).
pub const TRF_INVISIBLE: i32 = 4;
/// C `TRF` value 5 from `list-trap-flags.h` (including any enum prefix).
pub const TRF_FLOOR: i32 = 5;
/// C `TRF` value 6 from `list-trap-flags.h` (including any enum prefix).
pub const TRF_DOWN: i32 = 6;
/// C `TRF` value 7 from `list-trap-flags.h` (including any enum prefix).
pub const TRF_PIT: i32 = 7;
/// C `TRF` value 8 from `list-trap-flags.h` (including any enum prefix).
pub const TRF_ONETIME: i32 = 8;
/// C `TRF` value 9 from `list-trap-flags.h` (including any enum prefix).
pub const TRF_MAGICAL: i32 = 9;
/// C `TRF` value 10 from `list-trap-flags.h` (including any enum prefix).
pub const TRF_SAVE_THROW: i32 = 10;
/// C `TRF` value 11 from `list-trap-flags.h` (including any enum prefix).
pub const TRF_SAVE_ARMOR: i32 = 11;
/// C `TRF` value 12 from `list-trap-flags.h` (including any enum prefix).
pub const TRF_LOCK: i32 = 12;
/// C `TRF` value 13 from `list-trap-flags.h` (including any enum prefix).
pub const TRF_DELAY: i32 = 13;
/// C `TRF` value 14 from `list-trap-flags.h` (including any enum prefix).
pub const TRF_WEB: i32 = 14;
pub const TRF_MAX: i32 = 15;
