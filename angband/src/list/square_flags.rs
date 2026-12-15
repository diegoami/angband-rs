//!
//! \file list-square-flags.h
//! \brief special grid flags
//!
//! Adding flags to the end will not break savefiles (the added flags will be
//! read but not used when a savefile is loaded into an older version);
//! inserting into, deleting, or rearranging the existing flags will break
//! savefiles.  Flags below start from 1 on line 14, so a flag's sequence
//! number is its line number minus 13.
//!
//!
//! The `SQUARE` entries and their argument order match the C at the pin.
//! The index constants use the C consumer's prefix and any fixed offset.

/// Number of `SQUARE` entries in `list-square-flags.h`.
pub const SQUARE_COUNT: usize = 22;

/// Invoke a macro on every C entry, in file order and with the same arguments.
#[macro_export]
macro_rules! list_square_flags_entries {
    ($m:ident) => {
        $m!(NONE, "");
        $m!(MARK, "memorized feature");
        $m!(GLOW, "self-illuminating");
        $m!(VAULT, "part of a vault");
        $m!(ROOM, "part of a room");
        $m!(SEEN, "seen flag");
        $m!(VIEW, "view flag");
        $m!(WASSEEN, "previously seen (during update)");
        $m!(FEEL, "hidden points to trigger feelings");
        $m!(TRAP, "square containing a known trap");
        $m!(INVIS, "square containing an unknown trap");
        $m!(WALL_INNER, "inner wall generation flag");
        $m!(WALL_OUTER, "outer wall generation flag");
        $m!(WALL_SOLID, "solid wall generation flag");
        $m!(MON_RESTRICT, "no random monster flag");
        $m!(NO_TELEPORT, "player can't teleport from this square");
        $m!(NO_MAP, "square can't be magically mapped");
        $m!(NO_ESP, "telepathy doesn't work on this square");
        $m!(PROJECT, "marked for projection processing");
        $m!(DTRAP, "trap detected square");
        $m!(NO_STAIRS, "square is not suitable for placing stairs");
        $m!(
            CLOSE_PLAYER,
            "square is seen and in player's light radius or UNLIGHT detection radius"
        );
    };
}

/// C `SQUARE` value 0 from `list-square-flags.h` (including any enum prefix).
pub const SQUARE_NONE: i32 = 0;
/// C `SQUARE` value 1 from `list-square-flags.h` (including any enum prefix).
pub const SQUARE_MARK: i32 = 1;
/// C `SQUARE` value 2 from `list-square-flags.h` (including any enum prefix).
pub const SQUARE_GLOW: i32 = 2;
/// C `SQUARE` value 3 from `list-square-flags.h` (including any enum prefix).
pub const SQUARE_VAULT: i32 = 3;
/// C `SQUARE` value 4 from `list-square-flags.h` (including any enum prefix).
pub const SQUARE_ROOM: i32 = 4;
/// C `SQUARE` value 5 from `list-square-flags.h` (including any enum prefix).
pub const SQUARE_SEEN: i32 = 5;
/// C `SQUARE` value 6 from `list-square-flags.h` (including any enum prefix).
pub const SQUARE_VIEW: i32 = 6;
/// C `SQUARE` value 7 from `list-square-flags.h` (including any enum prefix).
pub const SQUARE_WASSEEN: i32 = 7;
/// C `SQUARE` value 8 from `list-square-flags.h` (including any enum prefix).
pub const SQUARE_FEEL: i32 = 8;
/// C `SQUARE` value 9 from `list-square-flags.h` (including any enum prefix).
pub const SQUARE_TRAP: i32 = 9;
/// C `SQUARE` value 10 from `list-square-flags.h` (including any enum prefix).
pub const SQUARE_INVIS: i32 = 10;
/// C `SQUARE` value 11 from `list-square-flags.h` (including any enum prefix).
pub const SQUARE_WALL_INNER: i32 = 11;
/// C `SQUARE` value 12 from `list-square-flags.h` (including any enum prefix).
pub const SQUARE_WALL_OUTER: i32 = 12;
/// C `SQUARE` value 13 from `list-square-flags.h` (including any enum prefix).
pub const SQUARE_WALL_SOLID: i32 = 13;
/// C `SQUARE` value 14 from `list-square-flags.h` (including any enum prefix).
pub const SQUARE_MON_RESTRICT: i32 = 14;
/// C `SQUARE` value 15 from `list-square-flags.h` (including any enum prefix).
pub const SQUARE_NO_TELEPORT: i32 = 15;
/// C `SQUARE` value 16 from `list-square-flags.h` (including any enum prefix).
pub const SQUARE_NO_MAP: i32 = 16;
/// C `SQUARE` value 17 from `list-square-flags.h` (including any enum prefix).
pub const SQUARE_NO_ESP: i32 = 17;
/// C `SQUARE` value 18 from `list-square-flags.h` (including any enum prefix).
pub const SQUARE_PROJECT: i32 = 18;
/// C `SQUARE` value 19 from `list-square-flags.h` (including any enum prefix).
pub const SQUARE_DTRAP: i32 = 19;
/// C `SQUARE` value 20 from `list-square-flags.h` (including any enum prefix).
pub const SQUARE_NO_STAIRS: i32 = 20;
/// C `SQUARE` value 21 from `list-square-flags.h` (including any enum prefix).
pub const SQUARE_CLOSE_PLAYER: i32 = 21;
