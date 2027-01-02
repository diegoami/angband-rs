//! Compare complete terrain and flavor preference exports with pinned C.

mod common;
#[allow(dead_code)]
#[path = "common/m5_object_vectors.rs"]
mod m5_object_vectors;

use std::ffi::CString;
use std::fs;

use angband::base::file::{file_close, file_open, AngFile, FileMode, FileType, StdHost};
use angband::base::util::{Log, TextHooks};
use angband::data::gamedata::GameSeeds;
use angband::data::parser::ParserError;
use angband::obj::util::{flavor_init, flavor_set_all_aware};
use angband::types::state::{EventBus, GameData, Paths};
use angband::ui::prefs::{
    dump_features, dump_flavors, process_pref_file_command, textui_prefs_init, PreferenceVariables,
    VisualPreferenceContext, VisualPreferences,
};
use angband_parity::json::JsonValue;
use angband_parity::reference::{build_engine_pin, VectorFile};
use angband_parity::transcript::sha256_hex;
use common::cave_capture::number;
use common::{repository_root, TempDir};
use m5_object_vectors::{fixture_player, fixture_rng, FIXTURE_SEED, FLAVOR_SEED};

struct QuietLog;
impl Log for QuietLog {}

type PreferenceWriter = fn(&GameData, &VisualPreferences, Option<&mut AngFile>);

fn write_preferences(
    user: &TempDir,
    context: &mut VisualPreferenceContext<'_>,
    filename: &str,
    writer: PreferenceWriter,
) -> Vec<u8> {
    let path = user.path().join(filename);
    let path_bytes = CString::new(path.as_os_str().as_encoded_bytes()).unwrap();
    let mut file = file_open(context.host, &path_bytes, FileMode::Write, FileType::Text).unwrap();
    writer(context.data, context.visuals, Some(&mut file));
    assert!(file_close(file), "close {filename}");
    fs::read(path).unwrap()
}

#[test]
fn stock_and_changed_glyph_exports_match_pinned_c() {
    let root = repository_root();
    let reference = VectorFile::load(&root.join("parity/reference/spoilers/vec-spoilers.json"))
        .expect("committed C spoiler vector");
    assert_eq!(
        build_engine_pin(&reference.value).unwrap(),
        angband::ENGINE_PIN
    );
    let fixture = reference.value.get("fixture").unwrap();
    assert_eq!(
        fixture.get("boundary").and_then(JsonValue::as_str),
        Some("after-init")
    );
    assert_eq!(
        fixture.get("rng_seed"),
        Some(&number(i64::from(FIXTURE_SEED)))
    );
    assert_eq!(
        fixture.get("flavor_seed"),
        Some(&number(i64::from(FLAVOR_SEED)))
    );
    let cases = reference.value.get("cases").unwrap().as_array().unwrap();
    let class = fixture.get("class").and_then(JsonValue::as_str).unwrap();

    let user = TempDir::new("spoiler-preference-exports");
    let paths = Paths {
        gamedata: CString::new(
            root.join("engine/angband/lib/gamedata")
                .as_os_str()
                .as_encoded_bytes(),
        )
        .unwrap(),
        user: CString::new(user.path().as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let (mut data, mut state) = GameData::load(
        &paths,
        GameSeeds {
            flavor: FLAVOR_SEED,
            randart: 0,
        },
    )
    .expect("pinned game data");
    let player = fixture_player(&data, class);
    let mut log = QuietLog;
    flavor_init(
        &paths,
        &mut data,
        &player,
        &mut fixture_rng(),
        &mut state,
        &mut log,
    );
    flavor_set_all_aware(&mut data);
    let mut visuals = VisualPreferences::default();
    let mut bus = EventBus::default();
    let mut host = StdHost;
    let text = TextHooks::default();
    let class = CString::new(class).unwrap();
    let mut context = VisualPreferenceContext {
        paths: &paths,
        data: &mut data,
        quarks: &mut Default::default(),
        visuals: &mut visuals,
        messages: &mut state.messages,
        events: &mut bus,
        host: &mut host,
        text: &text,
        variables: PreferenceVariables {
            system: c"headless",
            race: None,
            class: Some(&class),
        },
        error_limit: 1,
        windows: None,
    };
    textui_prefs_init(&mut context, &mut log).unwrap();

    let exports = [
        (3, "flavors.prf", dump_flavors as PreferenceWriter),
        (4, "terrain.prf", dump_features),
    ];
    for (index, filename, writer) in exports {
        let contents = write_preferences(&user, &mut context, filename, writer);
        let expected = &cases[index];
        assert_eq!(
            expected.get("output").and_then(JsonValue::as_str),
            Some(filename)
        );
        assert_eq!(
            expected.get("bytes"),
            Some(&number(contents.len() as i64)),
            "{filename}"
        );
        assert_eq!(
            expected.get("sha256").and_then(JsonValue::as_str),
            Some(sha256_hex(&contents).as_str()),
            "{filename}"
        );
    }

    for line in include_str!("fixtures/spoiler-preference-overrides.prf").lines() {
        let command = CString::new(line).unwrap();
        assert_eq!(
            process_pref_file_command(&mut context, &command, &mut log).unwrap(),
            ParserError::None,
            "{line}"
        );
    }
    let mut changed = include_str!("fixtures/spoiler-preferences.tsv").lines();
    assert_eq!(changed.next(), Some("output\tbytes\tsha256"));
    for (_, filename, writer) in exports {
        let filename = format!("changed-{filename}");
        let contents = write_preferences(&user, &mut context, &filename, writer);
        assert_eq!(
            format!("{filename}\t{}\t{}", contents.len(), sha256_hex(&contents)),
            changed.next().expect("C output with changed glyphs"),
            "{filename}"
        );
    }
    assert_eq!(changed.next(), None);
}
