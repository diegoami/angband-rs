//!
//! \file list-mon-timed.h
//! \brief Monster timed flags
//!
//! Fields:
//! - name         - the index name for this timed flag
//! - save         - does this effect get a saving throw?
//! - stack        - how does this effect stack? either NO, MAX, or INCR
//! - resist_flag  - monsters with this monster race flag will resist this effect
//! - time         - maximum that the timer for this effect can reach (must be below 32767)
//!   (messages)
//! - message_begin - the argument to the message code when the effect begins
//! - message_end - the argument to the message code when the effect ends
//! - message_increase - the argument to the message code when the effect increases
//!
//!
//! The `MON_TMD` entries and their argument order match the C at the pin.
//! The index constants use the C consumer's prefix and any fixed offset.

/// Number of `MON_TMD` entries in `list-mon-timed.h`.
pub const MON_TMD_COUNT: usize = 11;

/// Invoke a macro on every C entry, in file order and with the same arguments.
#[macro_export]
macro_rules! list_mon_timed_entries {
    ($m:ident) => {
        $m!(
            SLEEP,
            true,
            NO,
            RF_NO_SLEEP,
            10000,
            MON_MSG_FALL_ASLEEP,
            MON_MSG_WAKES_UP,
            0
        );
        $m!(
            STUN,
            false,
            MAX,
            RF_NO_STUN,
            50,
            MON_MSG_DAZED,
            MON_MSG_NOT_DAZED,
            MON_MSG_MORE_DAZED
        );
        $m!(
            CONF,
            false,
            MAX,
            RF_NO_CONF,
            50,
            MON_MSG_CONFUSED,
            MON_MSG_NOT_CONFUSED,
            MON_MSG_MORE_CONFUSED
        );
        $m!(
            FEAR,
            true,
            INCR,
            RF_NO_FEAR,
            10000,
            MON_MSG_FLEE_IN_TERROR,
            MON_MSG_NOT_AFRAID,
            MON_MSG_MORE_AFRAID
        );
        $m!(
            SLOW,
            false,
            INCR,
            RF_NO_SLOW,
            50,
            MON_MSG_SLOWED,
            MON_MSG_NOT_SLOWED,
            MON_MSG_MORE_SLOWED
        );
        $m!(
            FAST,
            false,
            INCR,
            0,
            50,
            MON_MSG_HASTED,
            MON_MSG_NOT_HASTED,
            MON_MSG_MORE_HASTED
        );
        $m!(
            HOLD,
            false,
            MAX,
            RF_NO_HOLD,
            50,
            MON_MSG_HELD,
            MON_MSG_NOT_HELD,
            0
        );
        $m!(
            DISEN,
            false,
            MAX,
            RF_IM_DISEN,
            50,
            MON_MSG_DISEN,
            MON_MSG_NOT_DISEN,
            0
        );
        $m!(
            COMMAND,
            false,
            MAX,
            0,
            50,
            MON_MSG_COMMAND,
            MON_MSG_NOT_COMMAND,
            0
        );
        $m!(CHANGED, false, MAX, 0, 50, 0, 0, 0);
        $m!(MAX, true, INCR, 0, 0, 0, 0, 0);
    };
}

/// C `MON_TMD` value 0 from `list-mon-timed.h` (including any enum prefix).
pub const MON_TMD_SLEEP: i32 = 0;
/// C `MON_TMD` value 1 from `list-mon-timed.h` (including any enum prefix).
pub const MON_TMD_STUN: i32 = 1;
/// C `MON_TMD` value 2 from `list-mon-timed.h` (including any enum prefix).
pub const MON_TMD_CONF: i32 = 2;
/// C `MON_TMD` value 3 from `list-mon-timed.h` (including any enum prefix).
pub const MON_TMD_FEAR: i32 = 3;
/// C `MON_TMD` value 4 from `list-mon-timed.h` (including any enum prefix).
pub const MON_TMD_SLOW: i32 = 4;
/// C `MON_TMD` value 5 from `list-mon-timed.h` (including any enum prefix).
pub const MON_TMD_FAST: i32 = 5;
/// C `MON_TMD` value 6 from `list-mon-timed.h` (including any enum prefix).
pub const MON_TMD_HOLD: i32 = 6;
/// C `MON_TMD` value 7 from `list-mon-timed.h` (including any enum prefix).
pub const MON_TMD_DISEN: i32 = 7;
/// C `MON_TMD` value 8 from `list-mon-timed.h` (including any enum prefix).
pub const MON_TMD_COMMAND: i32 = 8;
/// C `MON_TMD` value 9 from `list-mon-timed.h` (including any enum prefix).
pub const MON_TMD_CHANGED: i32 = 9;
/// C `MON_TMD` value 10 from `list-mon-timed.h` (including any enum prefix).
pub const MON_TMD_MAX: i32 = 10;
