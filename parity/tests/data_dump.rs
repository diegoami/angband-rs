mod common;

#[path = "common/m3_data_dump/mod.rs"]
mod data;

use angband::data::gamedata::{GameData, GameSeeds};
use angband::types::state::Paths;
use angband_parity::json::JsonValue;
use angband_parity::reference::{DataKind, JsonLinesReader, BUILD_KEYS, DATA_FORMAT};
use common::{repository_root, TempDir};
use std::collections::BTreeSet;
use std::ffi::CString;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::Path;
use std::process::Command;

fn write_jsonl(path: &Path, records: impl IntoIterator<Item = JsonValue>) {
    let mut file = BufWriter::new(File::create(path).unwrap());
    for mut record in records {
        data::ordered(&mut record);
        writeln!(file, "{}", record.to_compact_string()).unwrap();
    }
    file.flush().unwrap();
}

fn candidate_header() -> JsonValue {
    let build = BUILD_KEYS
        .into_iter()
        .map(|key| {
            let value = match key {
                "impl" => "rust",
                "build_name" => "m3-data-dump",
                "engine_upstream" => angband::ENGINE_PIN,
                "platform" => std::env::consts::OS,
                "binary" => "data_dump",
                _ => "unrecorded",
            };
            (key.to_owned(), JsonValue::String(value.to_owned()))
        })
        .collect();
    JsonValue::Object(vec![
        ("record".to_owned(), JsonValue::String("header".to_owned())),
        (
            "format".to_owned(),
            JsonValue::String(DATA_FORMAT.to_owned()),
        ),
        (
            "boundary".to_owned(),
            JsonValue::String("after-store-init".to_owned()),
        ),
        ("build".to_owned(), JsonValue::Object(build)),
    ])
}

fn reference_projection(source: &Path, name: &str) -> Vec<JsonValue> {
    let mut reference = JsonLinesReader::open(&source.join(name)).unwrap();
    let mut projected = vec![reference.next_value().unwrap().expect("dump header")];
    let mut tables = BTreeSet::new();
    while let Some(row) = reference.next_value().unwrap() {
        let table = row
            .get("table")
            .and_then(JsonValue::as_str)
            .expect("table name");
        if data::TABLES.contains(&table) {
            if row.get("record").and_then(JsonValue::as_str) == Some("table") {
                assert!(tables.insert(table.to_owned()));
            }
            projected.push(row);
        }
    }
    assert_eq!(
        tables,
        data::TABLES.iter().map(|name| (*name).to_owned()).collect()
    );
    projected
}

#[test]
fn integrated_m3_tables_match_after_store_init() {
    let root = repository_root();
    let scratch = TempDir::new("m3-data-dump");
    let name = DataKind::AfterStoreInit.filename();
    let oracle = root.join("parity/reference/data");
    let reference_root = scratch.path().join("reference");
    let reference = reference_root.join("parity/reference/data");
    fs::create_dir_all(&reference).unwrap();
    fs::copy(root.join("pins.json"), reference_root.join("pins.json")).unwrap();
    let fresh = std::env::var_os("ANGBAND_M3_ORACLE_CAPTURES").map(std::path::PathBuf::from);

    let user = scratch.path().join("user");
    fs::create_dir(&user).unwrap();
    let paths = Paths {
        gamedata: CString::new(
            root.join("engine/angband/lib/gamedata")
                .as_os_str()
                .as_encoded_bytes(),
        )
        .unwrap(),
        user: CString::new(user.as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    for seeds in [
        GameSeeds {
            flavor: 1,
            randart: 0,
        },
        GameSeeds {
            flavor: 17,
            randart: 0,
        },
        GameSeeds {
            flavor: 314_159,
            randart: 0,
        },
    ] {
        let capture = fresh
            .as_ref()
            .map(|root| root.join(format!("seed-{}", seeds.flavor)));
        let expected = capture.as_deref().unwrap_or(&oracle);
        fs::copy(expected.join("BUILD_ID"), reference.join("BUILD_ID")).unwrap();
        write_jsonl(&reference.join(name), reference_projection(expected, name));
        let generated = scratch.path().join(format!("rust-{}", seeds.flavor));
        fs::create_dir(&generated).unwrap();
        fs::write(
            generated.join("BUILD_ID"),
            format!("engine_upstream={}\n", angband::ENGINE_PIN),
        )
        .unwrap();
        let (game_data, game_state) =
            GameData::load(&paths, seeds).expect("M3 data initialization");
        assert_eq!(game_state.seed_flavor, seeds.flavor);
        assert_eq!(game_state.seed_randart, seeds.randart);
        write_jsonl(
            &generated.join(name),
            std::iter::once(candidate_header()).chain(data::tables(&game_data, &game_state)),
        );
        let checked = Command::new(env!("CARGO_BIN_EXE_parity"))
            .env("ANGBAND_RS_ROOT", &reference_root)
            .args(["check", "--data", "after-store-init", "--actual"])
            .arg(&generated)
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&checked.stdout);
        assert!(
            checked.status.success(),
            "flavor seed {}: {}{}",
            seeds.flavor,
            stdout,
            String::from_utf8_lossy(&checked.stderr),
        );
        println!("flavor seed {}: {}", seeds.flavor, stdout.trim_end());
    }
}

#[test]
fn monster_finish_error_names_the_file_parser() {
    use angband::base::file::StdHost;
    use angband::base::util::Log;
    use angband::data::datafile::{FileParseError, FileParserContext};
    use angband::data::monster::{load_monsters, MonsterLookups};
    use angband::data::parser::ParserError;
    use angband::types::misc::{AngbandConstants, Errr};
    use std::ffi::CStr;

    #[derive(Default)]
    struct TestLog(Vec<CString>);

    impl Log for TestLog {
        fn plog_aux(&mut self, message: &CStr) -> bool {
            self.0.push(message.to_owned());
            true
        }
    }

    let scratch = TempDir::new("monster-finish-error");
    fs::write(
        scratch.path().join("monster.txt"),
        "name:Test record\nfriends:100:1d1:missing-record\n",
    )
    .unwrap();
    let directory = CString::new(scratch.path().as_os_str().as_encoded_bytes()).unwrap();
    let mut log = TestLog::default();
    let mut context = FileParserContext {
        user_dir: &directory,
        gamedata_dir: &directory,
        text: &Default::default(),
        host: &mut StdHost,
        log: &mut log,
        error_limit: 2,
    };
    let result = load_monsters(
        MonsterLookups {
            bases: &[],
            kinds: &[],
            methods: &[],
            effects: &[],
            colors: &Default::default(),
            messages: &mut Default::default(),
            event_bus: &mut Default::default(),
        },
        &mut AngbandConstants::default(),
        &mut context,
    );
    assert!(
        matches!(result, Err(FileParseError::Parse(code)) if code == ParserError::InvalidMonster as Errr)
    );
    assert_eq!(
        log.0.last().map(CString::as_c_str),
        Some(c"Parser finish error in monster: invalid monster race")
    );
}
