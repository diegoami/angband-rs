//! Monster, melee, summoning, group and lore records at the pinned C sources.
//!
//! Fields retain C declaration order and scalar widths. Record pointers use
//! typed IDs; C-owned dynamic arrays use `Vec`. These are data frames only: no
//! C global, including `l_list`, is
//! reproduced as a Rust global. `l_list` is `GameState::lore`, indexed by race
//! (`mon-init.c:45,1911-1916`; `docs/ARCHITECTURE.md` §3).

use crate::list::mon_race_flags::RF_MAX;
use crate::list::mon_spells::RSF_MAX;
use crate::list::mon_temp_flags::MFLAG_MAX;
use crate::list::object_flags::OF_MAX;
use crate::list::player_flags::PF_MAX;
use crate::types::cave::Heatmap;
use crate::types::misc::{
    Bitflag, EffectId, Loc, MonsterBaseId, MonsterId, MonsterRaceId, ObjectId, ObjectKindId,
    RandomValue, Wchar,
};
use crate::types::target::Target;

/// Byte length of `MFLAG` sets (`monster.h:35-43`; `z-bitflag.h:27,42-44`).
pub const MFLAG_SIZE: usize = (MFLAG_MAX as usize).div_ceil(8);
/// Byte length of `RF` sets (`monster.h:65-71,97`; `z-bitflag.h:27,42-44`).
pub const RF_SIZE: usize = (RF_MAX as usize).div_ceil(8);
/// Byte length of `RSF` sets (`monster.h:122-129`; `z-bitflag.h:27,42-44`).
///
/// `RSF_MAX` comes from the final X-macro entry of the list. `RSF_COUNT` includes
/// that entry, so the C expression uses `RSF_MAX`, not the Rust entry count.
pub const RSF_SIZE: usize = (RSF_MAX as usize).div_ceil(8);
/// Byte length of object flag sets (`obj-properties.h:44-52,122`;
/// `z-bitflag.h:27,42-44`).
pub const OF_SIZE: usize = (OF_MAX as usize).div_ceil(8);
/// Byte length of intrinsic player flag sets (`player.h:40-51`).
pub const PF_SIZE: usize = (PF_MAX as usize).div_ceil(8);
/// Array length form of the C enum sentinel (`object.h:20-27`).
pub const ELEM_MAX: usize = crate::list::elements::ELEM_MAX as usize;
/// Array length form of the final monster-timed X-macro entry
/// (`mon-timed.h:33-40`; `list-mon-timed.h`). `MON_TMD_COUNT` includes `MAX`.
pub const MON_TMD_MAX: usize = crate::list::mon_timed::MON_TMD_MAX as usize;

/// Typed index of one direct-access `blow_methods` entry (`mon-init.c:92-100,216-240`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BlowMethodId(pub u16);

/// Typed index of one direct-access `blow_effects` entry (`mon-init.c:279-285,438-458`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BlowEffectId(pub u16);

/// Typed index within the fixed-size blow array of one race (`mon-init.c:1825-1851`).
///
/// This is a positional C index, not a permanent generation ID; lore uses the
/// same blow positions (`mon-lore.c:lore_update:638-649`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MonsterBlowId(pub u16);

/// Typed index of one direct-access `pain_messages` entry (`mon-init.c:529-552`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MonsterPainId(pub u16);

/// Typed link for a spell-power level node (`monster.h:169-181`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MonsterSpellLevelId(pub usize);

/// Typed link for a monster spell node (`monster.h:186-194`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MonsterSpellId(pub usize);

/// Typed link for an alternate spell message node (`monster.h:205-214`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MonsterAltmsgId(pub usize);

/// Typed link for a specified-drop node (`monster.h:234-241`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MonsterDropId(pub usize);

/// Typed link for a specific-friends node (`monster.h:254-262`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MonsterFriendsId(pub usize);

/// Typed link for a base-friends node (`monster.h:267-274`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MonsterFriendsBaseId(pub usize);

/// Typed link for a mimic-kind node (`monster.h:293-296`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MonsterMimicId(pub usize);

/// Typed link for a monster-shape node (`monster.h:301-306`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MonsterShapeId(pub usize);

/// Typed link for a melee action message node (`mon-blows.h:26-29`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BlowMessageId(pub usize);

/// Typed link for a summon-base filter node (`mon-summon.h:24-27`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MonsterBaseListId(pub usize);

/// Typed link for a summoning type; summon indices are C `int`
/// (`mon-summon.h:29-39`; `mon-summon.c:164-196`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SummonId(pub i32);

/// Typed link for a monster-group member-list node (`mon-group.h:23-26`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MonGroupListEntryId(pub usize);

/// Handle for the one explicit `GameState::player` targeted by a melee context.
///
/// The C field is a nullable `struct player *`, not a C arena index. This handle
/// carries neither a saved integer nor a generation; the player record itself
/// remains explicitly owned by game state (`mon-blows.h:54-68`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlayerId;

/**
 * Categories for the monster race flags
 *
 * `monster.h:monster_flag_type:74-95`.
 */
#[allow(non_camel_case_types)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(i32)]
pub enum MonsterFlagType {
    /// placeholder flag
    #[default]
    RFT_NONE = 0,
    /// an obvious property
    RFT_OBV = 1,
    /// for display purposes
    RFT_DISP = 2,
    /// related to generation
    RFT_GEN = 3,
    /// especially noteworthy for lore
    RFT_NOTE = 4,
    /// behaviour-related
    RFT_BEHAV = 5,
    /// drop details
    RFT_DROP = 6,
    /// detection properties
    RFT_DET = 7,
    /// environment shaping
    RFT_ALTER = 8,
    /// types of monster (noun)
    RFT_RACE_N = 9,
    /// types of monster (adjective)
    RFT_RACE_A = 10,
    /// vulnerabilities with no corresponding resistance
    RFT_VULN = 11,
    /// vulnerabilities with a corresponding resistance
    RFT_VULN_I = 12,
    /// elemental resistances
    RFT_RES = 13,
    /// immunity from status effects
    RFT_PROT = 14,
    RFT_MAX = 15,
}

/// The monster flag structure (`monster.h:monster_flag:134-141`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MonsterFlag {
    /// the RF_ index
    pub index: u16,
    /// RFT_ category; the C member is `uint16_t`, not the enum type
    pub r#type: u16,
    /// lore description
    pub desc: Option<String>,
}

/// Monster blows (`monster.h:monster_blow:143-153`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MonsterBlow {
    /// Unused after parsing. The final direct-access arrays nevertheless repair
    /// these links after copying (`mon-init.c:finish_parse_monster:1825-1851`).
    pub next: Option<MonsterBlowId>,
    /// Method
    pub method: Option<BlowMethodId>,
    /// Effect
    pub effect: Option<BlowEffectId>,
    /// Damage dice
    pub dice: RandomValue,
    /// Sightings of the blow (lore only)
    pub times_seen: i32,
}

/// Monster pain messages (`monster.h:monster_pain:155-163`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MonsterPain {
    pub messages: [Option<String>; 7],
    pub pain_idx: i32,
    pub next: Option<MonsterPainId>,
}

/// Monster spell levels (`monster.h:monster_spell_level:166-181`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MonsterSpellLevel {
    pub next: Option<MonsterSpellLevelId>,
    /// Spell power at which this level starts
    pub power: i32,
    /// Description of the attack used in lore text
    pub lore_desc: Option<String>,
    /// Color of the attack used in lore text
    pub lore_attr: u8,
    /// Color used in lore text when resisted
    pub lore_attr_resist: u8,
    /// Color used in lore text when resisted strongly
    pub lore_attr_immune: u8,
    /// Description of the attack
    pub message: Option<String>,
    /// Description of the attack if unseen
    pub blind_message: Option<String>,
    /// Description of a missed attack
    pub miss_message: Option<String>,
    /// Message on passing saving throw, if any
    pub save_message: Option<String>,
}

/// Monster spell types (`monster.h:monster_spell:183-194`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MonsterSpell {
    pub next: Option<MonsterSpellId>,
    /// Numerical index (RSF_FOO)
    pub index: u16,
    /// Flag for message colouring
    pub msgt: i32,
    /// To-hit level for the attack
    pub hit: i32,
    /// Effect(s) of the spell; the spell owns this effect chain
    /// (`mon-init.c:parse_mon_spell_effect:628-648,962-974`).
    pub effect: Option<EffectId>,
    /// Spell power dependent details
    pub level: Option<MonsterSpellLevelId>,
}

/**
 * Alternate spell message for a particular monster.
 *
 * `monster.h:monster_altmsg_type:197-203`.
 */
#[allow(non_camel_case_types)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(i32)]
pub enum MonsterAltmsgType {
    #[default]
    MON_ALTMSG_SEEN = 0,
    MON_ALTMSG_UNSEEN = 1,
    MON_ALTMSG_MISS = 2,
}

/// Alternate spell message record (`monster.h:monster_altmsg:205-214`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MonsterAltmsg {
    pub next: Option<MonsterAltmsgId>,
    /// The alternate text; "" for no message
    pub message: Option<String>,
    /// Which message of the spell to override
    pub msg_type: MonsterAltmsgType,
    /// Numerical index of the spell (RSF_FOO)
    pub index: u16,
}

/// Base monster type (`monster.h:monster_base:217-228`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MonsterBase {
    pub next: Option<MonsterBaseId>,
    /// Name for recognition in code
    pub name: Option<String>,
    /// In-game name
    pub text: Option<String>,
    /// Flags
    pub flags: [Bitflag; RF_SIZE],
    /// Default monster character
    pub d_char: Wchar,
    /// Pain messages, aliased from the direct-access pain table
    pub pain: Option<MonsterPainId>,
}

/// Specified monster drops (`monster.h:monster_drop:231-241`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MonsterDrop {
    pub next: Option<MonsterDropId>,
    pub kind: Option<ObjectKindId>,
    pub tval: u32,
    pub percent_chance: u32,
    pub min: u32,
    pub max: u32,
}

/// Monster group role (`monster.h:monster_group_role:243-249`).
#[allow(non_camel_case_types)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(i32)]
pub enum MonsterGroupRole {
    #[default]
    MON_GROUP_LEADER = 0,
    MON_GROUP_SERVANT = 1,
    MON_GROUP_BODYGUARD = 2,
    MON_GROUP_MEMBER = 3,
    MON_GROUP_SUMMON = 4,
}

/// Monster friends (specific monster) (`monster.h:monster_friends:251-262`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MonsterFriends {
    pub next: Option<MonsterFriendsId>,
    pub name: Option<String>,
    pub race: Option<MonsterRaceId>,
    pub role: MonsterGroupRole,
    pub percent_chance: u32,
    pub number_dice: u32,
    pub number_side: u32,
}

/// Monster friends (general type) (`monster.h:monster_friends_base:264-274`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MonsterFriendsBase {
    pub next: Option<MonsterFriendsBaseId>,
    pub base: Option<MonsterBaseId>,
    pub role: MonsterGroupRole,
    pub percent_chance: u32,
    pub number_dice: u32,
    pub number_side: u32,
}

/// Monster group info (`monster.h:monster_group_info:276-282`).
///
/// `index` stays C `int`: its zero/sentinel and saved-index conventions are not
/// replaced by an optional ID (`save.c:wr_monster:251-255`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MonsterGroupInfo {
    pub index: i32,
    pub role: MonsterGroupRole,
}

/// Monster group array selector (`monster.h:monster_group_type:284-288`).
#[allow(non_camel_case_types)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(i32)]
pub enum MonsterGroupType {
    #[default]
    PRIMARY_GROUP = 0,
    SUMMON_GROUP = 1,
    GROUP_MAX = 2,
}

/// Exact number of `group_info` entries (`monster.h:284-288,428`).
pub const GROUP_MAX: usize = MonsterGroupType::GROUP_MAX as usize;

/// How monsters mimic (`monster.h:monster_mimic:290-296`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MonsterMimic {
    pub next: Option<MonsterMimicId>,
    pub kind: Option<ObjectKindId>,
}

/// Different shapes a monster can take (`monster.h:monster_shape:298-306`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MonsterShape {
    pub next: Option<MonsterShapeId>,
    pub name: Option<String>,
    pub race: Option<MonsterRaceId>,
    pub base: Option<MonsterBaseId>,
}

/**
 * Monster "race" information
 *
 * Note that "d_attr" and "d_char" are used for MORE than "visual" stuff.
 *
 * Note that "cur_num" (and "max_num") represent the number of monsters
 * of the given race currently present (and allowed).  "cur_num" only accounts
 * for the original race of the monster and is not adjusted for shape changes.
 * Without persistent levels, cur_num is the number of monsters of the given
 * race on the current level (if in a Single Combat arena it is the number of
 * monsters on the level where Single Combat was cast).  With persistent levels,
 * the numbers are across all visited levels.  When a Single Combat arena is
 * active, the monster taken to the arena is only counted once even though it
 * appears both in the arena and in the level where Single Combat was cast.
 * "cur_num" and "max_num" are reset when a new player is created.
 *
 * Maybe "cur_num", and "max_num" should be moved out of this array since
 * they are not read from "monster.txt" and are the only fields affected by
 * the contents of the save file.
 *
 * `monster.h:monster_race:308-379`.
 */
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MonsterRace {
    pub next: Option<MonsterRaceId>,
    pub ridx: u32,
    pub name: Option<String>,
    pub text: Option<String>,
    /// Optional pluralized name
    pub plural: Option<String>,
    pub base: Option<MonsterBaseId>,
    /// Average HP for this creature
    pub avg_hp: i32,
    /// Armour Class
    pub ac: i32,
    /// Inactive counter (base)
    pub sleep: i32,
    /// Monster sense of hearing (1-100, standard 20)
    pub hearing: i32,
    /// Monster sense of smell (0-50, standard 20)
    pub smell: i32,
    /// Speed (normally 110)
    pub speed: i32,
    /// Light intensity
    pub light: i32,
    /// Exp value for kill
    pub mexp: i32,
    /// Innate spell frequency
    pub freq_innate: i32,
    /// Other spell frequency
    pub freq_spell: i32,
    /// Power of spells
    pub spell_power: i32,
    /// Flags
    pub flags: [Bitflag; RF_SIZE],
    /// Spell flags
    pub spell_flags: [Bitflag; RSF_SIZE],
    /// Melee blows; the parser list becomes a fixed-size direct-access array
    /// (`mon-init.c:finish_parse_monster:1825-1851`).
    pub blow: Vec<MonsterBlow>,
    /// Level of creature
    pub level: i32,
    /// Rarity of creature
    pub rarity: i32,
    /// Default monster attribute
    pub d_attr: u8,
    /// Default monster character
    pub d_char: Wchar,
    /// Maximum population allowed
    pub max_num: u8,
    /// Current monster population
    pub cur_num: i32,
    pub spell_msgs: Option<MonsterAltmsgId>,
    pub drops: Option<MonsterDropId>,
    pub friends: Option<MonsterFriendsId>,
    pub friends_base: Option<MonsterFriendsBaseId>,
    pub mimic_kinds: Option<MonsterMimicId>,
    pub shapes: Option<MonsterShapeId>,
    pub num_shapes: i32,
}

/// The portions of the player state a monster can learn
/// (`monster.h:monster_learned_player:381-389`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MonsterLearnedPlayer {
    /// object flags applied to the player from the race or items
    pub flags: [Bitflag; OF_SIZE],
    /// intrinsic player flags
    pub pflags: [Bitflag; PF_SIZE],
    /// elemental resistances
    pub res_level: [i16; ELEM_MAX],
}

/**
 * Monster information, for a specific monster.
 *
 * The upstream note says "fy, fx constrain dungeon size to 256x256", but that
 * note is stale: no `fy` or `fx` member is declared; `grid` is the location.
 *
 * The "held_obj" field points to the first object of a stack
 * of objects (if any) being carried by the monster (see above).
 *
 * `monster.h:monster:391-433`; stale note at `monster.h:394`, fields at
 * `monster.h:399-405`.
 */
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Monster {
    /// Monster race (current)
    pub race: Option<MonsterRaceId>,
    /// Original race of a changed monster
    pub original_race: Option<MonsterRaceId>,
    pub midx: i32,
    /// Location on map
    pub grid: Loc,
    /// Current Hit points
    pub hp: i16,
    /// Max Hit points
    pub maxhp: i16,
    /// Timed monster status effects. `MON_TMD_COUNT` includes the `MAX` list
    /// entry; the C array bound is `MON_TMD_MAX` itself.
    pub m_timed: [i16; MON_TMD_MAX],
    /// Monster "speed"
    pub mspeed: u8,
    /// Monster "energy"
    pub energy: u8,
    /// Current dis from player
    pub cdis: u8,
    /// Temporary monster flags
    pub mflag: [Bitflag; MFLAG_SIZE],
    /// Object this monster is mimicking: a slot of the object list of the chunk
    pub mimicked_obj: Option<ObjectId>,
    /// Object being held (if any): the head of a pile in the object list of the chunk
    pub held_obj: Option<ObjectId>,
    /// attr last used for drawing monster
    pub attr: u8,
    /// Known player state
    pub known_pstate: MonsterLearnedPlayer,
    /// Monster target
    pub target: Target,
    /// Monster group details
    pub group_info: [MonsterGroupInfo; GROUP_MAX],
    /// Monster location heatmap. This is running state, not a saved field:
    /// `wr_monster` and `rd_monster` omit it (`save.c:204-256`;
    /// `load.c:259-352`), and no production C code actively computes it.
    pub heatmap: Heatmap,
    /// What is the closest we want to be?
    pub min_range: u8,
    /// How close do we want to be?
    pub best_range: u8,
}

/// One monster melee action message (`mon-blows.h:blow_message:26-29`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BlowMessage {
    pub act_msg: Option<String>,
    pub next: Option<BlowMessageId>,
}

/// Monster melee method (`mon-blows.h:blow_method:31-42`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BlowMethod {
    pub name: Option<String>,
    pub cut: bool,
    pub stun: bool,
    pub miss: bool,
    pub phys: bool,
    pub msgt: i32,
    pub messages: Option<BlowMessageId>,
    pub num_messages: i32,
    pub desc: Option<String>,
    /// Link in the parser list, repaired for the direct-access array
    /// (`mon-init.c:finish_parse_meth:216-240`).
    pub next: Option<BlowMethodId>,
}

/**
 * Storage for context information for effect handlers called in
 * make_attack_normal().
 *
 * The members of this struct are initialized in an order-dependent way
 * (to be more cross-platform). If the members change, make sure to change
 * any initializers. Ideally, this should eventually used named initializers.
 *
 * `mon-blows.h:melee_effect_handler_context_s:46-68`.
 */
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MeleeEffectHandlerContext {
    /// Target (if player)
    pub p: Option<PlayerId>,
    /// Attacker
    pub mon: Option<MonsterId>,
    /// Target (if other monster)
    pub t_mon: Option<MonsterId>,
    pub rlev: i32,
    pub method: Option<BlowMethodId>,
    pub ac: i32,
    /// short monster name for death messages; unused if target is not the player
    pub ddesc: Option<String>,
    pub obvious: bool,
    pub blinked: bool,
    pub damage: i32,
    /// monster name for messaging
    pub m_name: Option<String>,
}

/// Melee blow effect (`mon-blows.h:blow_effect:75-87`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BlowEffect {
    pub name: Option<String>,
    pub power: i32,
    pub eval: i32,
    pub desc: Option<String>,
    /// Color of the attack used in lore text
    pub lore_attr: u8,
    /// Color used in lore text when resisted
    pub lore_attr_resist: u8,
    /// Color used in lore text when resisted strongly
    pub lore_attr_immune: u8,
    pub effect_type: Option<String>,
    pub resist: i32,
    pub lash_type: i32,
    /// Link in the parser list, repaired for the direct-access array
    /// (`mon-init.c:finish_parse_eff:438-458`).
    pub next: Option<BlowEffectId>,
}

/// One base in a summoning filter (`mon-summon.h:monster_base_list:24-27`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MonsterBaseList {
    pub base: Option<MonsterBaseId>,
    pub next: Option<MonsterBaseListId>,
}

/// Monster summoning type (`mon-summon.h:summon:29-39`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Summon {
    /// Parser-list link. Final direct-access entries set it to NULL
    /// (`mon-summon.c:finish_parse_summon:164-186`).
    pub next: Option<SummonId>,
    pub name: Option<String>,
    pub message_type: i32,
    pub unique_allowed: bool,
    pub bases: Option<MonsterBaseListId>,
    pub race_flag: i32,
    pub fallback_name: Option<String>,
    pub fallback: i32,
    pub desc: Option<String>,
}

/**
 * Monster "lore" information
 *
 * `mon-lore.h:monster_lore:27-70`. The `l_list` declaration at
 * `mon-lore.h:72-75` describes the GameState-owned array; it is not a Rust
 * global. Only `pkills` and `thefts` enter the character savefile; the broader
 * persistent lore is read from and written to `lore.txt`
 * (`save.c:356-373`; `load.c:500-544`; `mon-init.c:2622-2667`).
 */
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MonsterLore {
    /// Index of monster race; remains C `int`, including its sentinel values
    pub ridx: i32,
    /// Count sightings of this monster
    pub sights: u16,
    /// Count deaths from this monster
    pub deaths: u16,
    /// Count monsters killed in this life
    pub pkills: u16,
    /// Count objects stolen from the drop of the monster in this life
    pub thefts: u16,
    /// Count monsters killed in all lives
    pub tkills: u16,
    /// Number of times woken up (?)
    pub wake: u8,
    /// Number of times ignored (?)
    pub ignore: u8,
    /// Max number of gold dropped at once
    pub drop_gold: u8,
    /// Max number of item dropped at once
    pub drop_item: u8,
    /// Max number of innate spells seen
    pub cast_innate: u8,
    /// Max number of other spells seen
    pub cast_spell: u8,
    /// Knowledge of blows; allocated as `mon_blows_max` records
    /// (`mon-init.c:1910-1916`).
    pub blows: Vec<MonsterBlow>,
    /// Observed racial flags - a 1 indicates the flag (or lack thereof) is
    /// known to the player
    pub flags: [Bitflag; RF_SIZE],
    /// Observed racial spell flags
    pub spell_flags: [Bitflag; RSF_SIZE],
    pub drops: Option<MonsterDropId>,
    pub friends: Option<MonsterFriendsId>,
    pub friends_base: Option<MonsterFriendsBaseId>,
    pub mimic_kinds: Option<MonsterMimicId>,
    /* Derived known fields, put here for simplicity */
    pub all_known: bool,
    /// Dynamically allocated `mon_blows_max` booleans (`mon-init.c:1910-1916`).
    pub blow_known: Vec<bool>,
    pub armour_known: bool,
    pub drop_known: bool,
    pub sleep_known: bool,
    pub spell_freq_known: bool,
    pub innate_freq_known: bool,
}

/// One entry in the member list of a monster group
/// (`mon-group.h:mon_group_list_entry:23-26`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MonGroupListEntry {
    /// C-visible monster index; compaction can change it
    pub midx: i32,
    pub next: Option<MonGroupListEntryId>,
}

/// Monster group (`mon-group.h:monster_group:28-32`).
///
/// Both integer fields retain their C declarations and chunk-local index
/// semantics. They are not permanent generation IDs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MonsterGroup {
    pub index: i32,
    pub leader: i32,
    pub member_list: Option<MonGroupListEntryId>,
}
