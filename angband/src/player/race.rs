#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::data::guid::{guid_eq, Guid};
use crate::player::types::PlayerRace;
use crate::types::state::GameData;

/// Find the first race with this GUID in catalogue order.
/// Port of `src/player-race.c:player_id2race:21-28`.
pub fn player_id2race(game_data: &GameData, id: Guid) -> Option<&PlayerRace> {
    game_data
        .player_races
        .iter()
        .find(|race| guid_eq(race.ridx, id) != 0)
}

#[test]
fn race_guid_uses_the_stored_record_id() {
    let data = GameData {
        player_races: vec![
            PlayerRace {
                ridx: 2,
                r_mhp: 8,
                r_exp: 120,
                ..PlayerRace::default()
            },
            PlayerRace {
                ridx: 0,
                r_mhp: 5,
                r_exp: 90,
                ..PlayerRace::default()
            },
        ],
        ..GameData::default()
    };

    assert_eq!(player_id2race(&data, 2), Some(&data.player_races[0]));
    assert_eq!(player_id2race(&data, 0), Some(&data.player_races[1]));
    assert_eq!(player_id2race(&data, 1), None);
    assert_eq!(player_id2race(&GameData::default(), 0), None);
}
