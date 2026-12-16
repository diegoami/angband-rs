//!
//! \file list-room-flags.h
//! \brief List flags for room types
//!
//! Changing these flags would not affect savefiles but would affect the parsing
//! of vault.txt and room_template.txt.
//!
//! Fields:
//! name
//! help string
//!
//!
//! The `ROOMF` entries and their argument order match the C at the pin.
//! The index constants use the C consumer's prefix and any fixed offset.

/// Number of `ROOMF` entries in `list-room-flags.h`.
pub const ROOMF_COUNT: usize = 2;

/// Invoke a macro on every C entry, in file order and with the same arguments.
#[macro_export]
macro_rules! list_room_flags_entries {
    ($m:ident) => {
        $m!(FEW_ENTRANCES, "select alternate tunneling for a room since it can only be entered from a few directions or the entrances involve digging");
        $m!(MAX, "");
    };
}

pub const ROOMF_NONE: i32 = 0;
/// C `ROOMF` value 1 from `list-room-flags.h` (including any enum prefix).
pub const ROOMF_FEW_ENTRANCES: i32 = 1;
/// C `ROOMF` value 2 from `list-room-flags.h` (including any enum prefix).
pub const ROOMF_MAX: i32 = 2;
