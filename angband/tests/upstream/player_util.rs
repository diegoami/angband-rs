//! Resource and rest cases from the pinned player utility routines.

use std::{ffi::CString, path::PathBuf};

use angband::base::{bitflag::flag_on, rand::Rng};
use angband::cave::cave_new;
use angband::data::gamedata::GameSeeds;
use angband::list::{
    object_flags::{OF_IMPAIR_HP, OF_IMPAIR_MANA, OF_REGEN},
    player_flags::PF_COMBAT_REGEN,
    player_timed::{TMD_COUNT, TMD_FOOD, TMD_POISONED, TMD_SLOW},
};
use angband::player::{
    types::Player,
    util::{
        player_adjust_hp_precise, player_adjust_mana_precise, player_regen_hp, player_regen_mana,
        player_resting_can_regenerate, player_resting_complete_special, player_resting_count,
        player_resting_set_count, player_resting_step_turn, REST_COMPLETE,
    },
};
use angband::types::{
    misc::{OF_SIZE, PF_SIZE},
    state::{CommandQueue, EventBus, GameData, GameState, Messages, Paths, Stores},
};

const PR_HP: u32 = 0x0040;
const PR_MANA: u32 = 0x0080;
const PR_STATE: u32 = 0x8000;

#[test]
fn precise_resource_adjustments_match_the_pinned_cases() {
    let vectors = include_str!("player_util_vectors.txt");
    let mut counts = [0; 2];
    for (line, row) in vectors.lines().enumerate() {
        if row.starts_with('#') {
            continue;
        }
        let mut fields = row.split('\t');
        let resource = fields.next().unwrap();
        let fields = fields
            .map(|word| word.parse::<i32>().unwrap())
            .collect::<Vec<_>>();
        let [whole, fraction, max, gain, new_whole, new_fraction, redraw, ref change @ ..] =
            fields[..]
        else {
            panic!("bad fixture row {line}");
        };
        let mut player = Player::default();
        let (actual_whole, actual_fraction, actual_max, redraw_flag) = match resource {
            "hp" => {
                assert!(change.is_empty());
                player.chp = whole as i16;
                player.chp_frac = fraction as u16;
                player.mhp = max as i16;
                player_adjust_hp_precise(Some(&mut player), gain);
                counts[0] += 1;
                (player.chp, player.chp_frac, player.mhp, PR_HP)
            }
            "mana" => {
                player.csp = whole as i16;
                player.csp_frac = fraction as u16;
                player.msp = max as i16;
                let delta = player_adjust_mana_precise(Some(&mut player), gain);
                assert_eq!(change, [delta], "case {line}");
                counts[1] += 1;
                (player.csp, player.csp_frac, player.msp, PR_MANA)
            }
            other => panic!("unknown resource {other}"),
        };
        assert_eq!(actual_whole, new_whole as i16, "case {line}");
        assert_eq!(actual_fraction, new_fraction as u16, "case {line}");
        assert_eq!(actual_max, max as i16, "case {line}");
        assert_eq!(
            player.upkeep.redraw,
            if redraw != 0 { redraw_flag } else { 0 },
            "case {line}"
        );
    }
    assert_eq!(counts, [73, 45]);
}

fn load_data() -> GameData {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../engine/angband/lib/gamedata");
    let paths = Paths {
        gamedata: CString::new(path.as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    GameData::load(&paths, GameSeeds::default()).unwrap().0
}

#[test]
fn regeneration_matches_the_pinned_turns() {
    let mut data = load_data();
    let mut cave_state = GameState::default();
    let cave = cave_new(&data, &mut cave_state, 1, 1).unwrap();
    let chunk = cave_state.chunk(cave).unwrap();
    let mut stores = Stores;
    let mut rng = Rng::default();
    let mut messages = Messages::default();
    let mut events = EventBus::default();
    let full = data.timed_effects.food.full;
    let weak = data.timed_effects.food.weak - 1;
    let starving = data.timed_effects.food.starve - 1;
    // C probe columns: food, starting HP and SP with fractions, resulting
    // HP and SP with fractions, redraw bits.
    let cases = [
        (full, (27, 65000, 12, 64000), (28, 26506, 12, 64000, PR_HP)),
        (
            weak,
            (25, 17000, 12, 64000),
            (25, 38242, 12, 64000, PR_STATE),
        ),
        (full, (28, 0, 12, 0), (28, 1442, 12, 0, 0)),
        (starving, (28, 65000, 12, 0), (29, 906, 12, 0, PR_HP)),
        (full, (27, 0, 12, 64000), (27, 0, 13, 4898, PR_MANA)),
        (full, (75, 0, 12, 2000), (75, 2452, 11, 64596, PR_MANA)),
        (full, (25, 0, 0, 750), (25, 1875, 0, 0, 0)),
    ];
    for (case, (food, (hp, hp_frac, mana, mana_frac), expected)) in cases.into_iter().enumerate() {
        let mut player = Player {
            chp: hp,
            chp_frac: hp_frac,
            mhp: 100,
            csp: mana,
            csp_frac: mana_frac,
            msp: 30,
            timed: vec![0; TMD_COUNT],
            ..Player::default()
        };
        player.timed[TMD_FOOD as usize] = food as i16;
        let mut state = GameState::default();
        match case {
            1 => {
                player_resting_set_count(&mut state, Some(&mut player), 8);
                for turn in 1..=5 {
                    player_resting_step_turn(&data, &mut state, Some(&mut player));
                    assert_eq!(
                        player_resting_can_regenerate(&state, Some(&player)),
                        turn >= 5
                    );
                }
                assert_eq!(player_resting_count(Some(&player)), 3);
                assert_eq!(player.upkeep.energy_use, 100);
                assert_eq!(player.resting_turn, 5);
                flag_on(&mut player.state.flags, OF_SIZE, OF_REGEN);
                flag_on(&mut player.state.flags, OF_SIZE, OF_IMPAIR_HP);
            }
            2 => player.timed[TMD_POISONED as usize] = 2,
            4 => {
                flag_on(&mut player.state.flags, OF_SIZE, OF_REGEN);
                flag_on(&mut player.state.flags, OF_SIZE, OF_IMPAIR_MANA);
            }
            5 | 6 => {
                flag_on(&mut player.state.pflags, PF_SIZE, PF_COMBAT_REGEN);
                flag_on(&mut player.state.flags, OF_SIZE, OF_REGEN);
                player_resting_set_count(&mut state, Some(&mut player), REST_COMPLETE);
            }
            _ => {}
        }
        let regenerate = if case < 4 {
            player_regen_hp
        } else {
            player_regen_mana
        };
        regenerate(
            &mut data,
            chunk,
            &mut stores,
            &mut rng,
            &mut messages,
            &mut events,
            &mut state,
            Some(&mut player),
        );
        assert_eq!(
            (
                player.chp,
                player.chp_frac,
                player.csp,
                player.csp_frac,
                player.upkeep.redraw
            ),
            expected,
            "case {case}",
        );
    }
}

#[test]
fn complete_rest_waits_for_timers_and_recall() {
    let data = load_data();
    let mut state = GameState::default();
    let mut player = Player {
        chp: 40,
        mhp: 40,
        csp: 0,
        msp: 10,
        word_recall: 1,
        timed: vec![0; TMD_COUNT],
        ..Player::default()
    };
    flag_on(&mut player.state.pflags, PF_SIZE, PF_COMBAT_REGEN);
    player.timed[TMD_SLOW as usize] = 3;
    player_resting_set_count(&mut state, Some(&mut player), REST_COMPLETE);
    let mut commands = CommandQueue::default();
    let mut events = EventBus::default();
    player_resting_complete_special(
        &data,
        &mut commands,
        &mut events,
        &mut state,
        Some(&mut player),
    );
    assert_eq!(player_resting_count(Some(&player)), REST_COMPLETE);

    player.timed[TMD_SLOW as usize] = 0;
    player_resting_complete_special(
        &data,
        &mut commands,
        &mut events,
        &mut state,
        Some(&mut player),
    );
    assert_eq!(player_resting_count(Some(&player)), REST_COMPLETE);

    player.word_recall = 0;
    player_resting_complete_special(
        &data,
        &mut commands,
        &mut events,
        &mut state,
        Some(&mut player),
    );
    assert_eq!(player_resting_count(Some(&player)), 0);
    assert!(state.player_rest_disturb);
}
