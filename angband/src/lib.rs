//! Angband in Rust: a parity port of upstream Angband.
//!
//! Angband is the work of Ben Harrison, James E. Wilson, Robert A. Koeneke
//! and the Angband contributors, and is distributed under the GNU General
//! Public License, version 2, or the Angband licence. This port is a
//! derivative work, offered under the GNU General Public License, version 2
//! (the repository's `LICENSE`); its provenance is in `docs/PROVENANCE.md`.
//!
//! # What this crate is
//!
//! The game's engine: the rules, the world, the entities, the generation,
//! the game loop, the saves and the scores, and the interface logic. It
//! reproduces upstream Angband at the pin recorded by [`ENGINE_PIN`]: the
//! same seed, data, options and key stream play the same game, checked
//! against the C engine at its levels of evidence (vectors, data, cave, levels,
//! transcripts, saves and frames; `docs/SPEC.md`). The C is the oracle and is
//! never changed.
//!
//! # How the port is organised
//!
//! One C file maps to one module (`src/obj-make.c` is `obj::make`), a
//! function keeps the C's name in snake_case, a struct keeps the C's fields
//! in the C's order and widths, and every ported function cites the lines it
//! ports (`file:function:lines` at the pin). The static tables of the game
//! are one `GameData` the game owns; the running game is one game state; the
//! C's globals do not exist here (`docs/ARCHITECTURE.md`). The layers follow
//! upstream's own: the base (`z-*`), the data, the world, the entities, the
//! rules, the game, the interface; a layer never depends on the one above it.
//!
//! # Features
//!
//! None by default: a build without a feature is the game as the C plays it.
//! `rng-trace` logs every random draw. The scripted headless driver is a separate
//! frontend crate, and wizard mode remains runtime behaviour as in the C.
//!
//! The modules are laid out by milestone (M1) and filled from M2 on; until
//! then this crate holds the pin it is held to.
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]
#![forbid(unsafe_code)]
// Port-time only: generated signatures intentionally have no users or bodies.
// Remove these allows when the last stub is filled.
#![allow(dead_code, unused_variables)]

pub mod base;
pub mod cave;
pub mod data;
pub mod game;
pub mod gen;
pub mod headless;
pub mod list;
pub mod mon;
pub mod obj;
pub mod player;
pub mod rules;
pub mod sound;
pub mod types;
pub mod ui;

/// The upstream Angband commit this port reproduces, and the oracle's tree
/// (`engine/angband/`) is that commit's tree byte for byte. It is the `pin`
/// of `pins.json`, which `scripts/backlog.py pins` checks. The pin moves only on the
/// owner's word (RULES 21).
pub const ENGINE_PIN: &str = "c14fa18b0c94c29904ce834f243a5d2af1152935";

/// The upstream tree id of [`ENGINE_PIN`]: what `engine/tests/test_engine.py`
/// checks the oracle's tree against.
pub const ENGINE_TREE: &str = "096169a136fd6f9ecfc078cbbb91696337444418";

/// How [`ENGINE_PIN`] describes itself against upstream's tags: the release
/// `4.2.6` plus 297 commits of master.
pub const ENGINE_DESCRIBE: &str = "4.2.6-297-gc14fa18b0";

/// The upstream release this port's parity is stated against. It moves with
/// [`ENGINE_PIN`], on the owner's word.
pub const PARITY_BASELINE: &str = "4.2.6";

/// The name of the game, as upstream's `VERSION_NAME` (`buildid.h` at the pin).
pub const VERSION_NAME: &str = "Angband";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pin_is_a_commit_and_the_describe_names_it() {
        assert_eq!(ENGINE_PIN.len(), 40);
        assert!(ENGINE_PIN.bytes().all(|b| b.is_ascii_hexdigit()));
        assert_eq!(ENGINE_TREE.len(), 40);
        assert!(ENGINE_DESCRIBE.ends_with(&ENGINE_PIN[..9]));
    }

    #[test]
    fn the_baseline_is_the_release_the_pin_descends_from() {
        assert!(ENGINE_DESCRIBE.starts_with(PARITY_BASELINE));
    }
}
