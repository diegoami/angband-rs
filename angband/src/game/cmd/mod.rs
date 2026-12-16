//! The command queue and command implementations (`cmd-*.c`, M9).
//!
//! T1.20 adds `core`, `cave`, `obj`, `pickup`, `misc`, `spoil` and `wizard`.
//! The generator-owned leaves carry their C header comments and citations.
#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

pub mod cave;
pub mod core;
pub mod misc;
pub mod obj;
pub mod pickup;
pub mod spoil;
pub mod wizard;
