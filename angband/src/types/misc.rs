//! Core scalar/container types shared by the C-facing records.
//!
//! Citations are to the pin. Pointer-to-record fields become typed IDs when the
//! pointee belongs to an arena; owning linked lists use `Box`, and C-owned
//! arrays use `Vec`. No pointer is dereferenced by this M1 type frame.

use std::ffi::CString;
use std::fmt;

/// `struct loc` (`z-type.h:24-27`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Loc {
    pub x: i32,
    pub y: i32,
}

/// `struct grouper` (`z-type.h:41-45`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Grouper {
    pub tval: i32,
    pub name: Option<String>,
}

/// `struct point_set` (`z-type.h:50-54`): append-only storage, never a hash set.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PointSet {
    pub n: i32,
    pub allocated: i32,
    pub pts: Vec<Loc>,
}

/// `struct hint` (`hint.h:7-10`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Hint {
    pub hint: Option<CString>,
    pub next: Option<Box<Hint>>,
}

/// `bitflag` is `uint8_t` (`z-bitflag.h:27`), so a flag-set's length is bytes.
pub type Bitflag = u8;
/// `errr` is C `int` (`h-basic.h:147`).
pub type Errr = i32;
/// `wchar_t` is the 32-bit Linux x86-64 value used by the oracle.
pub type Wchar = i32;

macro_rules! id_type {
    ($name:ident, $inner:ty, $c:literal) => {
        #[doc = concat!("Typed container/reference ID for C `", $c, "`.")]
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(pub $inner);
    };
}

id_type!(
    ObjectId,
    u16,
    "struct object * (a slot of the arena of the container that holds the object, not object.oidx)"
);
id_type!(ObjectKindId, u32, "object_kind.kidx");
id_type!(MonsterId, i16, "monster/square monster index");
id_type!(MonsterRaceId, u32, "monster_race.ridx");
id_type!(MonsterBaseId, u32, "monster_base index");
id_type!(FeatureId, u16, "feature.fidx");
id_type!(TrapKindId, u16, "trap_kind.tidx");
id_type!(TrapId, u32, "trap instance");
id_type!(MonsterGroupId, u16, "monster group index");
id_type!(
    EffectId,
    u16,
    "struct effect * (a link of an effect chain, not the effect kind effect.index)"
);
id_type!(CaveProfileId, u16, "cave_profile index");
id_type!(
    RoomProfileId,
    usize,
    "room_profile index within its cave profile"
);
id_type!(PitProfileId, u16, "pit_profile.pit_idx");
id_type!(OwnerId, u32, "owner.oidx");
id_type!(HostDataId, usize, "void * host/frontend data");
id_type!(ConnectorId, u32, "connector link/current selection");

/// The object arena an [`ObjectId`] indexes. There are three containers, each with a
/// real and a known list (ARCHITECTURE §3): the chunk of the level, the gear of the character,
/// and the stock of a store. A pile's `prev`/`next` and a holder's head stay inside one
/// container, so those fields hold a bare [`ObjectId`] and the field names the
/// container. Only the C `object.oidx` (`Object::oidx`) belongs to the list of the chunk:
/// it is zero for gear and for store stock.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ObjectContainer {
    /// `chunk->objects`, the real objects of the level (`oidx` is the slot).
    #[default]
    Chunk,
    /// The known-object chunk of the player, aligned with the real list by `oidx`.
    KnownChunk,
    /// `player->gear`, the real gear list.
    Gear,
    /// `player->gear_k`, the known gear list.
    KnownGear,
    /// `store->stock`, the real stock of a store.
    Stock,
    /// `store->stock_k`, the known stock of a store.
    KnownStock,
}

/// An object reference whose container is not fixed by the field holding it: the
/// C `struct object *` of `player_upkeep.object` and of the missile event may point
/// into any container. The container is part of the value, so an index never
/// silently crosses index spaces.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ObjectRef {
    pub container: ObjectContainer,
    pub id: ObjectId,
}

/// `struct random`, typedef `random_value` (`z-rand.h:40-45`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RandomValue {
    pub base: i32,
    pub dice: i32,
    pub sides: i32,
    pub m_bonus: i32,
}

/// `enum aspect` (`z-rand.h:aspect:63-69`): how `damcalc`, `m_bonus_calc` and the dice
/// reduce a random value. The C's spelling and order are normative.
#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum Aspect {
    #[default]
    MINIMISE,
    AVERAGE,
    MAXIMISE,
    EXTREMIFY,
    RANDOMISE,
}

/// `struct my_rational` (`z-util.h:25-28`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MyRational {
    pub n: u32,
    pub d: u32,
}

/// A fixed-capacity byte string used by C records with `char name[N]`.
///
/// The array includes the C NUL byte. This is intentionally not a Rust `String`.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct StrBuf<const N: usize>(pub [u8; N]);

impl<const N: usize> Default for StrBuf<N> {
    fn default() -> Self {
        Self([0; N])
    }
}

impl<const N: usize> fmt::Debug for StrBuf<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("StrBuf").field(&self.0.as_slice()).finish()
    }
}

/// `struct critical_level` (`init.h:24-31`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CriticalLevel {
    pub next: Option<Box<CriticalLevel>>,
    pub cutoff: i32,
    pub mult: i32,
    pub add: i32,
    pub msgt: i32,
}

/// `struct o_critical_level` (`init.h:34-42`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OCriticalLevel {
    pub next: Option<Box<OCriticalLevel>>,
    pub chance: u32,
    pub added_dice: u32,
    pub msgt: i32,
}

/// `struct angband_constants` (`init.h:49-218`). Field order is the C's.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AngbandConstants {
    pub store_max: u16,
    pub trap_max: u16,
    pub k_max: u16,
    pub a_max: u16,
    pub e_max: u16,
    pub r_max: u16,
    pub mp_max: u16,
    pub s_max: u16,
    pub pit_max: u16,
    pub act_max: u16,
    pub curse_max: u8,
    pub slay_max: u8,
    pub brand_max: u8,
    pub mon_blows_max: u16,
    pub blow_methods_max: u16,
    pub blow_effects_max: u16,
    pub equip_slots_max: u16,
    pub profile_max: u16,
    pub quest_max: u16,
    pub projection_max: u16,
    pub calculation_max: u16,
    pub property_max: u16,
    pub ordinary_kind_max: u16,
    pub shape_max: u16,
    pub level_monster_max: u16,
    pub alloc_monster_chance: u16,
    pub level_monster_min: u16,
    pub town_monsters_day: u16,
    pub town_monsters_night: u16,
    pub repro_monster_max: u16,
    pub ood_monster_chance: u16,
    pub ood_monster_amount: u16,
    pub monster_group_max: u16,
    pub monster_group_dist: u16,
    pub glyph_hardness: u16,
    pub repro_monster_rate: u16,
    pub life_drain_percent: u16,
    pub flee_range: u16,
    pub turn_range: u16,
    pub level_room_max: u16,
    pub level_door_max: u16,
    pub wall_pierce_max: u16,
    pub tunn_grid_max: u16,
    pub room_item_av: u16,
    pub both_item_av: u16,
    pub both_gold_av: u16,
    pub level_pit_max: u16,
    pub max_depth: u16,
    pub day_length: u16,
    pub dungeon_hgt: u16,
    pub dungeon_wid: u16,
    pub town_hgt: u16,
    pub town_wid: u16,
    pub feeling_total: u16,
    pub feeling_need: u16,
    pub stair_skip: u16,
    pub move_energy: u16,
    pub pack_size: u16,
    pub quiver_size: u16,
    pub quiver_slot_size: u16,
    pub thrown_quiver_mult: u16,
    pub floor_size: u16,
    pub store_inven_max: u16,
    pub store_turns: u16,
    pub store_shuffle: u16,
    pub store_magic_level: u16,
    pub max_obj_depth: u16,
    pub great_obj: u16,
    pub great_ego: u16,
    pub fuel_torch: u16,
    pub fuel_lamp: u16,
    pub default_lamp: u16,
    pub max_sight: u16,
    pub max_range: u16,
    pub start_gold: u16,
    pub food_value: u16,
    pub lore_cast_threshold: u16,
    pub m_crit_debuff_toh: i32,
    pub m_crit_chance_weight_scl: i32,
    pub m_crit_chance_toh_scl: i32,
    pub m_crit_chance_level_scl: i32,
    pub m_crit_chance_toh_skill_scl: i32,
    pub m_crit_chance_offset: i32,
    pub m_crit_chance_range: i32,
    pub m_crit_power_weight_scl: i32,
    pub m_crit_power_random: i32,
    pub m_crit_level_head: Option<Box<CriticalLevel>>,
    pub r_crit_debuff_toh: i32,
    pub r_crit_chance_weight_scl: i32,
    pub r_crit_chance_toh_scl: i32,
    pub r_crit_chance_level_scl: i32,
    pub r_crit_chance_launched_toh_skill_scl: i32,
    pub r_crit_chance_thrown_toh_skill_scl: i32,
    pub r_crit_chance_offset: i32,
    pub r_crit_chance_range: i32,
    pub r_crit_power_weight_scl: i32,
    pub r_crit_power_random: i32,
    pub r_crit_level_head: Option<Box<CriticalLevel>>,
    pub o_m_crit_debuff_toh: i32,
    pub o_m_crit_power_toh_scl_num: i32,
    pub o_m_crit_power_toh_scl_den: i32,
    pub o_m_crit_chance_power_scl_num: i32,
    pub o_m_crit_chance_power_scl_den: i32,
    pub o_m_crit_chance_add_den: i32,
    pub o_m_crit_level_head: Option<Box<OCriticalLevel>>,
    pub o_m_max_added: MyRational,
    pub o_r_crit_debuff_toh: i32,
    pub o_r_crit_power_launched_toh_scl_num: i32,
    pub o_r_crit_power_launched_toh_scl_den: i32,
    pub o_r_crit_power_thrown_toh_scl_num: i32,
    pub o_r_crit_power_thrown_toh_scl_den: i32,
    pub o_r_crit_chance_power_scl_num: i32,
    pub o_r_crit_chance_power_scl_den: i32,
    pub o_r_crit_chance_add_den: i32,
    pub o_r_crit_level_head: Option<Box<OCriticalLevel>>,
    pub o_r_max_added: MyRational,
    pub max_hearing: i32,
}

/// Identity of an `init.c` lifecycle function; dispatch is explicit, not global.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModuleLifecycle {
    ZQuark,
    Messages,
    UiVisuals,
    Arrays,
    Player,
    Generate,
    Rune,
    ObjMake,
    Ignore,
    MonMake,
    Store,
    Options,
    UiPlayer,
    UiEquipCmp,
}

/// `struct init_module` (`init.h:220-224`). `None` preserves a NULL hook.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InitModule {
    pub name: Option<String>,
    pub init: Option<ModuleLifecycle>,
    pub cleanup: Option<ModuleLifecycle>,
}

pub const SET_CORR: i32 = 0x01;
pub const SET_ROOM: i32 = 0x02;
pub const SET_BOTH: i32 = 0x03;
pub const TYP_RUBBLE: i32 = 0;
pub const TYP_TRAP: i32 = 1;
pub const TYP_GOLD: i32 = 2;
pub const TYP_OBJECT: i32 = 3;
pub const TYP_GOOD: i32 = 4;
pub const TYP_GREAT: i32 = 5;

/// `FLAG_SIZE(n)`: the bytes of a flag set of `n` flags, `(n + FLAG_WIDTH - 1) /
/// FLAG_WIDTH` with `FLAG_WIDTH` 8 (`z-bitflag.h:FLAG_SIZE:44`). `n` is the C
/// `X_MAX` of the list (the enum sentinel), never the Rust entry count `X_COUNT`:
/// the two differ by the sentinel, and so give different sizes whenever
/// `X_COUNT` is a multiple of 8 (T2.28). Every `*_SIZE` constant of the frame is
/// this function of a list's `X_MAX`, each defined once, here or in its own module.
pub const fn flag_size(n: usize) -> usize {
    n.div_ceil(8)
}

/// `generate.h` puts `ROOMF_NONE` before the two list entries.
pub const ROOMF_SIZE: usize = flag_size(crate::list::room_flags::ROOMF_MAX as usize);
/// `FLAG_SIZE(RF_MAX)` (`monster.h:RF_SIZE:97`).
pub const RF_SIZE: usize = flag_size(crate::list::mon_race_flags::RF_MAX as usize);
/// `FLAG_SIZE(RSF_MAX)` (`monster.h:RSF_SIZE:129`). `RSF_MAX` comes from the final
/// X-macro entry of the list; `RSF_COUNT` includes that entry.
pub const RSF_SIZE: usize = flag_size(crate::list::mon_spells::RSF_MAX as usize);
/// `FLAG_SIZE(OF_MAX)` (`obj-properties.h:OF_SIZE:122`).
pub const OF_SIZE: usize = flag_size(crate::list::object_flags::OF_MAX as usize);
/// `FLAG_SIZE(PF_MAX)` (`player.h:PF_SIZE`; `player.h:40-51`).
pub const PF_SIZE: usize = flag_size(crate::list::player_flags::PF_MAX as usize);
/// `FLAG_SIZE(TRF_MAX)` (`trap.h:TRF_SIZE`).
pub const TRF_SIZE: usize = flag_size(crate::list::trap_flags::TRF_MAX as usize);

/// The fixed `DUN` table's builder identities (`list-dun-profiles.h`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaveBuilder {
    Town,
    Modified,
    Moria,
    Lair,
    Gauntlet,
    HardCentre,
    Labyrinth,
    Cavern,
    Classic,
}

/// The fixed `ROOM` table's builder identities (`list-rooms.h`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoomBuilder {
    Staircase,
    Simple,
    Moria,
    Large,
    Crossed,
    Circular,
    Overlap,
    Template,
    Interesting,
    Pit,
    Nest,
    Huge,
    RoomOfChambers,
    LesserVault,
    MediumVault,
    GreaterVault,
    LesserNewVault,
    MediumNewVault,
    GreaterNewVault,
}

/// `struct pit_monster_profile` (`generate.h:71-75`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PitMonsterProfile {
    pub next: Option<Box<PitMonsterProfile>>,
    pub base: Option<MonsterBaseId>,
}

/// `struct pit_color_profile` (`generate.h:80-84`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PitColorProfile {
    pub next: Option<Box<PitColorProfile>>,
    pub color: u8,
}

/// `struct pit_forbidden_monster` (`generate.h:89-93`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PitForbiddenMonster {
    pub next: Option<Box<PitForbiddenMonster>>,
    pub race: Option<MonsterRaceId>,
}

/// `struct pit_profile` (`generate.h:98-115`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PitProfile {
    pub next: Option<Box<PitProfile>>,
    pub pit_idx: i32,
    pub name: Option<String>,
    pub room_type: i32,
    pub ave: i32,
    pub rarity: i32,
    pub obj_rarity: i32,
    pub flags: [Bitflag; RF_SIZE],
    pub forbidden_flags: [Bitflag; RF_SIZE],
    pub freq_innate: i32,
    pub spell_flags: [Bitflag; RSF_SIZE],
    pub forbidden_spell_flags: [Bitflag; RSF_SIZE],
    pub bases: Option<Box<PitMonsterProfile>>,
    pub colors: Option<Box<PitColorProfile>>,
    pub forbidden_monsters: Option<Box<PitForbiddenMonster>>,
}

/// `struct dun_data` (`generate.h:123-192`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DunData {
    pub profile: Option<CaveProfileId>,
    pub cent_n: i32,
    pub cent: Vec<Loc>,
    pub ent_n: Vec<i32>,
    pub ent: Vec<Vec<Loc>>,
    pub ent2room: Vec<Vec<i32>>,
    pub door_n: i32,
    pub door: Vec<Loc>,
    pub wall_n: i32,
    pub wall: Vec<Loc>,
    pub tunn_n: i32,
    pub tunn: Vec<Loc>,
    pub block_hgt: i32,
    pub block_wid: i32,
    pub row_blocks: i32,
    pub col_blocks: i32,
    pub room_map: Vec<Vec<bool>>,
    pub pit_num: i32,
    pub pit_type: Option<PitProfileId>,
    pub join: Option<ConnectorId>,
    pub one_off_above: Option<ConnectorId>,
    pub one_off_below: Option<ConnectorId>,
    pub curr_join: Option<ConnectorId>,
    pub nstair_room: i32,
    pub quest: bool,
    pub persist: bool,
    pub forced_descent: bool,
}

/// `struct tunnel_profile` (`generate.h:195-202`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TunnelProfile {
    pub name: Option<String>,
    pub rnd: i32,
    pub chg: i32,
    pub con: i32,
    pub pen: i32,
    pub jct: i32,
}

/// `struct streamer_profile` (`generate.h:205-212`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StreamerProfile {
    pub name: Option<String>,
    pub den: i32,
    pub rng: i32,
    pub mag: i32,
    pub mc: i32,
    pub qua: i32,
    pub qc: i32,
}

/// `struct cave_profile` (`generate.h:221-236`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CaveProfile {
    pub next: Option<CaveProfileId>,
    pub name: Option<CString>,
    pub builder: Option<CaveBuilder>,
    pub block_size: i32,
    pub dun_rooms: i32,
    pub dun_unusual: i32,
    pub max_rarity: i32,
    pub n_room_profiles: i32,
    pub tun: TunnelProfile,
    pub str: StreamerProfile,
    pub room_profiles: Vec<RoomProfile>,
    pub min_level: i32,
    pub alloc: i32,
}

/// `struct room_profile` (`generate.h:250-261`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RoomProfile {
    pub next: Option<RoomProfileId>,
    pub name: Option<CString>,
    pub builder: Option<RoomBuilder>,
    pub rating: i32,
    pub height: i32,
    pub width: i32,
    pub level: i32,
    pub pit: bool,
    pub rarity: i32,
    pub cutoff: i32,
}

/// `struct vault` (`generate.h:267-284`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Vault {
    pub next: Option<Box<Vault>>,
    pub name: Option<CString>,
    pub text: Option<CString>,
    pub typ: Option<CString>,
    pub flags: [Bitflag; ROOMF_SIZE],
    pub rat: u8,
    pub hgt: u8,
    pub wid: u8,
    pub min_lev: u8,
    pub max_lev: u8,
}

/// `struct room_template` (`generate.h:291-307`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RoomTemplate {
    pub next: Option<Box<RoomTemplate>>,
    pub name: Option<CString>,
    pub text: Option<CString>,
    pub flags: [Bitflag; ROOMF_SIZE],
    pub typ: u8,
    pub rat: u8,
    pub hgt: u8,
    pub wid: u8,
    pub dor: u8,
    pub tval: u8,
}

pub const SYMTR_FLAG_NONE: i32 = 0;
pub const SYMTR_FLAG_NO_ROT: i32 = 1;
pub const SYMTR_FLAG_NO_REF: i32 = 2;
pub const SYMTR_FLAG_FORCE_REF: i32 = 4;
pub const SYMTR_MAX_WEIGHT: i32 = 32768;
pub const GRAPHICS_NONE: i32 = 0;

/// `struct _graphics_mode`, typedef `graphics_mode` (`grafmode.h:44-56`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GraphicsMode {
    pub p_next: Option<Box<GraphicsMode>>,
    pub graf_id: u8,
    pub alphablend: u8,
    pub overdraw_row: u8,
    pub overdraw_max: u8,
    pub cell_width: u16,
    pub cell_height: u16,
    pub path: StrBuf<256>,
    pub pref: StrBuf<32>,
    pub file: StrBuf<32>,
    pub menuname: StrBuf<32>,
}
