use std::ffi::CString;
use std::fmt::Write;

use angband::base::bitflag::{flag_has, flag_on, flag_setall};
use angband::data::gamedata::{GameData, GameSeeds};
use angband::game::paths::Paths;
use angband::list::mon_spells::RSF_MAX;
use angband::list::object_flags::{OF_PROT_CONF, OF_PROT_STUN};
use angband::mon::spell::spell_lore_color;
use angband::player::types::{Player, SKILL_SAVE, TMD_MAX};
use angband::types::misc::{OF_SIZE, RSF_SIZE};
use angband_parity::transcript::sha256_hex;

mod common;

#[test]
fn stock_spell_colors_match_pinned_c_for_known_player_defenses() {
    let user = common::TempDir::new("m6-spell-lore-colors");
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
    let mut expected = include_str!("fixtures/spell-lore-colors.tsv").lines();
    assert_eq!(expected.next(), Some("profile\tspells\tsha256"));

    for profile in 0..6 {
        let mut player = Player {
            timed: vec![0; TMD_MAX],
            ..Player::default()
        };
        if profile == 1 {
            player.known_state.skills[SKILL_SAVE] = 100;
        }
        if matches!(profile, 2 | 3) {
            for element in &mut player.known_state.el_info {
                element.res_level = if profile == 2 { 1 } else { 3 };
            }
        }
        if profile == 3 {
            flag_setall(&mut player.known_state.flags, OF_SIZE);
        }
        if profile >= 4 {
            flag_on(&mut player.known_state.flags, OF_SIZE, OF_PROT_STUN);
        }
        if profile == 5 {
            flag_on(&mut player.known_state.flags, OF_SIZE, OF_PROT_CONF);
        }
        let mut records = String::new();
        let mut count = 0;
        for (id, race) in data.monsters.records.iter().enumerate().skip(1) {
            if race.name.is_none() {
                continue;
            }
            for spell in (1..RSF_MAX).filter(|&spell| flag_has(&race.spell_flags, RSF_SIZE, spell))
            {
                let color = spell_lore_color(&data, &player, race, spell);
                writeln!(records, "{profile}\t{id}\t{spell}\t{color}").unwrap();
                count += 1;
            }
        }
        let row = format!("{profile}\t{count}\t{}", sha256_hex(records.as_bytes()));
        assert_eq!(expected.next(), Some(row.as_str()));
    }
    assert_eq!(expected.next(), None);
}
