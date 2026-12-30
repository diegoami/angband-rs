//! Frontend-owned virtual terminal state.

use crate::ui::types::{Term, ANGBAND_TERM_MAX};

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
}

#[test]
fn new_terminal_owner_matches_pinned_display_defaults() {
    let layout = Terminals::default().layout;
    assert_eq!((layout.tile_width, layout.tile_height), (1, 1));
    assert!(!layout.force_large_cursor);
    assert!(layout.small_cursor);
}
