//!
//! \file list-history-types.h
//! \brief History message types
//!
//!
//! The `HIST` entries and their argument order match the C at the pin.
//! The index constants use the C consumer's prefix and any fixed offset.

/// Number of `HIST` entries in `list-history-types.h`.
pub const HIST_COUNT: usize = 11;

/// Invoke a macro on every C entry, in file order and with the same arguments.
#[macro_export]
macro_rules! list_history_types_entries {
    ($m:ident) => {
        $m!(NONE, "");
        $m!(PLAYER_BIRTH, "Player was born");
        $m!(ARTIFACT_UNKNOWN, "Player found but not IDd an artifact");
        $m!(ARTIFACT_KNOWN, "Player has IDed an artifact");
        $m!(ARTIFACT_LOST, "Player had an artifact and lost it");
        $m!(PLAYER_DEATH, "Player has been slain");
        $m!(SLAY_UNIQUE, "Player has slain a unique monster");
        $m!(USER_INPUT, "User-added note");
        $m!(
            SAVEFILE_IMPORT,
            "Added when an older version savefile is imported"
        );
        $m!(GAIN_LEVEL, "Player gained a level");
        $m!(GENERIC, "Anything else not covered here (unused)");
    };
}

/// C `HIST` value 0 from `list-history-types.h` (including any enum prefix).
pub const HIST_NONE: i32 = 0;
/// C `HIST` value 1 from `list-history-types.h` (including any enum prefix).
pub const HIST_PLAYER_BIRTH: i32 = 1;
/// C `HIST` value 2 from `list-history-types.h` (including any enum prefix).
pub const HIST_ARTIFACT_UNKNOWN: i32 = 2;
/// C `HIST` value 3 from `list-history-types.h` (including any enum prefix).
pub const HIST_ARTIFACT_KNOWN: i32 = 3;
/// C `HIST` value 4 from `list-history-types.h` (including any enum prefix).
pub const HIST_ARTIFACT_LOST: i32 = 4;
/// C `HIST` value 5 from `list-history-types.h` (including any enum prefix).
pub const HIST_PLAYER_DEATH: i32 = 5;
/// C `HIST` value 6 from `list-history-types.h` (including any enum prefix).
pub const HIST_SLAY_UNIQUE: i32 = 6;
/// C `HIST` value 7 from `list-history-types.h` (including any enum prefix).
pub const HIST_USER_INPUT: i32 = 7;
/// C `HIST` value 8 from `list-history-types.h` (including any enum prefix).
pub const HIST_SAVEFILE_IMPORT: i32 = 8;
/// C `HIST` value 9 from `list-history-types.h` (including any enum prefix).
pub const HIST_GAIN_LEVEL: i32 = 9;
/// C `HIST` value 10 from `list-history-types.h` (including any enum prefix).
pub const HIST_GENERIC: i32 = 10;
pub const HIST_MAX: i32 = 11;
