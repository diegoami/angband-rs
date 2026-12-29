use std::ffi::{CStr, CString};

use angband::data::gamedata::{GameData, GameSeeds};
use angband::data::world::WorldLevel;
use angband::game::paths::Paths;
use angband::game::world::level_by_depth;

mod common;

#[test]
fn ordinary_world_depth_lookup_matches_pinned_catalogues() {
    let user = common::TempDir::new("m6-world-depth-lookup");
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
    let (stock, _) = GameData::load(&paths, GameSeeds::default()).unwrap();
    let mixed = GameData {
        world: [
            (-4, c"side", None, None),
            (12, c"first", Some(c"side"), None),
            (12, c"second", None, Some(c"last")),
            (8, c"last", None, None),
        ]
        .into_iter()
        .map(|(depth, name, up, down)| WorldLevel {
            depth,
            name: name.into(),
            up: up.map(CStr::to_owned),
            down: down.map(CStr::to_owned),
        })
        .collect(),
        ..GameData::default()
    };
    let empty = GameData::default();

    let rows = include_str!("fixtures/world-depth-lookup.tsv")
        .lines()
        .skip(1);
    assert_eq!(rows.clone().count(), 153);
    for row in rows {
        let fields: Vec<_> = row.split('\t').collect();
        let [world, depth, name, up, down] = fields.as_slice() else {
            panic!("invalid world depth oracle row {row}");
        };
        let catalogue = match *world {
            "stock" => &stock,
            "mixed" => &mixed,
            "empty" => &empty,
            _ => panic!("unknown world {world}"),
        };
        let level = level_by_depth(catalogue, depth.parse().unwrap());
        let (actual_name, actual_up, actual_down) = level.map_or((c"-", c"-", c"-"), |level| {
            (
                &level.name,
                level.up.as_deref().unwrap_or(c"-"),
                level.down.as_deref().unwrap_or(c"-"),
            )
        });
        assert_eq!(
            (
                actual_name.to_bytes(),
                actual_up.to_bytes(),
                actual_down.to_bytes()
            ),
            (name.as_bytes(), up.as_bytes(), down.as_bytes()),
            "world depth lookup for {row}"
        );
    }
}
