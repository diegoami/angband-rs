//!
//! \file list-mon-message.h
//! \brief List of monster message types
//!
//! id           - the message constant name
//! msg          - MSG_ type for the printed message
//! omit_subject - true to omit a monster name beforehand (see mon-msg.c)
//! text         - the message text
//!
//!
//! The `MON_MSG` entries and their argument order match the C at the pin.
//! The index constants use the C consumer's prefix and any fixed offset.

/// Number of `MON_MSG` entries in `list-mon-message.h`.
pub const MON_MSG_COUNT: usize = 63;

/// Invoke a macro on every C entry, in file order and with the same arguments.
#[macro_export]
macro_rules! list_mon_message_entries {
    ($m:ident) => {
        $m!(NONE, MSG_GENERIC, false, "[is|are] hurt.");
        $m!(DIE, MSG_KILL, false, "die[s].");
        $m!(DESTROYED, MSG_KILL, false, "[is|are] destroyed.");
        $m!(RESIST_A_LOT, MSG_GENERIC, false, "resist[s] a lot.");
        $m!(HIT_HARD, MSG_GENERIC, false, "[is|are] hit hard.");
        $m!(RESIST, MSG_GENERIC, false, "resist[s].");
        $m!(IMMUNE, MSG_GENERIC, false, "[is|are] immune.");
        $m!(RESIST_SOMEWHAT, MSG_GENERIC, false, "resist[s] somewhat.");
        $m!(UNAFFECTED, MSG_GENERIC, false, "[is|are] unaffected!");
        $m!(SPAWN, MSG_GENERIC, false, "spawn[s]!");
        $m!(HEALTHIER, MSG_GENERIC, false, "look[s] healthier.");
        $m!(FALL_ASLEEP, MSG_GENERIC, false, "fall[s] asleep!");
        $m!(WAKES_UP, MSG_GENERIC, false, "wake[s] up.");
        $m!(
            CRINGE_LIGHT,
            MSG_GENERIC,
            false,
            "cringe[s] from the light!"
        );
        $m!(
            SHRIVEL_LIGHT,
            MSG_KILL,
            false,
            "shrivel[s] away in the light!"
        );
        $m!(LOSE_SKIN, MSG_GENERIC, false, "lose[s] some skin!");
        $m!(DISSOLVE, MSG_KILL, false, "dissolve[s]!");
        $m!(CATCH_FIRE, MSG_GENERIC, false, "catch[es] fire!");
        $m!(BADLY_FROZEN, MSG_GENERIC, false, "[is|are] badly frozen.");
        $m!(SHUDDER, MSG_GENERIC, false, "shudder[s].");
        $m!(CHANGE, MSG_GENERIC, false, "change[s]!");
        $m!(DISAPPEAR, MSG_GENERIC, false, "disappear[s]!");
        $m!(
            MORE_DAZED,
            MSG_GENERIC,
            false,
            "[is|are] even more stunned."
        );
        $m!(DAZED, MSG_GENERIC, false, "[is|are] stunned.");
        $m!(NOT_DAZED, MSG_GENERIC, false, "[is|are] no longer stunned.");
        $m!(MORE_CONFUSED, MSG_GENERIC, false, "look[s] more confused.");
        $m!(CONFUSED, MSG_GENERIC, false, "look[s] confused.");
        $m!(
            NOT_CONFUSED,
            MSG_GENERIC,
            false,
            "[is|are] no longer confused."
        );
        $m!(MORE_SLOWED, MSG_GENERIC, false, "look[s] more slowed.");
        $m!(SLOWED, MSG_GENERIC, false, "look[s] slowed.");
        $m!(NOT_SLOWED, MSG_GENERIC, false, "speed[s] up.");
        $m!(MORE_HASTED, MSG_GENERIC, false, "look[s] even faster!");
        $m!(HASTED, MSG_GENERIC, false, "start[s] moving faster.");
        $m!(NOT_HASTED, MSG_GENERIC, false, "slow[s] down.");
        $m!(MORE_AFRAID, MSG_GENERIC, false, "look[s] more terrified!");
        $m!(FLEE_IN_TERROR, MSG_FLEE, false, "flee[s] in terror!");
        $m!(NOT_AFRAID, MSG_GENERIC, false, "[is|are] no longer afraid.");
        $m!(HELD, MSG_GENERIC, false, "[is|are] frozen to the spot!");
        $m!(NOT_HELD, MSG_GENERIC, false, "can move again.");
        $m!(DISEN, MSG_GENERIC, false, "seem[s] less magical!");
        $m!(NOT_DISEN, MSG_GENERIC, false, "seem[s] magical again.");
        $m!(COMMAND, MSG_GENERIC, false, "falls under your spell!");
        $m!(
            NOT_COMMAND,
            MSG_GENERIC,
            false,
            "is no longer under your control."
        );
        $m!(SHAPE_FAIL, MSG_GENERIC, false, "shimmers for a moment.");
        $m!(
            MORIA_DEATH,
            MSG_KILL,
            true,
            "You hear [a|several] scream[|s] of agony!"
        );
        $m!(DISINTEGRATES, MSG_KILL, false, "disintegrate[s]!");
        $m!(FREEZE_SHATTER, MSG_KILL, false, "freeze[s] and shatter[s]!");
        $m!(MANA_DRAIN, MSG_GENERIC, false, "lose[s] some mana!");
        $m!(BRIEF_PUZZLE, MSG_GENERIC, false, "look[s] briefly puzzled.");
        $m!(
            MAINTAIN_SHAPE,
            MSG_GENERIC,
            false,
            "maintain[s] the same shape."
        );
        $m!(UNHARMED, MSG_GENERIC, false, "[is|are] unharmed.");
        $m!(APPEAR, MSG_GENERIC, false, "appear[s]!");
        $m!(HIT_AND_RUN, MSG_GENERIC, true, "There is a puff of smoke!");
        $m!(QUAKE_DEATH, MSG_KILL, false, "[is|are] embedded in rock!");
        $m!(QUAKE_HURT, MSG_GENERIC, false, "wail[s] out in pain!");
        $m!(95, MSG_GENERIC, false, "");
        $m!(75, MSG_GENERIC, false, "");
        $m!(50, MSG_GENERIC, false, "");
        $m!(35, MSG_GENERIC, false, "");
        $m!(20, MSG_GENERIC, false, "");
        $m!(10, MSG_GENERIC, false, "");
        $m!(0, MSG_GENERIC, false, "");
        $m!(MAX, MSG_GENERIC, false, "");
    };
}

/// C `MON_MSG` value 0 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_NONE: i32 = 0;
/// C `MON_MSG` value 1 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_DIE: i32 = 1;
/// C `MON_MSG` value 2 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_DESTROYED: i32 = 2;
/// C `MON_MSG` value 3 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_RESIST_A_LOT: i32 = 3;
/// C `MON_MSG` value 4 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_HIT_HARD: i32 = 4;
/// C `MON_MSG` value 5 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_RESIST: i32 = 5;
/// C `MON_MSG` value 6 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_IMMUNE: i32 = 6;
/// C `MON_MSG` value 7 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_RESIST_SOMEWHAT: i32 = 7;
/// C `MON_MSG` value 8 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_UNAFFECTED: i32 = 8;
/// C `MON_MSG` value 9 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_SPAWN: i32 = 9;
/// C `MON_MSG` value 10 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_HEALTHIER: i32 = 10;
/// C `MON_MSG` value 11 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_FALL_ASLEEP: i32 = 11;
/// C `MON_MSG` value 12 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_WAKES_UP: i32 = 12;
/// C `MON_MSG` value 13 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_CRINGE_LIGHT: i32 = 13;
/// C `MON_MSG` value 14 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_SHRIVEL_LIGHT: i32 = 14;
/// C `MON_MSG` value 15 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_LOSE_SKIN: i32 = 15;
/// C `MON_MSG` value 16 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_DISSOLVE: i32 = 16;
/// C `MON_MSG` value 17 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_CATCH_FIRE: i32 = 17;
/// C `MON_MSG` value 18 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_BADLY_FROZEN: i32 = 18;
/// C `MON_MSG` value 19 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_SHUDDER: i32 = 19;
/// C `MON_MSG` value 20 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_CHANGE: i32 = 20;
/// C `MON_MSG` value 21 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_DISAPPEAR: i32 = 21;
/// C `MON_MSG` value 22 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_MORE_DAZED: i32 = 22;
/// C `MON_MSG` value 23 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_DAZED: i32 = 23;
/// C `MON_MSG` value 24 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_NOT_DAZED: i32 = 24;
/// C `MON_MSG` value 25 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_MORE_CONFUSED: i32 = 25;
/// C `MON_MSG` value 26 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_CONFUSED: i32 = 26;
/// C `MON_MSG` value 27 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_NOT_CONFUSED: i32 = 27;
/// C `MON_MSG` value 28 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_MORE_SLOWED: i32 = 28;
/// C `MON_MSG` value 29 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_SLOWED: i32 = 29;
/// C `MON_MSG` value 30 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_NOT_SLOWED: i32 = 30;
/// C `MON_MSG` value 31 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_MORE_HASTED: i32 = 31;
/// C `MON_MSG` value 32 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_HASTED: i32 = 32;
/// C `MON_MSG` value 33 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_NOT_HASTED: i32 = 33;
/// C `MON_MSG` value 34 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_MORE_AFRAID: i32 = 34;
/// C `MON_MSG` value 35 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_FLEE_IN_TERROR: i32 = 35;
/// C `MON_MSG` value 36 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_NOT_AFRAID: i32 = 36;
/// C `MON_MSG` value 37 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_HELD: i32 = 37;
/// C `MON_MSG` value 38 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_NOT_HELD: i32 = 38;
/// C `MON_MSG` value 39 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_DISEN: i32 = 39;
/// C `MON_MSG` value 40 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_NOT_DISEN: i32 = 40;
/// C `MON_MSG` value 41 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_COMMAND: i32 = 41;
/// C `MON_MSG` value 42 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_NOT_COMMAND: i32 = 42;
/// C `MON_MSG` value 43 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_SHAPE_FAIL: i32 = 43;
/// C `MON_MSG` value 44 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_MORIA_DEATH: i32 = 44;
/// C `MON_MSG` value 45 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_DISINTEGRATES: i32 = 45;
/// C `MON_MSG` value 46 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_FREEZE_SHATTER: i32 = 46;
/// C `MON_MSG` value 47 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_MANA_DRAIN: i32 = 47;
/// C `MON_MSG` value 48 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_BRIEF_PUZZLE: i32 = 48;
/// C `MON_MSG` value 49 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_MAINTAIN_SHAPE: i32 = 49;
/// C `MON_MSG` value 50 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_UNHARMED: i32 = 50;
/// C `MON_MSG` value 51 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_APPEAR: i32 = 51;
/// C `MON_MSG` value 52 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_HIT_AND_RUN: i32 = 52;
/// C `MON_MSG` value 53 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_QUAKE_DEATH: i32 = 53;
/// C `MON_MSG` value 54 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_QUAKE_HURT: i32 = 54;
/// C `MON_MSG` value 55 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_95: i32 = 55;
/// C `MON_MSG` value 56 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_75: i32 = 56;
/// C `MON_MSG` value 57 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_50: i32 = 57;
/// C `MON_MSG` value 58 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_35: i32 = 58;
/// C `MON_MSG` value 59 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_20: i32 = 59;
/// C `MON_MSG` value 60 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_10: i32 = 60;
/// C `MON_MSG` value 61 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_0: i32 = 61;
/// C `MON_MSG` value 62 from `list-mon-message.h` (including any enum prefix).
pub const MON_MSG_MAX: i32 = 62;
