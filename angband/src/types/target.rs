//! Targeting state (`target.h` at the pin).

use super::misc::Loc;

pub const TARGET_KILL: i32 = 0x01;
pub const TARGET_LOOK: i32 = 0x02;
pub const TARGET_XTRA: i32 = 0x04;
pub const TARGET_GRID: i32 = 0x08;
pub const TARGET_QUIET: i32 = 0x10;

/// `struct target` (`target.h:52-55`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TargetLocation {
    pub grid: Loc,
    pub midx: i32,
}

/// The player targeting globals (`target.c:36-51`) owned by one game.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Target {
    pub grid: Loc,
    pub midx: i32,
    pub set: bool,
    pub fixed: bool,
    pub old: TargetLocation,
}
