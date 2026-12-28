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
