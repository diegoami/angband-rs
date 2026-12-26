//! Numeric state tests from `src/tests/player/playerstat.c`, plus query boundaries.

use angband::base::bitflag::flag_on;
use angband::base::color::{COLOUR_DARK, COLOUR_L_GREEN, COLOUR_RED, COLOUR_YELLOW};
use angband::base::rand::{rand_state_init, Rng};
use angband::list::elements::ELEM_COLD;
use angband::list::object_flags::{OF_MAX, OF_PROT_FEAR};
use angband::list::player_flags::{PF_BRAVERY_30, PF_MAX};
use angband::list::stats::{STAT_MAX, STAT_STR};
use angband::player::properties::{class_has_ability, race_has_ability};
use angband::player::types::{Player, PlayerAbility, PlayerClass, PlayerRace};
use angband::player::{
    player_hp_attr, player_sp_attr, player_stat_dec, player_stat_inc, stat_idx_to_name,
    stat_name_to_idx,
};

const STRENGTH: usize = STAT_STR as usize;

#[test]
fn stat_inc_matches_pinned_bounds_and_draws() {
    let mut player = Player::default();
    let mut rng = Rng::default();
    rand_state_init(&mut rng, 7);
    rng.rand_quick = false;
    let before = rng.clone();

    player.stat_cur[STRENGTH] = 18 + 101;
    assert!(!player_stat_inc(&mut rng, Some(&mut player), STAT_STR));
    assert_eq!(player.upkeep.update, 0);

    player.stat_cur[STRENGTH] = 15;
    for next in 16..=18 {
        assert!(player_stat_inc(&mut rng, Some(&mut player), STAT_STR));
        assert_eq!(player.stat_cur[STRENGTH], next);
        assert_eq!(player.stat_max[STRENGTH], next);
    }
    assert_eq!(rng, before);
    assert_eq!(player.upkeep.update, 0x0000_0001);

    let mut expected = rng.clone();
    let gain = expected.randint1(26) as i16 + 13;
    assert!(player_stat_inc(&mut rng, Some(&mut player), STAT_STR));
    assert_eq!(player.stat_cur[STRENGTH], 18 + gain);
    assert_eq!(player.stat_max[STRENGTH], 18 + gain);
    assert_eq!(rng, expected);

    player.stat_cur[STRENGTH] = 18 + 90;
    assert!(player_stat_inc(&mut rng, Some(&mut player), STAT_STR));
    assert_eq!(player.stat_cur[STRENGTH], 18 + 100);
    assert_eq!(rng, expected);
}

#[test]
fn stat_dec_matches_temporary_and_permanent_state_changes() {
    let mut player = Player::default();
    player.stat_cur[STRENGTH] = 3;
    player.stat_max[STRENGTH] = 3;
    assert!(!player_stat_dec(Some(&mut player), STAT_STR, true));

    player.stat_cur[STRENGTH] = 15;
    player.stat_max[STRENGTH] = 15;
    assert!(player_stat_dec(Some(&mut player), STAT_STR, false));
    assert_eq!(player.stat_cur[STRENGTH], 14);
    assert_eq!(player.stat_max[STRENGTH], 15);
    assert!(player_stat_dec(Some(&mut player), STAT_STR, true));
    assert_eq!(player.stat_cur[STRENGTH], 13);
    assert_eq!(player.stat_max[STRENGTH], 14);

    player.stat_cur[STRENGTH] = 31;
    player.stat_max[STRENGTH] = 31;
    assert!(player_stat_dec(Some(&mut player), STAT_STR, false));
    assert_eq!(player.stat_cur[STRENGTH], 21);
    assert_eq!(player.stat_max[STRENGTH], 31);
    player.stat_max[STRENGTH] = 21;
    assert!(player_stat_dec(Some(&mut player), STAT_STR, true));
    assert_eq!(
        (player.stat_cur[STRENGTH], player.stat_max[STRENGTH]),
        (18, 18)
    );
    assert_eq!(player.upkeep.update, 0x0000_0001);
    assert_eq!(player.upkeep.redraw, 0x0000_0010);
}

#[test]
fn stat_names_and_invalid_stat_inputs() {
    for index in 0..STAT_MAX {
        assert_eq!(stat_name_to_idx(stat_idx_to_name(index)), index);
    }
    assert_eq!(stat_idx_to_name(-1), None);
    assert_eq!(stat_idx_to_name(STAT_MAX), None);
    assert_eq!(stat_name_to_idx(Some(c"max")), STAT_MAX);

    let mut player = Player::default();
    let mut rng = Rng::default();
    let before = rng.clone();
    assert!(!player_stat_inc(&mut rng, None, STAT_STR));
    assert!(!player_stat_inc(&mut rng, Some(&mut player), -1));
    assert!(!player_stat_dec(None, STAT_STR, true));
    assert!(!player_stat_dec(Some(&mut player), STAT_MAX, true));
    assert_eq!(rng, before);
    assert_eq!(player.upkeep.update, 0);
    assert_eq!(player.upkeep.redraw, 0);
}

#[test]
fn ability_queries_respect_type_and_index() {
    let mut race = PlayerRace::default();
    let mut class = PlayerClass::default();
    let player_flag = PF_MAX - 1;
    flag_on(
        &mut class.pflags,
        angband::types::misc::PF_SIZE,
        player_flag,
    );
    flag_on(&mut race.flags, angband::types::misc::OF_SIZE, OF_PROT_FEAR);
    race.el_info[ELEM_COLD as usize].res_level = -1;

    let mut ability = PlayerAbility {
        index: player_flag as u16,
        r#type: Some(c"player".to_owned()),
        ..PlayerAbility::default()
    };
    assert!(class_has_ability(Some(&class), Some(&mut ability)));
    assert!(!race_has_ability(Some(&race), Some(&mut ability)));
    assert!(!class_has_ability(None, Some(&mut ability)));
    assert!(!race_has_ability(Some(&race), None));
    ability.index = PF_MAX as u16;
    assert!(!class_has_ability(Some(&class), Some(&mut ability)));
    ability.index = PF_BRAVERY_30 as u16;
    assert!(!class_has_ability(Some(&class), Some(&mut ability)));

    ability.r#type = Some(c"object".to_owned());
    ability.index = OF_PROT_FEAR as u16;
    assert!(race_has_ability(Some(&race), Some(&mut ability)));
    assert!(!class_has_ability(Some(&class), Some(&mut ability)));
    ability.index = OF_MAX as u16;
    assert!(!race_has_ability(Some(&race), Some(&mut ability)));

    ability.r#type = Some(c"element".to_owned());
    ability.index = ELEM_COLD as u16;
    ability.value = -1;
    assert!(race_has_ability(Some(&race), Some(&mut ability)));
    assert!(!class_has_ability(Some(&class), Some(&mut ability)));
    ability.value = 1;
    assert!(!race_has_ability(Some(&race), Some(&mut ability)));
    ability.index = u16::MAX;
    assert!(!race_has_ability(Some(&race), Some(&mut ability)));
    ability.r#type = None;
    assert!(!race_has_ability(Some(&race), Some(&mut ability)));
}

#[test]
fn resource_status_uses_a_strict_warning_threshold() {
    let mut player = Player {
        mhp: 40,
        chp: 40,
        msp: 37,
        csp: 37,
        ..Player::default()
    };
    player.opts.hitpoint_warn = 3;
    assert_eq!(player_hp_attr(Some(&mut player)), COLOUR_L_GREEN);
    assert_eq!(player_sp_attr(Some(&mut player)), COLOUR_L_GREEN);
    player.chp = 13;
    player.csp = 12;
    assert_eq!(player_hp_attr(Some(&mut player)), COLOUR_YELLOW);
    assert_eq!(player_sp_attr(Some(&mut player)), COLOUR_YELLOW);
    player.chp = 12;
    player.csp = 11;
    assert_eq!(player_hp_attr(Some(&mut player)), COLOUR_RED);
    assert_eq!(player_sp_attr(Some(&mut player)), COLOUR_RED);
    assert_eq!(player_hp_attr(None), COLOUR_DARK);
    assert_eq!(player_sp_attr(None), COLOUR_DARK);
}

#[test]
fn intrinsic_and_timed_flags_use_loaded_records_and_active_durations() {
    use angband::base::bitflag::flag_has;
    use angband::data::gamedata::GameData;
    use angband::list::object_flags::{OF_FREE_ACT, OF_SEE_INVIS, OF_TELEPATHY};
    use angband::list::player_timed::{TMD_COUNT, TMD_FAST, TMD_TRAPSAFE};
    use angband::player::types::{PlayerClassId, PlayerRaceId, TimedEffectData};
    use angband::player::{player_flags, player_flags_timed};
    use angband::types::misc::{OF_SIZE, PF_SIZE};

    let mut data = GameData::default();
    let mut race = PlayerRace::default();
    let mut class = PlayerClass::default();
    flag_on(&mut race.flags, OF_SIZE, OF_FREE_ACT);
    flag_on(&mut class.flags, OF_SIZE, OF_SEE_INVIS);
    data.player_races.push(race);
    data.classes.records.push(class);
    data.timed_effects.records = vec![TimedEffectData::default(); TMD_COUNT];
    data.timed_effects.records[TMD_FAST as usize].oflag_dup = OF_TELEPATHY;
    data.timed_effects.records[TMD_TRAPSAFE as usize].oflag_dup = OF_TELEPATHY;

    let mut player = Player {
        race: Some(PlayerRaceId(0)),
        r#class: Some(PlayerClassId(0)),
        lev: 29,
        timed: vec![0; TMD_COUNT],
        ..Player::default()
    };
    flag_on(&mut player.state.pflags, PF_SIZE, PF_BRAVERY_30);
    let mut flags = [0; OF_SIZE];
    flag_on(&mut flags, OF_SIZE, OF_TELEPATHY);
    player_flags(&data, &player, &mut flags);
    assert!(flag_has(&flags, OF_SIZE, OF_FREE_ACT));
    assert!(flag_has(&flags, OF_SIZE, OF_SEE_INVIS));
    assert!(!flag_has(&flags, OF_SIZE, OF_TELEPATHY));
    assert!(!flag_has(&flags, OF_SIZE, OF_PROT_FEAR));

    player.lev = 30;
    player_flags(&data, &player, &mut flags);
    assert!(flag_has(&flags, OF_SIZE, OF_PROT_FEAR));
    player.timed[TMD_TRAPSAFE as usize] = 1;
    player_flags_timed(&data, &player, &mut flags);
    assert!(!flag_has(&flags, OF_SIZE, OF_TELEPATHY));
    player.timed[TMD_FAST as usize] = 1;
    player_flags_timed(&data, &player, &mut flags);
    assert!(flag_has(&flags, OF_SIZE, OF_TELEPATHY));
    assert!(flag_has(&flags, OF_SIZE, OF_FREE_ACT));
}
