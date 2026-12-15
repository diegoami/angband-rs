//!
//! \file list-randart-properties.h
//! \brief List of properties used in randart generation
//!
//!
//! The `ART_IDX` entries and their argument order match the C at the pin.
//! The index constants use the C consumer's prefix and any fixed offset.

/// Number of `ART_IDX` entries in `list-randart-properties.h`.
pub const ART_IDX_COUNT: usize = 95;

/// Invoke a macro on every C entry, in file order and with the same arguments.
#[macro_export]
macro_rules! list_randart_properties_entries {
    ($m:ident) => {
        $m!(BOW_SHOTS, false);
        $m!(BOW_MIGHT, false);
        $m!(BOW_BRAND, false);
        $m!(BOW_SLAY, false);
        $m!(WEAPON_HIT, false);
        $m!(WEAPON_DAM, false);
        $m!(NONWEAPON_HIT, false);
        $m!(NONWEAPON_DAM, false);
        $m!(NONWEAPON_HIT_DAM, false);
        $m!(NONWEAPON_BRAND, false);
        $m!(NONWEAPON_SLAY, false);
        $m!(NONWEAPON_BLOWS, false);
        $m!(NONWEAPON_SHOTS, false);
        $m!(MELEE_BLESS, false);
        $m!(MELEE_BRAND, false);
        $m!(MELEE_SLAY, false);
        $m!(MELEE_SINV, false);
        $m!(MELEE_BLOWS, false);
        $m!(MELEE_AC, false);
        $m!(MELEE_DICE, false);
        $m!(MELEE_WEIGHT, false);
        $m!(MELEE_TUNN, false);
        $m!(ALLARMOR_WEIGHT, false);
        $m!(BOOT_AC, false);
        $m!(BOOT_FEATHER, false);
        $m!(BOOT_STEALTH, false);
        $m!(BOOT_TRAP_IMM, false);
        $m!(BOOT_SPEED, false);
        $m!(BOOT_MOVES, false);
        $m!(GLOVE_AC, false);
        $m!(GLOVE_FA, false);
        $m!(GLOVE_DEX, false);
        $m!(GLOVE_HIT_DAM, false);
        $m!(HELM_AC, false);
        $m!(HELM_RBLIND, false);
        $m!(HELM_ESP, false);
        $m!(HELM_SINV, false);
        $m!(HELM_WIS, false);
        $m!(HELM_INT, false);
        $m!(SHIELD_AC, false);
        $m!(SHIELD_LRES, false);
        $m!(CLOAK_AC, false);
        $m!(CLOAK_STEALTH, false);
        $m!(ARMOR_AC, false);
        $m!(ARMOR_STEALTH, false);
        $m!(ARMOR_HLIFE, false);
        $m!(ARMOR_CON, false);
        $m!(ARMOR_LRES, false);
        $m!(ARMOR_ALLRES, false);
        $m!(ARMOR_HRES, false);
        $m!(GEN_STAT, false);
        $m!(GEN_SUST, false);
        $m!(GEN_STEALTH, false);
        $m!(GEN_SEARCH, false);
        $m!(GEN_INFRA, false);
        $m!(GEN_SPEED, false);
        $m!(GEN_IMMUNE, false);
        $m!(GEN_FA, false);
        $m!(GEN_HLIFE, false);
        $m!(GEN_FEATHER, false);
        $m!(GEN_LIGHT, false);
        $m!(GEN_SINV, false);
        $m!(GEN_ESP, false);
        $m!(GEN_SDIG, false);
        $m!(GEN_REGEN, false);
        $m!(GEN_LRES, false);
        $m!(GEN_RPOIS, false);
        $m!(GEN_RFEAR, false);
        $m!(GEN_RLIGHT, false);
        $m!(GEN_RDARK, false);
        $m!(GEN_RBLIND, false);
        $m!(GEN_RCONF, false);
        $m!(GEN_RSOUND, false);
        $m!(GEN_RSHARD, false);
        $m!(GEN_RNEXUS, false);
        $m!(GEN_RNETHER, false);
        $m!(GEN_RCHAOS, false);
        $m!(GEN_RDISEN, false);
        $m!(GEN_AC, false);
        $m!(GEN_TUNN, false);
        $m!(GEN_ACTIV, false);
        $m!(GEN_PSTUN, false);
        $m!(GEN_DAM_RED, false);
        $m!(GEN_MOVES, false);
        $m!(GEN_TRAP_IMM, false);
        $m!(WEAPON_AGGR, false);
        $m!(NONWEAPON_AGGR, false);
        $m!(MELEE_DICE_SUPER, true);
        $m!(BOW_SHOTS_SUPER, true);
        $m!(BOW_MIGHT_SUPER, true);
        $m!(GEN_SPEED_SUPER, true);
        $m!(MELEE_BLOWS_SUPER, true);
        $m!(MELEE_AC_SUPER, true);
        $m!(GEN_AC_SUPER, true);
        $m!(TOTAL, false);
    };
}

/// C `ART_IDX` value 0 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_BOW_SHOTS: i32 = 0;
/// C `ART_IDX` value 1 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_BOW_MIGHT: i32 = 1;
/// C `ART_IDX` value 2 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_BOW_BRAND: i32 = 2;
/// C `ART_IDX` value 3 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_BOW_SLAY: i32 = 3;
/// C `ART_IDX` value 4 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_WEAPON_HIT: i32 = 4;
/// C `ART_IDX` value 5 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_WEAPON_DAM: i32 = 5;
/// C `ART_IDX` value 6 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_NONWEAPON_HIT: i32 = 6;
/// C `ART_IDX` value 7 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_NONWEAPON_DAM: i32 = 7;
/// C `ART_IDX` value 8 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_NONWEAPON_HIT_DAM: i32 = 8;
/// C `ART_IDX` value 9 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_NONWEAPON_BRAND: i32 = 9;
/// C `ART_IDX` value 10 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_NONWEAPON_SLAY: i32 = 10;
/// C `ART_IDX` value 11 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_NONWEAPON_BLOWS: i32 = 11;
/// C `ART_IDX` value 12 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_NONWEAPON_SHOTS: i32 = 12;
/// C `ART_IDX` value 13 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_MELEE_BLESS: i32 = 13;
/// C `ART_IDX` value 14 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_MELEE_BRAND: i32 = 14;
/// C `ART_IDX` value 15 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_MELEE_SLAY: i32 = 15;
/// C `ART_IDX` value 16 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_MELEE_SINV: i32 = 16;
/// C `ART_IDX` value 17 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_MELEE_BLOWS: i32 = 17;
/// C `ART_IDX` value 18 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_MELEE_AC: i32 = 18;
/// C `ART_IDX` value 19 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_MELEE_DICE: i32 = 19;
/// C `ART_IDX` value 20 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_MELEE_WEIGHT: i32 = 20;
/// C `ART_IDX` value 21 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_MELEE_TUNN: i32 = 21;
/// C `ART_IDX` value 22 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_ALLARMOR_WEIGHT: i32 = 22;
/// C `ART_IDX` value 23 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_BOOT_AC: i32 = 23;
/// C `ART_IDX` value 24 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_BOOT_FEATHER: i32 = 24;
/// C `ART_IDX` value 25 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_BOOT_STEALTH: i32 = 25;
/// C `ART_IDX` value 26 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_BOOT_TRAP_IMM: i32 = 26;
/// C `ART_IDX` value 27 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_BOOT_SPEED: i32 = 27;
/// C `ART_IDX` value 28 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_BOOT_MOVES: i32 = 28;
/// C `ART_IDX` value 29 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_GLOVE_AC: i32 = 29;
/// C `ART_IDX` value 30 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_GLOVE_FA: i32 = 30;
/// C `ART_IDX` value 31 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_GLOVE_DEX: i32 = 31;
/// C `ART_IDX` value 32 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_GLOVE_HIT_DAM: i32 = 32;
/// C `ART_IDX` value 33 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_HELM_AC: i32 = 33;
/// C `ART_IDX` value 34 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_HELM_RBLIND: i32 = 34;
/// C `ART_IDX` value 35 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_HELM_ESP: i32 = 35;
/// C `ART_IDX` value 36 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_HELM_SINV: i32 = 36;
/// C `ART_IDX` value 37 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_HELM_WIS: i32 = 37;
/// C `ART_IDX` value 38 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_HELM_INT: i32 = 38;
/// C `ART_IDX` value 39 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_SHIELD_AC: i32 = 39;
/// C `ART_IDX` value 40 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_SHIELD_LRES: i32 = 40;
/// C `ART_IDX` value 41 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_CLOAK_AC: i32 = 41;
/// C `ART_IDX` value 42 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_CLOAK_STEALTH: i32 = 42;
/// C `ART_IDX` value 43 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_ARMOR_AC: i32 = 43;
/// C `ART_IDX` value 44 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_ARMOR_STEALTH: i32 = 44;
/// C `ART_IDX` value 45 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_ARMOR_HLIFE: i32 = 45;
/// C `ART_IDX` value 46 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_ARMOR_CON: i32 = 46;
/// C `ART_IDX` value 47 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_ARMOR_LRES: i32 = 47;
/// C `ART_IDX` value 48 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_ARMOR_ALLRES: i32 = 48;
/// C `ART_IDX` value 49 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_ARMOR_HRES: i32 = 49;
/// C `ART_IDX` value 50 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_GEN_STAT: i32 = 50;
/// C `ART_IDX` value 51 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_GEN_SUST: i32 = 51;
/// C `ART_IDX` value 52 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_GEN_STEALTH: i32 = 52;
/// C `ART_IDX` value 53 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_GEN_SEARCH: i32 = 53;
/// C `ART_IDX` value 54 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_GEN_INFRA: i32 = 54;
/// C `ART_IDX` value 55 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_GEN_SPEED: i32 = 55;
/// C `ART_IDX` value 56 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_GEN_IMMUNE: i32 = 56;
/// C `ART_IDX` value 57 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_GEN_FA: i32 = 57;
/// C `ART_IDX` value 58 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_GEN_HLIFE: i32 = 58;
/// C `ART_IDX` value 59 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_GEN_FEATHER: i32 = 59;
/// C `ART_IDX` value 60 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_GEN_LIGHT: i32 = 60;
/// C `ART_IDX` value 61 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_GEN_SINV: i32 = 61;
/// C `ART_IDX` value 62 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_GEN_ESP: i32 = 62;
/// C `ART_IDX` value 63 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_GEN_SDIG: i32 = 63;
/// C `ART_IDX` value 64 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_GEN_REGEN: i32 = 64;
/// C `ART_IDX` value 65 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_GEN_LRES: i32 = 65;
/// C `ART_IDX` value 66 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_GEN_RPOIS: i32 = 66;
/// C `ART_IDX` value 67 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_GEN_RFEAR: i32 = 67;
/// C `ART_IDX` value 68 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_GEN_RLIGHT: i32 = 68;
/// C `ART_IDX` value 69 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_GEN_RDARK: i32 = 69;
/// C `ART_IDX` value 70 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_GEN_RBLIND: i32 = 70;
/// C `ART_IDX` value 71 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_GEN_RCONF: i32 = 71;
/// C `ART_IDX` value 72 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_GEN_RSOUND: i32 = 72;
/// C `ART_IDX` value 73 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_GEN_RSHARD: i32 = 73;
/// C `ART_IDX` value 74 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_GEN_RNEXUS: i32 = 74;
/// C `ART_IDX` value 75 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_GEN_RNETHER: i32 = 75;
/// C `ART_IDX` value 76 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_GEN_RCHAOS: i32 = 76;
/// C `ART_IDX` value 77 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_GEN_RDISEN: i32 = 77;
/// C `ART_IDX` value 78 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_GEN_AC: i32 = 78;
/// C `ART_IDX` value 79 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_GEN_TUNN: i32 = 79;
/// C `ART_IDX` value 80 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_GEN_ACTIV: i32 = 80;
/// C `ART_IDX` value 81 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_GEN_PSTUN: i32 = 81;
/// C `ART_IDX` value 82 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_GEN_DAM_RED: i32 = 82;
/// C `ART_IDX` value 83 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_GEN_MOVES: i32 = 83;
/// C `ART_IDX` value 84 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_GEN_TRAP_IMM: i32 = 84;
/// C `ART_IDX` value 85 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_WEAPON_AGGR: i32 = 85;
/// C `ART_IDX` value 86 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_NONWEAPON_AGGR: i32 = 86;
/// C `ART_IDX` value 87 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_MELEE_DICE_SUPER: i32 = 87;
/// C `ART_IDX` value 88 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_BOW_SHOTS_SUPER: i32 = 88;
/// C `ART_IDX` value 89 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_BOW_MIGHT_SUPER: i32 = 89;
/// C `ART_IDX` value 90 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_GEN_SPEED_SUPER: i32 = 90;
/// C `ART_IDX` value 91 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_MELEE_BLOWS_SUPER: i32 = 91;
/// C `ART_IDX` value 92 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_MELEE_AC_SUPER: i32 = 92;
/// C `ART_IDX` value 93 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_GEN_AC_SUPER: i32 = 93;
/// C `ART_IDX` value 94 from `list-randart-properties.h` (including any enum prefix).
pub const ART_IDX_TOTAL: i32 = 94;
