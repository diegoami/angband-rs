use angband::base::types::loc;
use angband::cave::{cave_connectors_free, cave_free, cave_new};
use angband::types::cave::{Connector, SQUARE_SIZE};
use angband::types::misc::ConnectorId;
use angband::types::state::{GameData, GameState};

fn connector_id(index: u32) -> Option<ConnectorId> {
    (index != 0).then_some(ConnectorId(index))
}

#[test]
fn cleanup_retains_the_same_connector_slots_as_c() {
    let data = GameData::default();
    let fixture = include_str!("fixtures/cave-connectors.tsv");
    assert_eq!(fixture.lines().count(), 12);
    for row in fixture.lines() {
        let fields: Vec<_> = row.split('\t').collect();
        let root = connector_id(fields[1].parse().unwrap());
        let mut state = GameState::default();
        state.connectors.push(None);
        for (index, next) in fields[2].chars().enumerate() {
            let index = index as u8;
            state.connectors.push(Some(Connector {
                grid: loc(i32::from(index), 0),
                feat: index,
                info: [index; SQUARE_SIZE],
                next: connector_id(next.to_digit(10).unwrap()),
            }));
        }
        let before = state.connectors.clone();
        let chunk = if fields[0] == "1" {
            let id = cave_new(&data, &mut state, 2, 2).unwrap();
            state.chunk_mut(id).unwrap().join = root;
            cave_free(&mut state, None, id);
            Some(id)
        } else {
            cave_connectors_free(&mut state.connectors, root);
            None
        };
        let expected_mask = fields[3].parse::<u32>().unwrap();
        for (index, (current, original)) in
            state.connectors[1..].iter().zip(&before[1..]).enumerate()
        {
            let expected = if expected_mask & (1 << index) != 0 {
                original.as_ref()
            } else {
                None
            };
            assert_eq!(
                current.as_ref(),
                expected,
                "connector {} in {row}",
                index + 1
            );
        }
        assert_eq!(state.connectors.len(), before.len());
        assert_eq!(state.connectors[0], None);
        assert_eq!(
            chunk.is_some_and(|id| state.chunk(id).is_none()),
            fields[4] == "1",
            "chunk release in {row}"
        );
    }
}
