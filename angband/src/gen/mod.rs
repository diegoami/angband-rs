//! Dungeon generation (M7).
//!
//! T1.27/T1.15 add `util`, `chunk`, `room`, `cave`, `monster` and `generate`.
//! Each generated leaf owns its C header comment and `file:function:lines`
//! citations; no declaration is emitted before its file exists.
#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

pub mod angles;
pub mod cave;
pub mod chunk;
pub mod generate;
pub mod monster;
pub mod room;
pub mod util;

/// Saved levels in the order they were stored (`src/gen-chunk.c:38-39`).
/// The chunk arena retains ownership and keeps each ID stable.
#[derive(Default)]
pub struct ChunkList {
    pub(crate) ids: Vec<crate::player::types::ChunkId>,
}
