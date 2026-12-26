//! Object records and constants from `object.h` and `obj-properties.h` at the pin.
//!
//! C record fields retain declaration order and integer width. Nullable record
//! pointers are typed IDs; real and known objects are owned by their separate
//! containers, never by links inside `Object`. Dynamic C arrays are `Vec`s and
//! fixed C arrays keep their pinned lengths. No object behaviour is ported here.

use crate::types::misc::{
    Bitflag, EffectId, Loc, MonsterRaceId, ObjectId, ObjectKindId, ObjectRef, RandomValue, Wchar,
};
use crate::types::store::StoreId;
use std::ffi::CString;

/// `quark_t` is `size_t` (`z-quark.h:quark_t:27-30`).
pub type Quark = usize;

macro_rules! domain_id {
    ($name:ident, $inner:ty, $c:literal) => {
        #[doc = concat!("Typed link replacing a C `", $c, "` pointer.")]
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(pub $inner);
    };
}

domain_id!(DiceId, usize, "dice_t *");
domain_id!(ChestTrapId, usize, "struct chest_trap *");
domain_id!(BrandId, usize, "struct brand *");
domain_id!(SlayId, usize, "struct slay *");
domain_id!(CurseId, usize, "struct curse *");
domain_id!(ActivationId, i32, "struct activation *");
domain_id!(ObjectBaseId, i32, "struct object_base *");
domain_id!(ArtifactId, u32, "struct artifact *");
domain_id!(EgoItemId, u32, "struct ego_item *");
domain_id!(PossItemId, usize, "struct poss_item *");
domain_id!(FlavorId, u32, "struct flavor *");
domain_id!(ObjPropertyId, usize, "struct obj_property *");

/// `FLAG_SIZE(OF_MAX)` (`obj-properties.h:OF_SIZE:122`; `z-bitflag.h:44`), defined
/// once in `types::misc` (T2.28).
pub use crate::types::misc::OF_SIZE;
/// `FLAG_SIZE(KF_MAX)` (`obj-properties.h:KF_SIZE:142`; `z-bitflag.h:44`).
pub const KF_SIZE: usize = crate::types::misc::flag_size(crate::list::kind_flags::KF_MAX as usize);
/// Array length form of the C enum sentinel (`obj-properties.h:OBJ_MOD_MAX:66-74`).
pub const OBJ_MOD_MAX: usize = crate::list::object_modifiers::OBJ_MOD_MAX as usize;
/// Array length form of the C enum sentinel (`object.h:ELEM_MAX:20-27`).
pub const ELEM_MAX: usize = crate::list::elements::ELEM_MAX as usize;
/// Array length form of the C enum sentinel (`obj-properties.h:TV_MAX:35-42`).
pub const TV_MAX: usize = crate::list::tvals::TV_MAX as usize;

/// `ELEM_BASE_MIN` (`object.h:ELEM_BASE_MIN:29`).
pub const ELEM_BASE_MIN: i32 = crate::list::elements::ELEM_ACID;
/// `ELEM_BASE_MAX` (`object.h:ELEM_BASE_MAX:30`).
pub const ELEM_BASE_MAX: i32 = crate::list::elements::ELEM_COLD + 1;
/// `ELEM_HIGH_MIN` (`object.h:ELEM_HIGH_MIN:31`).
pub const ELEM_HIGH_MIN: i32 = crate::list::elements::ELEM_POIS;
/// `ELEM_HIGH_MAX` (`object.h:ELEM_HIGH_MAX:32`).
pub const ELEM_HIGH_MAX: i32 = crate::list::elements::ELEM_DISEN + 1;

/// `OBJ_MOD_MIN_STAT` (`obj-properties.h:OBJ_MOD_MIN_STAT:76-77`).
pub const OBJ_MOD_MIN_STAT: i32 = crate::list::object_modifiers::OBJ_MOD_STR;

/// `EL_INFO_HATES` (`object.h:element-info-flags:124-128`).
pub const EL_INFO_HATES: i32 = 0x01;
/// `EL_INFO_IGNORE` (`object.h:element-info-flags:124-128`).
pub const EL_INFO_IGNORE: i32 = 0x02;
/// `EL_INFO_RANDOM` (`object.h:element-info-flags:124-128`).
pub const EL_INFO_RANDOM: i32 = 0x04;

/// `OBJ_NOTICE_WORN` (`object.h:object-notice-flags:381-389`).
pub const OBJ_NOTICE_WORN: i32 = 0x01;
/// `OBJ_NOTICE_ASSESSED` (`object.h:object-notice-flags:381-389`).
pub const OBJ_NOTICE_ASSESSED: i32 = 0x02;
/// `OBJ_NOTICE_IGNORE` (`object.h:object-notice-flags:381-389`).
pub const OBJ_NOTICE_IGNORE: i32 = 0x04;
/// `OBJ_NOTICE_IMAGINED` (`object.h:object-notice-flags:381-389`).
pub const OBJ_NOTICE_IMAGINED: i32 = 0x08;

/// `enum object_flag_type` (`obj-properties.h:object_flag_type:82-95`).
#[allow(non_camel_case_types)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(i32)]
pub enum ObjectFlagType {
    OFT_NONE = 0,
    OFT_SUST,
    OFT_PROT,
    OFT_MISC,
    OFT_LIGHT,
    OFT_MELEE,
    OFT_BAD,
    OFT_DIG,
    OFT_THROW,
    OFT_CURSE_ONLY,
    OFT_MAX,
}
pub use ObjectFlagType::*;

/// `enum object_flag_id` (`obj-properties.h:object_flag_id:100-105`).
#[allow(non_camel_case_types)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(i32)]
pub enum ObjectFlagId {
    OFID_NONE = 0,
    OFID_NORMAL,
    OFID_TIMED,
    OFID_WIELD,
}
pub use ObjectFlagId::*;

/// `enum obj_property_type` (`obj-properties.h:obj_property_type:110-120`).
#[allow(non_camel_case_types)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(i32)]
pub enum ObjPropertyType {
    OBJ_PROPERTY_NONE = 0,
    OBJ_PROPERTY_STAT,
    OBJ_PROPERTY_MOD,
    OBJ_PROPERTY_FLAG,
    OBJ_PROPERTY_IGNORE,
    OBJ_PROPERTY_RESIST,
    OBJ_PROPERTY_VULN,
    OBJ_PROPERTY_IMM,
    OBJ_PROPERTY_MAX,
}
pub use ObjPropertyType::*;

/// Effect (`object.h:effect:49-62`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Effect {
    /// The next link of the chain (`struct effect *next`). An `EffectId` names a
    /// record of the chain, never an effect kind.
    pub next: Option<EffectId>,
    /// The effect kind (`effect.index`, an `EF_*` value), not an identity.
    pub index: u16,
    /// Dice expression used in the effect (`z-dice.h:dice_t:27`).
    pub dice: Option<DiceId>,
    /// Y coordinate or distance.
    pub y: i32,
    /// X coordinate or distance.
    pub x: i32,
    /// Projection type, timed effect type, etc.
    pub subtype: i32,
    /// Radius of the effect (if it has one).
    pub radius: i32,
    /// Extra parameter to be passed to the handler.
    pub other: i32,
    /// Message for death or whatever.
    pub msg: Option<CString>,
}

/// Chest trap (`object.h:chest_trap:64-78`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChestTrap {
    pub next: Option<ChestTrapId>,
    pub name: Option<CString>,
    pub code: Option<CString>,
    pub level: i32,
    pub effect: Option<EffectId>,
    pub pval: i32,
    pub destroy: bool,
    pub magic: bool,
    pub msg: Option<CString>,
    pub msg_death: Option<CString>,
}

/// Brand type (`object.h:brand:80-93`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Brand {
    pub code: Option<CString>,
    pub name: Option<CString>,
    pub verb: Option<CString>,
    pub resist_flag: i32,
    pub vuln_flag: i32,
    pub multiplier: i32,
    pub o_multiplier: i32,
    pub power: i32,
    pub next: Option<BrandId>,
}

/// Slay type (`object.h:slay:95-109`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Slay {
    pub code: Option<CString>,
    pub name: Option<CString>,
    pub base: Option<CString>,
    pub melee_verb: Option<CString>,
    pub range_verb: Option<CString>,
    pub race_flag: i32,
    pub multiplier: i32,
    pub o_multiplier: i32,
    pub power: i32,
    pub next: Option<SlayId>,
}

/// Curse type (`object.h:curse:111-122`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Curse {
    pub next: Option<CurseId>,
    pub name: Option<CString>,
    pub poss: Vec<bool>,
    /// The curse template object, owned separately from this link.
    pub obj: Option<ObjectId>,
    pub conflict: Option<CString>,
    pub conflict_flags: [Bitflag; OF_SIZE],
    pub desc: Option<CString>,
}

/// Element info type (`object.h:element_info:130-136`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ElementInfo {
    pub res_level: i16,
    pub flags: Bitflag,
}

/// Activation structure (`object.h:activation:138-151`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Activation {
    pub next: Option<ActivationId>,
    pub name: Option<CString>,
    pub index: i32,
    pub aim: bool,
    pub level: i32,
    pub power: i32,
    pub effect: Option<EffectId>,
    pub message: Option<CString>,
    pub desc: Option<CString>,
}

/// Information about object types, like rods, wands, etc.
/// (`object.h:object_base:155-173`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ObjectBase {
    pub name: Option<CString>,
    pub tval: i32,
    pub next: Option<ObjectBaseId>,
    pub attr: i32,
    pub flags: [Bitflag; OF_SIZE],
    /// Kind flags.
    pub kind_flags: [Bitflag; KF_SIZE],
    pub el_info: [ElementInfo; ELEM_MAX],
    pub break_perc: i32,
    pub max_stack: i32,
    pub num_svals: i32,
}

/// Information about object kinds, including player knowledge
/// (`object.h:object_kind:177-249`).
///
/// As in C, this record also contains the user-changeable kind state. The C TODO
/// about splitting those bits into a separate record does not change this frame.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ObjectKind {
    pub name: Option<CString>,
    pub text: Option<CString>,
    pub base: Option<ObjectBaseId>,
    pub next: Option<ObjectKindId>,
    pub kidx: u32,
    /// General object type (see `TV_` macros).
    pub tval: i32,
    /// Object sub-type.
    pub sval: i32,
    /// Item extra-parameter.
    pub pval: RandomValue,
    /// Bonus to hit.
    pub to_h: RandomValue,
    /// Bonus to damage.
    pub to_d: RandomValue,
    /// Bonus to armor.
    pub to_a: RandomValue,
    /// Base armor.
    pub ac: i32,
    /// Damage dice.
    pub dd: i32,
    /// Damage sides.
    pub ds: i32,
    /// Weight, in 1/10lbs.
    pub weight: i32,
    /// Object base cost.
    pub cost: i32,
    /// Flags.
    pub flags: [Bitflag; OF_SIZE],
    /// Kind flags.
    pub kind_flags: [Bitflag; KF_SIZE],
    pub modifiers: [RandomValue; OBJ_MOD_MAX],
    pub el_info: [ElementInfo; ELEM_MAX],
    pub brands: Vec<bool>,
    pub slays: Vec<bool>,
    /// Array of curse powers.
    pub curses: Vec<i32>,
    /// Default object attribute.
    pub d_attr: u8,
    /// Default object character.
    pub d_char: Wchar,
    /// Allocation: commonness.
    pub alloc_prob: i32,
    /// Highest normal dungeon level.
    pub alloc_min: i32,
    /// Lowest normal dungeon level.
    pub alloc_max: i32,
    /// Level (difficulty of activation).
    pub level: i32,
    /// Artifact-like activation.
    pub activation: Option<ActivationId>,
    /// Effect this item produces (`effects.c`).
    pub effect: Option<EffectId>,
    /// Power of the item effect.
    pub power: i32,
    pub effect_msg: Option<CString>,
    pub vis_msg: Option<CString>,
    /// Recharge time (rods/activation).
    pub time: RandomValue,
    /// Number of charges (staves/wands).
    pub charge: RandomValue,
    /// Probability of generating more than one.
    pub gen_mult_prob: i32,
    /// Number to generate.
    pub stack_size: RandomValue,
    /// Special object flavor (or zero).
    pub flavor: Option<FlavorId>,
    // Also saved in savefile.
    /// Autoinscription quark number.
    pub note_aware: usize,
    /// Autoinscription quark number.
    pub note_unaware: usize,
    /// Set if player is aware of the kind effects.
    pub aware: bool,
    /// Set if kind has been tried.
    pub tried: bool,
    /// Ignore settings.
    pub ignore: u8,
    /// Kind has been seen (to despoilify ignore menus).
    pub everseen: bool,
}

/// Unchanging information about artifacts (`object.h:artifact:257-302`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Artifact {
    pub name: Option<CString>,
    pub text: Option<CString>,
    pub aidx: u32,
    pub next: Option<ArtifactId>,
    /// General artifact type (see `TV_` macros).
    pub tval: i32,
    /// Artifact sub-type.
    pub sval: i32,
    /// Bonus to hit.
    pub to_h: i32,
    /// Bonus to damage.
    pub to_d: i32,
    /// Bonus to armor.
    pub to_a: i32,
    /// Base armor.
    pub ac: i32,
    /// Base damage dice.
    pub dd: i32,
    /// Base damage sides.
    pub ds: i32,
    /// Weight in 1/10lbs.
    pub weight: i32,
    /// Artifact (pseudo-)worth.
    pub cost: i32,
    /// Flags.
    pub flags: [Bitflag; OF_SIZE],
    pub modifiers: [i32; OBJ_MOD_MAX],
    pub el_info: [ElementInfo; ELEM_MAX],
    pub brands: Vec<bool>,
    pub slays: Vec<bool>,
    /// Array of curse powers.
    pub curses: Vec<i32>,
    /// Difficulty level for activation.
    pub level: i32,
    /// Chance of being generated (i.e. rarity).
    pub alloc_prob: i32,
    /// Minimum depth (can appear earlier).
    pub alloc_min: i32,
    /// Maximum depth (will NEVER appear deeper).
    pub alloc_max: i32,
    /// Artifact activation.
    pub activation: Option<ActivationId>,
    pub alt_msg: Option<CString>,
    /// Recharge time (if appropriate).
    pub time: RandomValue,
}

/// Artifact state which changes during play; except for `aidx`, it is saved to
/// the save file (`object.h:artifact_upkeep:304-313`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ArtifactUpkeep {
    /// For cross-indexing with `Artifact`.
    pub aidx: u32,
    /// Whether this artifact has been created.
    pub created: bool,
    /// Whether this artifact has been seen this game.
    pub seen: bool,
    /// Whether this artifact has ever been seen.
    pub everseen: bool,
}

/// Structure for possible object kinds for an ego item
/// (`object.h:poss_item:322-328`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PossItem {
    pub kidx: u32,
    pub next: Option<PossItemId>,
}

/// Information about ego-items (`object.h:ego_item:330-374`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EgoItem {
    pub next: Option<EgoItemId>,
    pub name: Option<CString>,
    pub text: Option<CString>,
    pub eidx: u32,
    /// Ego-item "cost".
    pub cost: i32,
    /// Flags.
    pub flags: [Bitflag; OF_SIZE],
    /// Flags to remove.
    pub flags_off: [Bitflag; OF_SIZE],
    /// Kind flags.
    pub kind_flags: [Bitflag; KF_SIZE],
    pub modifiers: [RandomValue; OBJ_MOD_MAX],
    pub min_modifiers: [i32; OBJ_MOD_MAX],
    pub el_info: [ElementInfo; ELEM_MAX],
    pub brands: Vec<bool>,
    pub slays: Vec<bool>,
    /// Array of curse powers.
    pub curses: Vec<i32>,
    /// Level rating boost.
    pub rating: i32,
    /// Chance of being generated (i.e. rarity).
    pub alloc_prob: i32,
    /// Minimum depth (can appear earlier).
    pub alloc_min: i32,
    /// Maximum depth (will NEVER appear deeper).
    pub alloc_max: i32,
    pub poss_items: Option<PossItemId>,
    /// Extra to-hit bonus.
    pub to_h: RandomValue,
    /// Extra to-dam bonus.
    pub to_d: RandomValue,
    /// Extra to-ac bonus.
    pub to_a: RandomValue,
    /// Minimum to-hit value.
    pub min_to_h: i32,
    /// Minimum to-dam value.
    pub min_to_d: i32,
    /// Minimum to-ac value.
    pub min_to_a: i32,
    /// Activation.
    pub activation: Option<ActivationId>,
    /// Recharge time for activation.
    pub time: RandomValue,
    /// Do not spoil ignore menus.
    pub everseen: bool,
}

/// Per-object curse power and timeout (`object.h:curse_data:391-394`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CurseData {
    pub power: i32,
    pub timeout: i32,
}

/// An item and its optional known record while outside every object arena.
/// A split or transfer owns both values until a container assigns their slots.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct DetachedObject {
    pub real: Object,
    pub known: Option<Object>,
}

/// A target for operations that accept either a listed item or a detached one.
/// Taking a detached item leaves its owner's option empty. A listed item is
/// resolved through its container for the duration of the operation.
pub enum ObjectLocation<'a> {
    Listed(ObjectRef),
    /// A real stock slot in a specific store.
    Stock {
        store: StoreId,
        id: ObjectId,
    },
    Detached(&'a mut Option<DetachedObject>),
}

/// Object information for a specific object (`object.h:object:396-473`).
///
/// A square or monster owns only the head `ObjectId` of a pile; the gear of
/// the character and the stock of a store each own their own arena and head
/// (`Player::gear`, `Store::stock`). An `ObjectId` is a slot of the arena of the container that holds
/// the object (`ObjectContainer`); it is not `oidx`, which only the list of the chunk uses.
/// `prev` and `next` are the C doubly linked list links. `held_m_idx` identifies
/// the holder: zero means no monster holder (floor, gear, store, or detached),
/// and a positive value is a monster ID; there is no negative store convention.
/// Held objects have `(0, 0)` as their grid. `mimicking_m_idx` likewise retains
/// the C signed 16-bit monster index and zero sentinel.
///
/// Real and known records are separately owned. `known` is only a typed link to
/// the known twin, never recursive `Box<Object>` ownership; either record can
/// outlive the other as upstream permits. `Clone` is intentionally not derived:
/// `object_copy` and `object_split` define copying (`obj-pile.c:713-735,779-821`).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Object {
    /// Kind of the object.
    pub kind: Option<ObjectKindId>,
    /// Ego item info of the object, if any.
    pub ego: Option<EgoItemId>,
    /// Artifact info of the object, if any.
    pub artifact: Option<ArtifactId>,
    /// Previous object in a pile: a slot of the arena of the same container as this object.
    pub prev: Option<ObjectId>,
    /// Next object in a pile: a slot of the arena of the same container as this object.
    pub next: Option<ObjectId>,
    /// Known version of this object, separately owned: a slot of the known
    /// list of the container (the known list of the chunk is aligned with the real one by `oidx`).
    pub known: Option<ObjectId>,
    /// `object.oidx`, the slot in the object list of the chunk; zero is the no-index
    /// sentinel and is what gear and store stock keep. It is not an `ObjectId`.
    pub oidx: u16,
    /// Position on map, or `(0, 0)`.
    pub grid: Loc,
    /// Item type (from kind).
    pub tval: u8,
    /// Item sub-type (from kind).
    pub sval: u8,
    /// Item extra-parameter.
    pub pval: i16,
    /// Item weight.
    pub weight: i16,
    /// Number of damage dice.
    pub dd: u8,
    /// Number of sides on each damage die.
    pub ds: u8,
    /// Normal AC.
    pub ac: i16,
    /// Plusses to AC.
    pub to_a: i16,
    /// Plusses to hit.
    pub to_h: i16,
    /// Plusses to damage.
    pub to_d: i16,
    /// Object flags.
    pub flags: [Bitflag; OF_SIZE],
    /// Object modifiers.
    pub modifiers: [i16; OBJ_MOD_MAX],
    /// Object element info.
    pub el_info: [ElementInfo; ELEM_MAX],
    /// Flag absence/presence of each brand.
    pub brands: Vec<bool>,
    /// Flag absence/presence of each slay.
    pub slays: Vec<bool>,
    /// Array of curse powers and timeouts.
    pub curses: Vec<CurseData>,
    /// Effect this item produces (`effects.c`).
    pub effect: Option<EffectId>,
    /// Message on use.
    pub effect_msg: Option<CString>,
    /// Artifact activation, if applicable.
    pub activation: Option<ActivationId>,
    /// Recharge time (rods/activation).
    pub time: RandomValue,
    /// Timeout Counter.
    pub timeout: i16,
    /// Number of items.
    pub number: u8,
    /// Attention paid to the object.
    pub notice: Bitflag,
    /// Monster holding us (if any); zero for every non-monster holder.
    pub held_m_idx: i16,
    /// Monster mimicking us (if any); zero means none.
    pub mimicking_m_idx: i16,
    /// How this item was found.
    pub origin: u8,
    /// What depth the item was found at.
    pub origin_depth: u8,
    /// Monster race that dropped it.
    pub origin_race: Option<MonsterRaceId>,
    /// Inscription index; zero means no inscription.
    pub note: usize,
}

/// Object flavor (`object.h:flavor:518-529`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Flavor {
    pub text: Option<CString>,
    pub next: Option<FlavorId>,
    pub fidx: u32,
    /// Associated object type.
    pub tval: u8,
    /// Associated object sub-type.
    pub sval: u8,
    /// Default flavor attribute.
    pub d_attr: u8,
    /// Default flavor character.
    pub d_char: Wchar,
}

/// The object property structure (`obj-properties.h:obj_property:167-184`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObjProperty {
    pub next: Option<ObjPropertyId>,
    /// Type of property.
    pub r#type: i32,
    /// Subtype of property.
    pub subtype: i32,
    /// How the property is identified (flags only?).
    pub id_type: i32,
    /// Index of the property for its type.
    pub index: i32,
    /// Base power rating.
    pub power: i32,
    /// Relative weight rating.
    pub mult: i32,
    /// Relative weight rating specific to object type.
    pub type_mult: [i32; TV_MAX],
    /// Property name.
    pub name: Option<CString>,
    /// Adjective for property.
    pub adjective: Option<CString>,
    /// Adjective for negative of property.
    pub neg_adj: Option<CString>,
    /// Message on noticing property.
    pub msg: Option<CString>,
    /// Extra text for object info.
    pub desc: Option<CString>,
}
