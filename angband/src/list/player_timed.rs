//!
//! \file list-player-timed.h
//! \brief timed player properties
//!
//! Fields:
//! symbol - the effect name
//! flag_redraw - the things to be redrawn when the effect is set
//! flag_update - the things to be updated when the effect is set
//!
//!
//! The `TMD` entries and their argument order match the C at the pin.
//! The index constants use the C consumer's prefix and any fixed offset.

/// Number of `TMD` entries in `list-player-timed.h`.
pub const TMD_COUNT: usize = 53;

/// Invoke a macro on every C entry, in file order and with the same arguments.
#[macro_export]
macro_rules! list_player_timed_entries {
    ($m:ident) => {
        $m!(FAST, PR_STATUS, PU_BONUS);
        $m!(SLOW, PR_STATUS, PU_BONUS);
        $m!(BLIND, PR_MAP, PU_UPDATE_VIEW | PU_MONSTERS);
        $m!(PARALYZED, PR_STATUS, PU_BONUS);
        $m!(CONFUSED, PR_STATUS, PU_BONUS);
        $m!(AFRAID, PR_STATUS, PU_BONUS);
        $m!(IMAGE, PR_MAP | PR_MONLIST | PR_ITEMLIST, PU_BONUS);
        $m!(POISONED, PR_STATUS, PU_BONUS);
        $m!(CUT, PR_STATUS, PU_BONUS);
        $m!(STUN, PR_STATUS, PU_BONUS);
        $m!(FOOD, PR_STATUS, PU_BONUS);
        $m!(PROTEVIL, PR_STATUS, PU_BONUS);
        $m!(INVULN, PR_STATUS, PU_BONUS);
        $m!(HERO, PR_STATUS, PU_BONUS);
        $m!(SHERO, PR_STATUS, PU_BONUS);
        $m!(SHIELD, PR_STATUS, PU_BONUS);
        $m!(BLESSED, PR_STATUS, PU_BONUS);
        $m!(SINVIS, PR_STATUS, PU_BONUS | PU_MONSTERS);
        $m!(SINFRA, PR_STATUS, PU_BONUS | PU_MONSTERS);
        $m!(OPP_ACID, PR_STATUS, PU_BONUS);
        $m!(OPP_ELEC, PR_STATUS, PU_BONUS);
        $m!(OPP_FIRE, PR_STATUS, PU_BONUS);
        $m!(OPP_COLD, PR_STATUS, PU_BONUS);
        $m!(OPP_POIS, PR_STATUS, PU_BONUS);
        $m!(OPP_CONF, PR_STATUS, PU_BONUS);
        $m!(AMNESIA, PR_STATUS, PU_BONUS);
        $m!(TELEPATHY, PR_STATUS, PU_BONUS);
        $m!(STONESKIN, PR_STATUS, PU_BONUS);
        $m!(TERROR, PR_STATUS, PU_BONUS);
        $m!(SPRINT, PR_STATUS, PU_BONUS);
        $m!(BOLD, PR_STATUS, PU_BONUS);
        $m!(SCRAMBLE, PR_STATUS, PU_BONUS);
        $m!(TRAPSAFE, PR_STATUS, PU_BONUS);
        $m!(FASTCAST, PR_STATUS, PU_BONUS);
        $m!(ATT_ACID, PR_STATUS, PU_BONUS);
        $m!(ATT_ELEC, PR_STATUS, PU_BONUS);
        $m!(ATT_FIRE, PR_STATUS, PU_BONUS);
        $m!(ATT_COLD, PR_STATUS, PU_BONUS);
        $m!(ATT_POIS, PR_STATUS, PU_BONUS);
        $m!(ATT_CONF, PR_STATUS, PU_BONUS);
        $m!(ATT_EVIL, PR_STATUS, PU_BONUS);
        $m!(ATT_DEMON, PR_STATUS, PU_BONUS);
        $m!(ATT_VAMP, PR_STATUS, PU_BONUS);
        $m!(HEAL, PR_STATUS, PU_BONUS);
        $m!(COMMAND, PR_STATUS, PU_BONUS);
        $m!(ATT_RUN, PR_STATUS, PU_BONUS);
        $m!(COVERTRACKS, PR_STATUS, PU_BONUS);
        $m!(POWERSHOT, PR_STATUS, PU_BONUS);
        $m!(TAUNT, PR_STATUS, PU_BONUS);
        $m!(BLOODLUST, PR_STATUS, PU_BONUS);
        $m!(BLACKBREATH, PR_STATUS, PU_BONUS);
        $m!(STEALTH, PR_STATUS, PU_BONUS);
        $m!(FREE_ACT, PR_STATUS, PU_BONUS);
    };
}

/// C `TMD` value 0 from `list-player-timed.h` (including any enum prefix).
pub const TMD_FAST: i32 = 0;
/// C `TMD` value 1 from `list-player-timed.h` (including any enum prefix).
pub const TMD_SLOW: i32 = 1;
/// C `TMD` value 2 from `list-player-timed.h` (including any enum prefix).
pub const TMD_BLIND: i32 = 2;
/// C `TMD` value 3 from `list-player-timed.h` (including any enum prefix).
pub const TMD_PARALYZED: i32 = 3;
/// C `TMD` value 4 from `list-player-timed.h` (including any enum prefix).
pub const TMD_CONFUSED: i32 = 4;
/// C `TMD` value 5 from `list-player-timed.h` (including any enum prefix).
pub const TMD_AFRAID: i32 = 5;
/// C `TMD` value 6 from `list-player-timed.h` (including any enum prefix).
pub const TMD_IMAGE: i32 = 6;
/// C `TMD` value 7 from `list-player-timed.h` (including any enum prefix).
pub const TMD_POISONED: i32 = 7;
/// C `TMD` value 8 from `list-player-timed.h` (including any enum prefix).
pub const TMD_CUT: i32 = 8;
/// C `TMD` value 9 from `list-player-timed.h` (including any enum prefix).
pub const TMD_STUN: i32 = 9;
/// C `TMD` value 10 from `list-player-timed.h` (including any enum prefix).
pub const TMD_FOOD: i32 = 10;
/// C `TMD` value 11 from `list-player-timed.h` (including any enum prefix).
pub const TMD_PROTEVIL: i32 = 11;
/// C `TMD` value 12 from `list-player-timed.h` (including any enum prefix).
pub const TMD_INVULN: i32 = 12;
/// C `TMD` value 13 from `list-player-timed.h` (including any enum prefix).
pub const TMD_HERO: i32 = 13;
/// C `TMD` value 14 from `list-player-timed.h` (including any enum prefix).
pub const TMD_SHERO: i32 = 14;
/// C `TMD` value 15 from `list-player-timed.h` (including any enum prefix).
pub const TMD_SHIELD: i32 = 15;
/// C `TMD` value 16 from `list-player-timed.h` (including any enum prefix).
pub const TMD_BLESSED: i32 = 16;
/// C `TMD` value 17 from `list-player-timed.h` (including any enum prefix).
pub const TMD_SINVIS: i32 = 17;
/// C `TMD` value 18 from `list-player-timed.h` (including any enum prefix).
pub const TMD_SINFRA: i32 = 18;
/// C `TMD` value 19 from `list-player-timed.h` (including any enum prefix).
pub const TMD_OPP_ACID: i32 = 19;
/// C `TMD` value 20 from `list-player-timed.h` (including any enum prefix).
pub const TMD_OPP_ELEC: i32 = 20;
/// C `TMD` value 21 from `list-player-timed.h` (including any enum prefix).
pub const TMD_OPP_FIRE: i32 = 21;
/// C `TMD` value 22 from `list-player-timed.h` (including any enum prefix).
pub const TMD_OPP_COLD: i32 = 22;
/// C `TMD` value 23 from `list-player-timed.h` (including any enum prefix).
pub const TMD_OPP_POIS: i32 = 23;
/// C `TMD` value 24 from `list-player-timed.h` (including any enum prefix).
pub const TMD_OPP_CONF: i32 = 24;
/// C `TMD` value 25 from `list-player-timed.h` (including any enum prefix).
pub const TMD_AMNESIA: i32 = 25;
/// C `TMD` value 26 from `list-player-timed.h` (including any enum prefix).
pub const TMD_TELEPATHY: i32 = 26;
/// C `TMD` value 27 from `list-player-timed.h` (including any enum prefix).
pub const TMD_STONESKIN: i32 = 27;
/// C `TMD` value 28 from `list-player-timed.h` (including any enum prefix).
pub const TMD_TERROR: i32 = 28;
/// C `TMD` value 29 from `list-player-timed.h` (including any enum prefix).
pub const TMD_SPRINT: i32 = 29;
/// C `TMD` value 30 from `list-player-timed.h` (including any enum prefix).
pub const TMD_BOLD: i32 = 30;
/// C `TMD` value 31 from `list-player-timed.h` (including any enum prefix).
pub const TMD_SCRAMBLE: i32 = 31;
/// C `TMD` value 32 from `list-player-timed.h` (including any enum prefix).
pub const TMD_TRAPSAFE: i32 = 32;
/// C `TMD` value 33 from `list-player-timed.h` (including any enum prefix).
pub const TMD_FASTCAST: i32 = 33;
/// C `TMD` value 34 from `list-player-timed.h` (including any enum prefix).
pub const TMD_ATT_ACID: i32 = 34;
/// C `TMD` value 35 from `list-player-timed.h` (including any enum prefix).
pub const TMD_ATT_ELEC: i32 = 35;
/// C `TMD` value 36 from `list-player-timed.h` (including any enum prefix).
pub const TMD_ATT_FIRE: i32 = 36;
/// C `TMD` value 37 from `list-player-timed.h` (including any enum prefix).
pub const TMD_ATT_COLD: i32 = 37;
/// C `TMD` value 38 from `list-player-timed.h` (including any enum prefix).
pub const TMD_ATT_POIS: i32 = 38;
/// C `TMD` value 39 from `list-player-timed.h` (including any enum prefix).
pub const TMD_ATT_CONF: i32 = 39;
/// C `TMD` value 40 from `list-player-timed.h` (including any enum prefix).
pub const TMD_ATT_EVIL: i32 = 40;
/// C `TMD` value 41 from `list-player-timed.h` (including any enum prefix).
pub const TMD_ATT_DEMON: i32 = 41;
/// C `TMD` value 42 from `list-player-timed.h` (including any enum prefix).
pub const TMD_ATT_VAMP: i32 = 42;
/// C `TMD` value 43 from `list-player-timed.h` (including any enum prefix).
pub const TMD_HEAL: i32 = 43;
/// C `TMD` value 44 from `list-player-timed.h` (including any enum prefix).
pub const TMD_COMMAND: i32 = 44;
/// C `TMD` value 45 from `list-player-timed.h` (including any enum prefix).
pub const TMD_ATT_RUN: i32 = 45;
/// C `TMD` value 46 from `list-player-timed.h` (including any enum prefix).
pub const TMD_COVERTRACKS: i32 = 46;
/// C `TMD` value 47 from `list-player-timed.h` (including any enum prefix).
pub const TMD_POWERSHOT: i32 = 47;
/// C `TMD` value 48 from `list-player-timed.h` (including any enum prefix).
pub const TMD_TAUNT: i32 = 48;
/// C `TMD` value 49 from `list-player-timed.h` (including any enum prefix).
pub const TMD_BLOODLUST: i32 = 49;
/// C `TMD` value 50 from `list-player-timed.h` (including any enum prefix).
pub const TMD_BLACKBREATH: i32 = 50;
/// C `TMD` value 51 from `list-player-timed.h` (including any enum prefix).
pub const TMD_STEALTH: i32 = 51;
/// C `TMD` value 52 from `list-player-timed.h` (including any enum prefix).
pub const TMD_FREE_ACT: i32 = 52;
pub const TMD_MAX: i32 = 53;
