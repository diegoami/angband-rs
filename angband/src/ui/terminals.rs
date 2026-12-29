//! Frontend-owned virtual terminal state.

use crate::ui::types::{Term, ANGBAND_TERM_MAX};

/// A slot in the interface's virtual terminal storage.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TerminalId(pub usize);

/// Per-frontend ownership of `angband_term[]` and the active `Term`.
#[derive(Debug, Default)]
pub struct Terminals {
    pub windows: [Option<Box<Term>>; ANGBAND_TERM_MAX],
    pub active: Option<TerminalId>,
}
