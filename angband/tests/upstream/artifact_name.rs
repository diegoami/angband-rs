//! Port of `src/tests/artifact/name.c` at the pin, with a fixed RNG seed.

#[path = "../common/mod.rs"]
mod common;

use angband::base::rand::Rng;
use angband::data::randname::{NameSections, RandnameGenerator, RandnameType};
use angband::obj::randart::artifact_gen_name;
use angband::obj::types::{Artifact, ObjectKind};
use angband::types::misc::AngbandConstants;
use angband::types::state::GameData;
use common::fixtures::test_torch;
use common::runner::{suite_main, RunOptions, TestCase, TestResult};
use std::ffi::CStr;
use std::process::ExitCode;

const NAMES_TRIES: usize = 100;
const SEED: u32 = 0xc14f_a18b;

// src/tests/artifact/name.c:setup_tests:10-16.
fn setup(_: &RunOptions) -> Result<GameData, String> {
    let mut data = GameData {
        constants: AngbandConstants {
            k_max: 2,
            ..AngbandConstants::default()
        },
        ..GameData::default()
    };
    data.object_kinds.records = vec![ObjectKind::default(), test_torch()];
    Ok(data)
}

// src/tests/artifact/name.c:teardown_tests:18-22. The runner drops the fixture.
fn teardown(_: &mut GameData) -> Result<(), String> {
    Ok(())
}

// src/tests/artifact/name.c:test_names:42-63.
fn test_names(data: &mut GameData, _: &RunOptions) -> TestResult {
    let names = [
        c"aaaaaa", c"bbbbbb", c"cccccc", c"dddddd", c"eeeeee", c"ffffff", c"gggggg", c"hhhhhh",
        c"iiiiii", c"jjjjjj",
    ];
    let mut sections = NameSections::default();
    for index in [0, RandnameType::Tolkien as usize] {
        sections[index] = names.into_iter().map(CStr::to_owned).collect();
    }
    let torch = &data.object_kinds.records[1];
    let artifact = Artifact {
        aidx: 1,
        tval: torch.tval,
        sval: torch.sval,
        name: Some(c"synthetic".to_owned()),
        ..Artifact::default()
    };
    let mut generator = RandnameGenerator::default();
    let mut rng = Rng::default();
    rng.rand_value = SEED;
    for _ in 0..NAMES_TRIES {
        let name = artifact_gen_name(&mut rng, &mut generator, Some(&artifact), &sections);
        let bytes = name.as_bytes();
        if let Some(first) = bytes.iter().position(|&byte| byte == b'\'') {
            require!(Some(first) != bytes.iter().rposition(|&byte| byte == b'\''));
        } else {
            require!(bytes.windows(3).any(|window| window == b"of "));
        }
    }
    ok!()
}

fn main() -> ExitCode {
    suite_main(
        "artifact/name",
        setup,
        teardown,
        &[TestCase {
            name: "names",
            function: test_names,
        }],
    )
}
