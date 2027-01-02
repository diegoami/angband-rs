use std::ffi::CString;

use angband::data::gamedata::{GameData, GameSeeds};
use angband::game::paths::Paths;
use angband::gen::generate::{
    get_level_profile_index_from_name, get_level_profile_name_from_index,
};

mod common;

#[test]
fn loaded_level_profile_lookups_match_c() {
    let user = common::TempDir::new("level-profile-lookup");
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
    let (mut data, _) = GameData::load(&paths, GameSeeds::default()).unwrap();

    let mut rows = include_str!("fixtures/level-profile-lookup.tsv").lines();
    assert_eq!(rows.next(), Some("index\tname\tlookup"));
    let rows: Vec<_> = rows.collect();
    assert_eq!(rows.len(), data.cave_profiles.len() + 4);
    for row in rows {
        let fields: Vec<_> = row.split('\t').collect();
        let [index, name, lookup] = fields.as_slice() else {
            panic!("bad oracle row {row:?}");
        };
        let index: i32 = index.parse().unwrap();
        let lookup = lookup.parse().unwrap();
        let expected = CString::new(*name).unwrap();
        let actual = get_level_profile_name_from_index(&data, index);
        if index < 0 || name.is_empty() {
            assert_eq!(actual, None, "{row}");
        } else {
            assert_eq!(actual, Some(expected.as_c_str()), "{row}");
        }
        assert_eq!(
            get_level_profile_index_from_name(&mut data, Some(&expected)),
            lookup,
            "{row}"
        );
    }
}
