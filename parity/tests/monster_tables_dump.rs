mod common;

#[path = "common/effect_dump.rs"]
mod effect_dump;

use angband::base::color::Colors;
use angband::base::file::StdHost;
use angband::base::util::{Log, TextHooks};
use angband::data::blow_effects::load_blow_effects;
use angband::data::blow_methods::{load_blow_methods, BlowMethodTable};
use angband::data::datafile::{run_parser_with_contextual_finish, FileParserContext};
use angband::data::init::init_game_constants;
use angband::data::lore::{load_lore, LoreTable};
use angband::data::monster::{load_monsters, MonsterLookups, MonsterTable};
use angband::data::monster_base::{finish_parse_mon_base, init_parse_mon_base, run_parse_mon_base};
use angband::data::monster_spell::{load_monster_spells, MonsterSpellTable};
use angband::data::pain::{finish_parse_pain, init_parse_pain, run_parse_pain};
use angband::data::pit::load_pits;
use angband::data::shape::load_shape;
use angband::data::summon::{load_summons, SummonTable};
use angband::game::message::messages_init;
use angband::mon::types::{
    BlowEffect, MonsterBase, MonsterBlow, MonsterDrop, MonsterDropId, MonsterFriends,
    MonsterFriendsBase, MonsterFriendsBaseId, MonsterFriendsId, MonsterMimic, MonsterMimicId,
};
use angband::obj::types::ObjectKind;
use angband::rules::effects::EffectLookupContext;
use angband::types::misc::{MonsterBaseId, PitProfile, RandomValue};
use angband::types::state::{EventBus, Messages};
use angband_parity::json::JsonValue;
use angband_parity::reference::JsonLinesReader;
use common::{repository_root, TempDir};
use effect_dump::check_effects;
use std::collections::BTreeMap;
use std::ffi::{CStr, CString};

#[derive(Default)]
struct TestLog(Vec<CString>);

impl Log for TestLog {
    fn plog_aux(&mut self, message: &CStr) -> bool {
        self.0.push(message.to_owned());
        true
    }
}

fn integer(value: impl ToString) -> JsonValue {
    JsonValue::Number(value.to_string())
}

fn number(value: &JsonValue) -> i32 {
    let JsonValue::Number(value) = value else {
        panic!("expected numeric dump field, got {value:?}");
    };
    value.parse().unwrap()
}

fn text(value: Option<&CStr>) -> JsonValue {
    value.map_or(JsonValue::Null, |value| {
        JsonValue::String(value.to_str().expect("UTF-8 in pinned input").to_owned())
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

fn link(table: &'static str, index: Option<impl ToString>) -> JsonValue {
    index.map_or(JsonValue::Null, |index| {
        object([
            ("table", JsonValue::String(table.to_owned())),
            ("index", integer(index)),
        ])
    })
}

fn base_link(bases: &[MonsterBase], id: Option<MonsterBaseId>) -> JsonValue {
    id.map_or(JsonValue::Null, |id| {
        object([
            ("table", JsonValue::String("monster_bases".to_owned())),
            ("index", integer(id.0)),
            ("name", text(bases[id.0 as usize].name.as_deref())),
        ])
    })
}

fn bits(flags: &[u8]) -> JsonValue {
    JsonValue::Array(flags.iter().copied().map(integer).collect())
}

fn random(value: RandomValue) -> JsonValue {
    object([
        ("base", integer(value.base)),
        ("dice", integer(value.dice)),
        ("sides", integer(value.sides)),
        ("m_bonus", integer(value.m_bonus)),
    ])
}

fn linked<I: Copy>(
    mut head: Option<I>,
    max: usize,
    mut value: impl FnMut(I, usize) -> (Option<I>, JsonValue),
) -> JsonValue {
    if head.is_none() {
        return JsonValue::Null;
    }
    let mut values = Vec::new();
    while let Some(id) = head {
        assert!(values.len() < max, "cyclic link in loaded data");
        let (next, row) = value(id, values.len());
        values.push(row);
        head = next;
    }
    JsonValue::Array(values)
}

fn check_blow_methods(rows: &[JsonValue], data: &BlowMethodTable) {
    assert_eq!(rows.len(), data.records.len());
    for (row, method) in rows.iter().zip(&data.records) {
        let messages = linked(method.messages, data.messages.len(), |id, index| {
            let message = &data.messages[id.0];
            (
                message.next,
                object([
                    ("act_msg", text(message.act_msg.as_deref())),
                    (
                        "next",
                        message.next.map_or(JsonValue::Null, |_| integer(index + 1)),
                    ),
                ]),
            )
        });
        let actual = object([
            ("name", text(method.name.as_deref())),
            ("cut", JsonValue::Bool(method.cut)),
            ("stun", JsonValue::Bool(method.stun)),
            ("miss", JsonValue::Bool(method.miss)),
            ("phys", JsonValue::Bool(method.phys)),
            ("msgt", integer(method.msgt)),
            ("messages", messages),
            ("num_messages", integer(method.num_messages)),
            ("desc", text(method.desc.as_deref())),
            ("next", link("blow_methods", method.next.map(|next| next.0))),
        ]);
        assert_eq!(row, &actual, "blow method {:?}", method.name);
    }
}

fn check_blow_effects(rows: &[JsonValue], data: &[BlowEffect]) {
    assert_eq!(rows.len(), data.len());
    for (row, effect) in rows.iter().zip(data) {
        let actual = object([
            ("name", text(effect.name.as_deref())),
            ("power", integer(effect.power)),
            ("eval", integer(effect.eval)),
            ("desc", text(effect.desc.as_deref())),
            ("lore_attr", integer(effect.lore_attr)),
            ("lore_attr_resist", integer(effect.lore_attr_resist)),
            ("lore_attr_immune", integer(effect.lore_attr_immune)),
            ("effect_type", text(effect.effect_type.as_deref())),
            ("resist", integer(effect.resist)),
            ("lash_type", integer(effect.lash_type)),
            ("next", link("blow_effects", effect.next.map(|next| next.0))),
        ]);
        assert_eq!(row, &actual, "blow effect {:?}", effect.name);
    }
}

fn check_summons(rows: &[JsonValue], data: &SummonTable, bases: &[MonsterBase]) {
    // The C dump enumerates initialized descriptors and stops at the sentinel.
    assert_eq!(rows.len() + 1, data.records.len());
    assert!(data.records.last().unwrap().desc.is_none());
    for (row, summon) in rows.iter().zip(&data.records) {
        let filters = linked(summon.bases, data.bases.len(), |id, index| {
            let filter = &data.bases[id.0];
            (
                filter.next,
                object([
                    ("base", base_link(bases, filter.base)),
                    (
                        "next",
                        link("monster_base_list", filter.next.map(|_| index + 1)),
                    ),
                ]),
            )
        });
        let actual = object([
            ("next", link("summons", summon.next.map(|next| next.0))),
            ("name", text(summon.name.as_deref())),
            ("message_type", integer(summon.message_type)),
            ("unique_allowed", JsonValue::Bool(summon.unique_allowed)),
            ("bases", filters),
            ("race_flag", integer(summon.race_flag)),
            ("fallback_name", text(summon.fallback_name.as_deref())),
            ("fallback", integer(summon.fallback)),
            ("desc", text(summon.desc.as_deref())),
        ]);
        assert_eq!(row, &actual, "summon {:?}", summon.name);
    }
}

fn check_spells(rows: &[JsonValue], data: &MonsterSpellTable) {
    assert_eq!(rows.len(), data.records.len());
    let mut id = data.head;
    for (index, row) in rows.iter().enumerate() {
        let spell = &data.records[id.unwrap().0];
        let levels = linked(spell.level, data.levels.len(), |id, index| {
            let level = &data.levels[id.0];
            (
                level.next,
                object([
                    (
                        "next",
                        level.next.map_or(JsonValue::Null, |_| integer(index + 1)),
                    ),
                    ("power", integer(level.power)),
                    ("lore_desc", text(level.lore_desc.as_deref())),
                    ("lore_attr", integer(level.lore_attr)),
                    ("lore_attr_resist", integer(level.lore_attr_resist)),
                    ("lore_attr_immune", integer(level.lore_attr_immune)),
                    ("message", text(level.message.as_deref())),
                    ("blind_message", text(level.blind_message.as_deref())),
                    ("miss_message", text(level.miss_message.as_deref())),
                    ("save_message", text(level.save_message.as_deref())),
                ]),
            )
        });
        for (field, value) in [
            (
                "next",
                link("monster_spells", spell.next.map(|_| index + 1)),
            ),
            ("index", integer(spell.index)),
            ("msgt", integer(spell.msgt)),
            ("hit", integer(spell.hit)),
            ("level", levels),
        ] {
            assert_eq!(row.get(field), Some(&value), "spell {index} {field}");
        }
        check_effects(&data.effects, spell.effect, row.get("effect").unwrap());
        id = spell.next;
    }
    assert!(id.is_none());
}

fn blows(records: &[MonsterBlow]) -> JsonValue {
    if records.is_empty() {
        return JsonValue::Null;
    }
    JsonValue::Array(
        records
            .iter()
            .map(|blow| {
                object([
                    ("next", link("monster_blows", blow.next.map(|next| next.0))),
                    ("method", link("blow_methods", blow.method.map(|id| id.0))),
                    ("effect", link("blow_effects", blow.effect.map(|id| id.0))),
                    ("dice", random(blow.dice)),
                    ("times_seen", integer(blow.times_seen)),
                ])
            })
            .collect(),
    )
}

fn drops(records: &[MonsterDrop], head: Option<MonsterDropId>) -> JsonValue {
    linked(head, records.len(), |id, index| {
        let drop = &records[id.0];
        (
            drop.next,
            object([
                ("next", link("monster_drops", drop.next.map(|_| index + 1))),
                ("kind", link("objects", drop.kind.map(|id| id.0))),
                ("tval", integer(drop.tval)),
                ("percent_chance", integer(drop.percent_chance)),
                ("min", integer(drop.min)),
                ("max", integer(drop.max)),
            ]),
        )
    })
}

fn friends(records: &[MonsterFriends], head: Option<MonsterFriendsId>) -> JsonValue {
    linked(head, records.len(), |id, index| {
        let friend = &records[id.0];
        assert!(
            friend.name.is_none(),
            "friend name must be dropped after lookup"
        );
        (
            friend.next,
            object([
                (
                    "next",
                    link("monster_friends", friend.next.map(|_| index + 1)),
                ),
                // The C dump emits this marker for the freed parse-time name.
                (
                    "name",
                    object([("status", text(Some(c"freed-parser-string")))]),
                ),
                ("race", link("monsters", friend.race.map(|id| id.0))),
                ("role", integer(friend.role as i32)),
                ("percent_chance", integer(friend.percent_chance)),
                ("number_dice", integer(friend.number_dice)),
                ("number_side", integer(friend.number_side)),
            ]),
        )
    })
}

fn friends_bases(
    records: &[MonsterFriendsBase],
    head: Option<MonsterFriendsBaseId>,
    bases: &[MonsterBase],
) -> JsonValue {
    linked(head, records.len(), |id, index| {
        let friend = &records[id.0];
        (
            friend.next,
            object([
                (
                    "next",
                    link("monster_friends_bases", friend.next.map(|_| index + 1)),
                ),
                ("base", base_link(bases, friend.base)),
                ("role", integer(friend.role as i32)),
                ("percent_chance", integer(friend.percent_chance)),
                ("number_dice", integer(friend.number_dice)),
                ("number_side", integer(friend.number_side)),
            ]),
        )
    })
}

fn mimics(records: &[MonsterMimic], head: Option<MonsterMimicId>) -> JsonValue {
    linked(head, records.len(), |id, index| {
        let mimic = &records[id.0];
        (
            mimic.next,
            object([
                (
                    "next",
                    link("monster_mimics", mimic.next.map(|_| index + 1)),
                ),
                ("kind", link("objects", mimic.kind.map(|id| id.0))),
            ]),
        )
    })
}

fn check_races(rows: &[JsonValue], data: &MonsterTable, bases: &[MonsterBase]) {
    assert_eq!(rows.len(), data.records.len());
    for (index, (row, race)) in rows.iter().zip(&data.records).enumerate() {
        let messages = linked(race.spell_msgs, data.spell_messages.len(), |id, index| {
            let message = &data.spell_messages[id.0];
            (
                message.next,
                object([
                    (
                        "next",
                        message.next.map_or(JsonValue::Null, |_| integer(index + 1)),
                    ),
                    ("message", text(message.message.as_deref())),
                    ("msg_type", integer(message.msg_type as i32)),
                    ("index", integer(message.index)),
                ]),
            )
        });
        let shapes = linked(race.shapes, data.shapes.len(), |id, index| {
            let shape = &data.shapes[id.0];
            (
                shape.next,
                object([
                    (
                        "next",
                        link("monster_shapes", shape.next.map(|_| index + 1)),
                    ),
                    ("name", text(shape.name.as_deref())),
                    ("race", link("monsters", shape.race.map(|id| id.0))),
                    ("base", base_link(bases, shape.base)),
                ]),
            )
        });
        let actual = object([
            ("next", link("monsters", race.next.map(|id| id.0))),
            ("ridx", integer(race.ridx)),
            ("name", text(race.name.as_deref())),
            ("text", text(race.text.as_deref())),
            ("plural", text(race.plural.as_deref())),
            ("base", base_link(bases, race.base)),
            ("avg_hp", integer(race.avg_hp)),
            ("ac", integer(race.ac)),
            ("sleep", integer(race.sleep)),
            ("hearing", integer(race.hearing)),
            ("smell", integer(race.smell)),
            ("speed", integer(race.speed)),
            ("light", integer(race.light)),
            ("mexp", integer(race.mexp)),
            ("freq_innate", integer(race.freq_innate)),
            ("freq_spell", integer(race.freq_spell)),
            ("spell_power", integer(race.spell_power)),
            ("flags", bits(&race.flags)),
            ("spell_flags", bits(&race.spell_flags)),
            ("blow", blows(&race.blow)),
            ("level", integer(race.level)),
            ("rarity", integer(race.rarity)),
            ("d_attr", integer(race.d_attr)),
            ("d_char", integer(race.d_char as u32)),
            ("max_num", integer(race.max_num)),
            ("cur_num", integer(race.cur_num)),
            ("spell_msgs", messages),
            ("drops", drops(&data.drops, race.drops)),
            ("friends", friends(&data.friends, race.friends)),
            (
                "friends_base",
                friends_bases(&data.friends_bases, race.friends_base, bases),
            ),
            ("mimic_kinds", mimics(&data.mimics, race.mimic_kinds)),
            ("shapes", shapes),
            ("num_shapes", integer(race.num_shapes)),
        ]);
        assert_eq!(row, &actual, "monster {index} {:?}", race.name);
    }
}

fn optional_list(values: impl Iterator<Item = JsonValue>) -> JsonValue {
    let values: Vec<_> = values.collect();
    if values.is_empty() {
        JsonValue::Null
    } else {
        JsonValue::Array(values)
    }
}

fn check_pits(rows: &[JsonValue], data: &[PitProfile], bases: &[MonsterBase]) {
    assert_eq!(rows.len(), data.len());
    for (row, pit) in rows.iter().zip(data) {
        let allowed = optional_list(
            std::iter::successors(pit.bases.as_deref(), |node| node.next.as_deref())
                .enumerate()
                .map(|(index, node)| {
                    object([
                        (
                            "next",
                            link(
                                "pit_monster_profiles",
                                node.next.as_ref().map(|_| index + 1),
                            ),
                        ),
                        ("base", base_link(bases, node.base)),
                    ])
                }),
        );
        let colors = optional_list(
            std::iter::successors(pit.colors.as_deref(), |node| node.next.as_deref())
                .enumerate()
                .map(|(index, node)| {
                    object([
                        (
                            "next",
                            node.next
                                .as_ref()
                                .map_or(JsonValue::Null, |_| integer(index + 1)),
                        ),
                        ("color", integer(node.color)),
                    ])
                }),
        );
        let forbidden = optional_list(
            std::iter::successors(pit.forbidden_monsters.as_deref(), |node| {
                node.next.as_deref()
            })
            .enumerate()
            .map(|(index, node)| {
                object([
                    (
                        "next",
                        link(
                            "pit_forbidden_monsters",
                            node.next.as_ref().map(|_| index + 1),
                        ),
                    ),
                    ("race", link("monsters", node.race.map(|id| id.0))),
                ])
            }),
        );
        let actual = object([
            ("next", link("pits", pit.next.map(|id| id.0))),
            ("pit_idx", integer(pit.pit_idx)),
            ("name", text(pit.name.as_deref())),
            ("room_type", integer(pit.room_type)),
            ("ave", integer(pit.ave)),
            ("rarity", integer(pit.rarity)),
            ("obj_rarity", integer(pit.obj_rarity)),
            ("flags", bits(&pit.flags)),
            ("forbidden_flags", bits(&pit.forbidden_flags)),
            ("freq_innate", integer(pit.freq_innate)),
            ("spell_flags", bits(&pit.spell_flags)),
            ("forbidden_spell_flags", bits(&pit.forbidden_spell_flags)),
            ("bases", allowed),
            ("colors", colors),
            ("forbidden_monsters", forbidden),
        ]);
        assert_eq!(row, &actual, "pit {:?}", pit.name);
    }
}

fn check_lore(rows: &[JsonValue], data: &LoreTable, bases: &[MonsterBase]) {
    assert_eq!(rows.len(), data.records.len());
    for (index, (row, lore)) in rows.iter().zip(&data.records).enumerate() {
        let actual = object([
            ("ridx", integer(lore.ridx)),
            ("sights", integer(lore.sights)),
            ("deaths", integer(lore.deaths)),
            ("pkills", integer(lore.pkills)),
            ("thefts", integer(lore.thefts)),
            ("tkills", integer(lore.tkills)),
            ("wake", integer(lore.wake)),
            ("ignore", integer(lore.ignore)),
            ("drop_gold", integer(lore.drop_gold)),
            ("drop_item", integer(lore.drop_item)),
            ("cast_innate", integer(lore.cast_innate)),
            ("cast_spell", integer(lore.cast_spell)),
            ("blows", blows(&lore.blows)),
            ("flags", bits(&lore.flags)),
            ("spell_flags", bits(&lore.spell_flags)),
            ("drops", drops(&data.drops, lore.drops)),
            ("friends", friends(&data.friends, lore.friends)),
            (
                "friends_base",
                friends_bases(&data.friends_bases, lore.friends_base, bases),
            ),
            ("mimic_kinds", mimics(&data.mimics, lore.mimic_kinds)),
            ("all_known", JsonValue::Bool(lore.all_known)),
            (
                "blow_known",
                JsonValue::Array(
                    lore.blow_known
                        .iter()
                        .copied()
                        .map(JsonValue::Bool)
                        .collect(),
                ),
            ),
            ("armour_known", JsonValue::Bool(lore.armour_known)),
            ("drop_known", JsonValue::Bool(lore.drop_known)),
            ("sleep_known", JsonValue::Bool(lore.sleep_known)),
            ("spell_freq_known", JsonValue::Bool(lore.spell_freq_known)),
            ("innate_freq_known", JsonValue::Bool(lore.innate_freq_known)),
        ]);
        assert_eq!(row, &actual, "lore record {index}");
    }
}

#[test]
fn monster_tables_match_the_pinned_after_store_dump() {
    let root = repository_root();
    let user = TempDir::new("monster-tables-user");
    let user_dir = CString::new(user.path().as_os_str().as_encoded_bytes()).unwrap();
    let gamedata = root.join("engine/angband/lib/gamedata");
    let gamedata_dir = CString::new(gamedata.as_os_str().as_encoded_bytes()).unwrap();
    let mut log = TestLog::default();
    let mut context = FileParserContext {
        user_dir: &user_dir,
        gamedata_dir: &gamedata_dir,
        text: &TextHooks::default(),
        host: &mut StdHost,
        log: &mut log,
        error_limit: 20,
    };

    let mut reference =
        JsonLinesReader::open(&root.join("parity/reference/data/data-after-store-init.jsonl"))
            .unwrap();
    let mut rows: BTreeMap<String, Vec<JsonValue>> = BTreeMap::new();
    let mut kinds = Vec::new();
    while let Some(row) = reference.next_value().unwrap() {
        if row.get("record").and_then(JsonValue::as_str) != Some("entry") {
            continue;
        }
        let table = row.get("table").and_then(JsonValue::as_str).unwrap();
        let fields = row.get("fields").unwrap();
        match table {
            // Isolate the monster readers from the order in which object and class PRs land.
            "objects" => {
                let kidx = number(fields.get("kidx").unwrap());
                assert_eq!(row.get("index"), Some(&integer(kinds.len())));
                kinds.push(ObjectKind {
                    name: fields
                        .get("name")
                        .and_then(JsonValue::as_str)
                        .map(|name| CString::new(name).unwrap()),
                    kidx: kidx as u32,
                    tval: number(fields.get("tval").unwrap()),
                    sval: number(fields.get("sval").unwrap()),
                    ..ObjectKind::default()
                });
            }
            "blow_methods" | "blow_effects" | "summons" | "monster_spells" | "monsters"
            | "pits" | "lore" => {
                let table = rows.entry(table.to_owned()).or_default();
                assert_eq!(row.get("index"), Some(&integer(table.len())));
                table.push(fields.clone());
            }
            _ => {}
        }
    }

    let colors = Colors::default();
    let mut events = EventBus::default();
    let mut messages = Messages::default();
    messages_init(&mut messages);
    let mut constants = init_game_constants(&mut events, &mut context).unwrap();
    let _pain = run_parser_with_contextual_finish(
        c"pain",
        init_parse_pain,
        run_parse_pain,
        &mut context,
        |p, _| finish_parse_pain(p, &mut constants),
    )
    .unwrap();
    let bases = run_parser_with_contextual_finish(
        c"monster bases",
        || init_parse_mon_base(&constants),
        run_parse_mon_base,
        &mut context,
        |p, _| finish_parse_mon_base(p),
    )
    .unwrap();
    let summons = load_summons(&bases, &mut context).unwrap();
    let shapes = load_shape(
        EffectLookupContext {
            shapes: &[],
            summons: &summons.records,
            messages: &mut messages,
            event_bus: &mut events,
        },
        &mut constants,
        &mut context,
    )
    .unwrap();
    let methods = load_blow_methods(&mut constants, &mut context).unwrap();
    let effects = load_blow_effects(&colors, &mut constants, &mut context).unwrap();
    let spells = load_monster_spells(
        &colors,
        EffectLookupContext {
            shapes: &shapes.records,
            summons: &summons.records,
            messages: &mut messages,
            event_bus: &mut events,
        },
        &mut context,
    )
    .unwrap();
    let mut monsters = load_monsters(
        MonsterLookups {
            bases: &bases,
            kinds: &kinds,
            methods: &methods.records,
            effects: &effects,
            colors: &colors,
            messages: &mut messages,
            event_bus: &mut events,
        },
        &mut constants,
        &mut context,
    )
    .unwrap();
    let pits = load_pits(
        &colors,
        &bases,
        &monsters.records,
        &mut constants,
        &mut context,
    )
    .unwrap();
    let lore = load_lore(
        &monsters.records,
        std::mem::take(&mut monsters.lore),
        MonsterLookups {
            bases: &bases,
            kinds: &kinds,
            methods: &methods.records,
            effects: &effects,
            colors: &colors,
            messages: &mut messages,
            event_bus: &mut events,
        },
        &constants,
        &mut context,
    )
    .unwrap();

    for (table, count) in [
        ("blow_methods", 20),
        ("blow_effects", 31),
        ("summons", 17),
        ("monster_spells", 91),
        ("monsters", 625),
        ("pits", 41),
        ("lore", 625),
    ] {
        assert_eq!(rows[table].len(), count, "pinned table {table}");
    }
    check_blow_methods(&rows["blow_methods"], &methods);
    check_blow_effects(&rows["blow_effects"], &effects);
    check_summons(&rows["summons"], &summons, &bases);
    check_spells(&rows["monster_spells"], &spells);
    check_races(&rows["monsters"], &monsters, &bases);
    check_pits(&rows["pits"], &pits, &bases);
    check_lore(&rows["lore"], &lore, &bases);
    assert!(log.0.is_empty(), "{:?}", log.0);
}
