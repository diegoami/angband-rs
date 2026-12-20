mod common;

use angband::base::file::StdHost;
use angband::base::util::{Log, TextHooks};
use angband::data::chest_trap::{cleanup_chest_trap, load_chest_trap, ChestTrapTable};
use angband::data::datafile::FileParserContext;
use angband::data::grafmode::{
    close_graphics_modes, get_graphics_mode, init_graphics_modes, is_dh_tile, GraphicsModes,
};
use angband::data::quest::load_quest;
use angband::data::store::StoreLookups;
use angband::gen::generate::{cleanup_template_parser, run_template_parser};
use angband::mon::types::{MonsterRace, Summon};
use angband::obj::types::{ObjectBase, ObjectKind};
use angband::player::types::{ClassBook, ClassMagic, PlayerClass, Quest};
use angband::rules::effects::EffectLookupContext;
use angband::rules::store::store_init;
use angband::types::cave::Feature;
use angband::types::misc::{
    AngbandConstants, CaveProfile, ObjectKindId, RoomProfile, RoomTemplate, Vault,
};
use angband::types::state::{EventBus, Messages};
use angband::types::store::Store;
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
    let mut data =
        run_template_parser(&mut constants, &mut EventBus::default(), &mut context).unwrap();
    let profiles = &data.profiles;
    let templates = &data.rooms;
    let vaults = &data.vaults;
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
    cleanup_template_parser(&mut data);
    assert!(data.profiles.is_empty() && data.rooms.is_none() && data.vaults.is_none());
}

// engine/frontend/dump_data.c:dump_chest_traps:1432-1451.
fn chest_trap_fields(table: &ChestTrapTable, i: usize) -> JsonValue {
    let trap = &table.records[i];
    let effects: Vec<_> =
        std::iter::successors(trap.effect, |id| table.effects.effect(*id).unwrap().next)
            .enumerate()
            .map(|(index, id)| {
                let effect = table.effects.effect(id).unwrap();
                let dice = effect.dice.map_or(JsonValue::Null, |id| {
                    let dice = table.effects.dice(id).unwrap();
                    assert!(dice.expressions.is_none());
                    object([
                        ("b", integer(dice.b)),
                        ("x", integer(dice.x)),
                        ("y", integer(dice.y)),
                        ("m", integer(dice.m)),
                        ("ex_b", JsonValue::Bool(dice.ex_b)),
                        ("ex_x", JsonValue::Bool(dice.ex_x)),
                        ("ex_y", JsonValue::Bool(dice.ex_y)),
                        ("ex_m", JsonValue::Bool(dice.ex_m)),
                        ("expressions", JsonValue::Null),
                    ])
                });
                object([
                    (
                        "next",
                        effect.next.map_or(JsonValue::Null, |_| integer(index + 1)),
                    ),
                    ("index", integer(effect.index)),
                    ("dice", dice),
                    ("y", integer(effect.y)),
                    ("x", integer(effect.x)),
                    ("subtype", integer(effect.subtype)),
                    ("radius", integer(effect.radius)),
                    ("other", integer(effect.other)),
                    ("msg", text(effect.msg.as_deref())),
                ])
            })
            .collect();
    let next = trap.next.map_or(JsonValue::Null, |id| {
        object([
            ("table", text(Some(c"chest_traps"))),
            ("index", integer(id.0)),
        ])
    });
    object([
        ("next", next),
        ("name", text(trap.name.as_deref())),
        ("code", text(trap.code.as_deref())),
        ("level", integer(trap.level)),
        ("pval", integer(trap.pval)),
        ("destroy", JsonValue::Bool(trap.destroy)),
        ("magic", JsonValue::Bool(trap.magic)),
        ("msg", text(trap.msg.as_deref())),
        ("msg_death", text(trap.msg_death.as_deref())),
        (
            "effect",
            if effects.is_empty() {
                JsonValue::Null
            } else {
                JsonValue::Array(effects)
            },
        ),
    ])
}

#[test]
fn chest_traps_match_the_pinned_initialization_dump() {
    let root = repository_root();
    let user = TempDir::new("chest-traps-user");
    let user_dir = CString::new(user.path().as_os_str().as_encoded_bytes()).unwrap();
    let gamedata = root.join("engine/angband/lib/gamedata");
    let gamedata_dir = CString::new(gamedata.as_os_str().as_encoded_bytes()).unwrap();
    let mut expected =
        JsonLinesReader::open(&root.join("parity/reference/data/data-after-init.jsonl")).unwrap();
    let mut summons = Vec::new();
    let mut chest_traps = Vec::new();
    while let Some(row) = expected.next_value().unwrap() {
        if row.get("record").and_then(JsonValue::as_str) != Some("entry") {
            continue;
        }
        match row.get("table").and_then(JsonValue::as_str) {
            Some("summons") => {
                assert_eq!(row.get("index"), Some(&integer(summons.len())));
                let fields = row.get("fields").unwrap();
                summons.push(Summon {
                    name: fields
                        .get("name")
                        .and_then(JsonValue::as_str)
                        .map(|name| CString::new(name).unwrap()),
                    ..Summon::default()
                });
            }
            Some("chest_traps") => chest_traps.push(row),
            _ => {}
        }
    }
    let mut log = CheckLog::default();
    let mut context = FileParserContext {
        user_dir: &user_dir,
        gamedata_dir: &gamedata_dir,
        text: &TextHooks::default(),
        host: &mut StdHost,
        log: &mut log,
        error_limit: 20,
    };
    let mut table = load_chest_trap(
        EffectLookupContext {
            shapes: &[],
            summons: &summons,
            messages: &mut Messages::default(),
            event_bus: &mut EventBus::default(),
        },
        &mut context,
    )
    .unwrap();
    assert!(log.0.is_empty());
    for (seen, row) in chest_traps.iter().enumerate() {
        assert_eq!(row.get("index"), Some(&integer(seen)));
        let fields = row.get("fields").unwrap();
        let actual = chest_trap_fields(&table, seen);
        assert_eq!(
            actual.as_object().unwrap().len(),
            fields.as_object().unwrap().len()
        );
        for (field, value) in actual.as_object().unwrap() {
            assert_eq!(fields.get(field), Some(value), "chest trap {seen} {field}");
        }
    }
    assert_eq!(chest_traps.len(), table.records.len());
    assert_eq!(chest_traps.len(), 7);
    cleanup_chest_trap(&mut table);
    assert!(table.records.is_empty());
}

#[derive(Default)]
struct ShopAndQuestInputs {
    constants: AngbandConstants,
    features: Vec<Feature>,
    object_bases: Vec<ObjectBase>,
    object_kinds: Vec<ObjectKind>,
    classes: Vec<PlayerClass>,
    races: Vec<MonsterRace>,
}

fn capture_number(fields: &JsonValue, key: &str) -> i32 {
    let JsonValue::Number(number) = fields.get(key).unwrap() else {
        panic!("expected number for {key}")
    };
    number.parse().unwrap()
}

fn capture_text(fields: &JsonValue, key: &str) -> Option<CString> {
    fields
        .get(key)
        .unwrap()
        .as_str()
        .map(|text| CString::new(text).unwrap())
}

// Construct only the input fields these two readers consult. The integrated
// GameData check exercises their actual upstream loaders in T3.11.
fn read_shop_and_quest_inputs(reader: &mut JsonLinesReader) -> ShopAndQuestInputs {
    let mut inputs = ShopAndQuestInputs::default();
    while let Some(row) = reader.next_value().unwrap() {
        if row.get("record").and_then(JsonValue::as_str) != Some("entry") {
            continue;
        }
        let fields = row.get("fields").unwrap();
        match row.get("table").and_then(JsonValue::as_str) {
            Some("z_info") => {
                inputs.constants.store_max = capture_number(fields, "store_max") as u16;
                inputs.constants.store_inven_max = capture_number(fields, "store_inven_max") as u16;
            }
            Some("features") => {
                let flags: Vec<u8> = fields
                    .get("flags")
                    .unwrap()
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|flag| {
                        let JsonValue::Number(number) = flag else {
                            panic!("expected feature flag byte")
                        };
                        number.parse().unwrap()
                    })
                    .collect();
                inputs.features.push(Feature {
                    name: None,
                    desc: None,
                    fidx: capture_number(fields, "fidx"),
                    mimic: None,
                    priority: 0,
                    shopnum: capture_number(fields, "shopnum") as u8,
                    dig: 0,
                    flags: flags.try_into().unwrap(),
                    d_attr: 0,
                    d_char: 0,
                    walk_msg: None,
                    run_msg: None,
                    hurt_msg: None,
                    die_msg: None,
                    confused_msg: None,
                    look_prefix: None,
                    look_in_preposition: None,
                    resist_flag: 0,
                });
            }
            Some("object_bases") => inputs.object_bases.push(ObjectBase {
                tval: capture_number(fields, "tval"),
                num_svals: capture_number(fields, "num_svals"),
                ..ObjectBase::default()
            }),
            Some("objects") => inputs.object_kinds.push(ObjectKind {
                name: capture_text(fields, "name"),
                kidx: capture_number(fields, "kidx") as u32,
                tval: capture_number(fields, "tval"),
                sval: capture_number(fields, "sval"),
                ..ObjectKind::default()
            }),
            Some("player_classes") => {
                let magic = fields.get("magic").unwrap();
                let books = magic
                    .get("books")
                    .unwrap()
                    .as_array()
                    .unwrap_or_default()
                    .iter()
                    .map(|book| ClassBook {
                        tval: capture_number(book, "tval"),
                        sval: capture_number(book, "sval"),
                        dungeon: book.get("dungeon") == Some(&JsonValue::Bool(true)),
                        ..ClassBook::default()
                    })
                    .collect();
                inputs.classes.push(PlayerClass {
                    magic: ClassMagic {
                        num_books: capture_number(magic, "num_books"),
                        books,
                        ..ClassMagic::default()
                    },
                    ..PlayerClass::default()
                });
            }
            Some("monsters") => inputs.races.push(MonsterRace {
                name: capture_text(fields, "name"),
                ridx: capture_number(fields, "ridx") as u32,
                ..MonsterRace::default()
            }),
            _ => (),
        }
    }
    inputs
}

fn stock_array(stock: &[ObjectKindId]) -> JsonValue {
    if stock.is_empty() {
        JsonValue::Null
    } else {
        JsonValue::Array(
            stock
                .iter()
                .map(|kind| {
                    object([
                        ("table", text(Some(c"object_kind"))),
                        ("index", integer(kind.0)),
                    ])
                })
                .collect(),
        )
    }
}

// engine/frontend/dump_data.c:dump_stores:2790-2835.
fn store_fields(store: &Store) -> JsonValue {
    let owners: Vec<_> =
        std::iter::successors(store.owners.as_deref(), |owner| owner.next.as_deref())
            .enumerate()
            .map(|(index, owner)| {
                object([
                    ("oidx", integer(owner.oidx)),
                    (
                        "next",
                        owner
                            .next
                            .as_ref()
                            .map_or(JsonValue::Null, |_| integer(index + 1)),
                    ),
                    ("name", text(owner.name.as_deref())),
                    ("max_cost", integer(owner.max_cost)),
                ])
            })
            .collect();
    let buys: Vec<_> = std::iter::successors(store.buy.as_deref(), |buy| buy.next.as_deref())
        .enumerate()
        .map(|(index, buy)| {
            object([
                (
                    "next",
                    buy.next
                        .as_ref()
                        .map_or(JsonValue::Null, |_| integer(index + 1)),
                ),
                ("tval", integer(buy.tval)),
                ("flag", integer(buy.flag)),
            ])
        })
        .collect();
    assert!(store.owner.is_none() && store.stock.is_none() && store.stock_k.is_none());
    object([
        (
            "owners",
            if owners.is_empty() {
                JsonValue::Null
            } else {
                JsonValue::Array(owners)
            },
        ),
        ("owner", JsonValue::Null),
        ("feat", integer(store.feat)),
        ("stock_num", integer(store.stock_num)),
        ("stock_size", integer(store.stock_size)),
        ("stock", JsonValue::Null),
        ("stock_k", JsonValue::Null),
        ("always_size", integer(store.always_size)),
        ("always_num", integer(store.always_num)),
        ("always_table", stock_array(&store.always_table)),
        ("normal_size", integer(store.normal_size)),
        ("normal_num", integer(store.normal_num)),
        ("normal_table", stock_array(&store.normal_table)),
        (
            "buy",
            if buys.is_empty() {
                JsonValue::Null
            } else {
                JsonValue::Array(buys)
            },
        ),
        ("turnover", integer(store.turnover)),
        ("normal_stock_min", integer(store.normal_stock_min)),
        ("normal_stock_max", integer(store.normal_stock_max)),
    ])
}

fn quest_fields(quest: &Quest) -> JsonValue {
    object([
        (
            "next",
            quest.next.map_or(JsonValue::Null, |id| {
                object([("table", text(Some(c"quests"))), ("index", integer(id.0))])
            }),
        ),
        ("index", integer(quest.index)),
        ("name", text(quest.name.as_deref())),
        ("level", integer(quest.level)),
        (
            "race",
            quest.race.map_or(JsonValue::Null, |id| {
                object([("table", text(Some(c"monsters"))), ("index", integer(id.0))])
            }),
        ),
        ("cur_num", integer(quest.cur_num)),
        ("max_num", integer(quest.max_num)),
    ])
}

#[test]
fn shops_and_quests_match_the_pinned_dump_using_captured_lookup_records() {
    let root = repository_root();
    let user = TempDir::new("shops-and-quests-user");
    let user_dir = CString::new(user.path().as_os_str().as_encoded_bytes()).unwrap();
    let gamedata = root.join("engine/angband/lib/gamedata");
    let gamedata_dir = CString::new(gamedata.as_os_str().as_encoded_bytes()).unwrap();
    let mut log = CheckLog::default();
    let mut context = FileParserContext {
        user_dir: &user_dir,
        gamedata_dir: &gamedata_dir,
        text: &TextHooks::default(),
        host: &mut StdHost,
        log: &mut log,
        error_limit: 20,
    };
    let dump = root.join("parity/reference/data/data-after-store-init.jsonl");
    let mut inputs = read_shop_and_quest_inputs(&mut JsonLinesReader::open(&dump).unwrap());
    let mut messages = Messages::default();
    let mut events = EventBus::default();
    let stores = store_init(
        &inputs.constants,
        StoreLookups {
            features: &inputs.features,
            bases: &inputs.object_bases,
            kinds: &inputs.object_kinds,
            classes: &inputs.classes,
            messages: &mut messages,
            event_bus: &mut events,
        },
        &mut context,
    )
    .unwrap();
    let quests = load_quest(&inputs.races, &mut inputs.constants, &mut context).unwrap();
    assert!(log.0.is_empty());
    let (mut store_count, mut quest_count) = (0, 0);
    let mut reader = JsonLinesReader::open(&dump).unwrap();
    while let Some(row) = reader.next_value().unwrap() {
        if row.get("record").and_then(JsonValue::as_str) != Some("entry") {
            continue;
        }
        let (actual, count) = match row.get("table").and_then(JsonValue::as_str) {
            Some("stores") => (store_fields(&stores[store_count]), &mut store_count),
            Some("quests") => (quest_fields(&quests[quest_count]), &mut quest_count),
            _ => continue,
        };
        assert_eq!(row.get("index"), Some(&integer(*count)));
        let fields = row.get("fields").unwrap();
        let actual = actual.as_object().unwrap();
        assert_eq!(actual.len(), fields.as_object().unwrap().len());
        for (field, value) in actual {
            assert_eq!(
                fields.get(field),
                Some(value),
                "table {:?}, index {count}, field {field}",
                row.get("table")
            );
        }
        *count += 1;
    }
    assert_eq!((store_count, quest_count), (stores.len(), quests.len()));
    assert_eq!((store_count, quest_count), (8, 2));
}

#[test]
fn graphics_modes_match_the_pinned_dump() {
    let root = repository_root();
    let tile_path = root.join("engine/angband/lib/tiles");
    let tiles = CString::new(tile_path.as_os_str().as_encoded_bytes()).unwrap();
    let user = TempDir::new("graphics-modes-user");
    let user_dir = CString::new(user.path().as_os_str().as_encoded_bytes()).unwrap();
    let mut log = CheckLog::default();
    let mut context = FileParserContext {
        user_dir: &user_dir,
        gamedata_dir: c".",
        text: &TextHooks::default(),
        host: &mut StdHost,
        log: &mut log,
        error_limit: 20,
    };
    let mut modes = GraphicsModes::default();
    assert!(
        init_graphics_modes(&tiles, &mut context, &mut EventBus::default(), &mut modes).unwrap()
    );
    assert!(log.0.is_empty());
    let mut expected =
        JsonLinesReader::open(&root.join("parity/reference/data/graphics.jsonl")).unwrap();
    for mode in &modes.modes {
        let path = CStr::from_bytes_until_nul(&mode.path.0).unwrap().to_bytes();
        let path = if path.is_empty() {
            String::new()
        } else {
            let suffix = path
                .strip_prefix(tiles.to_bytes())
                .expect("tiles path prefix");
            format!("./lib/tiles{}", std::str::from_utf8(suffix).unwrap())
        };
        let fields = object([
            ("record", text(Some(c"graphics"))),
            ("id", integer(mode.graf_id)),
            ("alphablend", integer(mode.alphablend)),
            ("overdrawRow", integer(mode.overdraw_row)),
            ("overdrawMax", integer(mode.overdraw_max)),
            ("cell_width", integer(mode.cell_width)),
            ("cell_height", integer(mode.cell_height)),
            ("path", JsonValue::String(path)),
            (
                "pref",
                text(Some(CStr::from_bytes_until_nul(&mode.pref.0).unwrap())),
            ),
            (
                "file",
                text(Some(CStr::from_bytes_until_nul(&mode.file.0).unwrap())),
            ),
            (
                "menuname",
                text(Some(CStr::from_bytes_until_nul(&mode.menuname.0).unwrap())),
            ),
        ]);
        assert_eq!(expected.next_value().unwrap(), Some(fields));
    }
    assert!(expected.next_value().unwrap().is_none());
    assert_eq!(modes.modes.len(), 7);
    assert_eq!(
        modes.high_id,
        i32::from(modes.modes.iter().map(|mode| mode.graf_id).max().unwrap())
    );
    assert_eq!(modes.current, Some(modes.modes.len() - 1));
    assert_eq!(get_graphics_mode(&mut modes, 0).unwrap().graf_id, 0);
    for index in 0..modes.modes.len() {
        let first = modes.modes[index].overdraw_row;
        let last = modes.modes[index].overdraw_max;
        modes.current = Some(index);
        for attribute in 0..=u8::MAX {
            let expected =
                attribute & 0x80 != 0 && first != 0 && (first..=last).contains(&(attribute & 0x7f));
            assert_eq!(
                is_dh_tile(&modes, i32::from(attribute), 0),
                i32::from(expected)
            );
        }
    }
    close_graphics_modes(&mut modes);
    assert!(modes.modes.is_empty() && modes.current.is_none());
}
