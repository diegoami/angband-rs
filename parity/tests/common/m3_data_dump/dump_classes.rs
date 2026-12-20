use super::dump_format::{
    effects, integer, integer_array, link as reference, object, optional_array, text,
};
use angband::data::class::ClassTable;
use angband::player::types::{ClassBook, ClassSpell, PlayerClass};
use angband::rules::effects::EffectStore;
use angband_parity::json::JsonValue;

fn starting_items(table: &ClassTable, class: &PlayerClass) -> JsonValue {
    let mut items = Vec::new();
    let mut next = class.start_items;
    while let Some(link) = next {
        let item = &table.start_items[link.0];
        items.push(object([
            ("tval", integer(item.tval)),
            ("sval", integer(item.sval)),
            ("min", integer(item.min)),
            ("max", integer(item.max)),
            (
                "eopts",
                if item.eopts.is_empty() {
                    JsonValue::Null
                } else {
                    integer_array(&item.eopts)
                },
            ),
            (
                "next",
                reference("start_item", "index", item.next.map(|_| items.len() + 1)),
            ),
        ]));
        next = item.next;
    }
    if items.is_empty() {
        JsonValue::Null
    } else {
        JsonValue::Array(items)
    }
}

fn spell_fields(store: &EffectStore, spell: &ClassSpell) -> JsonValue {
    object([
        ("name", text(spell.name.as_deref())),
        ("text", text(spell.text.as_deref())),
        ("effect", effects(store, spell.effect)),
        (
            "realm",
            reference("realms", "index", spell.realm.map(|id| id.0)),
        ),
        ("sidx", integer(spell.sidx)),
        ("bidx", integer(spell.bidx)),
        ("slevel", integer(spell.slevel)),
        ("smana", integer(spell.smana)),
        ("sfail", integer(spell.sfail)),
        ("sexp", integer(spell.sexp)),
    ])
}

fn book_fields(store: &EffectStore, book: &ClassBook) -> JsonValue {
    object([
        ("tval", integer(book.tval)),
        ("sval", integer(book.sval)),
        ("dungeon", JsonValue::Bool(book.dungeon)),
        ("num_spells", integer(book.num_spells)),
        (
            "realm",
            reference("realms", "index", book.realm.map(|id| id.0)),
        ),
        (
            "spells",
            optional_array(
                book.spells
                    .iter()
                    .map(|spell| spell_fields(store, spell))
                    .collect(),
            ),
        ),
    ])
}

pub(super) fn class_fields(table: &ClassTable, class: &PlayerClass) -> JsonValue {
    object([
        (
            "next",
            reference(
                "player_classes",
                "id",
                class.next.map(|id| table.records[id.0 as usize].cidx),
            ),
        ),
        ("name", text(class.name.as_deref())),
        ("cidx", integer(class.cidx)),
        (
            "title",
            JsonValue::Array(
                class
                    .title
                    .iter()
                    .map(|title| text(title.as_deref()))
                    .collect(),
            ),
        ),
        ("c_adj", integer_array(&class.c_adj)),
        ("c_skills", integer_array(&class.c_skills)),
        ("x_skills", integer_array(&class.x_skills)),
        ("c_mhp", integer(class.c_mhp)),
        ("c_exp", integer(class.c_exp)),
        ("flags", integer_array(&class.flags)),
        ("pflags", integer_array(&class.pflags)),
        ("max_attacks", integer(class.max_attacks)),
        ("min_weight", integer(class.min_weight)),
        ("att_multiply", integer(class.att_multiply)),
        ("start_items", starting_items(table, class)),
        (
            "magic",
            object([
                ("spell_first", integer(class.magic.spell_first)),
                ("spell_weight", integer(class.magic.spell_weight)),
                ("num_books", integer(class.magic.num_books)),
                (
                    "books",
                    optional_array(
                        class
                            .magic
                            .books
                            .iter()
                            .map(|book| book_fields(&table.effects, book))
                            .collect(),
                    ),
                ),
                ("total_spells", integer(class.magic.total_spells)),
            ]),
        ),
    ])
}
