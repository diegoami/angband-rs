use std::ffi::CString;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use angband::base::util::Log;
use angband::game::paths::Paths;
use angband_headless::stock_birth::{write_stock_birth_dump, StockBirth};

const MATRIX: &str = include_str!("fixtures/stock-birth-dumps.tsv");
const SEEDS: [u32; 5] = [1, 17, 101, 2026, 65535];

struct TestLog;
impl Log for TestLog {}

fn paths() -> Paths {
    let frontend = Path::new(env!("CARGO_MANIFEST_DIR"));
    Paths {
        gamedata: CString::new(
            frontend
                .join("../../engine/angband/lib/gamedata")
                .as_os_str()
                .as_encoded_bytes(),
        )
        .unwrap(),
        user: CString::new(
            frontend
                .join("tests/fixtures")
                .as_os_str()
                .as_encoded_bytes(),
        )
        .unwrap(),
        ..Paths::default()
    }
}

fn digest(bytes: &[u8]) -> String {
    let mut command = Command::new("sha256sum")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("start sha256sum");
    command.stdin.take().unwrap().write_all(bytes).unwrap();
    let output = command.wait_with_output().unwrap();
    assert!(output.status.success());
    std::str::from_utf8(&output.stdout)
        .unwrap()
        .split_whitespace()
        .next()
        .unwrap()
        .to_owned()
}

#[test]
fn every_stock_birth_dump_matches_the_pinned_c_bytes() {
    let paths = paths();
    let mut cases = MATRIX.lines();
    assert_eq!(cases.next(), Some("seed\trace\tclass\trows\tsha256"));
    for seed in SEEDS {
        for race in 0..11 {
            for class in 0..9 {
                let case = cases.next().expect("missing stock birth profile");
                let fields: Vec<_> = case.split('\t').collect();
                let [c_seed, c_race, c_class, c_rows, c_digest] = fields.as_slice() else {
                    panic!("invalid stock birth profile {case}");
                };
                assert_eq!(
                    (seed, race, class),
                    (
                        c_seed.parse().unwrap(),
                        c_race.parse().unwrap(),
                        c_class.parse().unwrap()
                    )
                );
                let profile = StockBirth {
                    seed,
                    race,
                    class,
                    name: Some(c"M6Fixture"),
                };
                let mut out = Vec::new();
                write_stock_birth_dump(&mut out, &paths, profile, &mut TestLog).unwrap_or_else(
                    |error| panic!("stock birth {seed}/{race}/{class} failed: {error}"),
                );
                assert_eq!(
                    out.iter().filter(|&&byte| byte == b'\n').count(),
                    c_rows.parse::<usize>().unwrap(),
                    "rows for {case}"
                );
                assert_eq!(digest(&out), *c_digest, "bytes for {case}");
            }
        }
    }
    assert_eq!(cases.next(), None);
}

#[test]
fn the_headless_command_writes_the_stock_dump_to_stdout() {
    let paths = paths();
    let output = Command::new(env!("CARGO_BIN_EXE_angband-headless"))
        .args([
            "dump-player-at-birth",
            paths.gamedata.to_str().unwrap(),
            paths.user.to_str().unwrap(),
            "17",
            "0",
            "0",
            "M6Fixture",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let case = MATRIX
        .lines()
        .find(|line| line.starts_with("17\t0\t0\t"))
        .unwrap();
    assert_eq!(digest(&output.stdout), case.rsplit('\t').next().unwrap());
}

#[test]
fn replay_setup_matches_c_on_fresh_characters() {
    use angband::list::tvals::TV_LIGHT;
    use angband::obj::util::lookup_sval;
    use angband::player::calcs::PlayerDisplay;
    use angband::types::misc::ObjectKindId;
    use angband_headless::player_dump::write_player_dump;
    use angband_headless::stock_birth::create_stock_character;

    let paths = paths();
    let mut cases = include_str!("fixtures/stock-setup.tsv").lines();
    assert_eq!(cases.next(), Some("seed\trace\tclass\trows\tsha256"));
    let cases: Vec<_> = cases.collect();
    assert_eq!(cases.len(), 5);
    for case in cases {
        let fields: Vec<_> = case.split('\t').collect();
        let [seed, race, class, rows, expected] = fields.as_slice() else {
            panic!("invalid stock setup profile {case}");
        };
        let mut character = create_stock_character(
            &paths,
            StockBirth {
                seed: seed.parse().unwrap(),
                race: race.parse().unwrap(),
                class: class.parse().unwrap(),
                name: Some(c"M6Fixture"),
            },
            &mut TestLog,
        )
        .unwrap();
        let display = PlayerDisplay {
            character_generated: true,
            map_is_visible: &|| true,
        };
        character.set_replay_level(5, &display).unwrap();
        let kinds = &character.data.object_kinds.records;
        let sval = lookup_sval(kinds, TV_LIGHT, Some(c"Lantern"));
        let kind = kinds
            .iter()
            .find(|kind| kind.tval == TV_LIGHT && kind.sval == sval)
            .expect("the stock lantern");
        character
            .give_replay_object(ObjectKindId(kind.kidx), None, &display)
            .unwrap();

        let mut out = Vec::new();
        write_player_dump(
            &mut out,
            &character.data,
            &character.state,
            &character.player,
        )
        .unwrap();
        assert_eq!(
            out.iter().filter(|&&byte| byte == b'\n').count(),
            rows.parse::<usize>().unwrap(),
            "rows for {case}"
        );
        assert_eq!(digest(&out), *expected, "bytes for {case}");
    }
}
