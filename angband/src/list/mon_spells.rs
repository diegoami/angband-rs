//!
//! \file list-mon-spells.h
//! \brief List of monster spell flags
//!
//! Flags below start from 0 on line 13, so a flag's sequence number is its line
//! number minus 13.
//!
//! Fields:
//! name - spell name
//! type - spell type
//!
//!
//! The `RSF` entries and their argument order match the C at the pin.
//! The index constants use the C consumer's prefix and any fixed offset.

/// Number of `RSF` entries in `list-mon-spells.h`.
pub const RSF_COUNT: usize = 93;

/// Invoke a macro on every C entry, in file order and with the same arguments.
#[macro_export]
macro_rules! list_mon_spells_entries {
    ($m:ident) => {
        $m!(NONE, 0);
        $m!(SHRIEK, RST_ANNOY | RST_INNATE);
        $m!(WHIP, RST_BOLT | RST_INNATE);
        $m!(SPIT, RST_BOLT | RST_INNATE);
        $m!(SHOT, RST_BOLT | RST_INNATE | RST_ARCHERY);
        $m!(ARROW, RST_BOLT | RST_INNATE | RST_ARCHERY);
        $m!(BOLT, RST_BOLT | RST_INNATE | RST_ARCHERY);
        $m!(BR_ACID, RST_BREATH | RST_INNATE);
        $m!(BR_ELEC, RST_BREATH | RST_INNATE);
        $m!(BR_FIRE, RST_BREATH | RST_INNATE);
        $m!(BR_COLD, RST_BREATH | RST_INNATE);
        $m!(BR_POIS, RST_BREATH | RST_INNATE);
        $m!(BR_NETH, RST_BREATH | RST_INNATE);
        $m!(BR_LIGHT, RST_BREATH | RST_INNATE);
        $m!(BR_DARK, RST_BREATH | RST_INNATE);
        $m!(BR_SOUN, RST_BREATH | RST_INNATE);
        $m!(BR_CHAO, RST_BREATH | RST_INNATE);
        $m!(BR_DISE, RST_BREATH | RST_INNATE);
        $m!(BR_NEXU, RST_BREATH | RST_INNATE);
        $m!(BR_TIME, RST_BREATH | RST_INNATE);
        $m!(BR_INER, RST_BREATH | RST_INNATE);
        $m!(BR_GRAV, RST_BREATH | RST_INNATE);
        $m!(BR_SHAR, RST_BREATH | RST_INNATE);
        $m!(BR_PLAS, RST_BREATH | RST_INNATE);
        $m!(BR_WALL, RST_BREATH | RST_INNATE);
        $m!(BR_MANA, RST_BREATH | RST_INNATE);
        $m!(BOULDER, RST_BOLT | RST_INNATE);
        $m!(WEAVE, RST_ANNOY | RST_INNATE);
        $m!(BA_ACID, RST_BALL);
        $m!(BA_ELEC, RST_BALL);
        $m!(BA_FIRE, RST_BALL);
        $m!(BA_COLD, RST_BALL);
        $m!(BA_POIS, RST_BALL);
        $m!(BA_SHAR, RST_BALL);
        $m!(BA_NETH, RST_BALL);
        $m!(BA_WATE, RST_BALL);
        $m!(BA_MANA, RST_BALL);
        $m!(BA_HOLY, RST_BALL);
        $m!(BA_DARK, RST_BALL);
        $m!(BA_LIGHT, RST_BALL);
        $m!(STORM, RST_BALL);
        $m!(DRAIN_MANA, RST_ANNOY);
        $m!(MIND_BLAST, RST_DIRECT | RST_ANNOY);
        $m!(BRAIN_SMASH, RST_DIRECT | RST_ANNOY);
        $m!(WOUND, RST_DIRECT);
        $m!(BO_ACID, RST_BOLT);
        $m!(BO_ELEC, RST_BOLT);
        $m!(BO_FIRE, RST_BOLT);
        $m!(BO_COLD, RST_BOLT);
        $m!(BO_POIS, RST_BOLT);
        $m!(BO_NETH, RST_BOLT);
        $m!(BO_WATE, RST_BOLT);
        $m!(BO_MANA, RST_BOLT);
        $m!(BO_PLAS, RST_BOLT);
        $m!(BO_ICE, RST_BOLT);
        $m!(MISSILE, RST_BOLT);
        $m!(BE_ELEC, RST_BALL);
        $m!(BE_NETH, RST_BALL);
        $m!(SCARE, RST_ANNOY);
        $m!(BLIND, RST_ANNOY);
        $m!(CONF, RST_ANNOY);
        $m!(SLOW, RST_ANNOY | RST_HASTE);
        $m!(HOLD, RST_ANNOY | RST_HASTE);
        $m!(HASTE, RST_HASTE);
        $m!(HEAL, RST_HEAL);
        $m!(HEAL_KIN, RST_HEAL_OTHER);
        $m!(BLINK, RST_TACTIC | RST_ESCAPE);
        $m!(TPORT, RST_ESCAPE);
        $m!(TELE_TO, RST_ANNOY);
        $m!(TELE_SELF_TO, RST_ANNOY);
        $m!(TELE_AWAY, RST_ESCAPE);
        $m!(TELE_LEVEL, RST_ESCAPE);
        $m!(DARKNESS, RST_ANNOY);
        $m!(TRAPS, RST_ANNOY);
        $m!(FORGET, RST_ANNOY);
        $m!(SHAPECHANGE, RST_TACTIC);
        $m!(S_KIN, RST_SUMMON);
        $m!(S_HI_DEMON, RST_SUMMON);
        $m!(S_MONSTER, RST_SUMMON);
        $m!(S_MONSTERS, RST_SUMMON);
        $m!(S_ANIMAL, RST_SUMMON);
        $m!(S_SPIDER, RST_SUMMON);
        $m!(S_HOUND, RST_SUMMON);
        $m!(S_HYDRA, RST_SUMMON);
        $m!(S_AINU, RST_SUMMON);
        $m!(S_DEMON, RST_SUMMON);
        $m!(S_UNDEAD, RST_SUMMON);
        $m!(S_DRAGON, RST_SUMMON);
        $m!(S_HI_UNDEAD, RST_SUMMON);
        $m!(S_HI_DRAGON, RST_SUMMON);
        $m!(S_WRAITH, RST_SUMMON);
        $m!(S_UNIQUE, RST_SUMMON);
        $m!(MAX, 0);
    };
}

/// C `RSF` value 0 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_NONE: i32 = 0;
/// C `RSF` value 1 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_SHRIEK: i32 = 1;
/// C `RSF` value 2 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_WHIP: i32 = 2;
/// C `RSF` value 3 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_SPIT: i32 = 3;
/// C `RSF` value 4 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_SHOT: i32 = 4;
/// C `RSF` value 5 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_ARROW: i32 = 5;
/// C `RSF` value 6 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BOLT: i32 = 6;
/// C `RSF` value 7 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BR_ACID: i32 = 7;
/// C `RSF` value 8 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BR_ELEC: i32 = 8;
/// C `RSF` value 9 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BR_FIRE: i32 = 9;
/// C `RSF` value 10 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BR_COLD: i32 = 10;
/// C `RSF` value 11 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BR_POIS: i32 = 11;
/// C `RSF` value 12 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BR_NETH: i32 = 12;
/// C `RSF` value 13 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BR_LIGHT: i32 = 13;
/// C `RSF` value 14 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BR_DARK: i32 = 14;
/// C `RSF` value 15 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BR_SOUN: i32 = 15;
/// C `RSF` value 16 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BR_CHAO: i32 = 16;
/// C `RSF` value 17 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BR_DISE: i32 = 17;
/// C `RSF` value 18 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BR_NEXU: i32 = 18;
/// C `RSF` value 19 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BR_TIME: i32 = 19;
/// C `RSF` value 20 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BR_INER: i32 = 20;
/// C `RSF` value 21 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BR_GRAV: i32 = 21;
/// C `RSF` value 22 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BR_SHAR: i32 = 22;
/// C `RSF` value 23 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BR_PLAS: i32 = 23;
/// C `RSF` value 24 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BR_WALL: i32 = 24;
/// C `RSF` value 25 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BR_MANA: i32 = 25;
/// C `RSF` value 26 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BOULDER: i32 = 26;
/// C `RSF` value 27 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_WEAVE: i32 = 27;
/// C `RSF` value 28 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BA_ACID: i32 = 28;
/// C `RSF` value 29 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BA_ELEC: i32 = 29;
/// C `RSF` value 30 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BA_FIRE: i32 = 30;
/// C `RSF` value 31 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BA_COLD: i32 = 31;
/// C `RSF` value 32 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BA_POIS: i32 = 32;
/// C `RSF` value 33 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BA_SHAR: i32 = 33;
/// C `RSF` value 34 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BA_NETH: i32 = 34;
/// C `RSF` value 35 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BA_WATE: i32 = 35;
/// C `RSF` value 36 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BA_MANA: i32 = 36;
/// C `RSF` value 37 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BA_HOLY: i32 = 37;
/// C `RSF` value 38 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BA_DARK: i32 = 38;
/// C `RSF` value 39 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BA_LIGHT: i32 = 39;
/// C `RSF` value 40 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_STORM: i32 = 40;
/// C `RSF` value 41 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_DRAIN_MANA: i32 = 41;
/// C `RSF` value 42 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_MIND_BLAST: i32 = 42;
/// C `RSF` value 43 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BRAIN_SMASH: i32 = 43;
/// C `RSF` value 44 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_WOUND: i32 = 44;
/// C `RSF` value 45 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BO_ACID: i32 = 45;
/// C `RSF` value 46 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BO_ELEC: i32 = 46;
/// C `RSF` value 47 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BO_FIRE: i32 = 47;
/// C `RSF` value 48 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BO_COLD: i32 = 48;
/// C `RSF` value 49 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BO_POIS: i32 = 49;
/// C `RSF` value 50 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BO_NETH: i32 = 50;
/// C `RSF` value 51 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BO_WATE: i32 = 51;
/// C `RSF` value 52 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BO_MANA: i32 = 52;
/// C `RSF` value 53 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BO_PLAS: i32 = 53;
/// C `RSF` value 54 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BO_ICE: i32 = 54;
/// C `RSF` value 55 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_MISSILE: i32 = 55;
/// C `RSF` value 56 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BE_ELEC: i32 = 56;
/// C `RSF` value 57 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BE_NETH: i32 = 57;
/// C `RSF` value 58 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_SCARE: i32 = 58;
/// C `RSF` value 59 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BLIND: i32 = 59;
/// C `RSF` value 60 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_CONF: i32 = 60;
/// C `RSF` value 61 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_SLOW: i32 = 61;
/// C `RSF` value 62 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_HOLD: i32 = 62;
/// C `RSF` value 63 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_HASTE: i32 = 63;
/// C `RSF` value 64 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_HEAL: i32 = 64;
/// C `RSF` value 65 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_HEAL_KIN: i32 = 65;
/// C `RSF` value 66 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_BLINK: i32 = 66;
/// C `RSF` value 67 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_TPORT: i32 = 67;
/// C `RSF` value 68 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_TELE_TO: i32 = 68;
/// C `RSF` value 69 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_TELE_SELF_TO: i32 = 69;
/// C `RSF` value 70 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_TELE_AWAY: i32 = 70;
/// C `RSF` value 71 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_TELE_LEVEL: i32 = 71;
/// C `RSF` value 72 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_DARKNESS: i32 = 72;
/// C `RSF` value 73 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_TRAPS: i32 = 73;
/// C `RSF` value 74 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_FORGET: i32 = 74;
/// C `RSF` value 75 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_SHAPECHANGE: i32 = 75;
/// C `RSF` value 76 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_S_KIN: i32 = 76;
/// C `RSF` value 77 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_S_HI_DEMON: i32 = 77;
/// C `RSF` value 78 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_S_MONSTER: i32 = 78;
/// C `RSF` value 79 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_S_MONSTERS: i32 = 79;
/// C `RSF` value 80 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_S_ANIMAL: i32 = 80;
/// C `RSF` value 81 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_S_SPIDER: i32 = 81;
/// C `RSF` value 82 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_S_HOUND: i32 = 82;
/// C `RSF` value 83 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_S_HYDRA: i32 = 83;
/// C `RSF` value 84 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_S_AINU: i32 = 84;
/// C `RSF` value 85 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_S_DEMON: i32 = 85;
/// C `RSF` value 86 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_S_UNDEAD: i32 = 86;
/// C `RSF` value 87 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_S_DRAGON: i32 = 87;
/// C `RSF` value 88 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_S_HI_UNDEAD: i32 = 88;
/// C `RSF` value 89 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_S_HI_DRAGON: i32 = 89;
/// C `RSF` value 90 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_S_WRAITH: i32 = 90;
/// C `RSF` value 91 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_S_UNIQUE: i32 = 91;
/// C `RSF` value 92 from `list-mon-spells.h` (including any enum prefix).
pub const RSF_MAX: i32 = 92;
