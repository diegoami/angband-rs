mod common;
#[allow(dead_code)]
#[path = "common/m5_object_vectors.rs"]
mod m5_object_vectors;

use std::ffi::{CStr, CString};
use std::fs;

use angband::base::file::StdHost;
use angband::base::util::Log;
use angband::data::gamedata::GameSeeds;
use angband::game::message::{message_str, messages_init};
use angband::game::wiz::spoil::{spoil_artifact, spoil_obj_desc};
use angband::list::options::OPT_BIRTH_RANDARTS;
use angband::list::tvals::TV_FOOD;
use angband::obj::curse::lookup_curse;
use angband::obj::util::{flavor_init, flavor_set_all_aware};
use angband::types::state::{EventBus, GameData, GameState, Messages, Paths, Rng};
use angband_parity::json::JsonValue;
use angband_parity::reference::{build_engine_pin, VectorFile};
use angband_parity::transcript::sha256_hex;
use common::cave_capture::number;
use common::{repository_root, TempDir};
use m5_object_vectors::{fixture_player, fixture_rng, FIXTURE_SEED, FLAVOR_SEED};

struct QuietLog;
impl Log for QuietLog {}

fn catalogue_fixture(user: &TempDir) -> (Paths, GameData, GameState, Rng) {
    let path = Paths {
        gamedata: CString::new(
            repository_root()
                .join("engine/angband/lib/gamedata")
                .as_os_str()
                .as_encoded_bytes(),
        )
        .unwrap(),
        user: CString::new(user.path().as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let (mut data, mut state) = GameData::load(
        &path,
        GameSeeds {
            flavor: FLAVOR_SEED,
            randart: 0,
        },
    )
    .unwrap();
    let player = fixture_player(&data, "Warrior");
    let mut rng = fixture_rng();
    flavor_init(
        &path,
        &mut data,
        &player,
        &mut rng,
        &mut state,
        &mut QuietLog,
    );
    flavor_set_all_aware(&mut data);
    (path, data, state, rng)
}

fn write_catalogue(
    user: &TempDir,
    path: &Paths,
    data: &mut GameData,
    state: &GameState,
    rng: &mut Rng,
) -> Vec<u8> {
    let player = fixture_player(data, "Warrior");
    let mut messages = Messages::default();
    messages_init(&mut messages);
    spoil_obj_desc(
        path,
        data,
        &player,
        rng,
        &mut messages,
        &mut EventBus::default(),
        state,
        &mut StdHost,
        c"Angband 4.2.6",
        Some(c"objects.txt"),
    );
    assert_eq!(
        message_str(&messages, 0),
        c"Successfully created a spoiler file."
    );
    fs::read(user.path().join("objects.txt")).unwrap()
}

#[test]
fn basic_item_catalogue_matches_committed_vector() {
    let reference =
        VectorFile::load(&repository_root().join("parity/reference/spoilers/vec-spoilers.json"))
            .unwrap();
    assert_eq!(
        build_engine_pin(&reference.value).unwrap(),
        angband::ENGINE_PIN
    );
    let fixture = reference.value.get("fixture").unwrap();
    assert_eq!(
        fixture.get("class").and_then(JsonValue::as_str),
        Some("Warrior")
    );
    assert_eq!(
        fixture.get("rng_seed"),
        Some(&number(i64::from(FIXTURE_SEED)))
    );
    assert_eq!(
        fixture.get("flavor_seed"),
        Some(&number(i64::from(FLAVOR_SEED)))
    );
    let case = &reference.value.get("cases").unwrap().as_array().unwrap()[0];
    assert_eq!(
        case.get("output").and_then(JsonValue::as_str),
        Some("objects.txt")
    );

    let user = TempDir::new("basic-item-spoiler");
    let (path, mut data, state, mut rng) = catalogue_fixture(&user);
    let actual = write_catalogue(&user, &path, &mut data, &state, &mut rng);
    assert_eq!(case.get("bytes").unwrap(), &number(actual.len() as i64));
    assert_eq!(
        case.get("sha256").and_then(JsonValue::as_str),
        Some(sha256_hex(&actual).as_str())
    );
    let expected = include_str!("fixtures/basic-item-spoiler.tsv");
    let (checkpoint, _) = expected.split_once('\n').unwrap();
    assert_eq!(
        format!("stock-next-rng\t{}", rng.randint0(1_000_000)),
        checkpoint
    );
}

#[test]
fn basic_item_catalogue_matches_c_ordering_and_utf8_columns() {
    fn change_food(data: &mut GameData, original: &CStr, name: &CStr, level: i32) {
        let kind = data
            .object_kinds
            .records
            .iter_mut()
            .find(|kind| kind.tval == TV_FOOD && kind.name.as_deref() == Some(original))
            .unwrap();
        kind.name = Some(name.to_owned());
        kind.cost = 11;
        kind.level = level;
    }

    let user = TempDir::new("basic-item-spoiler-controls");
    let (path, mut data, state, mut rng) = catalogue_fixture(&user);
    change_food(&mut data, c"& Hard Biscuit~", c"& Zèbre~", 7);
    change_food(&mut data, c"& Apple~", c"& Éclair~", 2);
    change_food(
        &mut data,
        c"& Handful~ of Dried Fruits",
        c"& Épice~ de la forêt ancienne aux lumières dorées très longues",
        2,
    );
    let curse = usize::try_from(lookup_curse(&data, Some(c"teleportation"))).unwrap();
    assert_ne!(curse, 0);
    let apple = data
        .object_kinds
        .records
        .iter_mut()
        .find(|kind| kind.name.as_deref() == Some(c"& Éclair~"))
        .unwrap();
    apple.curses.resize(data.curses.records.len(), 0);
    apple.curses[curse] = 15;
    let actual = write_catalogue(&user, &path, &mut data, &state, &mut rng);
    let output = std::str::from_utf8(&actual).unwrap();
    let (_, food) = output.split_once("\n\nFood\n\n").unwrap();
    let (food, _) = food.split_once("\n\nMushrooms\n\n").unwrap();
    let (_, expected) = include_str!("fixtures/basic-item-spoiler.tsv")
        .split_once('\n')
        .unwrap();
    assert_eq!(
        format!("control-next-rng\t{}\n{food}", rng.randint0(1_000_000)),
        expected
    );
}

#[test]
fn artifact_catalogues_match_pinned_c_bytes_and_rng() {
    let reference =
        VectorFile::load(&repository_root().join("parity/reference/spoilers/vec-spoilers.json"))
            .unwrap();
    assert_eq!(
        build_engine_pin(&reference.value).unwrap(),
        angband::ENGINE_PIN
    );
    let stock = &reference.value.get("cases").unwrap().as_array().unwrap()[1];
    assert_eq!(
        stock.get("output").and_then(JsonValue::as_str),
        Some("artifacts.txt")
    );

    let mut rows = include_str!("fixtures/artifact-spoiler.tsv").lines();
    assert_eq!(rows.next(), Some("case\tseed\tbytes\tsha256\tnext_rng"));
    for (case, seed) in [
        ("stock", 0),
        ("randart-metadata", 54723),
        ("randart-null-text", 54723),
    ] {
        let fields: Vec<_> = rows
            .next()
            .expect("pinned artifact case")
            .split('\t')
            .collect();
        let [name, expected_seed, bytes, digest, next_rng] = fields.as_slice() else {
            panic!("invalid artifact fixture row for {case}");
        };
        assert_eq!(*name, case);
        assert_eq!(expected_seed.parse::<u32>().unwrap(), seed);

        let user = TempDir::new(case);
        let (paths, mut data, mut state, mut rng) = catalogue_fixture(&user);
        write_catalogue(&user, &paths, &mut data, &state, &mut rng);
        state.seed_randart = seed;
        let mut player = fixture_player(&data, "Warrior");
        player.opts.opt[OPT_BIRTH_RANDARTS as usize] = seed != 0;
        if case == "randart-null-text" {
            data.artifacts.records[4].text = None; // Angrist, first in Edged Weapons.
        }
        let original_artifacts = data.artifacts.records.clone();
        let mut messages = Messages::default();
        messages_init(&mut messages);
        spoil_artifact(
            &paths,
            &mut data,
            &mut player,
            &mut rng,
            &mut messages,
            &mut EventBus::default(),
            &state,
            &mut StdHost,
            c"Angband 4.2.6",
            Some(c"artifacts.txt"),
        );
        assert_eq!(
            message_str(&messages, 0),
            c"Successfully created a spoiler file."
        );
        assert_eq!(data.artifacts.records, original_artifacts);
        assert_eq!(player.opts.opt[OPT_BIRTH_RANDARTS as usize], seed != 0);

        let actual = fs::read(user.path().join("artifacts.txt")).unwrap();
        let actual_digest = sha256_hex(&actual);
        assert_eq!(
            actual.len(),
            bytes.parse::<usize>().unwrap(),
            "size for {case}"
        );
        assert_eq!(actual_digest, *digest, "digest for {case}");
        assert_eq!(
            rng.randint0(1_000_000),
            next_rng.parse::<i32>().unwrap(),
            "RNG for {case}"
        );
        if case == "stock" {
            assert_eq!(stock.get("bytes"), Some(&number(actual.len() as i64)));
            assert_eq!(
                stock.get("sha256").and_then(JsonValue::as_str),
                Some(actual_digest.as_str())
            );
        }
    }
    assert_eq!(rows.next(), None);
}

#[test]
fn artifact_catalogue_reports_open_failure_before_preparing_items() {
    let user = TempDir::new("artifact-spoiler-open-error");
    let (paths, mut data, state, mut rng) = catalogue_fixture(&user);
    let before = rng.clone();
    let mut player = fixture_player(&data, "Warrior");
    let mut messages = Messages::default();
    messages_init(&mut messages);
    spoil_artifact(
        &paths,
        &mut data,
        &mut player,
        &mut rng,
        &mut messages,
        &mut EventBus::default(),
        &state,
        &mut StdHost,
        c"Angband 4.2.6",
        Some(c"missing/artifacts.txt"),
    );
    assert_eq!(message_str(&messages, 0), c"Cannot create spoiler file.");
    assert!(!user.path().join("missing/artifacts.txt").exists());
    assert_eq!(rng, before);
}
