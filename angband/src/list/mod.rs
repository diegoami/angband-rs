//! Upstream X-macro lists, kept in C file order.
//!
//! Each child preserves all macro arguments; index constants use C `int` (`i32`).

pub mod dun_profiles;
pub mod effects;
pub mod elements;
pub mod equip_slots;
pub mod history_types;
pub mod ignore_types;
pub mod kind_flags;
pub mod message;
pub mod mon_message;
pub mod mon_race_flags;
pub mod mon_spells;
pub mod mon_temp_flags;
pub mod mon_timed;
pub mod object_flags;
pub mod object_modifiers;
pub mod options;
pub mod origins;
pub mod parser_errors;
pub mod player_flags;
pub mod player_timed;
pub mod projections;
pub mod randart_properties;
pub mod room_flags;
pub mod rooms;
pub mod square_flags;
pub mod stats;
pub mod terrain;
pub mod terrain_flags;
pub mod trap_flags;
pub mod tvals;
pub mod ui_entry_renderers;
