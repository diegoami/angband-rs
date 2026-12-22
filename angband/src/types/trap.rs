//! Trap records (`trap.h:49-94` at the pin).

use std::ffi::CString;

use super::misc::{Bitflag, EffectId, Loc, RandomValue, TrapKindId, Wchar};

/// Array-length form of the C enum sentinel (`trap.h`; `list-trap-flags.h`).
pub const TRF_MAX: usize = crate::list::trap_flags::TRF_MAX as usize;
// the sizes are defined once, in `types::misc` (T2.28)
pub use super::misc::{OF_SIZE, TRF_SIZE};
pub const GLYPH_NONE: i32 = 0;
pub const GLYPH_WARDING: i32 = 1;
pub const GLYPH_DECOY: i32 = 2;

/// `struct trap_kind` (`trap.h:49-75`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TrapKind {
    pub name: Option<CString>,
    pub text: Option<CString>,
    pub desc: Option<CString>,
    pub msg: Option<CString>,
    pub msg_good: Option<CString>,
    pub msg_bad: Option<CString>,
    pub msg_xtra: Option<CString>,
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
    /// `struct trap *next`: the rest of this grid's list, owned by its head
    /// (`trap.c:square_free_trap` frees the list node by node).
    pub next: Option<Box<Trap>>,
    pub grid: Loc,
    pub power: u8,
    pub timeout: u8,
    pub flags: [Bitflag; TRF_SIZE],
}
