use angband::data::gamedata::GameData;
use angband::list::options::OPT_BIRTH_FORCE_DESCEND;
use angband::player::types::{Player, Quest};
use angband::player::util::{dungeon_get_next_level, player_set_recall_depth};
use angband::types::misc::AngbandConstants;

#[test]
fn ordinary_stair_and_recall_destinations_match_pinned_c() {
    let rows = include_str!("fixtures/stair-recall-depths.tsv")
        .lines()
        .skip(1);
    assert_eq!(rows.clone().count(), 108);
    for row in rows {
        let fields: Vec<_> = row.split('\t').collect();
        let [max_depth, skip, depth, added, visited, first, second, recall, forced, destination, recall_result] =
            fields.as_slice()
        else {
            panic!("invalid stair and recall oracle row {row}");
        };
        let game_data = GameData {
            constants: AngbandConstants {
                max_depth: max_depth.parse().unwrap(),
                stair_skip: skip.parse().unwrap(),
                quest_max: 2,
                ..AngbandConstants::default()
            },
            ..GameData::default()
        };
        let mut player = Player {
            max_depth: visited.parse().unwrap(),
            recall_depth: recall.parse().unwrap(),
            quests: [first, second]
                .into_iter()
                .map(|level| Quest {
                    level: level.parse().unwrap(),
                    ..Quest::default()
                })
                .collect(),
            ..Player::default()
        };
        player.opts.opt[OPT_BIRTH_FORCE_DESCEND as usize] = *forced == "1";
        let actual_destination = dungeon_get_next_level(
            &game_data,
            Some(&mut player),
            depth.parse().unwrap(),
            added.parse().unwrap(),
        );
        assert_eq!(
            actual_destination,
            destination.parse().unwrap(),
            "stairs for {row}"
        );
        player_set_recall_depth(&game_data, Some(&mut player));
        assert_eq!(
            player.recall_depth,
            recall_result.parse().unwrap(),
            "recall for {row}"
        );
    }
}
