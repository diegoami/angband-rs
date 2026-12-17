#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

//! The quark table of `z-quark.c`: strings stored once in a global array and named by their
//! index. The C's `quarks`, `nr_quarks` and `alloc_quarks` are the fields of [`Quarks`], which
//! the game state composes (the UI tasks decide where it lives).
//!
//! Quark 0 is reserved and has no string, so `quark_add` returns the first free slot from 1
//! up, and `quark_str(0)` is `NULL` (`None`). The indices are the ones a savefile stores.
//! A quark is looked up by a linear search, the first slot whose string is equal, as in the C.
//! `quark_add` before `quarks_init` is undefined in the C (a write through a null table); the
//! Rust panics.

use crate::obj::types::Quark;
use std::ffi::{CStr, CString};

/// `QUARKS_INIT` (`z-quark.c:QUARKS_INIT:28`): the first allocation, in slots.
const QUARKS_INIT: usize = 16;

/// The C's file-scope `quarks`, `nr_quarks` and `alloc_quarks` (`z-quark.c:24-26`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Quarks {
    /// `quarks`: slot 0 is special (no string).
    quarks: Vec<Option<CString>>,
    /// `nr_quarks`: the number of slots in use, the reserved one included.
    nr_quarks: usize,
    /// `alloc_quarks`: the number of slots allocated.
    alloc_quarks: usize,
}

impl Default for Quarks {
    /// `static size_t nr_quarks = 1; static size_t alloc_quarks = 0;` and no table.
    fn default() -> Self {
        Self {
            quarks: Vec::new(),
            nr_quarks: 1,
            alloc_quarks: 0,
        }
    }
}

/// Return a quark for the string 'str'
/// Port of `src/z-quark.c:quark_add:31-49`.
pub fn quark_add(quarks: &mut Quarks, str: &CStr) -> Quark {
    let mut q: Quark = 1;
    while q < quarks.nr_quarks {
        if quarks.quarks[q].as_deref() == Some(str) {
            return q;
        }
        q += 1;
    }

    if quarks.nr_quarks == quarks.alloc_quarks {
        quarks.alloc_quarks *= 2;
        quarks.quarks.resize(quarks.alloc_quarks, None);
    }
    assert!(
        quarks.nr_quarks < quarks.quarks.len(),
        "quark_add before quarks_init"
    );

    q = quarks.nr_quarks;
    quarks.nr_quarks += 1;
    quarks.quarks[q] = Some(str.to_owned());

    q
}

/// Return the string corresponding to the quark
/// Port of `src/z-quark.c:quark_str:51-54`.
pub fn quark_str(quarks: &Quarks, q: Quark) -> Option<&CStr> {
    if q >= quarks.nr_quarks {
        None
    } else {
        quarks.quarks.get(q).and_then(|s| s.as_deref())
    }
}

/// Initialise the quarks package
/// Port of `src/z-quark.c:quarks_init:56-61`.
pub fn quarks_init(quarks: &mut Quarks) {
    quarks.nr_quarks = 1;
    quarks.alloc_quarks = QUARKS_INIT;
    quarks.quarks = vec![None; quarks.alloc_quarks];
}

/// De-initialise the quarks package
/// Port of `src/z-quark.c:quarks_free:63-72`.
pub fn quarks_free(quarks: &mut Quarks) {
    // quarks[0] is special: the strings of 1 .. nr_quarks are dropped with the table
    quarks.quarks = Vec::new();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(text: &str) -> CString {
        CString::new(text).unwrap()
    }

    #[test]
    fn indices_start_at_one_and_deduplicate() {
        let mut quarks = Quarks::default();
        quarks_init(&mut quarks);
        assert_eq!(quark_add(&mut quarks, &c("alpha")), 1);
        assert_eq!(quark_add(&mut quarks, &c("beta")), 2);
        assert_eq!(quark_add(&mut quarks, &c("alpha")), 1);
        assert_eq!(quark_add(&mut quarks, &c("")), 3);
        assert_eq!(quark_str(&quarks, 0), None);
        assert_eq!(quark_str(&quarks, 3), Some(c("").as_c_str()));
        assert_eq!(quark_str(&quarks, 4), None);
    }

    #[test]
    fn the_table_grows_past_its_first_allocation() {
        let mut quarks = Quarks::default();
        quarks_init(&mut quarks);
        for i in 1..=100 {
            assert_eq!(quark_add(&mut quarks, &c(&format!("q{i}"))), i);
        }
        assert_eq!(quark_add(&mut quarks, &c("q50")), 50);
        assert_eq!(quark_str(&quarks, 100), Some(c("q100").as_c_str()));
    }

    #[test]
    fn init_empties_the_table_and_free_releases_it() {
        let mut quarks = Quarks::default();
        quarks_init(&mut quarks);
        quark_add(&mut quarks, &c("x"));
        quarks_init(&mut quarks);
        assert_eq!(quark_str(&quarks, 1), None);
        assert_eq!(quark_add(&mut quarks, &c("y")), 1);
        quarks_free(&mut quarks);
        // the C then reads freed memory; the Rust has no string to give
        assert_eq!(quark_str(&quarks, 1), None);
    }

    #[test]
    #[should_panic(expected = "before quarks_init")]
    fn adding_before_init_is_undefined_in_the_c_and_a_panic_here() {
        quark_add(&mut Quarks::default(), &c("x"));
    }
}
