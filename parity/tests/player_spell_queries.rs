//! Stock class and spellbook queries against the pinned C catalogue.

use std::ffi::CString;
use std::path::Path;

use angband::data::gamedata::GameSeeds;
use angband::game::paths::Paths;
use angband::obj::types::Object;
use angband::player::spell::{
    player_object_to_book, spell_book_count_spells, spell_by_index, spell_okay_to_study,
};
use angband::player::types::{Player, PlayerClassId};
use angband::types::state::GameData;

#[test]
fn ordinary_spell_queries_match_the_pinned_c_catalogue() {
    // `src/player.h:86`.
    const LEARNED: u8 = 0x01;
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let paths = Paths {
        gamedata: CString::new(
            root.join("../engine/angband/lib/gamedata")
                .as_os_str()
                .as_encoded_bytes(),
        )
        .unwrap(),
        user: CString::new(root.join("tests/fixtures").as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let (data, _) = GameData::load(&paths, GameSeeds::default()).unwrap();
    let rows = include_str!("fixtures/player-spell-queries.tsv");
    let mut rows = rows.lines();
    assert_eq!(rows.next(), Some("query\tclass\tfirst\tsecond\tresult"));
    assert_eq!(rows.clone().count(), 632);
    for row in rows {
        let fields: Vec<_> = row.split('\t').collect();
        let [query, class_guid, first, second, expected] = fields.as_slice() else {
            panic!("invalid C fixture row {row:?}");
        };
        let class_guid = class_guid.parse::<u32>().unwrap();
        let first = first.parse::<i32>().unwrap();
        let second = second.parse::<i32>().unwrap();
        let class_index = data
            .classes
            .records
            .iter()
            .position(|class| class.cidx == class_guid)
            .unwrap();
        let class = &data.classes.records[class_index];
        let spell_flags = (0..class.magic.total_spells)
            .map(|index| if index % 3 == 0 { LEARNED } else { 0 })
            .collect();
        let mut player = Player {
            r#class: Some(PlayerClassId(class_index as u32)),
            spell_flags,
            ..Player::default()
        };
        let actual = match *query {
            "spell" => {
                player.lev = second as i16;
                let details = spell_by_index(&data, Some(&player), first).map_or_else(
                    || String::from("-"),
                    |spell| {
                        format!(
                            "{},{},{},{},{},{},{}",
                            spell.sidx,
                            spell.bidx,
                            spell.slevel,
                            spell.smana,
                            spell.sfail,
                            spell.sexp,
                            spell.name.as_ref().unwrap().to_str().unwrap()
                        )
                    },
                );
                format!(
                    "{details},{}",
                    u8::from(spell_okay_to_study(&data, Some(&player), first))
                )
            }
            "book" => {
                player.lev = 20;
                let object = Object {
                    tval: u8::try_from(first).unwrap(),
                    sval: u8::try_from(second).unwrap(),
                    ..Object::default()
                };
                let book = player_object_to_book(&data, Some(&player), Some(&object));
                let book_number = book.map_or(-1, |book| {
                    class
                        .magic
                        .books
                        .iter()
                        .position(|entry| std::ptr::eq(entry, book))
                        .unwrap() as i32
                });
                let even = spell_book_count_spells(
                    &data,
                    Some(&player),
                    Some(&object),
                    Some(&|_, index| index % 2 == 0),
                );
                let learnable = spell_book_count_spells(
                    &data,
                    Some(&player),
                    Some(&object),
                    Some(&|p, index| spell_okay_to_study(&data, p, index)),
                );
                format!("{book_number},{even},{learnable}")
            }
            _ => panic!("unrecognized C fixture operation {query:?}"),
        };
        assert_eq!(actual, *expected, "{row}");
    }
}
