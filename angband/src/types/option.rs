//! Option records and C constants (`option.h` at the pin).

use crate::list::options::OPT_COUNT;

pub const PLAYER_NAME_LEN: usize = 32;
pub const OP_INTERFACE: i32 = 0;
pub const OP_BIRTH: i32 = 1;
pub const OP_CHEAT: i32 = 2;
pub const OP_SCORE: i32 = 3;
pub const OP_SPECIAL: i32 = 4;
pub const OP_MAX: i32 = 5;
pub const OPT_MAX: usize = OPT_COUNT;
pub const OPT_PAGE_MAX: i32 = OP_SCORE;
pub const OPT_PAGE_BIRTH: i32 = 1;

/// `struct player_options` (`option.h:61-69`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlayerOptions {
    pub opt: [bool; OPT_MAX],
    pub hitpoint_warn: u8,
    pub lazymove_delay: u8,
    pub delay_factor: u8,
    pub name_suffix: u8,
}

impl Default for PlayerOptions {
    fn default() -> Self {
        Self {
            opt: [false; OPT_MAX],
            hitpoint_warn: 0,
            lazymove_delay: 0,
            delay_factor: 0,
            name_suffix: 0,
        }
    }
}
