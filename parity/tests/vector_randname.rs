//! Replay `vec-randname` from the pinned oracle, including each final RNG state.

mod common;

use angband::base::file::StdHost;
use angband::base::rand::Rng;
use angband::base::util::{Log, TextHooks};
use angband::data::datafile::{cleanup_parser, run_parser, FileParserContext};
use angband::data::names::NAMES_PARSER;
use angband::data::parser::{parser_parse, ParserError};
use angband::data::randname::{randname_make, RandnameGenerator, RandnameType};
use angband_parity::json::JsonValue;
use angband_parity::reference::VectorFile;
use common::{repository_root, TempDir};
use std::ffi::{CStr, CString};

struct TestLog;
impl Log for TestLog {}

fn number(value: &JsonValue, field: &str) -> u32 {
    let Some(JsonValue::Number(number)) = value.get(field) else {
        panic!("missing numeric field {field}");
    };
    number.parse().unwrap()
}

fn string<'a>(value: &'a JsonValue, field: &str) -> &'a str {
    value.get(field).and_then(JsonValue::as_str).unwrap()
}

#[test]
fn randname_replays_all_c_cases_and_final_rng_states() {
    let root = repository_root();
    let vector = VectorFile::load(&root.join("parity/reference/data/vec-randname.json")).unwrap();
    assert_eq!(vector.name, "vec-randname");
    assert_eq!(vector.case_count, 6);
    let cases = vector.value.get("cases").unwrap().as_array().unwrap();

    let gamedata = root.join("engine/angband/lib/gamedata");
    let gamedata_dir = CString::new(gamedata.as_os_str().as_encoded_bytes()).unwrap();
    let user = TempDir::new("randname-user");
    let user_dir = CString::new(user.path().as_os_str().as_encoded_bytes()).unwrap();
    let mut context = FileParserContext {
        user_dir: &user_dir,
        gamedata_dir: &gamedata_dir,
        text: &TextHooks::default(),
        host: &mut StdHost,
        log: &mut TestLog,
        error_limit: 20,
    };
    let mut sections = run_parser(&NAMES_PARSER, &mut context).unwrap();
    let mut generator = RandnameGenerator::default();
    for case in cases {
        let label = string(case, "name");
        assert_eq!(string(case, "rng_mode"), "quick", "{label}");
        let name_type = match number(case, "section") {
            1 => RandnameType::Tolkien,
            2 => RandnameType::Scroll,
            section => panic!("{label}: unsupported section {section}"),
        };
        let min = number(case, "min") as usize;
        let max = number(case, "max") as usize;
        let expected = case.get("names").unwrap().as_array().unwrap();
        assert_eq!(expected.len(), number(case, "count") as usize, "{label}");
        let mut rng = Rng::default();
        rng.rand_value = number(case, "seed");
        for (index, entry) in expected.iter().enumerate() {
            let mut word = [0; 16];
            let capacity = word.len();
            let length = randname_make(
                &mut rng,
                &mut generator,
                name_type,
                min,
                max,
                &mut word,
                capacity,
                &sections,
            );
            assert_eq!(length, number(entry, "length") as usize, "{label}[{index}]");
            assert_eq!(
                CStr::from_bytes_until_nul(&word).unwrap().to_bytes(),
                string(entry, "text").as_bytes(),
                "{label}[{index}]"
            );
        }
        assert_eq!(rng.rand_value, number(case, "final_rand_value"), "{label}");
    }
    cleanup_parser(&NAMES_PARSER, &mut sections);
}

#[test]
fn names_finish_preserves_the_c_list_order_in_each_section() {
    let mut parser = (NAMES_PARSER.init)().unwrap();
    let text = TextHooks::default();
    for line in [
        c"word:default",
        c"section:1",
        c"word:first",
        c"section:2",
        c"word:other",
        c"section:1",
        c"word:second",
    ] {
        assert_eq!(
            parser_parse(&mut parser, line, &text, &mut TestLog).unwrap(),
            ParserError::None
        );
    }
    let mut sections = (NAMES_PARSER.finish)(parser).unwrap();
    assert_eq!(sections[0], [c"default".to_owned()]);
    assert_eq!(sections[1], [c"second".to_owned(), c"first".to_owned()]);
    assert_eq!(sections[2], [c"other".to_owned()]);
    cleanup_parser(&NAMES_PARSER, &mut sections);
    assert!(sections.iter().all(Vec::is_empty));
}
