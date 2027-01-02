use std::ffi::CString;

use angband::cave::cave_new;
use angband::data::gamedata::{GameData, GameSeeds, GameState};
use angband::game::paths::Paths;
use angband::gen::util::uncreate_artifacts;
use angband::obj::types::{ArtifactId, Object};
use angband::types::misc::ObjectId;

mod common;

#[test]
fn discarded_floor_artifacts_match_pinned_c() {
    let user = common::TempDir::new("m6-uncreate-artifacts");
    let paths = Paths {
        gamedata: CString::new(
            common::repository_root()
                .join("engine/angband/lib/gamedata")
                .as_os_str()
                .as_encoded_bytes(),
        )
        .unwrap(),
        user: CString::new(user.path().as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let (data, original) = GameData::load(&paths, GameSeeds::default()).unwrap();
    let rows = include_str!("fixtures/uncreate-artifacts.tsv")
        .lines()
        .skip(1);
    assert_eq!(rows.clone().count(), 40);

    for row in rows {
        let fields: Vec<i32> = row
            .split('\t')
            .map(|value| value.parse().unwrap())
            .collect();
        let [width, height, mode, initial, created, seen, everseen] = fields.as_slice() else {
            panic!("invalid oracle row {row}");
        };
        let mut upkeep = original.artifact_upkeep.clone();
        let mut state = GameState::default();
        let live = cave_new(&data, &mut state, *height, *width).unwrap();
        let cave = state.chunk_mut(live).unwrap();
        cave.objects[1] = Some(Object::default());
        for i in 1..=5 {
            cave.objects[i + 1] = Some(Object {
                artifact: Some(ArtifactId(i as u32)),
                ..Object::default()
            });
            upkeep[i].created = initial & (1 << (i - 1)) != 0;
            upkeep[i].seen = i % 2 == 0;
            upkeep[i].everseen = i % 3 != 0;
        }
        let last_y = (height - 1) as usize;
        let last_x = (width - 1) as usize;
        let mut link = |head: usize, tail: usize| {
            cave.objects[head].as_mut().unwrap().next = Some(ObjectId(tail as u16));
            cave.objects[tail].as_mut().unwrap().prev = Some(ObjectId(head as u16));
        };
        match mode {
            0 => {}
            1 => cave.squares[0][0].obj = Some(ObjectId(2)),
            2 => {
                cave.squares[0][0].obj = Some(ObjectId(1));
                link(1, 3);
            }
            3 => {
                cave.squares[0][0].obj = Some(ObjectId(2));
                cave.squares[last_y][last_x].obj = Some(ObjectId(4));
                link(4, 6);
            }
            4 => cave.squares[last_y][last_x].obj = Some(ObjectId(5)),
            _ => panic!("invalid discard case {row}"),
        }
        let held = if matches!(mode, 2 | 3) { 5 } else { 3 };
        cave.monsters[1].as_mut().unwrap().held_obj = Some(ObjectId(held));

        let pile_links = |objects: &[Option<Object>]| {
            objects
                .iter()
                .map(|entry| {
                    entry
                        .as_ref()
                        .map(|object| (object.artifact, object.prev, object.next))
                })
                .collect::<Vec<_>>()
        };
        let before = pile_links(&cave.objects);
        uncreate_artifacts(&data, &mut upkeep, cave);
        let mut actual_created = 0;
        let mut actual_seen = 0;
        let mut actual_everseen = 0;
        for (index, record) in upkeep[1..=5].iter().enumerate() {
            actual_created |= i32::from(record.created) << index;
            actual_seen |= i32::from(record.seen) << index;
            actual_everseen |= i32::from(record.everseen) << index;
        }
        assert_eq!(
            [actual_created, actual_seen, actual_everseen],
            [*created, *seen, *everseen],
            "{row}"
        );
        assert_eq!(pile_links(&cave.objects), before, "{row}");
    }
}
