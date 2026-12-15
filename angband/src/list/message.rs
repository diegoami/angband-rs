//!
//! \file list-message.h
//! \brief List of message types
//!
//! sound - the name, case-insensitive, of the entry in sound.prf (redundant)
//!
//!
//! The `MSG` entries and their argument order match the C at the pin.
//! The index constants use the C consumer's prefix and any fixed offset.

/// Number of `MSG` entries in `list-message.h`.
pub const MSG_COUNT: usize = 154;

/// Invoke a macro on every C entry, in file order and with the same arguments.
#[macro_export]
macro_rules! list_message_entries {
    ($m:ident) => {
        $m!(GENERIC, "");
        $m!(BIRTH, "");
        $m!(HIT, "hit");
        $m!(MISS, "miss");
        $m!(FLEE, "flee");
        $m!(DROP, "drop");
        $m!(KILL, "kill");
        $m!(LEVEL, "level");
        $m!(DEATH, "death");
        $m!(STUDY, "study");
        $m!(TELEPORT, "teleport");
        $m!(SHOOT, "shoot");
        $m!(QUAFF, "quaff");
        $m!(ZAP_ROD, "zap_rod");
        $m!(WALK, "walk");
        $m!(TPOTHER, "tpother");
        $m!(HITWALL, "hitwall");
        $m!(EAT, "eat");
        $m!(STORE1, "store1");
        $m!(STORE2, "store2");
        $m!(STORE3, "store3");
        $m!(STORE4, "store4");
        $m!(DIG, "dig");
        $m!(OPENDOOR, "opendoor");
        $m!(SHUTDOOR, "shutdoor");
        $m!(TPLEVEL, "tplevel");
        $m!(BELL, "bell");
        $m!(NOTHING_TO_OPEN, "nothing_to_open");
        $m!(LOCKPICK_FAIL, "lockpick_fail");
        $m!(STAIRS_DOWN, "stairs_down");
        $m!(HITPOINT_WARN, "hitpoint_warn");
        $m!(ACT_ARTIFACT, "act_artifact");
        $m!(USE_STAFF, "use_staff");
        $m!(DESTROY, "destroy");
        $m!(MON_HIT, "mon_hit");
        $m!(MON_TOUCH, "mon_touch");
        $m!(MON_PUNCH, "mon_punch");
        $m!(MON_KICK, "mon_kick");
        $m!(MON_CLAW, "mon_claw");
        $m!(MON_BITE, "mon_bite");
        $m!(MON_STING, "mon_sting");
        $m!(MON_BUTT, "mon_butt");
        $m!(MON_CRUSH, "mon_crush");
        $m!(MON_ENGULF, "mon_engulf");
        $m!(MON_CRAWL, "mon_crawl");
        $m!(MON_DROOL, "mon_drool");
        $m!(MON_SPIT, "mon_spit");
        $m!(MON_GAZE, "mon_gaze");
        $m!(MON_WAIL, "mon_wail");
        $m!(MON_SPORE, "mon_spore");
        $m!(MON_BEG, "mon_beg");
        $m!(MON_INSULT, "mon_insult");
        $m!(MON_MOAN, "mon_moan");
        $m!(RECOVER, "recover");
        $m!(BLIND, "blind");
        $m!(CONFUSED, "confused");
        $m!(POISONED, "poisoned");
        $m!(AFRAID, "afraid");
        $m!(PARALYZED, "paralyzed");
        $m!(DRUGGED, "drugged");
        $m!(SPEED, "speed");
        $m!(SLOW, "slow");
        $m!(SHIELD, "shield");
        $m!(BLESSED, "blessed");
        $m!(HERO, "hero");
        $m!(BERSERK, "berserk");
        $m!(BOLD, "bold");
        $m!(PROT_EVIL, "prot_evil");
        $m!(INVULN, "invuln");
        $m!(SEE_INVIS, "see_invis");
        $m!(INFRARED, "infrared");
        $m!(RES_ACID, "res_acid");
        $m!(RES_ELEC, "res_elec");
        $m!(RES_FIRE, "res_fire");
        $m!(RES_COLD, "res_cold");
        $m!(RES_POIS, "res_pois");
        $m!(STUN, "stun");
        $m!(CUT, "cut");
        $m!(STAIRS_UP, "stairs_up");
        $m!(STORE_ENTER, "store_enter");
        $m!(STORE_LEAVE, "store_leave");
        $m!(STORE_HOME, "store_home");
        $m!(MONEY1, "money1");
        $m!(MONEY2, "money2");
        $m!(MONEY3, "money3");
        $m!(SHOOT_HIT, "shoot_hit");
        $m!(STORE5, "store5");
        $m!(LOCKPICK, "lockpick");
        $m!(DISARM, "disarm");
        $m!(IDENT_BAD, "identify_bad");
        $m!(IDENT_EGO, "identify_ego");
        $m!(IDENT_ART, "identify_art");
        $m!(BR_ELEMENTS, "breathe_elements");
        $m!(BR_FROST, "breathe_frost");
        $m!(BR_ELEC, "breathe_elec");
        $m!(BR_ACID, "breathe_acid");
        $m!(BR_GAS, "breathe_gas");
        $m!(BR_FIRE, "breathe_fire");
        $m!(BR_DISEN, "breathe_disenchant");
        $m!(BR_CHAOS, "breathe_chaos");
        $m!(BR_SHARDS, "breathe_shards");
        $m!(BR_SOUND, "breathe_sound");
        $m!(BR_LIGHT, "breathe_light");
        $m!(BR_DARK, "breathe_dark");
        $m!(BR_NETHER, "breathe_nether");
        $m!(BR_NEXUS, "breathe_nexus");
        $m!(BR_TIME, "breathe_time");
        $m!(BR_INERTIA, "breathe_inertia");
        $m!(BR_GRAVITY, "breathe_gravity");
        $m!(BR_PLASMA, "breathe_plasma");
        $m!(BR_FORCE, "breathe_force");
        $m!(SUM_MONSTER, "summon_monster");
        $m!(SUM_AINU, "summon_ainu");
        $m!(SUM_UNDEAD, "summon_undead");
        $m!(SUM_ANIMAL, "summon_animal");
        $m!(SUM_SPIDER, "summon_spider");
        $m!(SUM_HOUND, "summon_hound");
        $m!(SUM_HYDRA, "summon_hydra");
        $m!(SUM_DEMON, "summon_demon");
        $m!(SUM_DRAGON, "summon_dragon");
        $m!(SUM_HI_UNDEAD, "summon_gr_undead");
        $m!(SUM_HI_DRAGON, "summon_gr_dragon");
        $m!(SUM_HI_DEMON, "summon_gr_demon");
        $m!(SUM_WRAITH, "summon_ringwraith");
        $m!(SUM_UNIQUE, "summon_unique");
        $m!(WIELD, "wield");
        $m!(QUIVER, "quiver");
        $m!(CURSED, "cursed");
        $m!(RUNE, "rune");
        $m!(HUNGRY, "hungry");
        $m!(NOTICE, "notice");
        $m!(AMBIENT_DAY, "ambient_day");
        $m!(AMBIENT_NITE, "ambient_nite");
        $m!(AMBIENT_DNG1, "ambient_dng1");
        $m!(AMBIENT_DNG2, "ambient_dng2");
        $m!(AMBIENT_DNG3, "ambient_dng3");
        $m!(AMBIENT_DNG4, "ambient_dng4");
        $m!(AMBIENT_DNG5, "ambient_dng5");
        $m!(CREATE_TRAP, "mon_create_trap");
        $m!(SHRIEK, "mon_shriek");
        $m!(CAST_FEAR, "mon_cast_fear");
        $m!(HIT_GOOD, "hit_good");
        $m!(HIT_GREAT, "hit_great");
        $m!(HIT_SUPERB, "hit_superb");
        $m!(HIT_HI_GREAT, "hit_hi_great");
        $m!(HIT_HI_SUPERB, "hit_hi_superb");
        $m!(SPELL, "cast_spell");
        $m!(PRAYER, "pray_prayer");
        $m!(KILL_UNIQUE, "kill_unique");
        $m!(KILL_KING, "kill_king");
        $m!(DRAIN_STAT, "drain_stat");
        $m!(MULTIPLY, "multiply");
        $m!(SCRAMBLE, "scramble");
        $m!(MAX, NULL);
    };
}

/// C `MSG` value 0 from `list-message.h` (including any enum prefix).
pub const MSG_GENERIC: i32 = 0;
/// C `MSG` value 1 from `list-message.h` (including any enum prefix).
pub const MSG_BIRTH: i32 = 1;
/// C `MSG` value 2 from `list-message.h` (including any enum prefix).
pub const MSG_HIT: i32 = 2;
/// C `MSG` value 3 from `list-message.h` (including any enum prefix).
pub const MSG_MISS: i32 = 3;
/// C `MSG` value 4 from `list-message.h` (including any enum prefix).
pub const MSG_FLEE: i32 = 4;
/// C `MSG` value 5 from `list-message.h` (including any enum prefix).
pub const MSG_DROP: i32 = 5;
/// C `MSG` value 6 from `list-message.h` (including any enum prefix).
pub const MSG_KILL: i32 = 6;
/// C `MSG` value 7 from `list-message.h` (including any enum prefix).
pub const MSG_LEVEL: i32 = 7;
/// C `MSG` value 8 from `list-message.h` (including any enum prefix).
pub const MSG_DEATH: i32 = 8;
/// C `MSG` value 9 from `list-message.h` (including any enum prefix).
pub const MSG_STUDY: i32 = 9;
/// C `MSG` value 10 from `list-message.h` (including any enum prefix).
pub const MSG_TELEPORT: i32 = 10;
/// C `MSG` value 11 from `list-message.h` (including any enum prefix).
pub const MSG_SHOOT: i32 = 11;
/// C `MSG` value 12 from `list-message.h` (including any enum prefix).
pub const MSG_QUAFF: i32 = 12;
/// C `MSG` value 13 from `list-message.h` (including any enum prefix).
pub const MSG_ZAP_ROD: i32 = 13;
/// C `MSG` value 14 from `list-message.h` (including any enum prefix).
pub const MSG_WALK: i32 = 14;
/// C `MSG` value 15 from `list-message.h` (including any enum prefix).
pub const MSG_TPOTHER: i32 = 15;
/// C `MSG` value 16 from `list-message.h` (including any enum prefix).
pub const MSG_HITWALL: i32 = 16;
/// C `MSG` value 17 from `list-message.h` (including any enum prefix).
pub const MSG_EAT: i32 = 17;
/// C `MSG` value 18 from `list-message.h` (including any enum prefix).
pub const MSG_STORE1: i32 = 18;
/// C `MSG` value 19 from `list-message.h` (including any enum prefix).
pub const MSG_STORE2: i32 = 19;
/// C `MSG` value 20 from `list-message.h` (including any enum prefix).
pub const MSG_STORE3: i32 = 20;
/// C `MSG` value 21 from `list-message.h` (including any enum prefix).
pub const MSG_STORE4: i32 = 21;
/// C `MSG` value 22 from `list-message.h` (including any enum prefix).
pub const MSG_DIG: i32 = 22;
/// C `MSG` value 23 from `list-message.h` (including any enum prefix).
pub const MSG_OPENDOOR: i32 = 23;
/// C `MSG` value 24 from `list-message.h` (including any enum prefix).
pub const MSG_SHUTDOOR: i32 = 24;
/// C `MSG` value 25 from `list-message.h` (including any enum prefix).
pub const MSG_TPLEVEL: i32 = 25;
/// C `MSG` value 26 from `list-message.h` (including any enum prefix).
pub const MSG_BELL: i32 = 26;
/// C `MSG` value 27 from `list-message.h` (including any enum prefix).
pub const MSG_NOTHING_TO_OPEN: i32 = 27;
/// C `MSG` value 28 from `list-message.h` (including any enum prefix).
pub const MSG_LOCKPICK_FAIL: i32 = 28;
/// C `MSG` value 29 from `list-message.h` (including any enum prefix).
pub const MSG_STAIRS_DOWN: i32 = 29;
/// C `MSG` value 30 from `list-message.h` (including any enum prefix).
pub const MSG_HITPOINT_WARN: i32 = 30;
/// C `MSG` value 31 from `list-message.h` (including any enum prefix).
pub const MSG_ACT_ARTIFACT: i32 = 31;
/// C `MSG` value 32 from `list-message.h` (including any enum prefix).
pub const MSG_USE_STAFF: i32 = 32;
/// C `MSG` value 33 from `list-message.h` (including any enum prefix).
pub const MSG_DESTROY: i32 = 33;
/// C `MSG` value 34 from `list-message.h` (including any enum prefix).
pub const MSG_MON_HIT: i32 = 34;
/// C `MSG` value 35 from `list-message.h` (including any enum prefix).
pub const MSG_MON_TOUCH: i32 = 35;
/// C `MSG` value 36 from `list-message.h` (including any enum prefix).
pub const MSG_MON_PUNCH: i32 = 36;
/// C `MSG` value 37 from `list-message.h` (including any enum prefix).
pub const MSG_MON_KICK: i32 = 37;
/// C `MSG` value 38 from `list-message.h` (including any enum prefix).
pub const MSG_MON_CLAW: i32 = 38;
/// C `MSG` value 39 from `list-message.h` (including any enum prefix).
pub const MSG_MON_BITE: i32 = 39;
/// C `MSG` value 40 from `list-message.h` (including any enum prefix).
pub const MSG_MON_STING: i32 = 40;
/// C `MSG` value 41 from `list-message.h` (including any enum prefix).
pub const MSG_MON_BUTT: i32 = 41;
/// C `MSG` value 42 from `list-message.h` (including any enum prefix).
pub const MSG_MON_CRUSH: i32 = 42;
/// C `MSG` value 43 from `list-message.h` (including any enum prefix).
pub const MSG_MON_ENGULF: i32 = 43;
/// C `MSG` value 44 from `list-message.h` (including any enum prefix).
pub const MSG_MON_CRAWL: i32 = 44;
/// C `MSG` value 45 from `list-message.h` (including any enum prefix).
pub const MSG_MON_DROOL: i32 = 45;
/// C `MSG` value 46 from `list-message.h` (including any enum prefix).
pub const MSG_MON_SPIT: i32 = 46;
/// C `MSG` value 47 from `list-message.h` (including any enum prefix).
pub const MSG_MON_GAZE: i32 = 47;
/// C `MSG` value 48 from `list-message.h` (including any enum prefix).
pub const MSG_MON_WAIL: i32 = 48;
/// C `MSG` value 49 from `list-message.h` (including any enum prefix).
pub const MSG_MON_SPORE: i32 = 49;
/// C `MSG` value 50 from `list-message.h` (including any enum prefix).
pub const MSG_MON_BEG: i32 = 50;
/// C `MSG` value 51 from `list-message.h` (including any enum prefix).
pub const MSG_MON_INSULT: i32 = 51;
/// C `MSG` value 52 from `list-message.h` (including any enum prefix).
pub const MSG_MON_MOAN: i32 = 52;
/// C `MSG` value 53 from `list-message.h` (including any enum prefix).
pub const MSG_RECOVER: i32 = 53;
/// C `MSG` value 54 from `list-message.h` (including any enum prefix).
pub const MSG_BLIND: i32 = 54;
/// C `MSG` value 55 from `list-message.h` (including any enum prefix).
pub const MSG_CONFUSED: i32 = 55;
/// C `MSG` value 56 from `list-message.h` (including any enum prefix).
pub const MSG_POISONED: i32 = 56;
/// C `MSG` value 57 from `list-message.h` (including any enum prefix).
pub const MSG_AFRAID: i32 = 57;
/// C `MSG` value 58 from `list-message.h` (including any enum prefix).
pub const MSG_PARALYZED: i32 = 58;
/// C `MSG` value 59 from `list-message.h` (including any enum prefix).
pub const MSG_DRUGGED: i32 = 59;
/// C `MSG` value 60 from `list-message.h` (including any enum prefix).
pub const MSG_SPEED: i32 = 60;
/// C `MSG` value 61 from `list-message.h` (including any enum prefix).
pub const MSG_SLOW: i32 = 61;
/// C `MSG` value 62 from `list-message.h` (including any enum prefix).
pub const MSG_SHIELD: i32 = 62;
/// C `MSG` value 63 from `list-message.h` (including any enum prefix).
pub const MSG_BLESSED: i32 = 63;
/// C `MSG` value 64 from `list-message.h` (including any enum prefix).
pub const MSG_HERO: i32 = 64;
/// C `MSG` value 65 from `list-message.h` (including any enum prefix).
pub const MSG_BERSERK: i32 = 65;
/// C `MSG` value 66 from `list-message.h` (including any enum prefix).
pub const MSG_BOLD: i32 = 66;
/// C `MSG` value 67 from `list-message.h` (including any enum prefix).
pub const MSG_PROT_EVIL: i32 = 67;
/// C `MSG` value 68 from `list-message.h` (including any enum prefix).
pub const MSG_INVULN: i32 = 68;
/// C `MSG` value 69 from `list-message.h` (including any enum prefix).
pub const MSG_SEE_INVIS: i32 = 69;
/// C `MSG` value 70 from `list-message.h` (including any enum prefix).
pub const MSG_INFRARED: i32 = 70;
/// C `MSG` value 71 from `list-message.h` (including any enum prefix).
pub const MSG_RES_ACID: i32 = 71;
/// C `MSG` value 72 from `list-message.h` (including any enum prefix).
pub const MSG_RES_ELEC: i32 = 72;
/// C `MSG` value 73 from `list-message.h` (including any enum prefix).
pub const MSG_RES_FIRE: i32 = 73;
/// C `MSG` value 74 from `list-message.h` (including any enum prefix).
pub const MSG_RES_COLD: i32 = 74;
/// C `MSG` value 75 from `list-message.h` (including any enum prefix).
pub const MSG_RES_POIS: i32 = 75;
/// C `MSG` value 76 from `list-message.h` (including any enum prefix).
pub const MSG_STUN: i32 = 76;
/// C `MSG` value 77 from `list-message.h` (including any enum prefix).
pub const MSG_CUT: i32 = 77;
/// C `MSG` value 78 from `list-message.h` (including any enum prefix).
pub const MSG_STAIRS_UP: i32 = 78;
/// C `MSG` value 79 from `list-message.h` (including any enum prefix).
pub const MSG_STORE_ENTER: i32 = 79;
/// C `MSG` value 80 from `list-message.h` (including any enum prefix).
pub const MSG_STORE_LEAVE: i32 = 80;
/// C `MSG` value 81 from `list-message.h` (including any enum prefix).
pub const MSG_STORE_HOME: i32 = 81;
/// C `MSG` value 82 from `list-message.h` (including any enum prefix).
pub const MSG_MONEY1: i32 = 82;
/// C `MSG` value 83 from `list-message.h` (including any enum prefix).
pub const MSG_MONEY2: i32 = 83;
/// C `MSG` value 84 from `list-message.h` (including any enum prefix).
pub const MSG_MONEY3: i32 = 84;
/// C `MSG` value 85 from `list-message.h` (including any enum prefix).
pub const MSG_SHOOT_HIT: i32 = 85;
/// C `MSG` value 86 from `list-message.h` (including any enum prefix).
pub const MSG_STORE5: i32 = 86;
/// C `MSG` value 87 from `list-message.h` (including any enum prefix).
pub const MSG_LOCKPICK: i32 = 87;
/// C `MSG` value 88 from `list-message.h` (including any enum prefix).
pub const MSG_DISARM: i32 = 88;
/// C `MSG` value 89 from `list-message.h` (including any enum prefix).
pub const MSG_IDENT_BAD: i32 = 89;
/// C `MSG` value 90 from `list-message.h` (including any enum prefix).
pub const MSG_IDENT_EGO: i32 = 90;
/// C `MSG` value 91 from `list-message.h` (including any enum prefix).
pub const MSG_IDENT_ART: i32 = 91;
/// C `MSG` value 92 from `list-message.h` (including any enum prefix).
pub const MSG_BR_ELEMENTS: i32 = 92;
/// C `MSG` value 93 from `list-message.h` (including any enum prefix).
pub const MSG_BR_FROST: i32 = 93;
/// C `MSG` value 94 from `list-message.h` (including any enum prefix).
pub const MSG_BR_ELEC: i32 = 94;
/// C `MSG` value 95 from `list-message.h` (including any enum prefix).
pub const MSG_BR_ACID: i32 = 95;
/// C `MSG` value 96 from `list-message.h` (including any enum prefix).
pub const MSG_BR_GAS: i32 = 96;
/// C `MSG` value 97 from `list-message.h` (including any enum prefix).
pub const MSG_BR_FIRE: i32 = 97;
/// C `MSG` value 98 from `list-message.h` (including any enum prefix).
pub const MSG_BR_DISEN: i32 = 98;
/// C `MSG` value 99 from `list-message.h` (including any enum prefix).
pub const MSG_BR_CHAOS: i32 = 99;
/// C `MSG` value 100 from `list-message.h` (including any enum prefix).
pub const MSG_BR_SHARDS: i32 = 100;
/// C `MSG` value 101 from `list-message.h` (including any enum prefix).
pub const MSG_BR_SOUND: i32 = 101;
/// C `MSG` value 102 from `list-message.h` (including any enum prefix).
pub const MSG_BR_LIGHT: i32 = 102;
/// C `MSG` value 103 from `list-message.h` (including any enum prefix).
pub const MSG_BR_DARK: i32 = 103;
/// C `MSG` value 104 from `list-message.h` (including any enum prefix).
pub const MSG_BR_NETHER: i32 = 104;
/// C `MSG` value 105 from `list-message.h` (including any enum prefix).
pub const MSG_BR_NEXUS: i32 = 105;
/// C `MSG` value 106 from `list-message.h` (including any enum prefix).
pub const MSG_BR_TIME: i32 = 106;
/// C `MSG` value 107 from `list-message.h` (including any enum prefix).
pub const MSG_BR_INERTIA: i32 = 107;
/// C `MSG` value 108 from `list-message.h` (including any enum prefix).
pub const MSG_BR_GRAVITY: i32 = 108;
/// C `MSG` value 109 from `list-message.h` (including any enum prefix).
pub const MSG_BR_PLASMA: i32 = 109;
/// C `MSG` value 110 from `list-message.h` (including any enum prefix).
pub const MSG_BR_FORCE: i32 = 110;
/// C `MSG` value 111 from `list-message.h` (including any enum prefix).
pub const MSG_SUM_MONSTER: i32 = 111;
/// C `MSG` value 112 from `list-message.h` (including any enum prefix).
pub const MSG_SUM_AINU: i32 = 112;
/// C `MSG` value 113 from `list-message.h` (including any enum prefix).
pub const MSG_SUM_UNDEAD: i32 = 113;
/// C `MSG` value 114 from `list-message.h` (including any enum prefix).
pub const MSG_SUM_ANIMAL: i32 = 114;
/// C `MSG` value 115 from `list-message.h` (including any enum prefix).
pub const MSG_SUM_SPIDER: i32 = 115;
/// C `MSG` value 116 from `list-message.h` (including any enum prefix).
pub const MSG_SUM_HOUND: i32 = 116;
/// C `MSG` value 117 from `list-message.h` (including any enum prefix).
pub const MSG_SUM_HYDRA: i32 = 117;
/// C `MSG` value 118 from `list-message.h` (including any enum prefix).
pub const MSG_SUM_DEMON: i32 = 118;
/// C `MSG` value 119 from `list-message.h` (including any enum prefix).
pub const MSG_SUM_DRAGON: i32 = 119;
/// C `MSG` value 120 from `list-message.h` (including any enum prefix).
pub const MSG_SUM_HI_UNDEAD: i32 = 120;
/// C `MSG` value 121 from `list-message.h` (including any enum prefix).
pub const MSG_SUM_HI_DRAGON: i32 = 121;
/// C `MSG` value 122 from `list-message.h` (including any enum prefix).
pub const MSG_SUM_HI_DEMON: i32 = 122;
/// C `MSG` value 123 from `list-message.h` (including any enum prefix).
pub const MSG_SUM_WRAITH: i32 = 123;
/// C `MSG` value 124 from `list-message.h` (including any enum prefix).
pub const MSG_SUM_UNIQUE: i32 = 124;
/// C `MSG` value 125 from `list-message.h` (including any enum prefix).
pub const MSG_WIELD: i32 = 125;
/// C `MSG` value 126 from `list-message.h` (including any enum prefix).
pub const MSG_QUIVER: i32 = 126;
/// C `MSG` value 127 from `list-message.h` (including any enum prefix).
pub const MSG_CURSED: i32 = 127;
/// C `MSG` value 128 from `list-message.h` (including any enum prefix).
pub const MSG_RUNE: i32 = 128;
/// C `MSG` value 129 from `list-message.h` (including any enum prefix).
pub const MSG_HUNGRY: i32 = 129;
/// C `MSG` value 130 from `list-message.h` (including any enum prefix).
pub const MSG_NOTICE: i32 = 130;
/// C `MSG` value 131 from `list-message.h` (including any enum prefix).
pub const MSG_AMBIENT_DAY: i32 = 131;
/// C `MSG` value 132 from `list-message.h` (including any enum prefix).
pub const MSG_AMBIENT_NITE: i32 = 132;
/// C `MSG` value 133 from `list-message.h` (including any enum prefix).
pub const MSG_AMBIENT_DNG1: i32 = 133;
/// C `MSG` value 134 from `list-message.h` (including any enum prefix).
pub const MSG_AMBIENT_DNG2: i32 = 134;
/// C `MSG` value 135 from `list-message.h` (including any enum prefix).
pub const MSG_AMBIENT_DNG3: i32 = 135;
/// C `MSG` value 136 from `list-message.h` (including any enum prefix).
pub const MSG_AMBIENT_DNG4: i32 = 136;
/// C `MSG` value 137 from `list-message.h` (including any enum prefix).
pub const MSG_AMBIENT_DNG5: i32 = 137;
/// C `MSG` value 138 from `list-message.h` (including any enum prefix).
pub const MSG_CREATE_TRAP: i32 = 138;
/// C `MSG` value 139 from `list-message.h` (including any enum prefix).
pub const MSG_SHRIEK: i32 = 139;
/// C `MSG` value 140 from `list-message.h` (including any enum prefix).
pub const MSG_CAST_FEAR: i32 = 140;
/// C `MSG` value 141 from `list-message.h` (including any enum prefix).
pub const MSG_HIT_GOOD: i32 = 141;
/// C `MSG` value 142 from `list-message.h` (including any enum prefix).
pub const MSG_HIT_GREAT: i32 = 142;
/// C `MSG` value 143 from `list-message.h` (including any enum prefix).
pub const MSG_HIT_SUPERB: i32 = 143;
/// C `MSG` value 144 from `list-message.h` (including any enum prefix).
pub const MSG_HIT_HI_GREAT: i32 = 144;
/// C `MSG` value 145 from `list-message.h` (including any enum prefix).
pub const MSG_HIT_HI_SUPERB: i32 = 145;
/// C `MSG` value 146 from `list-message.h` (including any enum prefix).
pub const MSG_SPELL: i32 = 146;
/// C `MSG` value 147 from `list-message.h` (including any enum prefix).
pub const MSG_PRAYER: i32 = 147;
/// C `MSG` value 148 from `list-message.h` (including any enum prefix).
pub const MSG_KILL_UNIQUE: i32 = 148;
/// C `MSG` value 149 from `list-message.h` (including any enum prefix).
pub const MSG_KILL_KING: i32 = 149;
/// C `MSG` value 150 from `list-message.h` (including any enum prefix).
pub const MSG_DRAIN_STAT: i32 = 150;
/// C `MSG` value 151 from `list-message.h` (including any enum prefix).
pub const MSG_MULTIPLY: i32 = 151;
/// C `MSG` value 152 from `list-message.h` (including any enum prefix).
pub const MSG_SCRAMBLE: i32 = 152;
/// C `MSG` value 153 from `list-message.h` (including any enum prefix).
pub const MSG_MAX: i32 = 153;
pub const SOUND_MAX: i32 = MSG_MAX;
