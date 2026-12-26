#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::util::my_strcap;
use crate::data::randname::{randname_make, NameSections, RandnameGenerator, RandnameType};
use crate::obj::types::Artifact;
use crate::types::state::Rng;
use std::ffi::CString;

// Word length bounds from `src/obj-randart.h:31-32`.
const MIN_NAME_LEN: usize = 5;
const MAX_NAME_LEN: usize = 9;

/// Use W. Sheldon Simms' random name generator.
/// Port of `src/obj-randart.c:artifact_gen_name:2713-2726`.
pub fn artifact_gen_name(
    rng: &mut Rng,
    generator: &mut RandnameGenerator,
    a: Option<&Artifact>,
    words: &NameSections,
) -> CString {
    let mut buffer = [0; MAX_NAME_LEN + 1];
    let capacity = buffer.len();
    let length = randname_make(
        rng,
        generator,
        RandnameType::Tolkien,
        MIN_NAME_LEN,
        MAX_NAME_LEN,
        &mut buffer,
        capacity,
        words,
    );
    my_strcap(Some(&mut buffer));
    let word = &buffer[..length];
    let name = if rng.one_in_(3) {
        [b"'".as_slice(), word, b"'"].concat()
    } else {
        [b"of ".as_slice(), word].concat()
    };
    CString::new(name).expect("generated name contains only letters and format punctuation")
}

// BEGIN GENERATED SIGNATURE STUBS

/// ------------------------------------------------------------------------
/// Initialize random artifacts
/// This mostly uses the artifact functions
/// ------------------------------------------------------------------------
/// Port of `src/obj-init.c:run_parse_randart:3138-3140`.
pub fn run_parse_randart(
    paths: &crate::types::state::Paths,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::types::misc::Errr {
    todo!()
}
/// Port of `src/obj-init.c:finish_parse_randart:3142-3174`.
pub fn finish_parse_randart(
    game_data: &mut crate::types::state::GameData,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::types::misc::Errr {
    todo!()
}
/// Randomize the artifacts
/// Port of `src/obj-randart.c:do_randart:3154-3219`.
pub fn do_randart(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    randart_seed: u32,
    create_file: bool,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
