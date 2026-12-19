#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::rand::Rng;
use crate::base::util::is_a_vowel;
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

const WORD_BOUNDARY: usize = 26;
const TOTAL: usize = 27;
type NameProbabilities = [[[u16; TOTAL + 1]; WORD_BOUNDARY + 1]; WORD_BOUNDARY + 1];

/// The most recently used probability table from `src/randname.c:83-102`.
#[derive(Default)]
pub struct RandnameGenerator {
    cached: Option<(RandnameType, Box<NameProbabilities>)>,
}

/// Count transitions and their row totals as in `src/randname.c:build_prob:41-68`.
fn build_prob(learn: &[CString]) -> Box<NameProbabilities> {
    let mut probabilities = Box::new([[[0u16; TOTAL + 1]; WORD_BOUNDARY + 1]; WORD_BOUNDARY + 1]);
    for name in learn {
        let mut previous = WORD_BOUNDARY;
        let mut current = WORD_BOUNDARY;
        for &letter in name.as_bytes() {
            let next = usize::from(letter.to_ascii_lowercase().wrapping_sub(b'a'));
            let weights = &mut probabilities[previous][current];
            weights[next] = weights[next].wrapping_add(1);
            weights[TOTAL] = weights[TOTAL].wrapping_add(1);
            previous = current;
            current = next;
        }
        let weights = &mut probabilities[previous][current];
        weights[WORD_BOUNDARY] = weights[WORD_BOUNDARY].wrapping_add(1);
        weights[TOTAL] = weights[TOTAL].wrapping_add(1);
    }
    probabilities
}

/// Generate a word using transition weights from the selected section.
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
    assert!(buflen > max && word_buf.len() >= buflen);
    if !generator
        .cached
        .as_ref()
        .is_some_and(|(cached, _)| *cached == name_type)
    {
        let probabilities = build_prob(&sections[name_type as usize]);
        generator.cached = Some((name_type, probabilities));
    }
    let (_, probabilities) = generator.cached.as_ref().expect("name probabilities");

    loop {
        let mut previous = WORD_BOUNDARY;
        let mut current = WORD_BOUNDARY;
        let mut retries = 0;
        let mut contains_vowel = false;
        let mut length = 0;
        while retries < 10 && length <= max {
            let weights = &probabilities[previous][current];
            let mut draw = rng.randint0(i32::from(weights[TOTAL]));
            let mut next = 0;
            while draw >= i32::from(weights[next]) {
                draw -= i32::from(weights[next]);
                next += 1;
            }
            assert!(next <= WORD_BOUNDARY);

            if next == WORD_BOUNDARY {
                if length >= min && contains_vowel {
                    word_buf[length] = 0;
                    return length;
                }
                retries += 1;
            } else {
                let letter = b'a' + next as u8;
                word_buf[length] = letter;
                contains_vowel |= is_a_vowel(i32::from(letter));
                length += 1;
                previous = current;
                current = next;
            }
        }
    }
}
