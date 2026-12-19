#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::rand::Rng;
use std::ffi::CString;

/// The exclusive upper bound for sections in `src/randname.h:24-31`.
pub const RANDNAME_NUM_TYPES: usize = 3;

/// The named generation sections of `src/randname.h:24-31`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum RandnameType {
    Tolkien = 1,
    Scroll = 2,
}

/// Owned section lists corresponding to `src/randname.c:27-30`.
pub type NameSections = [Vec<CString>; RANDNAME_NUM_TYPES];

type NameProbabilities = [[[u16; 28]; 27]; 27];

/// The most recently used probability table from `src/randname.c:83-102`.
#[derive(Default)]
pub struct RandnameGenerator {
    cached: Option<(RandnameType, Box<NameProbabilities>)>,
}

// BEGIN GENERATED SIGNATURE STUBS

/// Use W. Sheldon Simms' random name generator algorithm (Markov Chain stylee).
///
/// Generate a random word using the probability tables we built earlier.
/// Relies on the A2I and I2A macros (and so the ASCII character set) and
/// is_a_vowel (so the basic 5 English vowels).
/// Rust ownership signature.
/// Port of `src/randname.c:randname_make:77-165`.
pub fn randname_make(
    rng: &mut Rng,
    generator: &mut RandnameGenerator,
    name_type: RandnameType,
    min: usize,
    max: usize,
    word_buf: &mut [u8],
    buflen: usize,
    sections: &[Vec<CString>],
) -> usize {
    todo!()
}
// END GENERATED SIGNATURE STUBS
