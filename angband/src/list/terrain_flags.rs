//!
//! \file list-terrain-flags.h
//! \brief monster race blow effects
//!
//! Adjusting these flags does not break savefiles. Flags below start from 1
//! on line 13, so a flag's sequence number is its line number minus 12.
//!
//!
//!
//!
//! The `TF` entries and their argument order match the C at the pin.
//! The index constants use the C consumer's prefix and any fixed offset.

/// Number of `TF` entries in `list-terrain-flags.h`.
pub const TF_COUNT: usize = 32;

/// Invoke a macro on every C entry, in file order and with the same arguments.
#[macro_export]
macro_rules! list_terrain_flags_entries {
    ($m:ident) => {
        $m!(NONE, "");
        $m!(LOS, "Allows line of sight");
        $m!(PROJECT, "Allows projections to pass through");
        $m!(PASSABLE, "Can be passed through by all creatures");
        $m!(INTERESTING, "Is noticed on looking around");
        $m!(PERMANENT, "Is permanent");
        $m!(EASY, "Is easily passed through");
        $m!(TRAP, "Can hold a trap");
        $m!(NO_SCENT, "Cannot store scent");
        $m!(NO_FLOW, "No flow through");
        $m!(OBJECT, "Can hold objects");
        $m!(TORCH, "Becomes bright when torch-lit");
        $m!(HIDDEN, "Can be found by searching");
        $m!(GOLD, "Contains treasure");
        $m!(CLOSABLE, "Can be closed");
        $m!(FLOOR, "Is a clear floor");
        $m!(WALL, "Is a solid wall");
        $m!(ROCK, "Is rocky");
        $m!(GRANITE, "Is a granite rock wall");
        $m!(DOOR_ANY, "Is any door");
        $m!(DOOR_CLOSED, "Is a closed door");
        $m!(SHOP, "Is a shop");
        $m!(DOOR_JAMMED, "Is a jammed door");
        $m!(DOOR_LOCKED, "Is a locked door");
        $m!(MAGMA, "Is a magma seam");
        $m!(QUARTZ, "Is a quartz seam");
        $m!(STAIR, "Is a stair");
        $m!(UPSTAIR, "Is an up staircase");
        $m!(DOWNSTAIR, "Is a down staircase");
        $m!(SMOOTH, "Should have smooth boundaries");
        $m!(BRIGHT, "Is internally lit");
        $m!(FIERY, "Is fire-based");
    };
}

/// C `TF` value 0 from `list-terrain-flags.h` (including any enum prefix).
pub const TF_NONE: i32 = 0;
/// C `TF` value 1 from `list-terrain-flags.h` (including any enum prefix).
pub const TF_LOS: i32 = 1;
/// C `TF` value 2 from `list-terrain-flags.h` (including any enum prefix).
pub const TF_PROJECT: i32 = 2;
/// C `TF` value 3 from `list-terrain-flags.h` (including any enum prefix).
pub const TF_PASSABLE: i32 = 3;
/// C `TF` value 4 from `list-terrain-flags.h` (including any enum prefix).
pub const TF_INTERESTING: i32 = 4;
/// C `TF` value 5 from `list-terrain-flags.h` (including any enum prefix).
pub const TF_PERMANENT: i32 = 5;
/// C `TF` value 6 from `list-terrain-flags.h` (including any enum prefix).
pub const TF_EASY: i32 = 6;
/// C `TF` value 7 from `list-terrain-flags.h` (including any enum prefix).
pub const TF_TRAP: i32 = 7;
/// C `TF` value 8 from `list-terrain-flags.h` (including any enum prefix).
pub const TF_NO_SCENT: i32 = 8;
/// C `TF` value 9 from `list-terrain-flags.h` (including any enum prefix).
pub const TF_NO_FLOW: i32 = 9;
/// C `TF` value 10 from `list-terrain-flags.h` (including any enum prefix).
pub const TF_OBJECT: i32 = 10;
/// C `TF` value 11 from `list-terrain-flags.h` (including any enum prefix).
pub const TF_TORCH: i32 = 11;
/// C `TF` value 12 from `list-terrain-flags.h` (including any enum prefix).
pub const TF_HIDDEN: i32 = 12;
/// C `TF` value 13 from `list-terrain-flags.h` (including any enum prefix).
pub const TF_GOLD: i32 = 13;
/// C `TF` value 14 from `list-terrain-flags.h` (including any enum prefix).
pub const TF_CLOSABLE: i32 = 14;
/// C `TF` value 15 from `list-terrain-flags.h` (including any enum prefix).
pub const TF_FLOOR: i32 = 15;
/// C `TF` value 16 from `list-terrain-flags.h` (including any enum prefix).
pub const TF_WALL: i32 = 16;
/// C `TF` value 17 from `list-terrain-flags.h` (including any enum prefix).
pub const TF_ROCK: i32 = 17;
/// C `TF` value 18 from `list-terrain-flags.h` (including any enum prefix).
pub const TF_GRANITE: i32 = 18;
/// C `TF` value 19 from `list-terrain-flags.h` (including any enum prefix).
pub const TF_DOOR_ANY: i32 = 19;
/// C `TF` value 20 from `list-terrain-flags.h` (including any enum prefix).
pub const TF_DOOR_CLOSED: i32 = 20;
/// C `TF` value 21 from `list-terrain-flags.h` (including any enum prefix).
pub const TF_SHOP: i32 = 21;
/// C `TF` value 22 from `list-terrain-flags.h` (including any enum prefix).
pub const TF_DOOR_JAMMED: i32 = 22;
/// C `TF` value 23 from `list-terrain-flags.h` (including any enum prefix).
pub const TF_DOOR_LOCKED: i32 = 23;
/// C `TF` value 24 from `list-terrain-flags.h` (including any enum prefix).
pub const TF_MAGMA: i32 = 24;
/// C `TF` value 25 from `list-terrain-flags.h` (including any enum prefix).
pub const TF_QUARTZ: i32 = 25;
/// C `TF` value 26 from `list-terrain-flags.h` (including any enum prefix).
pub const TF_STAIR: i32 = 26;
/// C `TF` value 27 from `list-terrain-flags.h` (including any enum prefix).
pub const TF_UPSTAIR: i32 = 27;
/// C `TF` value 28 from `list-terrain-flags.h` (including any enum prefix).
pub const TF_DOWNSTAIR: i32 = 28;
/// C `TF` value 29 from `list-terrain-flags.h` (including any enum prefix).
pub const TF_SMOOTH: i32 = 29;
/// C `TF` value 30 from `list-terrain-flags.h` (including any enum prefix).
pub const TF_BRIGHT: i32 = 30;
/// C `TF` value 31 from `list-terrain-flags.h` (including any enum prefix).
pub const TF_FIERY: i32 = 31;
pub const TF_MAX: i32 = 32;
