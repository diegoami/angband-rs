#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Use W. Sheldon Simms' random name generator algorithm (Markov Chain stylee).
///
/// Generate a random word using the probability tables we built earlier.
/// Relies on the A2I and I2A macros (and so the ASCII character set) and
/// is_a_vowel (so the basic 5 English vowels).
/// Port of `src/randname.c:randname_make:77-165`.
pub fn randname_make(
    rng: &mut crate::types::state::Rng,
    game_state: &mut crate::types::state::GameState,
    name_type: crate::types::state::OpaqueRandnameType,
    min: usize,
    max: usize,
    word_buf: Option<&mut std::ffi::CStr>,
    buflen: usize,
    sections: Option<&Option<&Option<&std::ffi::CStr>>>,
) -> usize {
    todo!()
}
// END GENERATED SIGNATURE STUBS
