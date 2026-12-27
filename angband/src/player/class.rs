#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::data::guid::{guid_eq, Guid};
use crate::player::types::PlayerClass;
use crate::types::state::GameData;

/// Find the first class with this GUID in catalogue order.
/// Port of `src/player-class.c:player_id2class:22-29`.
pub fn player_id2class(game_data: &GameData, id: Guid) -> Option<&PlayerClass> {
    game_data
        .classes
        .records
        .iter()
        .find(|class| guid_eq(class.cidx, id) != 0)
}

#[test]
fn class_guid_uses_the_stored_record_id() {
    use crate::data::class::ClassTable;

    let data = GameData {
        classes: ClassTable {
            records: vec![
                PlayerClass {
                    cidx: 2,
                    c_exp: 135,
                    max_attacks: 3,
                    ..PlayerClass::default()
                },
                PlayerClass {
                    cidx: 0,
                    c_exp: 95,
                    max_attacks: 5,
                    ..PlayerClass::default()
                },
            ],
            ..ClassTable::default()
        },
        ..GameData::default()
    };

    assert_eq!(player_id2class(&data, 2), Some(&data.classes.records[0]));
    assert_eq!(player_id2class(&data, 0), Some(&data.classes.records[1]));
    assert_eq!(player_id2class(&data, 1), None);
    assert_eq!(player_id2class(&GameData::default(), 0), None);
}
