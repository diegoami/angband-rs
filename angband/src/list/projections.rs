//!
//! \file list-projections.h
//! \brief Spell types used by project() and related functions.
//!
//! ===== NOTICE =====
//! If you add new entries to this file, you must
//! also update lib/gamedata/projection.txt!
//! ===== NOTICE =====
//!
//!
//! The `PROJ` entries and their argument order match the C at the pin.
//! The index constants use the C consumer's prefix and any fixed offset.

/// Number of `PROJ` entries in `list-projections.h`.
pub const PROJ_COUNT: usize = 31;

/// Invoke a macro on every C entry, in file order and with the same arguments.
#[macro_export]
macro_rules! list_projections_entries {
    ($m:ident) => {
        $m!(LIGHT_WEAK);
        $m!(DARK_WEAK);
        $m!(KILL_WALL);
        $m!(KILL_DOOR);
        $m!(KILL_TRAP);
        $m!(MAKE_DOOR);
        $m!(MAKE_TRAP);
        $m!(AWAY_UNDEAD);
        $m!(AWAY_SPIRIT);
        $m!(AWAY_EVIL);
        $m!(AWAY_ALL);
        $m!(TURN_UNDEAD);
        $m!(TURN_EVIL);
        $m!(TURN_LIVING);
        $m!(TURN_ALL);
        $m!(DISP_UNDEAD);
        $m!(DISP_EVIL);
        $m!(DISP_ALL);
        $m!(SLEEP_UNDEAD);
        $m!(SLEEP_EVIL);
        $m!(SLEEP_ALL);
        $m!(MON_CLONE);
        $m!(MON_POLY);
        $m!(MON_HEAL);
        $m!(MON_SPEED);
        $m!(MON_SLOW);
        $m!(MON_CONF);
        $m!(MON_HOLD);
        $m!(MON_STUN);
        $m!(MON_DRAIN);
        $m!(MON_CRUSH);
    };
}

pub const PROJ_ACID: i32 = 0;
pub const PROJ_ELEC: i32 = 1;
pub const PROJ_FIRE: i32 = 2;
pub const PROJ_COLD: i32 = 3;
pub const PROJ_POIS: i32 = 4;
pub const PROJ_LIGHT: i32 = 5;
pub const PROJ_DARK: i32 = 6;
pub const PROJ_SOUND: i32 = 7;
pub const PROJ_SHARD: i32 = 8;
pub const PROJ_NEXUS: i32 = 9;
pub const PROJ_NETHER: i32 = 10;
pub const PROJ_CHAOS: i32 = 11;
pub const PROJ_DISEN: i32 = 12;
pub const PROJ_WATER: i32 = 13;
pub const PROJ_ICE: i32 = 14;
pub const PROJ_GRAVITY: i32 = 15;
pub const PROJ_INERTIA: i32 = 16;
pub const PROJ_FORCE: i32 = 17;
pub const PROJ_TIME: i32 = 18;
pub const PROJ_PLASMA: i32 = 19;
pub const PROJ_METEOR: i32 = 20;
pub const PROJ_MISSILE: i32 = 21;
pub const PROJ_MANA: i32 = 22;
pub const PROJ_HOLY_ORB: i32 = 23;
pub const PROJ_ARROW: i32 = 24;
/// C `PROJ` value 25 from `list-projections.h` (including any enum prefix).
pub const PROJ_LIGHT_WEAK: i32 = 25;
/// C `PROJ` value 26 from `list-projections.h` (including any enum prefix).
pub const PROJ_DARK_WEAK: i32 = 26;
/// C `PROJ` value 27 from `list-projections.h` (including any enum prefix).
pub const PROJ_KILL_WALL: i32 = 27;
/// C `PROJ` value 28 from `list-projections.h` (including any enum prefix).
pub const PROJ_KILL_DOOR: i32 = 28;
/// C `PROJ` value 29 from `list-projections.h` (including any enum prefix).
pub const PROJ_KILL_TRAP: i32 = 29;
/// C `PROJ` value 30 from `list-projections.h` (including any enum prefix).
pub const PROJ_MAKE_DOOR: i32 = 30;
/// C `PROJ` value 31 from `list-projections.h` (including any enum prefix).
pub const PROJ_MAKE_TRAP: i32 = 31;
/// C `PROJ` value 32 from `list-projections.h` (including any enum prefix).
pub const PROJ_AWAY_UNDEAD: i32 = 32;
/// C `PROJ` value 33 from `list-projections.h` (including any enum prefix).
pub const PROJ_AWAY_SPIRIT: i32 = 33;
/// C `PROJ` value 34 from `list-projections.h` (including any enum prefix).
pub const PROJ_AWAY_EVIL: i32 = 34;
/// C `PROJ` value 35 from `list-projections.h` (including any enum prefix).
pub const PROJ_AWAY_ALL: i32 = 35;
/// C `PROJ` value 36 from `list-projections.h` (including any enum prefix).
pub const PROJ_TURN_UNDEAD: i32 = 36;
/// C `PROJ` value 37 from `list-projections.h` (including any enum prefix).
pub const PROJ_TURN_EVIL: i32 = 37;
/// C `PROJ` value 38 from `list-projections.h` (including any enum prefix).
pub const PROJ_TURN_LIVING: i32 = 38;
/// C `PROJ` value 39 from `list-projections.h` (including any enum prefix).
pub const PROJ_TURN_ALL: i32 = 39;
/// C `PROJ` value 40 from `list-projections.h` (including any enum prefix).
pub const PROJ_DISP_UNDEAD: i32 = 40;
/// C `PROJ` value 41 from `list-projections.h` (including any enum prefix).
pub const PROJ_DISP_EVIL: i32 = 41;
/// C `PROJ` value 42 from `list-projections.h` (including any enum prefix).
pub const PROJ_DISP_ALL: i32 = 42;
/// C `PROJ` value 43 from `list-projections.h` (including any enum prefix).
pub const PROJ_SLEEP_UNDEAD: i32 = 43;
/// C `PROJ` value 44 from `list-projections.h` (including any enum prefix).
pub const PROJ_SLEEP_EVIL: i32 = 44;
/// C `PROJ` value 45 from `list-projections.h` (including any enum prefix).
pub const PROJ_SLEEP_ALL: i32 = 45;
/// C `PROJ` value 46 from `list-projections.h` (including any enum prefix).
pub const PROJ_MON_CLONE: i32 = 46;
/// C `PROJ` value 47 from `list-projections.h` (including any enum prefix).
pub const PROJ_MON_POLY: i32 = 47;
/// C `PROJ` value 48 from `list-projections.h` (including any enum prefix).
pub const PROJ_MON_HEAL: i32 = 48;
/// C `PROJ` value 49 from `list-projections.h` (including any enum prefix).
pub const PROJ_MON_SPEED: i32 = 49;
/// C `PROJ` value 50 from `list-projections.h` (including any enum prefix).
pub const PROJ_MON_SLOW: i32 = 50;
/// C `PROJ` value 51 from `list-projections.h` (including any enum prefix).
pub const PROJ_MON_CONF: i32 = 51;
/// C `PROJ` value 52 from `list-projections.h` (including any enum prefix).
pub const PROJ_MON_HOLD: i32 = 52;
/// C `PROJ` value 53 from `list-projections.h` (including any enum prefix).
pub const PROJ_MON_STUN: i32 = 53;
/// C `PROJ` value 54 from `list-projections.h` (including any enum prefix).
pub const PROJ_MON_DRAIN: i32 = 54;
/// C `PROJ` value 55 from `list-projections.h` (including any enum prefix).
pub const PROJ_MON_CRUSH: i32 = 55;
pub const PROJ_MAX: i32 = 56;
