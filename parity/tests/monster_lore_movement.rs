use std::ffi::CString;

use angband::base::bitflag::{flag_has, flag_on};
use angband::base::textblock::{textblock_attrs, textblock_new, textblock_text};
use angband::data::gamedata::{GameData, GameSeeds};
use angband::game::paths::Paths;
use angband::list::mon_race_flags::RF_MAX;
use angband::list::options::OPT_EFFECTIVE_SPEED;
use angband::mon::lore::{cheat_monster_lore, lore_append_movement, monster_flags_known};
use angband::player::types::Player;
use angband::types::misc::RF_SIZE;
use angband_parity::transcript::sha256_hex;

mod common;

#[test]
fn stock_movement_lore_matches_pinned_c_text_and_colors() {
    let user = common::TempDir::new("m6-monster-lore-movement");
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
    let (data, mut state) = GameData::load(&paths, GameSeeds::default()).unwrap();
    let mut rows = include_str!("fixtures/monster-lore-movement.tsv").lines();
    assert_eq!(rows.next(), Some("race\tprofile\tchars\tsha256"));
    let mut races = 0;
    let speeds = [110, 95, 110, 123];
    let depths = [0, 0, 32, 90];
    let mut player = Player::default();
    for (index, race) in data.monsters.records.iter().enumerate().skip(1) {
        if race.name.is_none() {
            continue;
        }
        races += 1;
        for profile in 0..4 {
            let mut lore = state.lore.records[index].clone();
            match profile {
                0 => cheat_monster_lore(&data, &mut state, Some(&mut lore), Some(race)),
                1 => lore.flags = race.flags,
                _ => {
                    lore.flags = [0; RF_SIZE];
                    for flag in (1..RF_MAX).step_by(2) {
                        if profile == 2 && flag_has(&race.flags, RF_SIZE, flag) {
                            flag_on(&mut lore.flags, RF_SIZE, flag);
                        }
                    }
                }
            }
            let mut known = [0; RF_SIZE];
            monster_flags_known(Some(&lore), Some(race), &mut known);
            let mut block = textblock_new();
            player.opts.opt[OPT_EFFECTIVE_SPEED as usize] = profile != 0;
            player.state.speed = speeds[profile];
            player.max_depth = depths[profile];
            lore_append_movement(&player, Some(&mut block), Some(race), Some(&lore), &known);
            let chars = textblock_text(&block)
                .iter()
                .position(|&point| point == 0)
                .expect("a terminated lore textblock");
            let mut bytes = Vec::with_capacity(chars * 5);
            for &point in &textblock_text(&block)[..chars] {
                bytes.extend_from_slice(&point.to_be_bytes());
            }
            bytes.extend_from_slice(&textblock_attrs(&block)[..chars]);
            let rendered = format!("{index}\t{profile}\t{chars}\t{}", sha256_hex(&bytes));
            let expected = rows.next().expect("a pinned C movement row");
            assert_eq!(
                rendered, expected,
                "race {index}, knowledge profile {profile}"
            );
        }
    }
    assert_eq!(races, 623);
    assert_eq!(rows.next(), None);
}
