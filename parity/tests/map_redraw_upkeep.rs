use angband::game::event::EventBus;
use angband::player::calcs::{redraw_stuff_with_map_update, PlayerDisplay, PR_REFRESH_MAP};
use angband::player::types::Player;

#[test]
fn whole_map_updates_request_refresh_at_the_same_boundary_as_pinned_c() {
    let rows = include_str!("fixtures/map-redraw-upkeep.tsv")
        .lines()
        .skip(1);
    assert_eq!(rows.clone().count(), 8);
    for row in rows {
        let fields: Vec<u32> = row
            .split('\t')
            .map(|value| value.parse().unwrap())
            .collect();
        let &[generated, visible, resting, redraw, expected_updates, expected_redraw] =
            fields.as_slice()
        else {
            panic!("invalid oracle row {row}");
        };
        let mut events = EventBus::default();
        let mut player = Player::default();
        player.upkeep.redraw = redraw;
        player.upkeep.resting = resting.try_into().unwrap();
        let display = PlayerDisplay {
            character_generated: generated != 0,
            map_is_visible: &|| visible != 0,
        };
        let mut updates = 0;
        redraw_stuff_with_map_update(&mut events, &display, &mut player, |player| {
            updates += 1;
            player.upkeep.redraw |= PR_REFRESH_MAP;
        });
        assert_eq!(updates, expected_updates, "{row}");
        assert_eq!(player.upkeep.redraw, expected_redraw, "{row}");
    }
}
