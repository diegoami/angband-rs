//!
//! \file list-mon-race-flags.h
//! \brief monster race flags
//!
//!
//!
//! The `RF` entries and their argument order match the C at the pin.
//! The index constants use the C consumer's prefix and any fixed offset.

/// Number of `RF` entries in `list-mon-race-flags.h`.
pub const RF_COUNT: usize = 85;

/// Invoke a macro on every C entry, in file order and with the same arguments.
#[macro_export]
macro_rules! list_mon_race_flags_entries {
    ($m:ident) => {
        $m!(NONE, RFT_NONE, "");
        $m!(UNIQUE, RFT_OBV, "");
        $m!(QUESTOR, RFT_OBV, "");
        $m!(MALE, RFT_OBV, "");
        $m!(FEMALE, RFT_OBV, "");
        $m!(GROUP_AI, RFT_OBV, "");
        $m!(NAME_COMMA, RFT_OBV, "");
        $m!(CHAR_CLEAR, RFT_DISP, "");
        $m!(ATTR_RAND, RFT_DISP, "");
        $m!(ATTR_CLEAR, RFT_DISP, "");
        $m!(ATTR_MULTI, RFT_DISP, "");
        $m!(ATTR_FLICKER, RFT_DISP, "");
        $m!(FORCE_DEPTH, RFT_GEN, "");
        $m!(FORCE_SLEEP, RFT_GEN, "");
        $m!(FORCE_EXTRA, RFT_GEN, "");
        $m!(SEASONAL, RFT_GEN, "");
        $m!(UNAWARE, RFT_NOTE, "");
        $m!(MULTIPLY, RFT_NOTE, "");
        $m!(REGENERATE, RFT_NOTE, "");
        $m!(FRIGHTENED, RFT_BEHAV, "");
        $m!(NEVER_BLOW, RFT_BEHAV, "");
        $m!(NEVER_MOVE, RFT_BEHAV, "");
        $m!(RAND_25, RFT_BEHAV, "");
        $m!(RAND_50, RFT_BEHAV, "");
        $m!(MIMIC_INV, RFT_BEHAV, "");
        $m!(STUPID, RFT_BEHAV, "");
        $m!(SMART, RFT_BEHAV, "");
        $m!(SPIRIT, RFT_BEHAV, "");
        $m!(POWERFUL, RFT_BEHAV, "");
        $m!(ONLY_GOLD, RFT_DROP, "");
        $m!(ONLY_ITEM, RFT_DROP, "");
        $m!(DROP_40, RFT_DROP, "");
        $m!(DROP_60, RFT_DROP, "");
        $m!(DROP_1, RFT_DROP, "");
        $m!(DROP_2, RFT_DROP, "");
        $m!(DROP_3, RFT_DROP, "");
        $m!(DROP_4, RFT_DROP, "");
        $m!(DROP_GOOD, RFT_DROP, "");
        $m!(DROP_GREAT, RFT_DROP, "");
        $m!(DROP_20, RFT_DROP, "");
        $m!(INVISIBLE, RFT_DET, "invisible");
        $m!(COLD_BLOOD, RFT_DET, "cold blooded");
        $m!(EMPTY_MIND, RFT_DET, "not detected by telepathy");
        $m!(WEIRD_MIND, RFT_DET, "rarely detected by telepathy");
        $m!(OPEN_DOOR, RFT_ALTER, "open doors");
        $m!(BASH_DOOR, RFT_ALTER, "bash down doors");
        $m!(PASS_WALL, RFT_ALTER, "pass through walls");
        $m!(KILL_WALL, RFT_ALTER, "bore through walls");
        $m!(SMASH_WALL, RFT_ALTER, "smash walls");
        $m!(MOVE_BODY, RFT_ALTER, "push past weaker monsters");
        $m!(KILL_BODY, RFT_ALTER, "destroy weaker monsters");
        $m!(TAKE_ITEM, RFT_ALTER, "pick up objects");
        $m!(KILL_ITEM, RFT_ALTER, "destroy objects");
        $m!(CLEAR_WEB, RFT_ALTER, "clear webs");
        $m!(PASS_WEB, RFT_ALTER, "pass through webs");
        $m!(ORC, RFT_RACE_N, "orc");
        $m!(TROLL, RFT_RACE_N, "troll");
        $m!(GIANT, RFT_RACE_N, "giant");
        $m!(DRAGON, RFT_RACE_N, "dragon");
        $m!(DEMON, RFT_RACE_N, "demon");
        $m!(ANIMAL, RFT_RACE_A, "natural");
        $m!(EVIL, RFT_RACE_A, "evil");
        $m!(UNDEAD, RFT_RACE_A, "undead");
        $m!(NONLIVING, RFT_RACE_A, "nonliving");
        $m!(METAL, RFT_RACE_A, "metal");
        $m!(HURT_LIGHT, RFT_VULN, "bright light");
        $m!(HURT_ROCK, RFT_VULN, "rock remover");
        $m!(HURT_FIRE, RFT_VULN_I, "fire");
        $m!(HURT_COLD, RFT_VULN_I, "cold");
        $m!(IM_ACID, RFT_RES, "acid");
        $m!(IM_ELEC, RFT_RES, "lightning");
        $m!(IM_FIRE, RFT_RES, "fire");
        $m!(IM_COLD, RFT_RES, "cold");
        $m!(IM_POIS, RFT_RES, "poison");
        $m!(IM_NETHER, RFT_RES, "nether");
        $m!(IM_WATER, RFT_RES, "water");
        $m!(IM_PLASMA, RFT_RES, "plasma");
        $m!(IM_NEXUS, RFT_RES, "nexus");
        $m!(IM_DISEN, RFT_RES, "disenchantment");
        $m!(NO_FEAR, RFT_PROT, "frightened");
        $m!(NO_STUN, RFT_PROT, "stunned");
        $m!(NO_CONF, RFT_PROT, "confused");
        $m!(NO_SLEEP, RFT_PROT, "slept");
        $m!(NO_HOLD, RFT_PROT, "held");
        $m!(NO_SLOW, RFT_PROT, "slowed");
    };
}

/// C `RF` value 0 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_NONE: i32 = 0;
/// C `RF` value 1 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_UNIQUE: i32 = 1;
/// C `RF` value 2 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_QUESTOR: i32 = 2;
/// C `RF` value 3 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_MALE: i32 = 3;
/// C `RF` value 4 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_FEMALE: i32 = 4;
/// C `RF` value 5 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_GROUP_AI: i32 = 5;
/// C `RF` value 6 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_NAME_COMMA: i32 = 6;
/// C `RF` value 7 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_CHAR_CLEAR: i32 = 7;
/// C `RF` value 8 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_ATTR_RAND: i32 = 8;
/// C `RF` value 9 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_ATTR_CLEAR: i32 = 9;
/// C `RF` value 10 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_ATTR_MULTI: i32 = 10;
/// C `RF` value 11 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_ATTR_FLICKER: i32 = 11;
/// C `RF` value 12 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_FORCE_DEPTH: i32 = 12;
/// C `RF` value 13 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_FORCE_SLEEP: i32 = 13;
/// C `RF` value 14 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_FORCE_EXTRA: i32 = 14;
/// C `RF` value 15 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_SEASONAL: i32 = 15;
/// C `RF` value 16 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_UNAWARE: i32 = 16;
/// C `RF` value 17 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_MULTIPLY: i32 = 17;
/// C `RF` value 18 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_REGENERATE: i32 = 18;
/// C `RF` value 19 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_FRIGHTENED: i32 = 19;
/// C `RF` value 20 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_NEVER_BLOW: i32 = 20;
/// C `RF` value 21 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_NEVER_MOVE: i32 = 21;
/// C `RF` value 22 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_RAND_25: i32 = 22;
/// C `RF` value 23 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_RAND_50: i32 = 23;
/// C `RF` value 24 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_MIMIC_INV: i32 = 24;
/// C `RF` value 25 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_STUPID: i32 = 25;
/// C `RF` value 26 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_SMART: i32 = 26;
/// C `RF` value 27 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_SPIRIT: i32 = 27;
/// C `RF` value 28 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_POWERFUL: i32 = 28;
/// C `RF` value 29 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_ONLY_GOLD: i32 = 29;
/// C `RF` value 30 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_ONLY_ITEM: i32 = 30;
/// C `RF` value 31 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_DROP_40: i32 = 31;
/// C `RF` value 32 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_DROP_60: i32 = 32;
/// C `RF` value 33 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_DROP_1: i32 = 33;
/// C `RF` value 34 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_DROP_2: i32 = 34;
/// C `RF` value 35 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_DROP_3: i32 = 35;
/// C `RF` value 36 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_DROP_4: i32 = 36;
/// C `RF` value 37 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_DROP_GOOD: i32 = 37;
/// C `RF` value 38 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_DROP_GREAT: i32 = 38;
/// C `RF` value 39 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_DROP_20: i32 = 39;
/// C `RF` value 40 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_INVISIBLE: i32 = 40;
/// C `RF` value 41 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_COLD_BLOOD: i32 = 41;
/// C `RF` value 42 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_EMPTY_MIND: i32 = 42;
/// C `RF` value 43 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_WEIRD_MIND: i32 = 43;
/// C `RF` value 44 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_OPEN_DOOR: i32 = 44;
/// C `RF` value 45 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_BASH_DOOR: i32 = 45;
/// C `RF` value 46 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_PASS_WALL: i32 = 46;
/// C `RF` value 47 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_KILL_WALL: i32 = 47;
/// C `RF` value 48 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_SMASH_WALL: i32 = 48;
/// C `RF` value 49 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_MOVE_BODY: i32 = 49;
/// C `RF` value 50 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_KILL_BODY: i32 = 50;
/// C `RF` value 51 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_TAKE_ITEM: i32 = 51;
/// C `RF` value 52 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_KILL_ITEM: i32 = 52;
/// C `RF` value 53 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_CLEAR_WEB: i32 = 53;
/// C `RF` value 54 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_PASS_WEB: i32 = 54;
/// C `RF` value 55 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_ORC: i32 = 55;
/// C `RF` value 56 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_TROLL: i32 = 56;
/// C `RF` value 57 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_GIANT: i32 = 57;
/// C `RF` value 58 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_DRAGON: i32 = 58;
/// C `RF` value 59 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_DEMON: i32 = 59;
/// C `RF` value 60 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_ANIMAL: i32 = 60;
/// C `RF` value 61 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_EVIL: i32 = 61;
/// C `RF` value 62 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_UNDEAD: i32 = 62;
/// C `RF` value 63 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_NONLIVING: i32 = 63;
/// C `RF` value 64 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_METAL: i32 = 64;
/// C `RF` value 65 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_HURT_LIGHT: i32 = 65;
/// C `RF` value 66 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_HURT_ROCK: i32 = 66;
/// C `RF` value 67 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_HURT_FIRE: i32 = 67;
/// C `RF` value 68 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_HURT_COLD: i32 = 68;
/// C `RF` value 69 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_IM_ACID: i32 = 69;
/// C `RF` value 70 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_IM_ELEC: i32 = 70;
/// C `RF` value 71 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_IM_FIRE: i32 = 71;
/// C `RF` value 72 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_IM_COLD: i32 = 72;
/// C `RF` value 73 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_IM_POIS: i32 = 73;
/// C `RF` value 74 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_IM_NETHER: i32 = 74;
/// C `RF` value 75 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_IM_WATER: i32 = 75;
/// C `RF` value 76 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_IM_PLASMA: i32 = 76;
/// C `RF` value 77 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_IM_NEXUS: i32 = 77;
/// C `RF` value 78 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_IM_DISEN: i32 = 78;
/// C `RF` value 79 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_NO_FEAR: i32 = 79;
/// C `RF` value 80 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_NO_STUN: i32 = 80;
/// C `RF` value 81 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_NO_CONF: i32 = 81;
/// C `RF` value 82 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_NO_SLEEP: i32 = 82;
/// C `RF` value 83 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_NO_HOLD: i32 = 83;
/// C `RF` value 84 from `list-mon-race-flags.h` (including any enum prefix).
pub const RF_NO_SLOW: i32 = 84;
pub const RF_MAX: i32 = 85;
