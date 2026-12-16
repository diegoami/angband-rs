//! Monsters, lore, groups and monster behaviour (M6/M8).
//!
//! The generated children are `types`, `make`, `move`, `attack`, `blows`,
//! `spell`, `summon`, `timed`, `lore`, `desc`, `util`, `list`, `group`, `msg`
//! and `predicate`. T1.17 reviews their C signatures and citations.
#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

pub mod attack;
pub mod blows;
pub mod desc;
pub mod group;
pub mod list;
pub mod lore;
pub mod make;
pub mod r#move;
pub mod msg;
pub mod predicate;
pub mod spell;
pub mod summon;
pub mod timed;
pub mod types;
pub mod util;
