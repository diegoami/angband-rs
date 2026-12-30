//! Frontend-owned virtual terminal state.

use std::collections::VecDeque;

use crate::types::misc::Errr;
use crate::ui::types::{Keypress, Term, ANGBAND_TERM_MAX};

/// A slot in the interface's virtual terminal storage.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TerminalId(pub usize);

/// Per-frontend ownership of `angband_term[]` and the active `Term`.
#[derive(Debug, Default)]
pub struct Terminals {
    pub windows: [Option<Box<Term>>; ANGBAND_TERM_MAX],
    pub active: Option<TerminalId>,
    /// A frontend event pump can enqueue events and signal a disconnect.
    pub input_hook: Option<fn(&mut Terminals, i32, i32) -> Errr>,
    /// Drain pending input without asking the frontend for further events.
    pub disconnecting: bool,
    /// Recent in-game keypresses, ordered oldest to newest.
    pub recent_keys: VecDeque<Keypress>,
    pub input: TerminalInput,
}

/// Pending keymap input and request state for one terminal frontend.
#[derive(Debug, Default)]
pub struct TerminalInput {
    pub pending_keys: VecDeque<Keypress>,
    pub flush_pending: bool,
    pub scan_cutoff: u32,
    pub waiting_for_command: bool,
    pub keymap_auto_more: bool,
    pub screen_save_depth: i16,
}
