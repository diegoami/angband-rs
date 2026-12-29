use std::ffi::CString;

use angband::base::bitflag::flag_off;
use angband::base::rand::{rand_state_init, Rng};
use angband::base::textblock::{textblock_attrs, textblock_new, textblock_text};
use angband::data::gamedata::{GameData, GameSeeds};
use angband::game::paths::Paths;
use angband::list::mon_race_flags::RF_SMART;
use angband::list::mon_spells::RSF_MAX;
use angband::mon::lore::{cheat_monster_lore, lore_append_spells};
use angband::player::types::Player;
use angband::types::misc::{RF_SIZE, RSF_SIZE};
use angband_parity::transcript::sha256_hex;

mod common;

#[test]
fn stock_spell_lore_matches_pinned_c_text_colors_and_rng() {
    let user = common::TempDir::new("m6-monster-lore-spells");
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
    let player = Player::default();
    let mut rows = include_str!("fixtures/monster-lore-spells.tsv").lines();
    assert_eq!(rows.next(), Some("race\tmode\tchars\tsha256\tnext_rng"));
    let mut races = 0;
    for (index, race) in data.monsters.records.iter().enumerate().skip(1) {
        if race.name.is_none() {
            continue;
        }
        races += 1;
        let mut lore = state.lore.records[index].clone();
        cheat_monster_lore(&data, &mut state, Some(&mut lore), Some(race));
        let mut flags = race.flags;
        for mode in 0..4 {
            let mut rng = Rng::default();
            rand_state_init(&mut rng, 0x62fa68ef);
            rng.rand_quick = false;
            if mode == 3 {
                for spell in (2..RSF_MAX).step_by(2) {
                    flag_off(&mut lore.spell_flags, RSF_SIZE, spell);
                }
                flag_off(&mut flags, RF_SIZE, RF_SMART);
            }
            lore.armour_known = mode == 0;
            lore.innate_freq_known = mode == 0;
            lore.spell_freq_known = mode == 0;
            lore.cast_innate = u8::from(mode == 1);
            lore.cast_spell = u8::from(mode == 1 || mode == 3);

            let mut block = textblock_new();
            lore_append_spells(
                &data,
                &player,
                &mut rng,
                Some(&mut block),
                Some(race),
                Some(&lore),
                &flags,
            );
            let chars = textblock_text(&block)
                .iter()
                .position(|&point| point == 0)
                .expect("a terminated lore textblock");
            let mut bytes = Vec::with_capacity(chars * 5);
            for &point in &textblock_text(&block)[..chars] {
                bytes.extend_from_slice(&point.to_be_bytes());
            }
            bytes.extend_from_slice(&textblock_attrs(&block)[..chars]);
            let rendered = format!(
                "{index}\t{mode}\t{chars}\t{}\t{}",
                sha256_hex(&bytes),
                rng.randint0(100_000)
            );
            let expected = rows.next().expect("a pinned C spell row");
            assert_eq!(rendered, expected, "race {index}, knowledge profile {mode}");
        }
    }
    assert_eq!(races, 623);
    assert_eq!(rows.next(), None);
}
