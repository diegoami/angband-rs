//! Synthetic artifact name vectors shared with the pinned C fixture.

use angband::base::rand::Rng;
use angband::data::randname::{NameSections, RandnameGenerator, RandnameType};
use angband::list::tvals::TV_LIGHT;
use angband::obj::randart::artifact_gen_name;
use angband::obj::types::Artifact;
use std::ffi::CStr;

#[test]
fn formats_names_from_the_caller_corpus_with_the_same_draws() {
    let mut sections = NameSections::default();
    sections[RandnameType::Tolkien as usize] = [
        c"alumo",
        c"alumera",
        c"barune",
        c"belorin",
        c"calupa",
        c"calupino",
        c"doremitan",
        c"dalero",
        c"elofira",
        c"emavolo",
        c"fenacori",
        c"fineramol",
        c"qued",
        c"tetramolune",
    ]
    .into_iter()
    .map(CStr::to_owned)
    .collect();
    sections[RandnameType::Scroll as usize] = vec![c"separate".to_owned()];
    let artifact = Artifact {
        aidx: 1,
        tval: TV_LIGHT,
        sval: 1,
        name: Some(c"old fixture".to_owned()),
        ..Artifact::default()
    };
    let mut generator = RandnameGenerator::default();
    let mut saw_quoted = false;
    let mut saw_prefixed = false;
    for seed in [0, 0x1357_9bdf, 0x2468_ace0] {
        let mut rng = Rng::default();
        rng.rand_value = seed;
        for attempt in 0..16 {
            let artifact = (attempt % 2 == 0).then_some(&artifact);
            let name = artifact_gen_name(&mut rng, &mut generator, artifact, &sections);
            let name = name
                .to_str()
                .expect("generated letters and punctuation are ASCII");
            let word = if let Some(word) = name.strip_prefix("of ") {
                saw_prefixed = true;
                word
            } else {
                saw_quoted = true;
                name.strip_prefix('\'')
                    .and_then(|word| word.strip_suffix('\''))
                    .expect("a quoted name has matching quotes")
            };
            assert!((5..=9).contains(&word.len()), "{name}");
            let (first, rest) = word.as_bytes().split_first().unwrap();
            assert!(first.is_ascii_uppercase(), "{name}");
            assert!(rest.iter().all(u8::is_ascii_lowercase), "{name}");
            assert_ne!(word, "Separate");
            println!("artifact-name {seed} {attempt} {name} {}", rng.rand_value);
        }
    }
    assert!(saw_quoted && saw_prefixed);
}
