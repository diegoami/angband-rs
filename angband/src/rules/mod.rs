//! Effects, projections, combat, shops and targeting (M8).
//!
//! T1.19 adds and reviews `effects`, `info`, `handler_attack`,
//! `handler_general`, `store`, `target` and `project`. Leaf files carry the C
//! citations; this root contains no game behaviour in M1.
#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

pub mod effects;
pub mod handler_attack;
pub mod handler_general;
pub mod info;
pub mod project;
pub mod store;
pub mod target;
