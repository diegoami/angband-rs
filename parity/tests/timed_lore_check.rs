use std::ffi::CString;

use angband::base::bitflag::flag_setall;
use angband::data::gamedata::{GameData, GameSeeds};
use angband::game::paths::Paths;
use angband::player::timed::player_inc_check_lore;
use angband::player::types::{Player, TMD_MAX};
use angband::types::misc::{OF_SIZE, PF_SIZE};

mod common;

fn player_with_protections(profile: usize) -> Player {
    let mut player = Player {
        timed: vec![0; TMD_MAX],
        ..Player::default()
    };
    if profile == 1 {
        flag_setall(&mut player.state.flags, OF_SIZE);
        flag_setall(&mut player.state.pflags, PF_SIZE);
        for element in &mut player.state.el_info {
            element.res_level = 1;
        }
    }
    if matches!(profile, 2 | 7) {
        flag_setall(&mut player.known_state.flags, OF_SIZE);
    }
    if matches!(profile, 3 | 7) {
        flag_setall(&mut player.known_state.pflags, PF_SIZE);
    }
    if matches!(profile, 4 | 5 | 7) {
        for element in &mut player.known_state.el_info {
            element.res_level = if profile == 5 { -1 } else { 1 };
        }
    }
    if matches!(profile, 6 | 7) {
        player.timed.fill(3);
    }
    player
}

#[test]
fn timed_lore_uses_observed_protections_like_the_pinned_engine() {
    let user = common::TempDir::new("m6-timed-lore-check");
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
    let mut cases = include_str!("fixtures/timed-lore-check.tsv").lines();
    assert_eq!(cases.next(), Some("profile\tindex\tallowed"));
    for profile in 0..8 {
        let player = player_with_protections(profile);
        for index in 0..TMD_MAX {
            let allowed = player_inc_check_lore(&data.timed_effects, &player, index as i32);
            let row = format!("{profile}\t{index}\t{}", u8::from(allowed));
            assert_eq!(cases.next(), Some(row.as_str()));
        }
    }
    assert_eq!(cases.next(), None);
}
