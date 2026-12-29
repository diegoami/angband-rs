use std::ffi::CString;

use angband::base::bitflag::{flag_has, flag_on};
use angband::base::textblock::{textblock_attrs, textblock_new, textblock_text};
use angband::data::gamedata::{GameData, GameSeeds};
use angband::game::paths::Paths;
use angband::list::mon_race_flags::RF_MAX;
use angband::mon::lore::{cheat_monster_lore, lore_append_abilities, monster_flags_known};
use angband::types::misc::RF_SIZE;
use angband_parity::transcript::sha256_hex;

mod common;

#[test]
fn stock_ability_lore_matches_pinned_c_text_and_colors() {
    let user = common::TempDir::new("m6-monster-lore-abilities");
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
    let mut rows = include_str!("fixtures/monster-lore-abilities.tsv").lines();
    assert_eq!(rows.next(), Some("race\tprofile\tchars\tsha256"));
    let mut races = 0;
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
                2 => {
                    lore.flags = [0; RF_SIZE];
                    for flag in (1..RF_MAX).step_by(2) {
                        if flag_has(&race.flags, RF_SIZE, flag) {
                            flag_on(&mut lore.flags, RF_SIZE, flag);
                        }
                    }
                }
                _ => lore.flags = [0; RF_SIZE],
            }
            let mut known = [0; RF_SIZE];
            monster_flags_known(Some(&lore), Some(race), &mut known);
            let mut block = textblock_new();
            lore_append_abilities(Some(&mut block), Some(race), Some(&lore), &known);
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
            let expected = rows.next().expect("a pinned C ability row");
            assert_eq!(
                rendered, expected,
                "race {index}, knowledge profile {profile}"
            );
        }
    }
    assert_eq!(races, 623);
    assert_eq!(rows.next(), None);
}
