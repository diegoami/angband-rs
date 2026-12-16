//!
//! \file list-effects.h
//! \brief List of effects
//!
//! name: effect code
//! aim: does the effect require aiming?
//! info: info label for spells
//! args: how many arguments the description takes
//! info flags: flags for object description
//! description: text of description
//! menu_name: format string for menu name; use an empty string if there's no
//! plan to use it from a menu
//!
//!
//! The `EFFECT` entries and their argument order match the C at the pin.
//! The index constants use the C consumer's prefix and any fixed offset.

/// Number of `EFFECT` entries in `list-effects.h`.
pub const EF_COUNT: usize = 112;

/// Invoke a macro on every C entry, in file order and with the same arguments.
#[macro_export]
macro_rules! list_effects_entries {
    ($m:ident) => {
        $m!(RANDOM,						false,	NULL,		0,		EFINFO_NONE,	"randomly ",	"");
        $m!(DAMAGE,						false,	"hurt",		1,		EFINFO_DICE,	"does %s damage to the player",	"");
        $m!(HEAL_HP,						false,	"heal",		2,		EFINFO_HEAL,	"heals %s hitpoints%s",	"heal self");
        $m!(MON_HEAL_HP,					false,	NULL,		0,		EFINFO_NONE,	"heals monster hitpoints",	"");
        $m!(MON_HEAL_KIN,				false,	NULL,		0,		EFINFO_NONE,	"heals fellow monster hitpoints",	"");
        $m!(NOURISH,						false,	NULL,		3,		EFINFO_FOOD,	"%s for %s turns (%s percent)",	"%s %s");
        $m!(CRUNCH,						false,	NULL,		0,		EFINFO_NONE,	"crunches",	"");
        $m!(CURE,						false,	NULL,		1,		EFINFO_CURE,	"cures %s",	"cure %s");
        $m!(TIMED_SET,					false,	NULL,		2,		EFINFO_TIMED,	"administers %s for %s turns",	"administer %s");
        $m!(TIMED_INC,					false,	"dur",		2,		EFINFO_TIMED,	"extends %s for %s turns",	"extend %s");
        $m!(TIMED_INC_NO_RES,			false,	"dur",		2,		EFINFO_TIMED,	"extends %s for %s turns (unresistable)",	"extend %s");
        $m!(MON_TIMED_INC,				false,	NULL,		2,		EFINFO_TIMED,	"increases monster %s by %s turns",	"");
        $m!(TIMED_DEC,					false,	NULL,		2,		EFINFO_TIMED,	"reduces length of %s by %s turns",	"reduce %s");
        $m!(GLYPH,						false,	NULL,		1,		EFINFO_NONE,	"inscribes a glyph beneath you",	"inscribe a glyph");
        $m!(WEB,							false,	NULL,		0,		EFINFO_NONE,	"creates a web",	"create a web");
        $m!(RESTORE_STAT,				false,	NULL,		1,		EFINFO_STAT,	"restores your %s",	"restore %s");
        $m!(DRAIN_STAT,					false,	NULL,		1,		EFINFO_STAT,	"reduces your %s",	"");
        $m!(LOSE_RANDOM_STAT,			false,	NULL,		1,		EFINFO_STAT,	"reduces a stat other than %s",	"");
        $m!(GAIN_STAT,					false,	NULL,		1,		EFINFO_STAT,	"increases your %s",	"");
        $m!(RESTORE_EXP,					false,	NULL,		0,		EFINFO_NONE,	"restores your experience",	"restore experience");
        $m!(GAIN_EXP,					false,	NULL,		1,		EFINFO_CONST,	"grants %d experience points",	"");
        $m!(DRAIN_LIGHT,					false,	NULL,		0,		EFINFO_NONE,	"drains your light source",	"");
        $m!(DRAIN_MANA,					false,	NULL,		0,		EFINFO_NONE,	"drains some mana",	"");
        $m!(RESTORE_MANA,				false,	NULL,		0,		EFINFO_NONE,	"restores some mana",	"restore some mana");
        $m!(REMOVE_CURSE,				false,	NULL,		1,		EFINFO_DICE,	"attempts power %s removal of a single curse on an object",	"remove curse");
        $m!(RECALL,						false,	NULL,		0,		EFINFO_NONE,	"returns you from the dungeon or takes you to the dungeon after a short delay",	"recall");
        $m!(DEEP_DESCENT,				false,	NULL,		0,		EFINFO_NONE,	"teleports you up to five dungeon levels lower than the lowest point you have reached so far", "descend to the depths");
        $m!(ALTER_REALITY,				false,	NULL,		0,		EFINFO_NONE,	"creates a new dungeon level",	"alter reality");
        $m!(MAP_AREA,					false,	NULL,		0,		EFINFO_NONE,	"maps the area around you",	"map surroundings");
        $m!(READ_MINDS,					false,	NULL,		0,		EFINFO_NONE,	"maps the area around recently detected monsters",	"read minds");
        $m!(DETECT_TRAPS,				false,	NULL,		0,		EFINFO_NONE,	"detects traps nearby",	"detect traps");
        $m!(DETECT_DOORS,				false,	NULL,		0,		EFINFO_NONE,	"detects doors nearby",	"detect doors");
        $m!(DETECT_STAIRS,				false,	NULL,		0,		EFINFO_NONE,	"detects stairs nearby",	"detect stairs");
        $m!(DETECT_ORE,					false,	NULL,		0,		EFINFO_NONE,	"detects veins nearby",	"detect veins");
        $m!(SENSE_GOLD,					false,	NULL,		0,		EFINFO_NONE,	"senses gold nearby",	"sense gold");
        $m!(DETECT_GOLD,					false,	NULL,		0,		EFINFO_NONE,	"detects gold nearby",	"detect gold");
        $m!(SENSE_OBJECTS,				false,	NULL,		0,		EFINFO_NONE,	"senses objects nearby",	"sense objects");
        $m!(DETECT_OBJECTS,				false,	NULL,		0,		EFINFO_NONE,	"detects objects nearby",	"detect objects");
        $m!(DETECT_LIVING_MONSTERS,		false,	NULL,		0,		EFINFO_NONE,	"detects living creatures nearby",	"detect living");
        $m!(DETECT_VISIBLE_MONSTERS,		false,	NULL,		0,		EFINFO_NONE,	"detects visible creatures nearby",	"detect visible");
        $m!(DETECT_INVISIBLE_MONSTERS,	false,	NULL,		0,		EFINFO_NONE,	"detects invisible creatures nearby",	"detect invisible");
        $m!(DETECT_FEARFUL_MONSTERS,		false,	NULL,		0,		EFINFO_NONE,	"detects creatures nearby which are susceptible to fear",	"detect fearful");
        $m!(IDENTIFY,					false,	NULL,		0,		EFINFO_NONE,	"identifies a single unknown rune on a selected item",	"identify");
        $m!(DETECT_EVIL,					false,	NULL,		0,		EFINFO_NONE,	"detects evil creatures nearby",	"detect evil");
        $m!(DETECT_SOUL,					false,	NULL,		0,		EFINFO_NONE,	"detects creatures with a spirit nearby",	"detect souls");
        $m!(CREATE_STAIRS,				false,	NULL,		0,		EFINFO_NONE,	"creates a staircase beneath your feet",	"create stairs");
        $m!(DISENCHANT,					false,	NULL,		0,		EFINFO_NONE,	"disenchants one of your wielded items",	"disenchant item");
        $m!(ENCHANT,						false,	NULL,		0,		EFINFO_NONE,	"attempts to magically enhance an item",	"enchant item");
        $m!(RECHARGE,					false,	"power",	0,		EFINFO_NONE,	"tries to recharge a wand or staff, destroying the wand or staff on failure",	"recharge");
        $m!(PROJECT_LOS,					false,	"power",	1,		EFINFO_SEEN,	"%s which are in line of sight",	"%s in line of sight");
        $m!(PROJECT_LOS_AWARE,			false,	"power",	1,		EFINFO_SEEN,	"%s which are in line of sight",	"%s in line of sight");
        $m!(ACQUIRE,						false,	NULL,		0,		EFINFO_NONE,	"creates good items nearby",	"create good items");
        $m!(WAKE,						false,	NULL,		0,		EFINFO_NONE,	"awakens all nearby sleeping monsters",	"awaken all");
        $m!(SUMMON,						false,	NULL,		1,		EFINFO_SUMM,	"summons %s at the current dungeon level",	"summon %s");
        $m!(BANISH,						false,	NULL,		0,		EFINFO_NONE,	"removes all of a given creature type from the level",	"banish");
        $m!(MASS_BANISH,					false,	NULL,		0,		EFINFO_NONE,	"removes all nearby creatures",	"banish all");
        $m!(PROBE,						false,	NULL,		0,		EFINFO_NONE,	"gives you information on the health and abilities of monsters you can see",	"probe");
        $m!(TELEPORT,					false,	"range",	2,		EFINFO_TELE,	"teleports %s randomly %s",	"teleport %s %s");
        $m!(TELEPORT_TO,					false,	NULL,		0,		EFINFO_NONE,	"teleports toward a target",	"teleport to target");
        $m!(TELEPORT_LEVEL,				false,	NULL,		0,		EFINFO_NONE,	"teleports you one level up or down",	"teleport level");
        $m!(RUBBLE,						false,	NULL,		0,		EFINFO_NONE,	"causes rubble to fall around you",	"");
        $m!(GRANITE,						false,	NULL,
0,		EFINFO_NONE,	"causes a granite wall to fall behind you",		"");
        $m!(DESTRUCTION,					false,	NULL,		1,		EFINFO_QUAKE,	"destroys an area around you in the shape of a circle radius %d, and blinds you for 1d10+10 turns",	"destroy area");
        $m!(EARTHQUAKE,					false,	NULL,		1,		EFINFO_QUAKE,	"causes an earthquake around you of radius %d",	"cause earthquake");
        $m!(LIGHT_LEVEL,					false,	NULL,		0,		EFINFO_NONE,	"completely lights up and magically maps the level",	"light level");
        $m!(DARKEN_LEVEL,				false,	NULL,		0,		EFINFO_NONE,	"completely darkens up and magically maps the level",	"darken level");
        $m!(LIGHT_AREA,					false,	NULL,		0,		EFINFO_NONE,	"lights up the surrounding area",	"light area");
        $m!(DARKEN_AREA,					false,	NULL,		0,		EFINFO_NONE,	"darkens the surrounding area",	"darken area");
        $m!(SPOT,						false,	"dam",		4,		EFINFO_SPOT,	"creates a ball of %s with radius %d, centred on and hitting the player, with full intensity to radius %d, dealing %s damage at the centre",	"engulf with %s");
        $m!(SPHERE,						false,	"dam",		4,		EFINFO_SPOT,	"creates a ball of %s with radius %d, centred on the player, with full intensity to radius %d, dealing %s damage at the centre",	"project %s");
        $m!(BALL,						true,	"dam",		3,		EFINFO_BALL,	"fires a ball of %s with radius %d, dealing %s damage at the centre",	"fire a ball of %s");
        $m!(BREATH,						true,	NULL,		3,		EFINFO_BREATH,	"breathes a cone of %s with width %d degrees, dealing %s damage at the source",	"breathe a cone of %s");
        $m!(ARC,							true,	"dam",		3,		EFINFO_BREATH,	"produces a cone of %s with width %d degrees, dealing %s damage at the source",	"produce a cone of %s");
        $m!(SHORT_BEAM,					true,	"dam",		3,		EFINFO_SHORT,	"produces a beam of %s with length %d, dealing %s damage",	"produce a beam of %s");
        $m!(LASH,						true,	NULL,		2,		EFINFO_LASH,	"fires a beam of %s length %d, dealing damage determined by blows",	"lash with %s");
        $m!(SWARM,						true,	"dam",		3,		EFINFO_BALL,	"fires a series of %s balls of radius %d, dealing %s damage at the centre of each",	"fire a swarm of %s balls");
        $m!(STRIKE,						true,	"dam",		3,		EFINFO_BALL,	"creates a ball of %s with radius %d, dealing %s damage at the centre",	"strike with %s");
        $m!(STAR,						false,	"dam",		2,		EFINFO_BOLTD,	"fires a line of %s in all directions, each dealing %s damage",	"fire a line of %s in all directions");
        $m!(STAR_BALL,					false,	"dam",		3,		EFINFO_BALL,	"fires balls of %s with radius %d in all directions, dealing %s damage at the centre of each",	"fire balls of %s in all directions");
        $m!(BOLT,						true,	"dam",		2,		EFINFO_BOLTD,	"casts a bolt of %s dealing %s damage",	"cast a bolt of %s");
        $m!(BEAM,						true,	"dam",		2,		EFINFO_BOLTD,	"casts a beam of %s dealing %s damage",	"cast a beam of %s");
        $m!(BOLT_OR_BEAM,				true,	"dam",		2,		EFINFO_BOLTD,	"casts a bolt or beam of %s dealing %s damage",	"cast a bolt or beam of %s");
        $m!(LINE,						true,	"dam",		2,		EFINFO_BOLTD,	"creates a line of %s dealing %s damage",	"create a line of %s");
        $m!(ALTER,						true,	NULL,		1,		EFINFO_BOLT,	"creates a line which %s",	"create a line which %s");
        $m!(BOLT_STATUS,					true,	NULL,		1,		EFINFO_BOLT,	"casts a bolt which %s",	"cast a bolt which %s");
        $m!(BOLT_STATUS_DAM,				true,	"dam",		2,		EFINFO_BOLTD,	"casts a bolt which %s, dealing %s damage",	"cast a bolt which %s");
        $m!(BOLT_AWARE,					true,	NULL,		1,		EFINFO_BOLT,	"creates a bolt which %s",	"create a bolt which %s");
        $m!(TOUCH,						false,	NULL,		1,		EFINFO_TOUCH,	"%s on all adjacent squares",	"%s all adjacent");
        $m!(TOUCH_AWARE,					false,	NULL,		1,		EFINFO_TOUCH,	"%s on all adjacent squares",	"%s all adjacent");
        $m!(CURSE_ARMOR,					false,	NULL,		0,		EFINFO_NONE,	"curses your worn armor",	"curse armor");
        $m!(CURSE_WEAPON,				false,	NULL,		0,		EFINFO_NONE,	"curses your wielded melee weapon",	"curse weapon");
        $m!(BRAND_WEAPON,				false,	NULL,		0,		EFINFO_NONE,	"brands your wielded melee weapon",	"brand weapon");
        $m!(BRAND_AMMO,					false,	NULL,		0,		EFINFO_NONE,	"brands a stack of ammunition",	"brand ammunition");
        $m!(BRAND_BOLTS,					false,	NULL,		0,		EFINFO_NONE,	"brands bolts with fire, in an unbalanced fashion",	"brand bolts");
        $m!(CREATE_ARROWS,				false,	NULL,		0,		EFINFO_NONE,	"uses a staff to create a stack of arrows",	"use staff for arrows");
        $m!(TAP_DEVICE,					false,	NULL,		0,		EFINFO_NONE,	"drains magical energy from a staff or wand",	"tap device");
        $m!(TAP_UNLIFE,					false,	"dam",		1,		EFINFO_DICE,	"drains %s mana from the closest undead monster, damaging it",	"tap unlife");
        $m!(SHAPECHANGE,					false,	NULL,		0,		EFINFO_NONE,	"changes the player's shape",	"change shape");
        $m!(CURSE,						true,	"dam",		0,		EFINFO_NONE,	"damages a monster directly",	"curse");
        $m!(COMMAND,						true,	NULL,		0,		EFINFO_NONE,	"takes control of a monster",	"command");
        $m!(JUMP_AND_BITE,				false,	NULL,		0,		EFINFO_NONE,	"jumps the player to the closest living monster and bites it",	"jump and bite");
        $m!(MOVE_ATTACK,					true,	"blows",	1,		EFINFO_DICE,	"moves the player up to 4 spaces and executes up to %d melee blows",	"move and attack");
        $m!(SINGLE_COMBAT,				true,	NULL,		0,		EFINFO_NONE,	"engages a monster in single combat",	"engage in single combat");
        $m!(MELEE_BLOWS,					true,	"blows",	1,		EFINFO_DICE,	"strikes %d blows against an adjacent monster",	"pummel");
        $m!(SWEEP,						false,	"blows",	1,		EFINFO_DICE,	"strikes %d blows against all adjacent monsters",	"sweep");
        $m!(BIZARRE,						true,	NULL,		0,		EFINFO_NONE,	"does bizarre things",	"do bizarre things");
        $m!(WONDER,						true,	NULL,		0,		EFINFO_NONE,	"creates random and unpredictable effects",	"create random effects");
        $m!(SELECT,						false,	NULL,		0,		EFINFO_NONE,	"selects one of ",	"");
        $m!(SET_VALUE,					false,	NULL,		0,		EFINFO_NONE,	"",					"");
        $m!(CLEAR_VALUE,					false,	NULL,		0,		EFINFO_NONE,	"",					"");
        $m!(SCRAMBLE_STATS,					false,  NULL,		0,		EFINFO_NONE,	"", 					"");
        $m!(UNSCRAMBLE_STATS,				false,	NULL,		0,		EFINFO_NONE,	"",					"");
    };
}

pub const EF_NONE: i32 = 0;
/// C `EF` value 1 from `list-effects.h` (including any enum prefix).
pub const EF_RANDOM: i32 = 1;
/// C `EF` value 2 from `list-effects.h` (including any enum prefix).
pub const EF_DAMAGE: i32 = 2;
/// C `EF` value 3 from `list-effects.h` (including any enum prefix).
pub const EF_HEAL_HP: i32 = 3;
/// C `EF` value 4 from `list-effects.h` (including any enum prefix).
pub const EF_MON_HEAL_HP: i32 = 4;
/// C `EF` value 5 from `list-effects.h` (including any enum prefix).
pub const EF_MON_HEAL_KIN: i32 = 5;
/// C `EF` value 6 from `list-effects.h` (including any enum prefix).
pub const EF_NOURISH: i32 = 6;
/// C `EF` value 7 from `list-effects.h` (including any enum prefix).
pub const EF_CRUNCH: i32 = 7;
/// C `EF` value 8 from `list-effects.h` (including any enum prefix).
pub const EF_CURE: i32 = 8;
/// C `EF` value 9 from `list-effects.h` (including any enum prefix).
pub const EF_TIMED_SET: i32 = 9;
/// C `EF` value 10 from `list-effects.h` (including any enum prefix).
pub const EF_TIMED_INC: i32 = 10;
/// C `EF` value 11 from `list-effects.h` (including any enum prefix).
pub const EF_TIMED_INC_NO_RES: i32 = 11;
/// C `EF` value 12 from `list-effects.h` (including any enum prefix).
pub const EF_MON_TIMED_INC: i32 = 12;
/// C `EF` value 13 from `list-effects.h` (including any enum prefix).
pub const EF_TIMED_DEC: i32 = 13;
/// C `EF` value 14 from `list-effects.h` (including any enum prefix).
pub const EF_GLYPH: i32 = 14;
/// C `EF` value 15 from `list-effects.h` (including any enum prefix).
pub const EF_WEB: i32 = 15;
/// C `EF` value 16 from `list-effects.h` (including any enum prefix).
pub const EF_RESTORE_STAT: i32 = 16;
/// C `EF` value 17 from `list-effects.h` (including any enum prefix).
pub const EF_DRAIN_STAT: i32 = 17;
/// C `EF` value 18 from `list-effects.h` (including any enum prefix).
pub const EF_LOSE_RANDOM_STAT: i32 = 18;
/// C `EF` value 19 from `list-effects.h` (including any enum prefix).
pub const EF_GAIN_STAT: i32 = 19;
/// C `EF` value 20 from `list-effects.h` (including any enum prefix).
pub const EF_RESTORE_EXP: i32 = 20;
/// C `EF` value 21 from `list-effects.h` (including any enum prefix).
pub const EF_GAIN_EXP: i32 = 21;
/// C `EF` value 22 from `list-effects.h` (including any enum prefix).
pub const EF_DRAIN_LIGHT: i32 = 22;
/// C `EF` value 23 from `list-effects.h` (including any enum prefix).
pub const EF_DRAIN_MANA: i32 = 23;
/// C `EF` value 24 from `list-effects.h` (including any enum prefix).
pub const EF_RESTORE_MANA: i32 = 24;
/// C `EF` value 25 from `list-effects.h` (including any enum prefix).
pub const EF_REMOVE_CURSE: i32 = 25;
/// C `EF` value 26 from `list-effects.h` (including any enum prefix).
pub const EF_RECALL: i32 = 26;
/// C `EF` value 27 from `list-effects.h` (including any enum prefix).
pub const EF_DEEP_DESCENT: i32 = 27;
/// C `EF` value 28 from `list-effects.h` (including any enum prefix).
pub const EF_ALTER_REALITY: i32 = 28;
/// C `EF` value 29 from `list-effects.h` (including any enum prefix).
pub const EF_MAP_AREA: i32 = 29;
/// C `EF` value 30 from `list-effects.h` (including any enum prefix).
pub const EF_READ_MINDS: i32 = 30;
/// C `EF` value 31 from `list-effects.h` (including any enum prefix).
pub const EF_DETECT_TRAPS: i32 = 31;
/// C `EF` value 32 from `list-effects.h` (including any enum prefix).
pub const EF_DETECT_DOORS: i32 = 32;
/// C `EF` value 33 from `list-effects.h` (including any enum prefix).
pub const EF_DETECT_STAIRS: i32 = 33;
/// C `EF` value 34 from `list-effects.h` (including any enum prefix).
pub const EF_DETECT_ORE: i32 = 34;
/// C `EF` value 35 from `list-effects.h` (including any enum prefix).
pub const EF_SENSE_GOLD: i32 = 35;
/// C `EF` value 36 from `list-effects.h` (including any enum prefix).
pub const EF_DETECT_GOLD: i32 = 36;
/// C `EF` value 37 from `list-effects.h` (including any enum prefix).
pub const EF_SENSE_OBJECTS: i32 = 37;
/// C `EF` value 38 from `list-effects.h` (including any enum prefix).
pub const EF_DETECT_OBJECTS: i32 = 38;
/// C `EF` value 39 from `list-effects.h` (including any enum prefix).
pub const EF_DETECT_LIVING_MONSTERS: i32 = 39;
/// C `EF` value 40 from `list-effects.h` (including any enum prefix).
pub const EF_DETECT_VISIBLE_MONSTERS: i32 = 40;
/// C `EF` value 41 from `list-effects.h` (including any enum prefix).
pub const EF_DETECT_INVISIBLE_MONSTERS: i32 = 41;
/// C `EF` value 42 from `list-effects.h` (including any enum prefix).
pub const EF_DETECT_FEARFUL_MONSTERS: i32 = 42;
/// C `EF` value 43 from `list-effects.h` (including any enum prefix).
pub const EF_IDENTIFY: i32 = 43;
/// C `EF` value 44 from `list-effects.h` (including any enum prefix).
pub const EF_DETECT_EVIL: i32 = 44;
/// C `EF` value 45 from `list-effects.h` (including any enum prefix).
pub const EF_DETECT_SOUL: i32 = 45;
/// C `EF` value 46 from `list-effects.h` (including any enum prefix).
pub const EF_CREATE_STAIRS: i32 = 46;
/// C `EF` value 47 from `list-effects.h` (including any enum prefix).
pub const EF_DISENCHANT: i32 = 47;
/// C `EF` value 48 from `list-effects.h` (including any enum prefix).
pub const EF_ENCHANT: i32 = 48;
/// C `EF` value 49 from `list-effects.h` (including any enum prefix).
pub const EF_RECHARGE: i32 = 49;
/// C `EF` value 50 from `list-effects.h` (including any enum prefix).
pub const EF_PROJECT_LOS: i32 = 50;
/// C `EF` value 51 from `list-effects.h` (including any enum prefix).
pub const EF_PROJECT_LOS_AWARE: i32 = 51;
/// C `EF` value 52 from `list-effects.h` (including any enum prefix).
pub const EF_ACQUIRE: i32 = 52;
/// C `EF` value 53 from `list-effects.h` (including any enum prefix).
pub const EF_WAKE: i32 = 53;
/// C `EF` value 54 from `list-effects.h` (including any enum prefix).
pub const EF_SUMMON: i32 = 54;
/// C `EF` value 55 from `list-effects.h` (including any enum prefix).
pub const EF_BANISH: i32 = 55;
/// C `EF` value 56 from `list-effects.h` (including any enum prefix).
pub const EF_MASS_BANISH: i32 = 56;
/// C `EF` value 57 from `list-effects.h` (including any enum prefix).
pub const EF_PROBE: i32 = 57;
/// C `EF` value 58 from `list-effects.h` (including any enum prefix).
pub const EF_TELEPORT: i32 = 58;
/// C `EF` value 59 from `list-effects.h` (including any enum prefix).
pub const EF_TELEPORT_TO: i32 = 59;
/// C `EF` value 60 from `list-effects.h` (including any enum prefix).
pub const EF_TELEPORT_LEVEL: i32 = 60;
/// C `EF` value 61 from `list-effects.h` (including any enum prefix).
pub const EF_RUBBLE: i32 = 61;
/// C `EF` value 62 from `list-effects.h` (including any enum prefix).
pub const EF_GRANITE: i32 = 62;
/// C `EF` value 63 from `list-effects.h` (including any enum prefix).
pub const EF_DESTRUCTION: i32 = 63;
/// C `EF` value 64 from `list-effects.h` (including any enum prefix).
pub const EF_EARTHQUAKE: i32 = 64;
/// C `EF` value 65 from `list-effects.h` (including any enum prefix).
pub const EF_LIGHT_LEVEL: i32 = 65;
/// C `EF` value 66 from `list-effects.h` (including any enum prefix).
pub const EF_DARKEN_LEVEL: i32 = 66;
/// C `EF` value 67 from `list-effects.h` (including any enum prefix).
pub const EF_LIGHT_AREA: i32 = 67;
/// C `EF` value 68 from `list-effects.h` (including any enum prefix).
pub const EF_DARKEN_AREA: i32 = 68;
/// C `EF` value 69 from `list-effects.h` (including any enum prefix).
pub const EF_SPOT: i32 = 69;
/// C `EF` value 70 from `list-effects.h` (including any enum prefix).
pub const EF_SPHERE: i32 = 70;
/// C `EF` value 71 from `list-effects.h` (including any enum prefix).
pub const EF_BALL: i32 = 71;
/// C `EF` value 72 from `list-effects.h` (including any enum prefix).
pub const EF_BREATH: i32 = 72;
/// C `EF` value 73 from `list-effects.h` (including any enum prefix).
pub const EF_ARC: i32 = 73;
/// C `EF` value 74 from `list-effects.h` (including any enum prefix).
pub const EF_SHORT_BEAM: i32 = 74;
/// C `EF` value 75 from `list-effects.h` (including any enum prefix).
pub const EF_LASH: i32 = 75;
/// C `EF` value 76 from `list-effects.h` (including any enum prefix).
pub const EF_SWARM: i32 = 76;
/// C `EF` value 77 from `list-effects.h` (including any enum prefix).
pub const EF_STRIKE: i32 = 77;
/// C `EF` value 78 from `list-effects.h` (including any enum prefix).
pub const EF_STAR: i32 = 78;
/// C `EF` value 79 from `list-effects.h` (including any enum prefix).
pub const EF_STAR_BALL: i32 = 79;
/// C `EF` value 80 from `list-effects.h` (including any enum prefix).
pub const EF_BOLT: i32 = 80;
/// C `EF` value 81 from `list-effects.h` (including any enum prefix).
pub const EF_BEAM: i32 = 81;
/// C `EF` value 82 from `list-effects.h` (including any enum prefix).
pub const EF_BOLT_OR_BEAM: i32 = 82;
/// C `EF` value 83 from `list-effects.h` (including any enum prefix).
pub const EF_LINE: i32 = 83;
/// C `EF` value 84 from `list-effects.h` (including any enum prefix).
pub const EF_ALTER: i32 = 84;
/// C `EF` value 85 from `list-effects.h` (including any enum prefix).
pub const EF_BOLT_STATUS: i32 = 85;
/// C `EF` value 86 from `list-effects.h` (including any enum prefix).
pub const EF_BOLT_STATUS_DAM: i32 = 86;
/// C `EF` value 87 from `list-effects.h` (including any enum prefix).
pub const EF_BOLT_AWARE: i32 = 87;
/// C `EF` value 88 from `list-effects.h` (including any enum prefix).
pub const EF_TOUCH: i32 = 88;
/// C `EF` value 89 from `list-effects.h` (including any enum prefix).
pub const EF_TOUCH_AWARE: i32 = 89;
/// C `EF` value 90 from `list-effects.h` (including any enum prefix).
pub const EF_CURSE_ARMOR: i32 = 90;
/// C `EF` value 91 from `list-effects.h` (including any enum prefix).
pub const EF_CURSE_WEAPON: i32 = 91;
/// C `EF` value 92 from `list-effects.h` (including any enum prefix).
pub const EF_BRAND_WEAPON: i32 = 92;
/// C `EF` value 93 from `list-effects.h` (including any enum prefix).
pub const EF_BRAND_AMMO: i32 = 93;
/// C `EF` value 94 from `list-effects.h` (including any enum prefix).
pub const EF_BRAND_BOLTS: i32 = 94;
/// C `EF` value 95 from `list-effects.h` (including any enum prefix).
pub const EF_CREATE_ARROWS: i32 = 95;
/// C `EF` value 96 from `list-effects.h` (including any enum prefix).
pub const EF_TAP_DEVICE: i32 = 96;
/// C `EF` value 97 from `list-effects.h` (including any enum prefix).
pub const EF_TAP_UNLIFE: i32 = 97;
/// C `EF` value 98 from `list-effects.h` (including any enum prefix).
pub const EF_SHAPECHANGE: i32 = 98;
/// C `EF` value 99 from `list-effects.h` (including any enum prefix).
pub const EF_CURSE: i32 = 99;
/// C `EF` value 100 from `list-effects.h` (including any enum prefix).
pub const EF_COMMAND: i32 = 100;
/// C `EF` value 101 from `list-effects.h` (including any enum prefix).
pub const EF_JUMP_AND_BITE: i32 = 101;
/// C `EF` value 102 from `list-effects.h` (including any enum prefix).
pub const EF_MOVE_ATTACK: i32 = 102;
/// C `EF` value 103 from `list-effects.h` (including any enum prefix).
pub const EF_SINGLE_COMBAT: i32 = 103;
/// C `EF` value 104 from `list-effects.h` (including any enum prefix).
pub const EF_MELEE_BLOWS: i32 = 104;
/// C `EF` value 105 from `list-effects.h` (including any enum prefix).
pub const EF_SWEEP: i32 = 105;
/// C `EF` value 106 from `list-effects.h` (including any enum prefix).
pub const EF_BIZARRE: i32 = 106;
/// C `EF` value 107 from `list-effects.h` (including any enum prefix).
pub const EF_WONDER: i32 = 107;
/// C `EF` value 108 from `list-effects.h` (including any enum prefix).
pub const EF_SELECT: i32 = 108;
/// C `EF` value 109 from `list-effects.h` (including any enum prefix).
pub const EF_SET_VALUE: i32 = 109;
/// C `EF` value 110 from `list-effects.h` (including any enum prefix).
pub const EF_CLEAR_VALUE: i32 = 110;
/// C `EF` value 111 from `list-effects.h` (including any enum prefix).
pub const EF_SCRAMBLE_STATS: i32 = 111;
/// C `EF` value 112 from `list-effects.h` (including any enum prefix).
pub const EF_UNSCRAMBLE_STATS: i32 = 112;
pub const EF_MAX: i32 = 113;
