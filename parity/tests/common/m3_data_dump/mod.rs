mod dump_basics;
mod dump_classes;
mod dump_dungeon;
mod dump_fight;
mod dump_format;
mod dump_items;
mod dump_monsters;
mod dump_player;

use angband::data::gamedata::{GameData, GameState};
use angband_parity::json::JsonValue;
use dump_format::{integer, link, object, string, text};
use std::collections::BTreeSet;

pub(super) const TABLES: &[&str] = &[
    "z_info",
    "world",
    "projections",
    "player_properties",
    "features",
    "object_bases",
    "slays",
    "brands",
    "pain_messages",
    "monster_bases",
    "summons",
    "curses",
    "shapes",
    "objects",
    "activations",
    "egos",
    "history_charts",
    "bodies",
    "player_races",
    "realms",
    "player_classes",
    "artifacts",
    "artifact_upkeeps",
    "object_properties",
    "timed_effects",
    "player_food_constants",
    "blow_methods",
    "blow_effects",
    "monster_spells",
    "monsters",
    "pits",
    "lore",
    "traps",
    "chest_traps",
    "quests",
    "flavors",
    "hints",
    "name_sections",
    "stores",
    "cave_profiles",
    "vaults",
    "room_templates",
    "object_kind_singletons",
];

/// Canonicalize object field ordering while retaining table, row and array order.
pub(super) fn ordered(value: &mut JsonValue) {
    match value {
        JsonValue::Object(fields) => {
            fields.sort_by(|a, b| a.0.cmp(&b.0));
            for (_, value) in fields {
                ordered(value);
            }
        }
        JsonValue::Array(values) => {
            for value in values {
                ordered(value);
            }
        }
        _ => {}
    }
}

pub(super) fn tables(data: &GameData, state: &GameState) -> Vec<JsonValue> {
    let mut output = Vec::new();
    let mut emitted = BTreeSet::new();

    macro_rules! table {
        ($name:literal, $values:expr) => {{
            let values: Vec<_> = $values.into_iter().collect();
            assert!(emitted.insert($name));
            output.push(object([
                ("record", string("table")),
                ("table", string($name)),
                ("count", integer(values.len())),
            ]));
            for (index, fields) in values.into_iter().enumerate() {
                output.push(object([
                    ("record", string("entry")),
                    ("table", string($name)),
                    ("index", integer(index)),
                    ("fields", fields),
                ]));
            }
        }};
    }

    table!("z_info", [dump_basics::constants(&data.constants)]);
    table!(
        "world",
        data.world.iter().enumerate().map(|(i, level)| object([
            ("depth", integer(level.depth)),
            ("name", text(Some(&level.name))),
            ("up", text(level.up.as_deref())),
            ("down", text(level.down.as_deref())),
            (
                "next",
                link(
                    "world",
                    "index",
                    (i + 1 < data.world.len()).then_some(i + 1)
                )
            ),
        ]))
    );
    table!(
        "projections",
        data.projections.iter().map(dump_basics::projection_fields)
    );
    table!(
        "player_properties",
        data.player_properties
            .records
            .iter()
            .map(dump_player::property_fields)
    );
    table!(
        "features",
        data.features
            .iter()
            .map(|row| dump_fight::feature(&data.features, row))
    );
    table!(
        "object_bases",
        data.object_bases.iter().map(dump_items::base)
    );
    table!("slays", data.slays.iter().map(dump_basics::slay_fields));
    table!("brands", data.brands.iter().map(dump_basics::brand_fields));
    table!(
        "pain_messages",
        data.monster_pain.iter().map(dump_basics::pain_fields)
    );
    table!(
        "monster_bases",
        data.monster_bases.iter().map(dump_basics::base_fields)
    );
    table!(
        "summons",
        dump_monsters::summons(&data.summons, &data.monster_bases)
    );
    table!(
        "curses",
        data.curses
            .records
            .iter()
            .map(|row| dump_fight::curse(&data.curses, row))
    );
    table!(
        "shapes",
        data.shapes
            .records
            .iter()
            .map(|row| dump_player::shape_fields(&data.shapes, row))
    );
    table!(
        "objects",
        data.object_kinds.records.iter().map(|row| {
            dump_items::kind(
                row,
                &data.object_bases,
                &data.object_kinds.effects,
                &data.flavors.records,
            )
        })
    );
    table!(
        "activations",
        data.activations
            .records
            .iter()
            .map(|row| dump_fight::activation(&data.activations, row))
    );
    table!(
        "egos",
        data.egos
            .records
            .iter()
            .map(|row| dump_items::ego(&data.egos, row))
    );
    table!(
        "history_charts",
        dump_player::histories(&data.histories, &data.player_races)
    );
    table!(
        "bodies",
        std::iter::successors(data.bodies.head, |id| data.bodies.bodies[id.0].next)
            .enumerate()
            .map(|(i, id)| dump_player::body_fields(&data.bodies, &data.bodies.bodies[id.0], i))
    );
    table!(
        "player_races",
        (0..data.player_races.len()).map(|i| dump_player::race_fields(
            &data.player_races,
            &data.histories,
            i
        ))
    );
    table!("realms", data.realms.iter().map(dump_player::realm_fields));
    table!(
        "player_classes",
        data.classes
            .records
            .iter()
            .map(|row| dump_classes::class_fields(&data.classes, row))
    );
    table!(
        "artifacts",
        data.artifacts.records.iter().map(dump_items::artifact)
    );
    table!(
        "artifact_upkeeps",
        state.artifact_upkeep.iter().map(dump_items::upkeep)
    );
    table!(
        "object_properties",
        data.object_properties
            .records
            .iter()
            .map(dump_fight::property)
    );
    table!(
        "timed_effects",
        data.timed_effects
            .records
            .iter()
            .map(|row| dump_player::timed_fields(&data.timed_effects, row))
    );
    let food = &data.timed_effects.food;
    table!(
        "player_food_constants",
        [
            ("PY_FOOD_MAX", food.max),
            ("PY_FOOD_FULL", food.full),
            ("PY_FOOD_HUNGRY", food.hungry),
            ("PY_FOOD_WEAK", food.weak),
            ("PY_FOOD_FAINT", food.faint),
            ("PY_FOOD_STARVE", food.starve),
        ]
        .into_iter()
        .map(|(name, value)| object([("name", string(name)), ("value", integer(value))]))
    );
    table!(
        "blow_methods",
        dump_monsters::blow_methods(&data.blow_methods)
    );
    table!(
        "blow_effects",
        dump_monsters::blow_effects(&data.blow_effects)
    );
    table!(
        "monster_spells",
        dump_monsters::spells(&data.monster_spells)
    );
    table!(
        "monsters",
        dump_monsters::races(&data.monsters, &data.monster_bases)
    );
    table!(
        "pits",
        dump_monsters::pits(&data.pit_profiles, &data.monster_bases)
    );
    table!(
        "lore",
        dump_monsters::lore(&state.lore, &data.monster_bases)
    );
    table!(
        "traps",
        data.traps.records[..usize::from(data.constants.trap_max)]
            .iter()
            .map(|row| dump_fight::trap(&data.traps, row))
    );
    table!(
        "chest_traps",
        (0..data.chest_traps.records.len())
            .map(|i| dump_dungeon::chest_trap_fields(&data.chest_traps, i))
    );
    table!("quests", data.quests.iter().map(dump_dungeon::quest_fields));
    table!(
        "flavors",
        std::iter::successors(data.flavors.head, |id| data.flavors.records[id.0 as usize]
            .next)
        .map(|id| dump_items::flavor(&data.flavors.records[id.0 as usize], &data.flavors.records))
    );
    table!(
        "hints",
        std::iter::successors(data.hints.as_deref(), |row| row.next.as_deref())
            .enumerate()
            .map(|(i, row)| object([
                ("hint", text(row.hint.as_deref())),
                (
                    "next",
                    link("hints", "index", row.next.as_ref().map(|_| i + 1))
                ),
            ]))
    );
    table!(
        "name_sections",
        data.names
            .iter()
            .enumerate()
            .skip(1)
            .map(|(i, words)| object([
                ("name_type", integer(i)),
                (
                    "words",
                    JsonValue::Array(words.iter().map(|word| text(Some(word))).collect())
                ),
            ]))
    );
    table!(
        "stores",
        state.stores.iter().map(dump_dungeon::store_fields)
    );
    let caves = dump_dungeon::cave_names();
    let rooms = dump_dungeon::room_names();
    table!(
        "cave_profiles",
        data.cave_profiles
            .iter()
            .map(|row| dump_dungeon::cave_profile(row, &caves, &rooms))
    );
    table!(
        "vaults",
        std::iter::successors(data.vaults.as_deref(), |row| row.next.as_deref())
            .enumerate()
            .map(|(i, row)| dump_dungeon::vault(row, i))
    );
    table!(
        "room_templates",
        std::iter::successors(data.room_templates.as_deref(), |row| row.next.as_deref())
            .enumerate()
            .map(|(i, row)| dump_dungeon::room_template(row, i))
    );
    table!(
        "object_kind_singletons",
        [
            ("unknown_item_kind", data.artifacts.unknown_item_kind),
            ("unknown_gold_kind", data.artifacts.unknown_gold_kind),
            ("pile_kind", data.artifacts.pile_kind),
            ("curse_object_kind", data.artifacts.curse_object_kind),
        ]
        .into_iter()
        .map(|(name, id)| object([
            ("name", string(name)),
            ("value", link("objects", "index", id.map(|id| id.0))),
        ]))
    );

    assert_eq!(emitted, TABLES.iter().copied().collect());
    output
}
