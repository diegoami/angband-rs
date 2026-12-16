//! Wizard/debug commands, spoilers and optional statistics (M9).
//!
//! T1.20 adds `debug` and `spoil`; P9.6 owns `stats`. Wizard mode is runtime C
//! behaviour, not a Cargo feature (ARCHITECTURE §9).
#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

pub mod debug;
pub mod spoil;
pub mod stats;
