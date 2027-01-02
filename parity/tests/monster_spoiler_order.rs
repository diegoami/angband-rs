use std::ffi::CString;

use angband::data::gamedata::{GameData, GameSeeds};
use angband::game::paths::Paths;
use angband::ui::knowledge::{cmp_monsters, monster_spoiler_order};

mod common;

#[test]
fn extended_monster_order_matches_the_pinned_c_catalog() {
    let user = common::TempDir::new("m6-spoiler-order");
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
    let (data, _) = GameData::load(&paths, GameSeeds::default()).unwrap();
    let mut rows = include_str!("fixtures/monster-spoiler-order.tsv").lines();
    assert_eq!(rows.next(), Some("index\tlevel\texperience"));
    let order = monster_spoiler_order(&data);
    assert_eq!(order.len(), rows.clone().count());
    for (&index, row) in order.iter().zip(rows) {
        let race = &data.monsters.records[index];
        assert_eq!(format!("{index}\t{}\t{}", race.level, race.mexp), row);
    }
    let mut ties = 0;
    for pair in order.windows(2) {
        let a = &data.monsters.records[pair[0]];
        let b = &data.monsters.records[pair[1]];
        let compare = cmp_monsters(a, b);
        assert!(compare <= 0);
        assert_eq!(cmp_monsters(b, a), -compare);
        if compare == 0 {
            assert!(pair[0] < pair[1], "catalog order within equal keys");
            ties += 1;
        }
    }
    assert!(ties > 0);
}
