//! Cross-domain C records and integer/container types.
//!
//! Header-backed records cite their pinned C headers. Fields retain C declaration order;
//! integer widths, fixed byte capacities and flag-set sizes are normative.
#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

pub mod cave;
pub mod cmd;
pub mod event;
pub mod misc;
pub mod option;
pub mod projection;
pub mod savefile;
pub mod score;
pub(crate) mod slots;
pub mod state;
pub mod store;
pub mod target;
pub mod trap;
