//! Trap records (`trap.h:49-94` at the pin).

use super::misc::{Bitflag, EffectId, Loc, RandomValue, TrapId, TrapKindId, Wchar};
use crate::list::object_flags::OF_COUNT;
use crate::list::trap_flags::TRF_COUNT;

pub const TRF_MAX: usize = TRF_COUNT;
pub const TRF_SIZE: usize = TRF_MAX.div_ceil(8);
pub const OF_SIZE: usize = OF_COUNT.div_ceil(8);
pub const GLYPH_NONE: i32 = 0;
pub const GLYPH_WARDING: i32 = 1;
pub const GLYPH_DECOY: i32 = 2;

/// `struct trap_kind` (`trap.h:49-75`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrapKind {
    pub name: Option<String>,
    pub text: Option<String>,
    pub desc: Option<String>,
    pub msg: Option<String>,
    pub msg_good: Option<String>,
    pub msg_bad: Option<String>,
    pub msg_xtra: Option<String>,
    pub next: Option<TrapKindId>,
    pub tidx: i32,
    pub d_attr: u8,
    pub d_char: Wchar,
    pub rarity: i32,
    pub min_depth: i32,
    pub max_num: i32,
    pub power: RandomValue,
    pub flags: [Bitflag; TRF_SIZE],
    pub save_flags: [Bitflag; OF_SIZE],
    pub effect: Option<EffectId>,
    pub effect_xtra: Option<EffectId>,
}

/// `struct trap` (`trap.h:82-94`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trap {
    pub t_idx: u8,
    pub kind: Option<TrapKindId>,
    pub next: Option<TrapId>,
    pub grid: Loc,
    pub power: u8,
    pub timeout: u8,
    pub flags: [Bitflag; TRF_SIZE],
}
