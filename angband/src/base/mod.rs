//! The Z layer and low-level utilities (M2).
//!
//! Module root only: each leaf cites its C file/function at the pin. T1.27 and
//! its review tasks add `bitflag`, `color`, `debug`, `dice`, `expression`,
//! `file`, `form`, `quark`, `queue`, `rand`, `textblock`, `types`, `util` and
//! `virt` together with their generated files.
#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

pub mod bitflag;
pub mod color;
pub mod debug;
pub mod dice;
pub mod expression;
pub mod file;
pub mod form;
pub mod quark;
pub mod queue;
pub mod rand;
pub mod textblock;
pub mod types;
pub mod util;
