//! Player, class, race, history, timed-effect and path-support records at the pin.
//!
//! Fields retain C declaration order and scalar widths. Record pointers use
//! typed IDs; C-owned dynamic arrays use `Vec`, and fixed arrays keep their C
//! bounds. Gear, known gear, quiver and inventory remain distinct references as
//! ARCHITECTURE §3 requires. `player-path.h` has only an opaque `pfdistances`
//! declaration, so this frame invents no fields for it.
#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::obj::types::{ElementInfo, Object};
use crate::types::misc::{
    Bitflag, EffectId, Loc, MonsterId, MonsterRaceId, ObjectId, ObjectKindId, ObjectRef, StrBuf,
};
use crate::types::option::{PlayerOptions, PLAYER_NAME_LEN};
use crate::types::slots;
use std::ffi::CString;

/// C array bound `STAT_MAX` (`player.h:29-38`; `list-stats.h`).
pub const STAT_MAX: usize = crate::list::stats::STAT_MAX as usize;
/// C array bound `SKILL_MAX` (`player.h:skill-indexes:115-131`).
pub const SKILL_MAX: usize = 10;
/// The skill indexes (`player.h:skill-indexes:115-131`), in the C's order.
pub const SKILL_DISARM_PHYS: usize = 0;
pub const SKILL_DISARM_MAGIC: usize = 1;
pub const SKILL_DEVICE: usize = 2;
pub const SKILL_SAVE: usize = 3;
pub const SKILL_SEARCH: usize = 4;
pub const SKILL_STEALTH: usize = 5;
pub const SKILL_TO_HIT_MELEE: usize = 6;
pub const SKILL_TO_HIT_BOW: usize = 7;
pub const SKILL_TO_HIT_THROW: usize = 8;
pub const SKILL_DIGGING: usize = 9;
/// C array bound `PY_MAX_LEVEL` (`player.h:77-81`).
pub const PY_MAX_LEVEL: usize = 50;
// Byte length of object flag sets (`player.h:player_state:401-438`) and of
// intrinsic player flag sets (`player.h:40-51`): defined once, in `types::misc`
// (T2.28).
pub use crate::types::misc::{OF_SIZE, PF_SIZE};
/// C array bound `ELEM_MAX` (`object.h:20-27`).
pub const ELEM_MAX: usize = crate::list::elements::ELEM_MAX as usize;
/// C array bound `OBJ_MOD_MAX` (`obj-properties.h:66-74`).
pub const OBJ_MOD_MAX: usize = crate::list::object_modifiers::OBJ_MOD_MAX as usize;
/// Number of player timed effects (`player-timed.h:25-34`; `list-player-timed.h`).
pub const TMD_MAX: usize = crate::list::player_timed::TMD_MAX as usize;
/// Byte length of history-type sets (`player-history.h:24-42`).
pub const HIST_SIZE: usize =
    crate::types::misc::flag_size(crate::list::history_types::HIST_MAX as usize);

macro_rules! domain_id {
    ($name:ident, $inner:ty, $c:literal) => {
        #[doc = concat!("Typed link replacing a C `", $c, "` pointer.")]
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(pub $inner);
    };
}

domain_id!(QuestId, usize, "struct quest *");
domain_id!(EquipSlotId, usize, "struct equip_slot *");
domain_id!(PlayerBodyId, usize, "struct player_body *");
domain_id!(PlayerRaceId, u32, "struct player_race *");
domain_id!(PlayerBlowId, usize, "struct player_blow *");
domain_id!(PlayerShapeId, i32, "struct player_shape *");
domain_id!(StartItemId, usize, "struct start_item *");
domain_id!(MagicRealmId, usize, "struct magic_realm *");
domain_id!(PlayerClassId, u32, "struct player_class *");
domain_id!(PlayerAbilityId, usize, "struct player_ability *");
domain_id!(HistoryEntryId, usize, "struct history_entry *");
domain_id!(HistoryChartId, u32, "struct history_chart *");
domain_id!(ChunkId, usize, "struct chunk *");
domain_id!(TimedGradeId, usize, "struct timed_grade *");
domain_id!(TimedFailureId, usize, "struct timed_failure *");
domain_id!(TimedEffectDataId, usize, "struct timed_effect_data *");

/// Structure for quests (`player.h:quest:133-145`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Quest {
    pub next: Option<QuestId>,
    pub index: u8,
    pub name: Option<CString>,
    pub level: u8,
    pub race: Option<MonsterRaceId>,
    pub cur_num: i32,
    pub max_num: i32,
}

/// A single equipment slot (`player.h:equip_slot:147-156`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EquipSlot {
    pub next: Option<EquipSlotId>,
    pub r#type: u16,
    pub name: Option<CString>,
    /// The worn item: a slot of the real gear list (`Player::gear`).
    pub obj: Option<ObjectId>,
}

/// A player body (`player.h:player_body:158-167`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlayerBody {
    pub next: Option<PlayerBodyId>,
    pub name: Option<CString>,
    pub count: u16,
    pub slots: Option<EquipSlotId>,
}

/// Player race info (`player.h:player_race:169-203`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlayerRace {
    pub next: Option<PlayerRaceId>,
    pub name: Option<CString>,
    pub ridx: u32,
    pub r_mhp: i32,
    pub r_exp: i32,
    pub b_age: i32,
    pub m_age: i32,
    pub base_hgt: i32,
    pub mod_hgt: i32,
    pub base_wgt: i32,
    pub mod_wgt: i32,
    pub infra: i32,
    pub body: i32,
    pub r_adj: [i32; STAT_MAX],
    pub r_skills: [i32; SKILL_MAX],
    pub flags: [Bitflag; OF_SIZE],
    pub pflags: [Bitflag; PF_SIZE],
    pub history: Option<HistoryChartId>,
    pub el_info: [ElementInfo; ELEM_MAX],
}

/// Blow names for shapechanged players (`player.h:player_blow:205-211`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlayerBlow {
    pub next: Option<PlayerBlowId>,
    pub name: Option<CString>,
}

/// Player shapechange info (`player.h:player_shape:213-236`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlayerShape {
    pub next: Option<PlayerShapeId>,
    pub name: Option<CString>,
    pub sidx: i32,
    pub to_a: i32,
    pub to_h: i32,
    pub to_d: i32,
    pub skills: [i32; SKILL_MAX],
    pub flags: [Bitflag; OF_SIZE],
    pub pflags: [Bitflag; PF_SIZE],
    pub modifiers: [i32; OBJ_MOD_MAX],
    pub el_info: [ElementInfo; ELEM_MAX],
    pub effect: Option<EffectId>,
    pub blows: Option<PlayerBlowId>,
    pub num_blows: i32,
}

/// Items the player starts with (`player.h:start_item:238-249`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StartItem {
    pub tval: i32,
    pub sval: i32,
    pub min: i32,
    pub max: i32,
    pub eopts: Vec<i32>,
    pub next: Option<StartItemId>,
}

/// Structure for magic realms (`player.h:magic_realm:251-262`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MagicRealm {
    pub next: Option<MagicRealmId>,
    pub code: Option<String>,
    pub name: Option<CString>,
    pub stat: i32,
    pub verb: Option<CString>,
    pub spell_noun: Option<CString>,
    pub book_noun: Option<CString>,
}

/// Class-dependent information on a spell (`player.h:class_spell:264-280`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ClassSpell {
    pub name: Option<CString>,
    pub text: Option<CString>,
    pub effect: Option<EffectId>,
    pub realm: Option<MagicRealmId>,
    pub sidx: i32,
    pub bidx: i32,
    pub slevel: i32,
    pub smana: i32,
    pub sfail: i32,
    pub sexp: i32,
}

/// Class-dependent information on a spell book (`player.h:class_book:282-292`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ClassBook {
    pub tval: i32,
    pub sval: i32,
    pub dungeon: bool,
    pub num_spells: i32,
    pub realm: Option<MagicRealmId>,
    pub spells: Vec<ClassSpell>,
}

/// Class magic knowledge (`player.h:class_magic:294-303`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ClassMagic {
    pub spell_first: i32,
    pub spell_weight: i32,
    pub num_books: i32,
    pub books: Vec<ClassBook>,
    pub total_spells: i32,
}

/// Player class info (`player.h:player_class:305-333`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlayerClass {
    pub next: Option<PlayerClassId>,
    pub name: Option<CString>,
    pub cidx: u32,
    pub title: [Option<CString>; 10],
    pub c_adj: [i32; STAT_MAX],
    pub c_skills: [i32; SKILL_MAX],
    pub x_skills: [i32; SKILL_MAX],
    pub c_mhp: i32,
    pub c_exp: i32,
    pub flags: [Bitflag; OF_SIZE],
    pub pflags: [Bitflag; PF_SIZE],
    pub max_attacks: i32,
    pub min_weight: i32,
    pub att_multiply: i32,
    pub start_items: Option<StartItemId>,
    pub magic: ClassMagic,
}

/// Info for player abilities (`player.h:player_ability:335-346`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlayerAbility {
    pub next: Option<PlayerAbilityId>,
    pub index: u16,
    pub r#type: Option<CString>,
    pub name: Option<CString>,
    pub desc: Option<CString>,
    pub group: i32,
    pub value: i32,
}

/// One entry in the history-generation graph (`player.h:history_entry:348-377`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HistoryEntry {
    pub next: Option<HistoryEntryId>,
    pub succ: Option<HistoryChartId>,
    pub isucc: i32,
    pub roll: i32,
    pub text: Option<CString>,
}

/// One chart in the history-generation graph (`player.h:history_chart:379-383`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HistoryChart {
    pub next: Option<HistoryChartId>,
    pub entries: Option<HistoryEntryId>,
    pub idx: u32,
}

/// Player history vector bookkeeping (`player.h:player_history:385-394`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlayerHistory {
    pub entries: Vec<HistoryInfo>,
    pub next: usize,
    pub length: usize,
}

/// Variable state changed by equipment (`player.h:player_state:396-438`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlayerState {
    pub stat_add: [i32; STAT_MAX],
    pub stat_ind: [i32; STAT_MAX],
    pub stat_use: [i32; STAT_MAX],
    pub stat_top: [i32; STAT_MAX],
    pub skills: [i32; SKILL_MAX],
    pub speed: i32,
    pub num_blows: i32,
    pub num_shots: i32,
    pub num_moves: i32,
    pub ammo_mult: i32,
    pub ammo_tval: i32,
    pub ac: i32,
    pub dam_red: i32,
    pub perc_dam_red: i32,
    pub to_a: i32,
    pub to_h: i32,
    pub to_d: i32,
    pub see_infra: i32,
    pub cur_light: i32,
    pub heavy_wield: bool,
    pub heavy_shoot: bool,
    pub bless_wield: bool,
    pub cumber_armor: bool,
    pub flags: [Bitflag; OF_SIZE],
    pub pflags: [Bitflag; PF_SIZE],
    pub el_info: [ElementInfo; ELEM_MAX],
}

/// Temporary derived player variables (`player.h:player_upkeep:442-495`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlayerUpkeep {
    pub playing: bool,
    pub autosave: bool,
    pub generate_level: bool,
    pub only_partial: bool,
    pub dropping: bool,
    pub energy_use: i32,
    pub new_spells: i32,
    pub health_who: Option<MonsterId>,
    pub monster_race: Option<MonsterRaceId>,
    /// `struct object *object`: the object being looked at; it may be in any container.
    pub object: Option<ObjectRef>,
    pub object_kind: Option<ObjectKindId>,
    pub notice: u32,
    pub update: u32,
    pub redraw: u32,
    pub command_wrk: i32,
    pub create_up_stair: bool,
    pub create_down_stair: bool,
    pub light_level: bool,
    pub arena_level: bool,
    pub resting: i32,
    pub running: i32,
    pub running_firststep: bool,
    /// Quiver entries alias the real gear list: slots of `Player::gear`.
    pub quiver: Vec<Option<ObjectId>>,
    /// Pack entries alias the real gear list: slots of `Player::gear`.
    pub inven: Vec<Option<ObjectId>>,
    pub total_weight: i32,
    pub inven_cnt: i32,
    pub equip_cnt: i32,
    pub quiver_cnt: i32,
    pub recharge_pow: i32,
    pub step_count: i32,
    pub steps: Vec<i16>,
    pub path_dest: Loc,
}

/// Player information (`player.h:player:497-619`).
///
/// `Clone` is not derived: the player owns `obj_k`, an `Object`, and objects are
/// copied only by `object_copy`/`object_split` (`obj-pile.c:713-735,779-821`).
#[derive(Debug, PartialEq, Eq)]
pub struct Player {
    pub race: Option<PlayerRaceId>,
    pub r#class: Option<PlayerClassId>,
    pub grid: Loc,
    pub old_grid: Loc,
    pub hitdie: u8,
    pub expfact: u8,
    pub age: i16,
    pub ht: i16,
    pub wt: i16,
    pub au: i32,
    pub max_depth: i16,
    pub recall_depth: i16,
    pub depth: i16,
    pub max_lev: i16,
    pub lev: i16,
    pub max_exp: i32,
    pub exp: i32,
    pub exp_frac: u16,
    pub mhp: i16,
    pub chp: i16,
    pub chp_frac: u16,
    pub msp: i16,
    pub csp: i16,
    pub csp_frac: u16,
    pub stat_max: [i16; STAT_MAX],
    pub stat_cur: [i16; STAT_MAX],
    pub stat_map: [i16; STAT_MAX],
    pub timed: Vec<i16>,
    pub word_recall: i16,
    pub deep_descent: i16,
    pub energy: i16,
    pub total_energy: u32,
    pub resting_turn: u32,
    pub food: i16,
    pub unignoring: u8,
    pub skip_cmd_coercion: u8,
    pub noise_grid: Loc,
    pub noise_falloff: u16,
    pub spell_flags: Vec<u8>,
    pub spell_order: Vec<u8>,
    pub full_name: StrBuf<PLAYER_NAME_LEN>,
    pub died_from: StrBuf<80>,
    pub history: Option<CString>,
    /// Runtime quest records copied from the catalogue at birth.
    pub quests: Vec<Quest>,
    pub total_winner: u16,
    pub noscore: u16,
    pub is_dead: bool,
    pub wizard: bool,
    pub player_hp: [i16; PY_MAX_LEVEL],
    pub au_birth: i32,
    pub stat_birth: [i16; STAT_MAX],
    pub ht_birth: i16,
    pub wt_birth: i16,
    pub opts: PlayerOptions,
    pub hist: PlayerHistory,
    pub body: PlayerBody,
    pub shape: Option<PlayerShapeId>,
    /// Head of the real gear list, a slot of the gear arena (`oidx` stays zero).
    pub gear: Option<ObjectId>,
    /// Head of the known gear list, a slot of the known-gear arena.
    pub gear_k: Option<ObjectId>,
    /// The one object of rune knowledge (`player.h:613`), owned by the player and in
    /// no container: allocated at birth/load and never linked into a pile.
    pub obj_k: Option<Box<Object>>,
    pub cave: Option<ChunkId>,
    pub state: PlayerState,
    pub known_state: PlayerState,
    /// `struct player_upkeep *upkeep`: exactly one per player, allocated with it
    /// (`player.c:494`, `player-birth.c:431`) and so owned, not a reference.
    pub upkeep: Box<PlayerUpkeep>,
    /// Stable Rust slots with the real gear list headed by `gear`.
    pub gear_slots: Vec<Option<Object>>,
    /// Stable Rust slots with the known gear list headed by `gear_k`.
    pub known_gear_slots: Vec<Option<Object>>,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            race: None,
            r#class: None,
            grid: Loc::default(),
            old_grid: Loc::default(),
            hitdie: 0,
            expfact: 0,
            age: 0,
            ht: 0,
            wt: 0,
            au: 0,
            max_depth: 0,
            recall_depth: 0,
            depth: 0,
            max_lev: 0,
            lev: 0,
            max_exp: 0,
            exp: 0,
            exp_frac: 0,
            mhp: 0,
            chp: 0,
            chp_frac: 0,
            msp: 0,
            csp: 0,
            csp_frac: 0,
            stat_max: [0; STAT_MAX],
            stat_cur: [0; STAT_MAX],
            stat_map: [0; STAT_MAX],
            timed: Vec::new(),
            word_recall: 0,
            deep_descent: 0,
            energy: 0,
            total_energy: 0,
            resting_turn: 0,
            food: 0,
            unignoring: 0,
            skip_cmd_coercion: 0,
            noise_grid: Loc::default(),
            noise_falloff: 0,
            spell_flags: Vec::new(),
            spell_order: Vec::new(),
            full_name: StrBuf::default(),
            died_from: StrBuf::default(),
            history: None,
            quests: Vec::new(),
            total_winner: 0,
            noscore: 0,
            is_dead: false,
            wizard: false,
            player_hp: [0; PY_MAX_LEVEL],
            au_birth: 0,
            stat_birth: [0; STAT_MAX],
            ht_birth: 0,
            wt_birth: 0,
            opts: PlayerOptions::default(),
            hist: PlayerHistory::default(),
            body: PlayerBody::default(),
            shape: None,
            gear: None,
            gear_k: None,
            obj_k: None,
            cave: None,
            state: PlayerState::default(),
            known_state: PlayerState::default(),
            upkeep: Box::default(),
            gear_slots: Vec::new(),
            known_gear_slots: Vec::new(),
        }
    }
}

impl Player {
    /// Borrow real gear by its slot, independent of the C-visible object index.
    pub fn gear_object(&self, id: ObjectId) -> Option<&Object> {
        slots::get(&self.gear_slots, usize::from(id.0))
    }

    /// Borrow a gear item and the known record named by its link.
    /// A dangling link, missing slot, or vacant slot fails the borrow.
    pub fn gear_object_and_known_mut(
        &mut self,
        id: ObjectId,
    ) -> Option<(&mut Object, Option<&mut Object>)> {
        let real = slots::get_mut(&mut self.gear_slots, usize::from(id.0))?;
        let known = match real.known {
            Some(id) => Some(slots::get_mut(
                &mut self.known_gear_slots,
                usize::from(id.0),
            )?),
            None => None,
        };
        Some((real, known))
    }
}

#[test]
fn gear_borrow_uses_each_arena_slot_even_when_both_object_indices_are_zero() {
    let mut player = Player {
        gear: Some(ObjectId(0)),
        gear_k: Some(ObjectId(2)),
        gear_slots: vec![Some(Object {
            known: Some(ObjectId(2)),
            ..Object::default()
        })],
        known_gear_slots: vec![None, None, Some(Object::default())],
        ..Player::default()
    };

    let (real, known) = player.gear_object_and_known_mut(ObjectId(0)).unwrap();
    real.number = 2;
    let known = known.unwrap();
    known.number = real.number;
    assert_eq!(real.oidx, 0);
    assert_eq!(known.oidx, 0);
    assert_eq!(player.gear_object(ObjectId(0)).unwrap().number, 2);
    assert_eq!(player.known_gear_slots[2].as_ref().unwrap().number, 2);
    assert!(player.gear_object_and_known_mut(ObjectId(2)).is_none());
    player.known_gear_slots[2] = None;
    assert!(player.gear_object_and_known_mut(ObjectId(0)).is_none());
}

/// Player history table entry (`player-history.h:history_info:44-54`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HistoryInfo {
    pub r#type: [Bitflag; HIST_SIZE],
    pub dlev: i16,
    pub clev: i16,
    pub a_idx: u8,
    pub turn: i32,
    pub event: StrBuf<80>,
}

/// One graded level of a timed effect (`player-timed.h:timed_grade:60-68`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TimedGrade {
    pub grade: i32,
    pub color: u8,
    pub max: i32,
    pub name: Option<CString>,
    pub up_msg: Option<CString>,
    pub down_msg: Option<CString>,
    pub next: Option<TimedGradeId>,
}

/// One timed-effect failure condition (`player-timed.h:timed_failure:70-74`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TimedFailure {
    pub next: Option<TimedFailureId>,
    pub code: i32,
    pub idx: i32,
}

/// Static data for one timed effect (`player-timed.h:timed_effect_data:76-102`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TimedEffectData {
    pub name: Option<String>,
    pub flag_redraw: u32,
    pub flag_update: u32,
    pub desc: Option<CString>,
    pub on_end: Option<CString>,
    pub on_increase: Option<CString>,
    pub on_decrease: Option<CString>,
    pub msgt: i32,
    pub fail: Option<TimedFailureId>,
    pub grade: Option<TimedGradeId>,
    pub on_begin_effect: Option<EffectId>,
    pub on_end_effect: Option<EffectId>,
    pub flags: Bitflag,
    pub lower_bound: i32,
    pub oflag_dup: i32,
    pub oflag_syn: bool,
    pub temp_resist: i32,
    pub temp_brand: i32,
    pub temp_slay: i32,
}

/// State exposed to timed-effect parser unit tests
/// (`player-timed.h:timed_effect_parse_state:104-115`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TimedEffectParseState {
    pub t: Option<TimedEffectDataId>,
    pub e: Option<EffectId>,
}
