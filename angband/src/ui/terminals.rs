//! Frontend-owned virtual terminal state.

use std::collections::VecDeque;

use crate::types::misc::Errr;
use crate::ui::types::{Keypress, Term, ANGBAND_TERM_MAX};

/// A slot in the interface's virtual terminal storage.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TerminalId(pub usize);

/// Tile dimensions and cursor preferences owned by the display frontend.
/// Defaults match `src/ui-term.c:1654-1661`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TerminalLayout {
    pub tile_width: u8,
    pub tile_height: u8,
    pub force_large_cursor: bool,
    pub small_cursor: bool,
}

impl Default for TerminalLayout {
    fn default() -> Self {
        Self {
            tile_width: 1,
            tile_height: 1,
            force_large_cursor: false,
            small_cursor: true,
        }
    }
}

/// Per-frontend ownership of `angband_term[]` and the active `Term`.
#[derive(Debug, Default)]
pub struct Terminals {
    pub layout: TerminalLayout,
    pub windows: [Option<Box<Term>>; ANGBAND_TERM_MAX],
    pub active: Option<TerminalId>,
    /// The display flags in force in each window (`ui-term.c:301`).
    pub window_flags: [u32; ANGBAND_TERM_MAX],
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

#[test]
fn new_terminal_owner_matches_pinned_display_defaults() {
    let layout = Terminals::default().layout;
    assert_eq!((layout.tile_width, layout.tile_height), (1, 1));
    assert!(!layout.force_large_cursor);
    assert!(layout.small_cursor);
}
