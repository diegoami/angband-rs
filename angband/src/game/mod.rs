//! Commands, messages, events, world loop, paths, saves, scores and startup.
//!
//! T1.20's generated children are `input`, `world`, `message`, `paths`,
//! `buildid`, `cmd`, `save`, `score`, `wiz` and `event`. No other declaration
//! precedes its file.
#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

pub mod buildid;
pub mod cmd;
pub mod event;
pub mod input;
pub mod message;
pub mod paths;
pub mod save;
pub mod score;
pub mod wiz;
pub mod world;
