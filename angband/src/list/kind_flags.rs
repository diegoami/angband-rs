//!
//! \file list-kind-flags.h
//! \brief object kind flags
//!
//! These are flags that go on object kinds, egos and artifacts, but not on
//! individual objects.
//!
//! Flags below start from 1 on line 13, so a flag's sequence number is
//! its line number minus 12.
//!
//!
//! The `KF` entries and their argument order match the C at the pin.
//! The index constants use the C consumer's prefix and any fixed offset.

/// Number of `KF` entries in `list-kind-flags.h`.
pub const KF_COUNT: usize = 16;

/// Invoke a macro on every C entry, in file order and with the same arguments.
#[macro_export]
macro_rules! list_kind_flags_entries {
    ($m:ident) => {
        $m!(NONE, "");
        $m!(RAND_HI_RES, "");
        $m!(RAND_SUSTAIN, "");
        $m!(RAND_POWER, "");
        $m!(INSTA_ART, "");
        $m!(QUEST_ART, "");
        $m!(EASY_KNOW, "");
        $m!(GOOD, "");
        $m!(SHOW_DICE, "");
        $m!(SHOW_MULT, "");
        $m!(SHOOTS_SHOTS, "");
        $m!(SHOOTS_ARROWS, "");
        $m!(SHOOTS_BOLTS, "");
        $m!(RAND_BASE_RES, "");
        $m!(RAND_RES_POWER, "");
        $m!(MAX, "");
    };
}

/// C `KF` value 0 from `list-kind-flags.h` (including any enum prefix).
pub const KF_NONE: i32 = 0;
/// C `KF` value 1 from `list-kind-flags.h` (including any enum prefix).
pub const KF_RAND_HI_RES: i32 = 1;
/// C `KF` value 2 from `list-kind-flags.h` (including any enum prefix).
pub const KF_RAND_SUSTAIN: i32 = 2;
/// C `KF` value 3 from `list-kind-flags.h` (including any enum prefix).
pub const KF_RAND_POWER: i32 = 3;
/// C `KF` value 4 from `list-kind-flags.h` (including any enum prefix).
pub const KF_INSTA_ART: i32 = 4;
/// C `KF` value 5 from `list-kind-flags.h` (including any enum prefix).
pub const KF_QUEST_ART: i32 = 5;
/// C `KF` value 6 from `list-kind-flags.h` (including any enum prefix).
pub const KF_EASY_KNOW: i32 = 6;
/// C `KF` value 7 from `list-kind-flags.h` (including any enum prefix).
pub const KF_GOOD: i32 = 7;
/// C `KF` value 8 from `list-kind-flags.h` (including any enum prefix).
pub const KF_SHOW_DICE: i32 = 8;
/// C `KF` value 9 from `list-kind-flags.h` (including any enum prefix).
pub const KF_SHOW_MULT: i32 = 9;
/// C `KF` value 10 from `list-kind-flags.h` (including any enum prefix).
pub const KF_SHOOTS_SHOTS: i32 = 10;
/// C `KF` value 11 from `list-kind-flags.h` (including any enum prefix).
pub const KF_SHOOTS_ARROWS: i32 = 11;
/// C `KF` value 12 from `list-kind-flags.h` (including any enum prefix).
pub const KF_SHOOTS_BOLTS: i32 = 12;
/// C `KF` value 13 from `list-kind-flags.h` (including any enum prefix).
pub const KF_RAND_BASE_RES: i32 = 13;
/// C `KF` value 14 from `list-kind-flags.h` (including any enum prefix).
pub const KF_RAND_RES_POWER: i32 = 14;
/// C `KF` value 15 from `list-kind-flags.h` (including any enum prefix).
pub const KF_MAX: i32 = 15;
