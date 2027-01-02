use std::ffi::CString;
use std::fmt::Write as _;

use angband::base::bitflag::flag_on;
use angband::data::gamedata::{GameData, GameSeeds};
use angband::game::paths::Paths;
use angband::list::mon_race_flags::{RF_BASH_DOOR, RF_MAX, RF_NEVER_MOVE, RF_OPEN_DOOR};
use angband::list::mon_spells::{RSF_BA_FIRE, RSF_BR_FIRE, RSF_HEAL};
use angband::list::mon_temp_flags::{MFLAG_CAMOUFLAGE, MFLAG_VISIBLE};
use angband::mon::lore::{
    lore_learn_flag_if_visible, lore_learn_flags_if_visible, lore_learn_spell,
    lore_learn_spell_if_visible,
};
use angband::mon::types::{Monster, MonsterBlow, MonsterLore, MonsterRace, MFLAG_SIZE};
use angband::player::types::Player;
use angband::types::misc::{MonsterRaceId, RF_SIZE, RSF_SIZE};
use angband::types::state::VariadicArg::Signed;

mod common;

fn encoded(flags: &[u8]) -> String {
    let mut result = String::with_capacity(flags.len() * 2);
    for flag in flags {
        write!(result, "{flag:02x}").unwrap();
    }
    result
}

#[test]
fn live_lore_observations_match_c_counts_knowledge_and_redraw() {
    let user = common::TempDir::new("m6-lore-observations");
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
    let (mut data, mut state) = GameData::load(&paths, GameSeeds::default()).unwrap();
    let blows = usize::from(data.constants.mon_blows_max);
    let mut race = MonsterRace {
        ridx: 1,
        freq_innate: 10,
        freq_spell: 10,
        blow: vec![MonsterBlow::default(); blows],
        ..MonsterRace::default()
    };
    flag_on(&mut race.flags, RF_SIZE, RF_OPEN_DOOR);
    flag_on(&mut race.flags, RF_SIZE, RF_BASH_DOOR);
    flag_on(&mut race.spell_flags, RSF_SIZE, RSF_BR_FIRE);
    flag_on(&mut race.spell_flags, RSF_SIZE, RSF_HEAL);
    data.monsters.records[1] = race;
    let race = &data.monsters.records[1];

    let mut rows = include_str!("fixtures/lore-observations.tsv").lines();
    assert_eq!(rows.next(), Some("profile\top\tinnate\tspell\tinnate_known\tspell_known\tall_known\tredraw\tflags\tspells"));
    for profile in 0..32 {
        for op in 0..8 {
            let mut monster = Monster {
                race: Some(MonsterRaceId(1)),
                ..Monster::default()
            };
            if profile & 1 != 0 {
                flag_on(&mut monster.mflag, MFLAG_SIZE, MFLAG_VISIBLE);
            }
            if profile & 8 != 0 {
                flag_on(&mut monster.mflag, MFLAG_SIZE, MFLAG_CAMOUFLAGE);
            }
            let mut player = Player::default();
            player.upkeep.monster_race = (profile & 2 != 0).then_some(MonsterRaceId(1));
            player.upkeep.redraw = 0x80;
            let cast = if profile & 16 != 0 {
                255
            } else {
                (data.constants.lore_cast_threshold - u16::from(profile & 1 == 0)) as u8
            };
            let complete = profile & 4 != 0;
            let mut lore = MonsterLore {
                blows: vec![MonsterBlow::default(); blows],
                blow_known: vec![false; blows],
                armour_known: complete,
                drop_known: complete,
                sleep_known: complete,
                innate_freq_known: complete,
                spell_freq_known: complete,
                cast_innate: cast,
                cast_spell: cast,
                ..MonsterLore::default()
            };
            if complete {
                flag_on(&mut lore.flags, RF_SIZE, RF_BASH_DOOR);
                if op != 4 && op != 6 {
                    flag_on(&mut lore.flags, RF_SIZE, RF_OPEN_DOOR);
                }
                if op != 0 && op != 2 {
                    flag_on(&mut lore.spell_flags, RSF_SIZE, RSF_BR_FIRE);
                }
                if op != 1 && op != 7 {
                    flag_on(&mut lore.spell_flags, RSF_SIZE, RSF_HEAL);
                }
            }
            if profile & 8 != 0 {
                if op == 0 || op == 2 {
                    flag_on(&mut lore.spell_flags, RSF_SIZE, RSF_BR_FIRE);
                }
                if op == 1 || op == 7 {
                    flag_on(&mut lore.spell_flags, RSF_SIZE, RSF_HEAL);
                }
                if op == 3 {
                    flag_on(&mut lore.spell_flags, RSF_SIZE, RSF_BA_FIRE);
                }
                if op == 4 || op == 6 {
                    flag_on(&mut lore.flags, RF_SIZE, RF_OPEN_DOOR);
                }
                if op == 5 || op == 6 {
                    flag_on(&mut lore.flags, RF_SIZE, RF_NEVER_MOVE);
                }
                if op == 6 {
                    flag_on(&mut lore.flags, RF_SIZE, RF_BASH_DOOR);
                }
            }
            match op {
                0 | 1 | 7 => lore_learn_spell(
                    &data,
                    &mut state,
                    Some(&mut lore),
                    Some(&mut player),
                    Some(race),
                    if op == 0 { RSF_BR_FIRE } else { RSF_HEAL },
                    op != 1,
                ),
                2 | 3 => lore_learn_spell_if_visible(
                    &data,
                    &mut state,
                    Some(&mut lore),
                    Some(&mut player),
                    Some(&monster),
                    if op == 2 { RSF_BR_FIRE } else { RSF_BA_FIRE },
                    true,
                ),
                4 | 5 => lore_learn_flag_if_visible(
                    &data,
                    &mut state,
                    Some(&mut lore),
                    Some(&mut player),
                    Some(&monster),
                    if op == 4 { RF_OPEN_DOOR } else { RF_NEVER_MOVE },
                ),
                6 => lore_learn_flags_if_visible(
                    &data,
                    &mut state,
                    Some(&mut lore),
                    Some(&mut player),
                    Some(&monster),
                    &[RF_OPEN_DOOR, RF_BASH_DOOR, RF_NEVER_MOVE, RF_MAX]
                        .map(|flag| Signed(i64::from(flag))),
                ),
                _ => unreachable!(),
            }
            let actual = format!(
                "{profile}\t{op}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                lore.cast_innate,
                lore.cast_spell,
                u8::from(lore.innate_freq_known),
                u8::from(lore.spell_freq_known),
                u8::from(lore.all_known),
                player.upkeep.redraw,
                encoded(&lore.flags),
                encoded(&lore.spell_flags),
            );
            assert_eq!(rows.next(), Some(actual.as_str()));
        }
    }
    assert_eq!(rows.next(), None);
}
