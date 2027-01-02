//! Stock spell storage against the pinned C initializer.

use std::ffi::CString;
use std::fmt::Write as _;
use std::path::Path;

use angband::data::gamedata::GameSeeds;
use angband::game::paths::Paths;
use angband::player::spell::{player_spells_free, player_spells_init};
use angband::player::types::{Player, PlayerClassId};
use angband::types::state::GameData;

fn spell_bytes(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return String::from("-");
    }
    let mut text = String::new();
    for byte in bytes {
        write!(text, "{byte:02x}").unwrap();
    }
    text
}

#[test]
fn ordinary_spell_storage_matches_pinned_c_for_every_stock_class() {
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
    let mut rows = include_str!("fixtures/player-spell-storage.tsv").lines();
    assert_eq!(rows.next(), Some("class\tpreloaded\tflags\torder"));
    for class_id in 0..9 {
        let class_index = data
            .classes
            .records
            .iter()
            .position(|class| class.cidx == class_id)
            .unwrap();
        for preloaded in 0..2 {
            let mut player = Player {
                r#class: Some(PlayerClassId(class_index as u32)),
                ..Player::default()
            };
            if preloaded != 0 {
                player.spell_flags = vec![1, 2, 4];
                player.spell_order = vec![7, 8, 9];
            }
            player_spells_init(&data, &mut player);
            let actual = format!(
                "{class_id}\t{preloaded}\t{}\t{}",
                spell_bytes(&player.spell_flags),
                spell_bytes(&player.spell_order),
            );
            assert_eq!(rows.next(), Some(actual.as_str()));
            player_spells_free(Some(&mut player));
            assert_eq!(player.spell_flags.capacity(), 0);
            assert_eq!(player.spell_order.capacity(), 0);
        }
    }
    assert_eq!(rows.next(), None);
}
