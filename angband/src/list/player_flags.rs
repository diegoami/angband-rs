//!
//! \file list-player-flags.h
//! \brief player race and class flags
//!
//! Adjusting these flags does not break savefiles. Flags below start from 1
//! on line 14, so a flag's sequence number is its line number minus 13.
//!
//! Fields:
//! symbol - the flag name
//! additional details in player_property.txt
//!
//!
//! The `PF` entries and their argument order match the C at the pin.
//! The index constants use the C consumer's prefix and any fixed offset.

/// Number of `PF` entries in `list-player-flags.h`.
pub const PF_COUNT: usize = 18;

/// Invoke a macro on every C entry, in file order and with the same arguments.
#[macro_export]
macro_rules! list_player_flags_entries {
    ($m:ident) => {
        $m!(NONE);
        $m!(FAST_SHOT);
        $m!(BRAVERY_30);
        $m!(BLESS_WEAPON);
        $m!(ZERO_FAIL);
        $m!(BEAM);
        $m!(CHOOSE_SPELLS);
        $m!(KNOW_MUSHROOM);
        $m!(KNOW_ZAPPER);
        $m!(SEE_ORE);
        $m!(NO_MANA);
        $m!(CHARM);
        $m!(UNLIGHT);
        $m!(ROCK);
        $m!(STEAL);
        $m!(SHIELD_BASH);
        $m!(EVIL);
        $m!(COMBAT_REGEN);
    };
}

/// C `PF` value 0 from `list-player-flags.h` (including any enum prefix).
pub const PF_NONE: i32 = 0;
/// C `PF` value 1 from `list-player-flags.h` (including any enum prefix).
pub const PF_FAST_SHOT: i32 = 1;
/// C `PF` value 2 from `list-player-flags.h` (including any enum prefix).
pub const PF_BRAVERY_30: i32 = 2;
/// C `PF` value 3 from `list-player-flags.h` (including any enum prefix).
pub const PF_BLESS_WEAPON: i32 = 3;
/// C `PF` value 4 from `list-player-flags.h` (including any enum prefix).
pub const PF_ZERO_FAIL: i32 = 4;
/// C `PF` value 5 from `list-player-flags.h` (including any enum prefix).
pub const PF_BEAM: i32 = 5;
/// C `PF` value 6 from `list-player-flags.h` (including any enum prefix).
pub const PF_CHOOSE_SPELLS: i32 = 6;
/// C `PF` value 7 from `list-player-flags.h` (including any enum prefix).
pub const PF_KNOW_MUSHROOM: i32 = 7;
/// C `PF` value 8 from `list-player-flags.h` (including any enum prefix).
pub const PF_KNOW_ZAPPER: i32 = 8;
/// C `PF` value 9 from `list-player-flags.h` (including any enum prefix).
pub const PF_SEE_ORE: i32 = 9;
/// C `PF` value 10 from `list-player-flags.h` (including any enum prefix).
pub const PF_NO_MANA: i32 = 10;
/// C `PF` value 11 from `list-player-flags.h` (including any enum prefix).
pub const PF_CHARM: i32 = 11;
/// C `PF` value 12 from `list-player-flags.h` (including any enum prefix).
pub const PF_UNLIGHT: i32 = 12;
/// C `PF` value 13 from `list-player-flags.h` (including any enum prefix).
pub const PF_ROCK: i32 = 13;
/// C `PF` value 14 from `list-player-flags.h` (including any enum prefix).
pub const PF_STEAL: i32 = 14;
/// C `PF` value 15 from `list-player-flags.h` (including any enum prefix).
pub const PF_SHIELD_BASH: i32 = 15;
/// C `PF` value 16 from `list-player-flags.h` (including any enum prefix).
pub const PF_EVIL: i32 = 16;
/// C `PF` value 17 from `list-player-flags.h` (including any enum prefix).
pub const PF_COMBAT_REGEN: i32 = 17;
pub const PF_MAX: i32 = 18;
