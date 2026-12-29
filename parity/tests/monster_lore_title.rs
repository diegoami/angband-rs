use std::ffi::CString;

use angband::base::textblock::{textblock_attrs, textblock_new, textblock_text};
use angband::data::gamedata::{GameData, GameSeeds};
use angband::game::paths::Paths;
use angband::list::options::OPT_PURPLE_UNIQUES;
use angband::player::types::Player;
use angband::ui::mon_lore::{lore_title, LoreVisuals};
use angband::ui::prefs::VisualGlyph;
use angband_parity::transcript::sha256_hex;

mod common;

#[test]
fn stock_recall_titles_match_pinned_c_text_and_colors() {
    let user = common::TempDir::new("m6-monster-lore-title");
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
    let mut rows = include_str!("fixtures/monster-lore-title.tsv").lines();
    assert_eq!(rows.next(), Some("race\tprofile\tchars\tsha256"));
    let mut glyphs = vec![VisualGlyph::default(); data.monsters.records.len()];
    let mut player = Player::default();
    let mut races = 0;
    for (index, race) in data.monsters.records.iter().enumerate().skip(1) {
        if race.name.is_none() {
            continue;
        }
        races += 1;
        for profile in 0..4 {
            player.opts.opt[OPT_PURPLE_UNIQUES as usize] = profile != 0;
            glyphs[index] = VisualGlyph {
                attr: if profile == 2 {
                    128 + (index % 16) as u8
                } else {
                    race.d_attr
                },
                ch: if profile > 1 {
                    'Ω' as i32
                } else {
                    race.d_char
                },
            };
            let visuals = LoreVisuals {
                monsters: &glyphs,
                tile_width: if profile == 3 { 2 } else { 1 },
                tile_height: 1,
            };
            let mut block = textblock_new();
            lore_title(&player, visuals, Some(&mut block), Some(race));
            let chars = textblock_text(&block)
                .iter()
                .position(|&point| point == 0)
                .expect("a terminated title block");
            let mut bytes = Vec::with_capacity(chars * 5);
            for &point in &textblock_text(&block)[..chars] {
                bytes.extend_from_slice(&point.to_be_bytes());
            }
            bytes.extend_from_slice(&textblock_attrs(&block)[..chars]);
            let rendered = format!("{index}\t{profile}\t{chars}\t{}", sha256_hex(&bytes));
            let expected = rows.next().expect("a pinned C title row");
            assert_eq!(rendered, expected, "race {index}, visual profile {profile}");
        }
    }
    assert_eq!(races, 623);
    assert_eq!(rows.next(), None);
}
