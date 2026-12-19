mod common;

use angband::base::file::StdHost;
use angband::base::util::{Log, TextHooks};
use angband::data::datafile::FileParserContext;
use angband::data::dungeon_profile::{finish_parse_profile, init_parse_profile, run_parse_profile};
use angband::data::parser::ParserError;
use angband::data::room_template::{finish_parse_room, init_parse_room, run_parse_room};
use angband::data::vault::{finish_parse_vault, init_parse_vault, run_parse_vault};
use angband::types::misc::{AngbandConstants, CaveProfile, RoomProfile, RoomTemplate, Vault};
use angband_parity::json::JsonValue;
use angband_parity::reference::JsonLinesReader;
use common::{repository_root, TempDir};
use std::ffi::{CStr, CString};

#[derive(Default)]
struct CheckLog(Vec<CString>);

impl Log for CheckLog {
    fn plog_aux(&mut self, message: &CStr) -> bool {
        self.0.push(message.to_owned());
        true
    }
}

fn integer(value: impl ToString) -> JsonValue {
    JsonValue::Number(value.to_string())
}
fn text(value: Option<&CStr>) -> JsonValue {
    value.map_or(JsonValue::Null, |v| {
        JsonValue::String(v.to_str().unwrap().to_owned())
    })
}
fn object(fields: impl IntoIterator<Item = (&'static str, JsonValue)>) -> JsonValue {
    JsonValue::Object(
        fields
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value))
            .collect(),
    )
}
fn link(table: &'static str, next: Option<usize>) -> JsonValue {
    next.map_or(JsonValue::Null, |index| {
        object([
            ("table", JsonValue::String(table.to_owned())),
            ("index", integer(index)),
        ])
    })
}
fn flags(values: &[u8]) -> JsonValue {
    JsonValue::Array(values.iter().map(integer).collect())
}
fn cave_names() -> Vec<&'static str> {
    let mut names = Vec::new();
    macro_rules! push {
        ($name:literal,$builder:ident) => {
            names.push($name);
        };
    }
    angband::list_dun_profiles_entries!(push);
    names
}
fn room_names() -> Vec<&'static str> {
    let mut names = Vec::new();
    macro_rules! push {
        ($name:literal,$h:literal,$w:literal,$builder:ident) => {
            names.push($name);
        };
    }
    angband::list_rooms_entries!(push);
    names
}
fn room_profile(r: &RoomProfile, names: &[&str]) -> JsonValue {
    object([
        ("next", link("room_profiles", r.next.map(|next| next.0))),
        ("name", text(r.name.as_deref())),
        (
            "builder",
            r.builder.map_or(JsonValue::Null, |b| {
                JsonValue::String(names[b as usize].to_owned())
            }),
        ),
        ("rating", integer(r.rating)),
        ("height", integer(r.height)),
        ("width", integer(r.width)),
        ("level", integer(r.level)),
        ("pit", JsonValue::Bool(r.pit)),
        ("rarity", integer(r.rarity)),
        ("cutoff", integer(r.cutoff)),
    ])
}
fn cave_profile(r: &CaveProfile, caves: &[&str], rooms: &[&str]) -> JsonValue {
    let tun = &r.tun;
    let stream = &r.str;
    object([
        (
            "next",
            link("cave_profiles", r.next.map(|next| usize::from(next.0))),
        ),
        ("name", text(r.name.as_deref())),
        (
            "builder",
            r.builder.map_or(JsonValue::Null, |b| {
                JsonValue::String(caves[b as usize].to_owned())
            }),
        ),
        ("block_size", integer(r.block_size)),
        ("dun_rooms", integer(r.dun_rooms)),
        ("dun_unusual", integer(r.dun_unusual)),
        ("max_rarity", integer(r.max_rarity)),
        ("n_room_profiles", integer(r.n_room_profiles)),
        (
            "tun",
            object([
                (
                    "name",
                    tun.name.clone().map_or(JsonValue::Null, JsonValue::String),
                ),
                ("rnd", integer(tun.rnd)),
                ("chg", integer(tun.chg)),
                ("con", integer(tun.con)),
                ("pen", integer(tun.pen)),
                ("jct", integer(tun.jct)),
            ]),
        ),
        (
            "str",
            object([
                (
                    "name",
                    stream
                        .name
                        .clone()
                        .map_or(JsonValue::Null, JsonValue::String),
                ),
                ("den", integer(stream.den)),
                ("rng", integer(stream.rng)),
                ("mag", integer(stream.mag)),
                ("mc", integer(stream.mc)),
                ("qua", integer(stream.qua)),
                ("qc", integer(stream.qc)),
            ]),
        ),
        (
            "room_profiles",
            if r.room_profiles.is_empty() {
                JsonValue::Null
            } else {
                JsonValue::Array(
                    r.room_profiles
                        .iter()
                        .map(|row| room_profile(row, rooms))
                        .collect(),
                )
            },
        ),
        ("min_level", integer(r.min_level)),
        ("alloc", integer(r.alloc)),
    ])
}
fn room_template(r: &RoomTemplate, index: usize) -> JsonValue {
    object([
        (
            "next",
            link("room_templates", r.next.as_ref().map(|_| index + 1)),
        ),
        ("name", text(r.name.as_deref())),
        ("text", text(r.text.as_deref())),
        ("flags", flags(&r.flags)),
        ("typ", integer(r.typ)),
        ("rat", integer(r.rat)),
        ("hgt", integer(r.hgt)),
        ("wid", integer(r.wid)),
        ("dor", integer(r.dor)),
        ("tval", integer(r.tval)),
    ])
}
fn vault(r: &Vault, index: usize) -> JsonValue {
    object([
        ("next", link("vaults", r.next.as_ref().map(|_| index + 1))),
        ("name", text(r.name.as_deref())),
        ("text", text(r.text.as_deref())),
        ("typ", text(r.typ.as_deref())),
        ("flags", flags(&r.flags)),
        ("rat", integer(r.rat)),
        ("hgt", integer(r.hgt)),
        ("wid", integer(r.wid)),
        ("min_lev", integer(r.min_lev)),
        ("max_lev", integer(r.max_lev)),
    ])
}
#[test]
fn dungeon_templates_match_the_pinned_initialization_dump() {
    let root = repository_root();
    let user = TempDir::new("dungeon-templates-user");
    let user_dir = CString::new(user.path().as_os_str().as_encoded_bytes()).unwrap();
    let gamedata = root.join("engine/angband/lib/gamedata");
    let gamedata_dir = CString::new(gamedata.as_os_str().as_encoded_bytes()).unwrap();
    let reference = root.join("parity/reference/data/data-after-init.jsonl");
    let mut expected = JsonLinesReader::open(&reference).unwrap();
    let max_depth = loop {
        let row = expected
            .next_value()
            .unwrap()
            .expect("z_info reference entry");
        if row.get("table").and_then(JsonValue::as_str) == Some("z_info")
            && row.get("record").and_then(JsonValue::as_str) == Some("entry")
        {
            let JsonValue::Number(depth) = row.get("fields").unwrap().get("max_depth").unwrap()
            else {
                panic!("expected a numeric maximum depth");
            };
            break depth.parse().unwrap();
        }
    };
    let mut constants = AngbandConstants {
        max_depth,
        ..AngbandConstants::default()
    };
    let mut log = CheckLog::default();
    let mut context = FileParserContext {
        user_dir: &user_dir,
        gamedata_dir: &gamedata_dir,
        text: &TextHooks::default(),
        host: &mut StdHost,
        log: &mut log,
        error_limit: 20,
    };
    let mut profiles = init_parse_profile().unwrap();
    assert_eq!(
        run_parse_profile(&mut profiles, &mut context).unwrap(),
        ParserError::None
    );
    let profiles = finish_parse_profile(profiles, &mut constants).unwrap();
    let mut rooms = init_parse_room().unwrap();
    assert_eq!(
        run_parse_room(&mut rooms, &mut context).unwrap(),
        ParserError::None
    );
    let templates = finish_parse_room(rooms).unwrap();
    let mut vaults = init_parse_vault(&constants).unwrap();
    assert_eq!(
        run_parse_vault(&mut vaults, &mut context).unwrap(),
        ParserError::None
    );
    let vaults = finish_parse_vault(vaults).unwrap();
    assert!(log.0.is_empty());
    let mut template = templates.as_deref();
    let mut current_vault = vaults.as_deref();
    let (mut cave_index, mut room_index, mut vault_index) = (0, 0, 0);
    let cave_names = cave_names();
    let room_names = room_names();
    while let Some(row) = expected.next_value().unwrap() {
        if row.get("record").and_then(JsonValue::as_str) != Some("entry") {
            continue;
        }
        let actual = match row.get("table").and_then(JsonValue::as_str) {
            Some("cave_profiles") => {
                let actual = cave_profile(&profiles[cave_index], &cave_names, &room_names);
                assert_eq!(row.get("index"), Some(&integer(cave_index)));
                cave_index += 1;
                actual
            }
            Some("room_templates") => {
                let r = template.expect("template link");
                let actual = room_template(r, room_index);
                template = r.next.as_deref();
                assert_eq!(row.get("index"), Some(&integer(room_index)));
                room_index += 1;
                actual
            }
            Some("vaults") => {
                let r = current_vault.expect("vault link");
                let actual = vault(r, vault_index);
                current_vault = r.next.as_deref();
                assert_eq!(row.get("index"), Some(&integer(vault_index)));
                vault_index += 1;
                actual
            }
            _ => continue,
        };
        let expected = row.get("fields").unwrap();
        let keys = actual.as_object().unwrap();
        assert_eq!(keys.len(), expected.as_object().unwrap().len());
        for (key, value) in keys {
            assert_eq!(
                Some(value),
                expected.get(key),
                "table {:?}, index {:?}, field {key}",
                row.get("table"),
                row.get("index")
            );
        }
    }
    assert_eq!(cave_index, profiles.len());
    assert_eq!(cave_index, usize::from(constants.profile_max));
    assert!(template.is_none());
    assert!(current_vault.is_none());
    assert_eq!((cave_index, room_index, vault_index), (9, 415, 161));
}
