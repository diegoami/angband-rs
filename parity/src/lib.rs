//! Reference loaders, trace digests and parity checks for the Angband port.
//!
//! The committed references under `parity/reference/` and `harness/reference/`
//! are captured from the pinned C oracle. This crate never becomes an input to
//! the engine or a source of game behaviour. A successful load is not parity:
//! a check passes only after a separately produced Rust candidate compares
//! equal at the requested evidence level.

#![forbid(unsafe_code)]

pub mod check;
pub mod diff;
pub mod digest;
pub mod error;
pub mod json;
pub mod reference;
pub mod save;
pub mod trace;
pub mod transcript;

pub use check::{Check, CheckOutcome, Repository};
pub use diff::Difference;
pub use error::{ErrorKind, ParityError, Result};
