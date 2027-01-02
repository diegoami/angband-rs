//! Cave records (`cave.h` at the pin).

use std::ffi::CString;

use super::misc::{Bitflag, ConnectorId, FeatureId, Loc, MonsterId, ObjectId, ObjectKindId, Wchar};
use super::slots;
use crate::list::square_flags::SQUARE_COUNT;
use crate::list::terrain::FEAT_COUNT;
use crate::list::terrain_flags::TF_COUNT;
use crate::mon::types::MonsterGroup;
use crate::types::trap::Trap;

pub const DIR_UNKNOWN: i32 = 0;
pub const DIR_NW: i32 = 7;
pub const DIR_N: i32 = 8;
pub const DIR_NE: i32 = 9;
pub const DIR_W: i32 = 4;
pub const DIR_TARGET: i32 = 5;
pub const DIR_NONE: i32 = 5;
pub const DIR_E: i32 = 6;
pub const DIR_SW: i32 = 1;
pub const DIR_S: i32 = 2;
pub const DIR_SE: i32 = 3;

pub const SQUARE_MAX: usize = SQUARE_COUNT;
pub const SQUARE_SIZE: usize = SQUARE_MAX.div_ceil(8);
pub const TF_MAX: usize = TF_COUNT;
pub const TF_SIZE: usize = TF_MAX.div_ceil(8);
pub const FEAT_MAX: usize = FEAT_COUNT;

/// `enum grid_light_level` (`cave.h:137-144`). C spellings are retained.
#[allow(non_camel_case_types)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum GridLightLevel {
    LIGHTING_LOS = 0,
    LIGHTING_TORCH = 1,
    LIGHTING_LIT = 2,
    LIGHTING_DARK = 3,
    LIGHTING_MAX = 4,
}
pub use GridLightLevel::*;

/// `struct feature` (`cave.h:109-133`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Feature {
    pub name: Option<CString>,
    pub desc: Option<CString>,
    pub fidx: i32,
    pub mimic: Option<FeatureId>,
    pub priority: u8,
    pub shopnum: u8,
    pub dig: u8,
    pub flags: [Bitflag; TF_SIZE],
    pub d_attr: u8,
    pub d_char: Wchar,
    pub walk_msg: Option<CString>,
    pub run_msg: Option<CString>,
    pub hurt_msg: Option<CString>,
    pub die_msg: Option<CString>,
    pub confused_msg: Option<CString>,
    pub look_prefix: Option<CString>,
    pub look_in_preposition: Option<CString>,
    pub resist_flag: i32,
}

/// `struct grid_data` (`cave.h:146-159`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GridData {
    pub m_idx: u32,
    pub f_idx: u32,
    pub first_kind: Option<ObjectKindId>,
    /// The trap the map shows on the grid (`cave-map.c:map_info`): a copy of the
    /// known one, with no list behind it.
    pub trap: Option<Trap>,
    pub multiple_objects: bool,
    pub unseen_object: bool,
    pub unseen_money: bool,
    pub lighting: GridLightLevel,
    pub in_view: bool,
    pub is_player: bool,
    pub hallucinate: bool,
}

/// `struct square` (`cave.h:161-168`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Square {
    pub feat: u8,
    pub info: [Bitflag; SQUARE_SIZE],
    pub light: i32,
    pub mon: i16,
    /// Head of the pile on this grid, a slot of the object list of the chunk (`oidx`).
    pub obj: Option<ObjectId>,
    /// The first trap of the grid and, through `next`, the rest of its list.
    pub trap: Option<Box<Trap>>,
}

/// `struct heatmap` (`cave.h:170-172`): row-major `height × width` `u16` grids.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Heatmap {
    pub grids: Vec<Vec<u16>>,
}

/// `struct connector` (`cave.h:174-179`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Connector {
    pub grid: Loc,
    pub feat: u8,
    pub info: [Bitflag; SQUARE_SIZE],
    pub next: Option<ConnectorId>,
}

/// `struct chunk` (`cave.h:181-214`).
///
/// Only the two arena value types are generic. With no parameters, the M1 frame
/// uses typed IDs; the signature generator uses `Chunk<Object, Monster>` after
/// T1.11. No C field is added, removed or reordered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chunk<O = ObjectId, M = MonsterId> {
    pub name: Option<String>,
    pub turn: i32,
    pub depth: i32,
    pub feeling: u8,
    pub obj_rating: u32,
    pub mon_rating: u32,
    pub good_item: bool,
    pub height: i32,
    pub width: i32,
    pub feeling_squares: u16,
    pub feat_count: Vec<i32>,
    pub squares: Vec<Vec<Square>>,
    pub noise: Heatmap,
    pub scent: Heatmap,
    pub decoy: Loc,
    pub objects: Vec<Option<O>>,
    pub obj_max: u16,
    pub monsters: Vec<Option<M>>,
    pub mon_max: u16,
    pub mon_cnt: u16,
    pub mon_current: i32,
    pub num_repro: i32,
    /// Owned group records in chunk-local index order. Slot zero is reserved
    /// for the missing-group sentinel (`src/mon-group.c:monster_group_index_new:209-219`).
    pub monster_groups: Vec<Option<MonsterGroup>>,
    pub join: Option<ConnectorId>,
}

impl<O, M> Chunk<O, M> {
    /// Borrow the object in this chunk's slot. A missing slot returns `None`.
    pub fn object(&self, id: ObjectId) -> Option<&O> {
        slots::get(&self.objects, usize::from(id.0))
    }
}
