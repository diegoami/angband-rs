//!
//! \file list-mon-temp-flags.h
//! \brief Temporary monster flags
//!
//!
//! The `MFLAG` entries and their argument order match the C at the pin.
//! The index constants use the C consumer's prefix and any fixed offset.

/// Number of `MFLAG` entries in `list-mon-temp-flags.h`.
pub const MFLAG_COUNT: usize = 11;

/// Invoke a macro on every C entry, in file order and with the same arguments.
#[macro_export]
macro_rules! list_mon_temp_flags_entries {
    ($m:ident) => {
        $m!(NONE, "");
        $m!(VIEW, "Monster is in line of sight");
        $m!(ACTIVE, "Monster is in active mode");
        $m!(NICE, "Monster is still being nice");
        $m!(SHOW, "Monster is recently memorized");
        $m!(MARK, "Monster is currently memorized");
        $m!(VISIBLE, "Monster is \"visible\"");
        $m!(CAMOUFLAGE, "Player doesn't know this is a monster");
        $m!(AWARE, "Monster is aware of the player");
        $m!(HANDLED, "Monster has been processed this turn");
        $m!(TRACKING, "Monster is tracking the player by sound or scent");
    };
}

/// C `MFLAG` value 0 from `list-mon-temp-flags.h` (including any enum prefix).
pub const MFLAG_NONE: i32 = 0;
/// C `MFLAG` value 1 from `list-mon-temp-flags.h` (including any enum prefix).
pub const MFLAG_VIEW: i32 = 1;
/// C `MFLAG` value 2 from `list-mon-temp-flags.h` (including any enum prefix).
pub const MFLAG_ACTIVE: i32 = 2;
/// C `MFLAG` value 3 from `list-mon-temp-flags.h` (including any enum prefix).
pub const MFLAG_NICE: i32 = 3;
/// C `MFLAG` value 4 from `list-mon-temp-flags.h` (including any enum prefix).
pub const MFLAG_SHOW: i32 = 4;
/// C `MFLAG` value 5 from `list-mon-temp-flags.h` (including any enum prefix).
pub const MFLAG_MARK: i32 = 5;
/// C `MFLAG` value 6 from `list-mon-temp-flags.h` (including any enum prefix).
pub const MFLAG_VISIBLE: i32 = 6;
/// C `MFLAG` value 7 from `list-mon-temp-flags.h` (including any enum prefix).
pub const MFLAG_CAMOUFLAGE: i32 = 7;
/// C `MFLAG` value 8 from `list-mon-temp-flags.h` (including any enum prefix).
pub const MFLAG_AWARE: i32 = 8;
/// C `MFLAG` value 9 from `list-mon-temp-flags.h` (including any enum prefix).
pub const MFLAG_HANDLED: i32 = 9;
/// C `MFLAG` value 10 from `list-mon-temp-flags.h` (including any enum prefix).
pub const MFLAG_TRACKING: i32 = 10;
pub const MFLAG_MAX: i32 = 11;
