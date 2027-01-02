//! Compare the normal player naming entry point with pinned C.

mod common;

use std::ffi::{CStr, CString};

use angband::base::file::StdHost;
use angband::base::rand::{rand_state_init, Rng};
use angband::base::util::{Log, TextHooks};
use angband::data::datafile::{run_parser, FileParserContext};
use angband::data::names::NAMES_PARSER;
use angband::data::randname::{randname_make, NameSections, RandnameGenerator, RandnameType};
use angband::player::player_random_name;
use angband_parity::trace::decode_hex;
use common::{repository_root, TempDir};

struct TestLog;
impl Log for TestLog {}

fn stock_sections() -> NameSections {
    let gamedata = repository_root().join("engine/angband/lib/gamedata");
    let gamedata_dir = CString::new(gamedata.as_os_str().as_encoded_bytes()).unwrap();
    let user = TempDir::new("player-name-sections");
    let user_dir = CString::new(user.path().as_os_str().as_encoded_bytes()).unwrap();
    run_parser(
        &NAMES_PARSER,
        &mut FileParserContext {
            user_dir: &user_dir,
            gamedata_dir: &gamedata_dir,
            text: &TextHooks::default(),
            host: &mut StdHost,
            log: &mut TestLog,
            error_limit: 20,
        },
    )
    .expect("stock catalog of names")
}

fn synthetic_sections(tolkien: &[&CStr]) -> NameSections {
    [
        Vec::new(),
        tolkien.iter().map(|name| (*name).to_owned()).collect(),
        vec![c"torin".to_owned(), c"tofig".to_owned()],
    ]
}

fn seed_rng(rng: &mut Rng, seed: u32) {
    rng.state_i = 0;
    rng.rand_value = seed;
    rand_state_init(rng, seed);
    rng.rand_quick = false;
}

fn generate_scroll(rng: &mut Rng, generator: &mut RandnameGenerator, sections: &NameSections) {
    let mut buffer = [0; 10];
    let capacity = buffer.len();
    randname_make(
        rng,
        generator,
        RandnameType::Scroll,
        4,
        8,
        &mut buffer,
        capacity,
        sections,
    );
}

#[test]
fn player_names_match_c_buffer_bytes_and_rng() {
    let stock = stock_sections();
    let section_a = synthetic_sections(&[
        c"aerin",
        c"aerwen",
        c"Elda",
        c"Aragorn",
        c"ELENORIA",
        c"gilraen",
        c"gildor",
        c"haldir",
        c"elros",
    ]);
    let section_b = synthetic_sections(&[c"obar", c"obaren", c"obarian", c"orona"]);
    let mut generator = RandnameGenerator::default();
    let mut rng = Rng::default();
    let mut turns = [0; 4];
    let mut rows = include_str!("fixtures/player-random-name.tsv").lines();
    assert_eq!(
        rows.next(),
        Some("scenario\tturn\tseed\tbuflen\tlength\tbuffer_hex\tnext_rng")
    );
    for row in rows {
        let fields: Vec<_> = row.split('\t').collect();
        let [scenario, turn, seed, buflen, length, buffer_hex, next_rng] = fields.as_slice() else {
            panic!("invalid C fixture row {row}");
        };
        let turn = turn.parse::<usize>().unwrap();
        let seed = seed.parse::<u32>().unwrap();
        let (group, sections) = match (*scenario, turn) {
            ("stock", _) => {
                seed_rng(&mut rng, seed);
                (0, &stock)
            }
            ("section-a", 0) => {
                seed_rng(&mut rng, seed);
                generate_scroll(&mut rng, &mut generator, &section_a);
                (1, &section_a)
            }
            ("section-a", _) => (1, &section_a),
            ("same-type-cache", _) => (2, &section_b),
            ("cache-replaced", 0) => {
                generate_scroll(&mut rng, &mut generator, &section_b);
                (3, &section_b)
            }
            ("cache-replaced", _) => (3, &section_b),
            _ => panic!("unexpected naming scenario {scenario}"),
        };
        assert_eq!(turns[group], turn, "{scenario} turn order");
        let mut buffer = [0xa5; 25];
        let actual = player_random_name(
            &mut rng,
            &mut generator,
            sections,
            &mut buffer,
            buflen.parse().unwrap(),
        );
        assert_eq!(
            actual,
            length.parse::<usize>().unwrap(),
            "{scenario} turn {turn} length"
        );
        assert_eq!(
            buffer.as_slice(),
            decode_hex(buffer_hex).unwrap(),
            "{scenario} turn {turn} buffer"
        );
        assert_eq!(
            rng.randint0(1_000_000),
            next_rng.parse::<i32>().unwrap(),
            "{scenario} turn {turn} RNG"
        );
        turns[group] += 1;
    }
    assert_eq!(turns, [6, 10, 5, 5]);
}
