//! Objects, piles, descriptions, knowledge, gear and values (M5).
//!
//! The generated children are `types`, `pile`, `make`, `desc`, `info`,
//! `knowledge`, `power`, `properties`, `randart`, `util`, `gear`, `chest`,
//! `curse`, `ignore`, `list`, `slays`, `tval` and `source`. T1.16 reviews their
//! C signatures and citations.
#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

pub mod chest;
pub mod curse;
pub mod desc;
pub mod gear;
pub mod ignore;
pub mod info;
pub mod knowledge;
pub mod list;
pub mod make;
pub mod pile;
pub mod power;
pub mod properties;
pub mod randart;
pub mod slays;
pub mod source;
pub mod tval;
pub mod types;
pub mod util;
