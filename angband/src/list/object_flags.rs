//!
//! \file list-object-flags.h
//! \brief object flags for all objects
//!
//! Changing flag order will break savefiles. Flags
//! below start from 1 on line 17, so a flag's sequence number is its line
//! number minus 16.
//!
//! Each sustain flag (SUST_*) has a matching stat in src/list-stats.h,
//! which should be at the same index in that file as the sustain in this file.
//!
//! The second argument to OF is the label used in the debugging commands
//! object flag display.  At most the first five characters are used.
//!
//! Flag properties are defined in lib/gamedata/object_property.txt
//!
//!
//! The `OF` entries and their argument order match the C at the pin.
//! The index constants use the C consumer's prefix and any fixed offset.

/// Number of `OF` entries in `list-object-flags.h`.
pub const OF_COUNT: usize = 39;

/// Invoke a macro on every C entry, in file order and with the same arguments.
#[macro_export]
macro_rules! list_object_flags_entries {
    ($m:ident) => {
        $m!(SUST_STR, " sStr");
        $m!(SUST_INT, " sInt");
        $m!(SUST_WIS, " sWis");
        $m!(SUST_DEX, " sDex");
        $m!(SUST_CON, " sCon");
        $m!(PROT_FEAR, "pFear");
        $m!(PROT_BLIND, "pBlnd");
        $m!(PROT_CONF, "pConf");
        $m!(PROT_STUN, "pStun");
        $m!(SLOW_DIGEST, "S.Dig");
        $m!(FEATHER, "Feath");
        $m!(REGEN, "Regen");
        $m!(TELEPATHY, "  ESP");
        $m!(SEE_INVIS, "S.Inv");
        $m!(FREE_ACT, "FrAct");
        $m!(HOLD_LIFE, "HLife");
        $m!(IMPACT, "Impct");
        $m!(BLESSED, " Bless");
        $m!(BURNS_OUT, "BuOut");
        $m!(TAKES_FUEL, "TFuel");
        $m!(NO_FUEL, "NFuel");
        $m!(IMPAIR_HP, "ImpHP");
        $m!(IMPAIR_MANA, "ImpSP");
        $m!(AFRAID, " Fear");
        $m!(NO_TELEPORT, "NoTel");
        $m!(AGGRAVATE, "Aggrv");
        $m!(DRAIN_EXP, "DrExp");
        $m!(STICKY, "Stick");
        $m!(FRAGILE, "Fragl");
        $m!(LIGHT_2, "Lght2");
        $m!(LIGHT_3, "Lght3");
        $m!(DIG_1, " Dig1");
        $m!(DIG_2, " Dig2");
        $m!(DIG_3, " Dig3");
        $m!(EXPLODE, "Expld");
        $m!(TRAP_IMMUNE, "TrpIm");
        $m!(THROWING, "Throw");
        $m!(MULTIPLY_WEIGHT, "MulWg");
        $m!(MAX, "");
    };
}

pub const OF_NONE: i32 = 0;
/// C `OF` value 1 from `list-object-flags.h` (including any enum prefix).
pub const OF_SUST_STR: i32 = 1;
/// C `OF` value 2 from `list-object-flags.h` (including any enum prefix).
pub const OF_SUST_INT: i32 = 2;
/// C `OF` value 3 from `list-object-flags.h` (including any enum prefix).
pub const OF_SUST_WIS: i32 = 3;
/// C `OF` value 4 from `list-object-flags.h` (including any enum prefix).
pub const OF_SUST_DEX: i32 = 4;
/// C `OF` value 5 from `list-object-flags.h` (including any enum prefix).
pub const OF_SUST_CON: i32 = 5;
/// C `OF` value 6 from `list-object-flags.h` (including any enum prefix).
pub const OF_PROT_FEAR: i32 = 6;
/// C `OF` value 7 from `list-object-flags.h` (including any enum prefix).
pub const OF_PROT_BLIND: i32 = 7;
/// C `OF` value 8 from `list-object-flags.h` (including any enum prefix).
pub const OF_PROT_CONF: i32 = 8;
/// C `OF` value 9 from `list-object-flags.h` (including any enum prefix).
pub const OF_PROT_STUN: i32 = 9;
/// C `OF` value 10 from `list-object-flags.h` (including any enum prefix).
pub const OF_SLOW_DIGEST: i32 = 10;
/// C `OF` value 11 from `list-object-flags.h` (including any enum prefix).
pub const OF_FEATHER: i32 = 11;
/// C `OF` value 12 from `list-object-flags.h` (including any enum prefix).
pub const OF_REGEN: i32 = 12;
/// C `OF` value 13 from `list-object-flags.h` (including any enum prefix).
pub const OF_TELEPATHY: i32 = 13;
/// C `OF` value 14 from `list-object-flags.h` (including any enum prefix).
pub const OF_SEE_INVIS: i32 = 14;
/// C `OF` value 15 from `list-object-flags.h` (including any enum prefix).
pub const OF_FREE_ACT: i32 = 15;
/// C `OF` value 16 from `list-object-flags.h` (including any enum prefix).
pub const OF_HOLD_LIFE: i32 = 16;
/// C `OF` value 17 from `list-object-flags.h` (including any enum prefix).
pub const OF_IMPACT: i32 = 17;
/// C `OF` value 18 from `list-object-flags.h` (including any enum prefix).
pub const OF_BLESSED: i32 = 18;
/// C `OF` value 19 from `list-object-flags.h` (including any enum prefix).
pub const OF_BURNS_OUT: i32 = 19;
/// C `OF` value 20 from `list-object-flags.h` (including any enum prefix).
pub const OF_TAKES_FUEL: i32 = 20;
/// C `OF` value 21 from `list-object-flags.h` (including any enum prefix).
pub const OF_NO_FUEL: i32 = 21;
/// C `OF` value 22 from `list-object-flags.h` (including any enum prefix).
pub const OF_IMPAIR_HP: i32 = 22;
/// C `OF` value 23 from `list-object-flags.h` (including any enum prefix).
pub const OF_IMPAIR_MANA: i32 = 23;
/// C `OF` value 24 from `list-object-flags.h` (including any enum prefix).
pub const OF_AFRAID: i32 = 24;
/// C `OF` value 25 from `list-object-flags.h` (including any enum prefix).
pub const OF_NO_TELEPORT: i32 = 25;
/// C `OF` value 26 from `list-object-flags.h` (including any enum prefix).
pub const OF_AGGRAVATE: i32 = 26;
/// C `OF` value 27 from `list-object-flags.h` (including any enum prefix).
pub const OF_DRAIN_EXP: i32 = 27;
/// C `OF` value 28 from `list-object-flags.h` (including any enum prefix).
pub const OF_STICKY: i32 = 28;
/// C `OF` value 29 from `list-object-flags.h` (including any enum prefix).
pub const OF_FRAGILE: i32 = 29;
/// C `OF` value 30 from `list-object-flags.h` (including any enum prefix).
pub const OF_LIGHT_2: i32 = 30;
/// C `OF` value 31 from `list-object-flags.h` (including any enum prefix).
pub const OF_LIGHT_3: i32 = 31;
/// C `OF` value 32 from `list-object-flags.h` (including any enum prefix).
pub const OF_DIG_1: i32 = 32;
/// C `OF` value 33 from `list-object-flags.h` (including any enum prefix).
pub const OF_DIG_2: i32 = 33;
/// C `OF` value 34 from `list-object-flags.h` (including any enum prefix).
pub const OF_DIG_3: i32 = 34;
/// C `OF` value 35 from `list-object-flags.h` (including any enum prefix).
pub const OF_EXPLODE: i32 = 35;
/// C `OF` value 36 from `list-object-flags.h` (including any enum prefix).
pub const OF_TRAP_IMMUNE: i32 = 36;
/// C `OF` value 37 from `list-object-flags.h` (including any enum prefix).
pub const OF_THROWING: i32 = 37;
/// C `OF` value 38 from `list-object-flags.h` (including any enum prefix).
pub const OF_MULTIPLY_WEIGHT: i32 = 38;
/// C `OF` value 39 from `list-object-flags.h` (including any enum prefix).
pub const OF_MAX: i32 = 39;
