#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::util::create_mon_flag_mask;
use crate::base::bitflag::{
    flag_copy, flag_has, flag_inter, flag_is_equal, flag_is_subset, flag_on, flag_setall,
    flag_union, flag_wipe,
};
use crate::base::color::{COLOUR_BLUE, COLOUR_L_BLUE, COLOUR_RED};
use crate::base::textblock::{textblock_append, textblock_append_c, Textblock};
use crate::base::util::TextHooks;
use crate::data::lore::LoreTable;
use crate::list::mon_race_flags::{
    RF_DROP_GOOD, RF_DROP_GREAT, RF_FEMALE, RF_GROUP_AI, RF_MALE, RF_MAX, RF_ONLY_GOLD,
    RF_ONLY_ITEM, RF_UNIQUE,
};
use crate::mon::make::mon_create_drop_count;
use crate::mon::types::{MonsterDrop, MonsterLore, MonsterRace};
use crate::player::types::Player;
use crate::types::misc::{AngbandConstants, Bitflag, MonsterRaceId, RF_SIZE, RSF_SIZE};
use crate::types::state::{GameData, GameState, Rng, VariadicArg};
use std::ffi::CStr;

/// Request a recall redraw when the player is tracking this race.
fn mark_lore_redraw(player: Option<&mut Player>, race: &MonsterRace) {
    // src/player-calcs.h:PR_MONSTER:72.
    const PR_MONSTER: u32 = 0x00200000;
    if let Some(player) = player {
        if player.upkeep.monster_race == Some(MonsterRaceId(race.ridx)) {
            player.upkeep.redraw |= PR_MONSTER;
        }
    }
}

/// Refresh the properties inferred from recorded monster observations.
/// Port of `src/mon-lore.c:lore_update:598-700`.
pub fn lore_update(
    constants: &AngbandConstants,
    lore: Option<&mut MonsterLore>,
    p: Option<&mut Player>,
    race: Option<&MonsterRace>,
) {
    use crate::mon::types::MonsterFlagType::{
        RFT_DISP, RFT_DROP, RFT_GEN, RFT_MAX, RFT_OBV, RFT_RACE_A, RFT_RACE_N,
    };
    use crate::types::state::VariadicArg::Signed;
    use std::sync::OnceLock;

    let (Some(lore), Some(race)) = (lore, race) else {
        return;
    };
    static MASKS: OnceLock<([Bitflag; RF_SIZE], [Bitflag; RF_SIZE])> = OnceLock::new();
    let (obvious, obvious_at_death) = MASKS.get_or_init(|| {
        let mut obvious = [0; RF_SIZE];
        let mut obvious_at_death = [0; RF_SIZE];
        create_mon_flag_mask(
            &mut obvious,
            &[
                Signed(RFT_OBV as i64),
                Signed(RFT_DISP as i64),
                Signed(RFT_MAX as i64),
            ],
        );
        create_mon_flag_mask(
            &mut obvious_at_death,
            &[
                Signed(RFT_RACE_A as i64),
                Signed(RFT_RACE_N as i64),
                Signed(RFT_DROP as i64),
                Signed(RFT_GEN as i64),
                Signed(RFT_MAX as i64),
            ],
        );
        (obvious, obvious_at_death)
    });

    let mut fully_known = true;
    flag_union(&mut lore.flags, obvious, RF_SIZE);

    for (i, blow) in race
        .blow
        .iter()
        .take(usize::from(constants.mon_blows_max))
        .enumerate()
    {
        let observed = &mut lore.blows[i];
        if lore.blow_known[i] || observed.times_seen != 0 || lore.all_known {
            lore.blow_known[i] = true;
            observed.method = blow.method;
            observed.effect = blow.effect;
            observed.dice = blow.dice;
        } else {
            fully_known = false;
        }
    }

    if lore.tkills > 0 || lore.all_known {
        lore.armour_known = true;
        lore.drop_known = true;
        flag_union(&mut lore.flags, obvious_at_death, RF_SIZE);
    } else {
        fully_known = false;
    }

    if lore.all_known
        || lore.ignore == u8::MAX
        || i32::from(lore.wake) * i32::from(lore.wake) > race.sleep
        || (race.sleep == 0 && lore.tkills >= 10)
    {
        lore.sleep_known = true;
    } else {
        fully_known = false;
    }

    if u16::from(lore.cast_innate) > constants.lore_cast_threshold || lore.all_known {
        lore.innate_freq_known = true;
    } else if race.freq_innate != 0 {
        fully_known = false;
    }
    if u16::from(lore.cast_spell) > constants.lore_cast_threshold || lore.all_known {
        lore.spell_freq_known = true;
    } else if race.freq_spell != 0 {
        fully_known = false;
    }

    if lore.all_known {
        flag_setall(&mut lore.flags, RF_SIZE);
        flag_copy(&mut lore.spell_flags, &race.spell_flags, RSF_SIZE);
    } else if fully_known
        && flag_is_subset(&lore.flags, &race.flags, RF_SIZE)
        && flag_is_equal(&lore.spell_flags, &race.spell_flags, RSF_SIZE)
    {
        lore.all_known = true;
        lore.armour_known = true;
        lore.drop_known = true;
        lore.sleep_known = true;
        lore.innate_freq_known = true;
        lore.spell_freq_known = true;
    }

    mark_lore_redraw(p, race);
}

/// Learn about a monster's flag.
///
/// \param lore points to the lore record to be updated for what is learned.
/// \param p points to the player doing the learning.
/// \param race points to the struct monster_race describing the monster the
/// player is learning about.
/// \param flag is the race flag, from list-mon-race-flags.h, that the player
/// is learning.
///
/// Handles any side effects on the derived known fields in lore and marks
/// what needs to be redrawn in the user interface.
/// Port of `src/mon-lore.c:lore_learn_flag:362-379`.
pub fn lore_learn_flag(
    constants: &AngbandConstants,
    lore: Option<&mut MonsterLore>,
    p: Option<&mut Player>,
    race: Option<&MonsterRace>,
    flag: i32,
) {
    let (Some(lore), Some(race)) = (lore, race) else {
        return;
    };
    if flag_on(&mut lore.flags, RF_SIZE, flag) && flag_has(&race.flags, RF_SIZE, flag) {
        update_after_flag_learned(constants, lore, p, race);
    }
}

/// Learn about flags for a monster.
///
/// \param lore points to the lore record to be updated for what is learned.
/// \param p points to the player doing the learning.
/// \param race points to the struct monster_race describing the monster the
/// player is learning about.
///
/// The flags, from list-mon-race-flags.h, to be learned appear after race,
/// separated by commas and terminated with RF_MAX.  This can be a bit more
/// efficient than separate calls to lore_learn_flag().
///
/// Handles any side effects on the derived known fields in lore and marks
/// what needs to be redrawn in the user interface.
/// Port of `src/mon-lore.c:lore_learn_flags:396-420`.
pub fn lore_learn_flags(
    game_data: &GameData,
    _game_state: &mut GameState,
    lore: Option<&mut MonsterLore>,
    p: Option<&mut Player>,
    race: Option<&MonsterRace>,
    args: &[VariadicArg],
) {
    let (Some(lore), Some(race)) = (lore, race) else {
        return;
    };
    let mut learned = false;
    for arg in args {
        let flag = match arg {
            VariadicArg::Signed(value) => *value as i32,
            VariadicArg::Unsigned(value) => *value as i32,
            _ => panic!("a monster race flag argument must be an integer"),
        };
        if flag == RF_MAX {
            break;
        }
        learned |= flag_on(&mut lore.flags, RF_SIZE, flag) && flag_has(&race.flags, RF_SIZE, flag);
    }
    if learned {
        update_after_flag_learned(&game_data.constants, lore, p, race);
    }
}

/// Record in the lore that a player observed a monster's melee attack.
///
/// \param lore is the lore record for the type of monster that attacked.
/// \param blow_index is the index for the blow.  It must be greater than
/// or equal to zero and less than z_info->mon_blows_max.
/// \return true if something was learned and lore_update() should be called
/// on the lore record.  Otherwise, return false.
/// Port of `src/mon-lore.c:lore_record_blow:495-507`.
pub fn lore_record_blow(
    game_data: &GameData,
    lore: Option<&mut MonsterLore>,
    blow_index: i32,
) -> bool {
    assert!((0..i32::from(game_data.constants.mon_blows_max)).contains(&blow_index));
    let Some(lore) = lore else {
        return false;
    };
    let seen = &mut lore.blows[blow_index as usize].times_seen;
    let first = *seen == 0;
    *seen = seen.saturating_add(1);
    first
}

/// Record in the lore that a player died due to a monster.
///
/// \param lore is the lore record for the type of monster that killed the
/// player.
/// \param p is the player that was killed.
/// \param race points to the race record for the monster that was killed.
/// Port of `src/mon-lore.c:lore_record_player_death:518-527`.
pub fn lore_record_player_death(
    lore: Option<&mut MonsterLore>,
    p: Option<&mut Player>,
    race: Option<&MonsterRace>,
) {
    let (Some(lore), Some(race)) = (lore, race) else {
        return;
    };
    if lore.deaths < u16::MAX {
        lore.deaths += 1;
        mark_lore_redraw(p, race);
    }
}

/// Record in the lore that a player killed a monster.
///
/// \param lore is the lore record for the type of monster that was killed
/// by the player.
/// \param p is the player that killed the monster.
/// \param race points to the race record for the monster that was killed.
/// Port of `src/mon-lore.c:lore_record_player_victory:538-566`.
pub fn lore_record_player_victory(
    game_data: &GameData,
    _game_state: &mut GameState,
    lore: Option<&mut MonsterLore>,
    p: Option<&mut Player>,
    race: Option<&MonsterRace>,
) {
    let (Some(lore), Some(race)) = (lore, race) else {
        return;
    };
    let personal_kill_count_changed = lore.pkills < u16::MAX;
    let total_kill_count_changed = lore.tkills < u16::MAX;
    lore.pkills = lore.pkills.saturating_add(1);
    if lore.tkills == 0 {
        lore.tkills = 1;
        lore_update(&game_data.constants, Some(lore), p, Some(race));
    } else {
        lore.tkills = lore.tkills.saturating_add(1);
        if personal_kill_count_changed || total_kill_count_changed {
            mark_lore_redraw(p, race);
        }
    }
}

/// Record in the lore that a player sighted a monster.
///
/// \param lore is the lore record for the type of monster seen by the player.
/// \param p is the player of interest.
/// \param race points to the race record for the monster seen.
/// Port of `src/mon-lore.c:lore_record_sighting:576-586`.
pub fn lore_record_sighting(
    constants: &AngbandConstants,
    lore: Option<&mut MonsterLore>,
    p: Option<&mut Player>,
    race: Option<&MonsterRace>,
) {
    let Some(lore) = lore else {
        return;
    };
    lore.sights = lore.sights.saturating_add(1);
    if lore.sights == 1 {
        lore_update(constants, Some(lore), p, race);
    }
}

/// Determine whether the monster is fully known
///
/// \param lore points to the lore record to inspect for the monster.
/// \param race points to the race of the monster.
/// Port of `src/mon-lore.c:lore_is_fully_known:794-836`.
pub fn lore_is_fully_known(
    constants: &AngbandConstants,
    lore: Option<&MonsterLore>,
    race: Option<&MonsterRace>,
) -> bool {
    let (Some(lore), Some(race)) = (lore, race) else {
        return false;
    };
    if lore.all_known {
        return true;
    }
    if !lore.armour_known
        || (!lore.spell_freq_known && race.freq_spell != 0)
        || (!lore.innate_freq_known && race.freq_innate != 0)
        || !lore.drop_known
        || !lore.sleep_known
    {
        return false;
    }
    for (index, _) in race
        .blow
        .iter()
        .take(usize::from(constants.mon_blows_max))
        .take_while(|blow| blow.method.is_some())
        .enumerate()
    {
        if !lore.blow_known.get(index).copied().unwrap_or(false) {
            return false;
        }
    }
    flag_is_subset(&lore.flags, &race.flags, RF_SIZE)
        && flag_is_equal(&lore.spell_flags, &race.spell_flags, RSF_SIZE)
}

/// Copies into `flags` the flags of the given monster race that are known
/// to the given lore structure (usually the player's knowledge).
///
/// Known flags will be 1 for present, or 0 for not present. Unknown flags
/// will always be 0.
/// Port of `src/mon-lore.c:monster_flags_known:903-908`.
pub fn monster_flags_known(
    lore: Option<&MonsterLore>,
    race: Option<&MonsterRace>,
    flags: &mut [Bitflag],
) {
    let (Some(lore), Some(race)) = (lore, race) else {
        flag_wipe(flags, RF_SIZE);
        return;
    };
    flag_copy(flags, &race.flags, RF_SIZE);
    flag_inter(flags, &lore.flags, RF_SIZE);
}

/// Append the monster race description to a textblock.
///
/// \param tb is the textblock we are adding to.
/// \param race is the monster race we are describing.
/// Port of `src/mon-lore.c:lore_append_flavor:1306-1311`.
pub fn lore_append_flavor(tb: Option<&mut Textblock>, race: Option<&MonsterRace>) {
    let (Some(tb), Some(race)) = (tb, race) else {
        return;
    };
    let flavor = race.text.as_ref().map_or(VariadicArg::Pointer(0), |text| {
        VariadicArg::Text(text.clone())
    });
    textblock_append(tb, &TextHooks::default(), c"%s\n", &[flavor]);
}

/// Get the lore record for this monster race, if its slot exists.
/// Port of `src/mon-lore.c:get_lore:2137-2141`.
pub fn get_lore(lore: &mut LoreTable, race: MonsterRaceId) -> Option<&mut MonsterLore> {
    lore.records.get_mut(race.0 as usize)
}

/// Record observed treasure and make newly observed flags visible in tracked recall.
/// Port of `src/mon-lore.c:lore_treasure:853-894`.
pub fn lore_treasure(
    data: &GameData,
    table: &mut LoreTable,
    rng: &mut Rng,
    player: Option<&mut Player>,
    monster: Option<&crate::mon::types::Monster>,
    num_item: i32,
    num_gold: i32,
) {
    let Some(race_id) = monster.and_then(|monster| monster.race) else {
        return;
    };
    let Some(lore) = get_lore(table, race_id) else {
        return;
    };

    assert!(num_item >= 0);
    assert!(num_gold >= 0);
    if num_item > i32::from(lore.drop_item) {
        lore.drop_item = num_item as u8;
    }
    if num_gold > i32::from(lore.drop_gold) {
        lore.drop_gold = num_gold as u8;
    }

    let mut learned = flag_on(&mut lore.flags, RF_SIZE, RF_DROP_GOOD);
    learned |= flag_on(&mut lore.flags, RF_SIZE, RF_DROP_GREAT);
    if num_item != 0 && lore.drop_gold == 0 && rng.one_in_(4) {
        learned |= flag_on(&mut lore.flags, RF_SIZE, RF_ONLY_ITEM);
    }
    if num_gold != 0 && lore.drop_item == 0 && rng.one_in_(4) {
        learned |= flag_on(&mut lore.flags, RF_SIZE, RF_ONLY_GOLD);
    }

    if let Some(race) = data
        .monsters
        .records
        .get(race_id.0 as usize)
        .filter(|_| learned)
    {
        mark_lore_redraw(player, race);
    }
}

#[cfg(test)]
#[test]
fn lore_treasure_matches_pinned_c() {
    use crate::mon::types::Monster;

    let mut data = GameData::default();
    data.monsters.records = vec![
        MonsterRace::default(),
        MonsterRace {
            ridx: 1,
            ..MonsterRace::default()
        },
    ];
    let monster = Monster {
        race: Some(MonsterRaceId(1)),
        original_race: Some(MonsterRaceId(0)),
        ..Monster::default()
    };
    let flags = [
        RF_DROP_GOOD,
        RF_DROP_GREAT,
        RF_ONLY_ITEM,
        RF_ONLY_GOLD,
        RF_UNIQUE,
    ];
    let mut cases = include_str!("../../../parity/tests/fixtures/lore-treasure.tsv").lines();
    assert_eq!(
        cases.next(),
        Some("tracking\tseed\titem\tgold\told_item\told_gold\tknown\tnew_item\tnew_gold\tflags\tredraw\trng\tother_sights"),
    );
    for row in cases {
        let values: Vec<u32> = row
            .split('\t')
            .map(|value| value.parse().unwrap())
            .collect();
        let [tracking, seed, item, gold, old_item, old_gold, known, new_item, new_gold, expected, redraw, random, other_sights] =
            values.as_slice()
        else {
            panic!("invalid lore treasure row {row}");
        };
        let mut table = LoreTable {
            records: vec![
                MonsterLore {
                    sights: 99,
                    ..MonsterLore::default()
                },
                MonsterLore {
                    drop_item: *old_item as u8,
                    drop_gold: *old_gold as u8,
                    ..MonsterLore::default()
                },
            ],
            ..LoreTable::default()
        };
        for (index, flag) in flags.into_iter().enumerate() {
            if known & (1 << index) != 0 {
                flag_on(&mut table.records[1].flags, RF_SIZE, flag);
            }
        }
        let mut rng = Rng::default();
        rng.rand_quick = true;
        rng.rand_value = *seed;
        let mut player = Player::default();
        player.upkeep.redraw = 0x80;
        player.upkeep.monster_race = match tracking {
            1 => Some(MonsterRaceId(1)),
            2 => Some(MonsterRaceId(0)),
            _ => None,
        };

        lore_treasure(
            &data,
            &mut table,
            &mut rng,
            Some(&mut player),
            Some(&monster),
            *item as i32,
            *gold as i32,
        );

        let observed = &table.records[1];
        let learned = flags
            .into_iter()
            .enumerate()
            .fold(0, |mask, (index, flag)| {
                mask | (u32::from(flag_has(&observed.flags, RF_SIZE, flag)) << index)
            });
        assert_eq!(u32::from(observed.drop_item), *new_item, "{row}");
        assert_eq!(u32::from(observed.drop_gold), *new_gold, "{row}");
        assert_eq!(learned, *expected, "{row}");
        assert_eq!(player.upkeep.redraw, *redraw, "{row}");
        assert_eq!(rng.rand_value, *random, "{row}");
        assert_eq!(u32::from(table.records[0].sights), *other_sights, "{row}");
    }
}

fn update_after_flag_learned(
    constants: &AngbandConstants,
    lore: &mut MonsterLore,
    p: Option<&mut Player>,
    race: &MonsterRace,
) {
    if flag_is_subset(&lore.flags, &race.flags, RF_SIZE)
        && lore_is_fully_known(constants, Some(lore), Some(race))
    {
        lore.all_known = true;
        lore_update(constants, Some(lore), p, Some(race));
    } else {
        mark_lore_redraw(p, race);
    }
}

#[cfg(test)]
use crate::base::color::COLOUR_WHITE;
#[cfg(test)]
use crate::base::textblock::{textblock_attrs, textblock_new, textblock_text};
#[cfg(test)]
use crate::list::mon_race_flags::{RF_COLD_BLOOD, RF_INVISIBLE, RF_MULTIPLY};
#[cfg(test)]
use crate::list::mon_spells::RSF_BLINK;
#[cfg(test)]
use crate::mon::types::{BlowMethodId, MonsterBlow};

#[test]
fn lore_lookup_mutates_the_selected_slot() {
    let mut table = LoreTable {
        records: vec![MonsterLore::default(); 2],
        ..LoreTable::default()
    };
    get_lore(&mut table, MonsterRaceId(1)).unwrap().sights = 12;

    assert_eq!(table.records[0].sights, 0);
    assert_eq!(table.records[1].sights, 12);
    assert!(get_lore(&mut table, MonsterRaceId(2)).is_none());
}

#[test]
fn first_sighting_refreshes_obvious_knowledge_and_saturates() {
    let constants = AngbandConstants::default();
    let mut race = MonsterRace {
        ridx: 2,
        ..MonsterRace::default()
    };
    flag_on(&mut race.flags, RF_SIZE, RF_UNIQUE);
    flag_on(&mut race.flags, RF_SIZE, RF_INVISIBLE);
    let mut lore = MonsterLore::default();
    let mut player = Player::default();
    player.upkeep.monster_race = Some(MonsterRaceId(race.ridx));

    lore_record_sighting(&constants, Some(&mut lore), Some(&mut player), Some(&race));
    assert_eq!(lore.sights, 1);
    assert!(flag_has(&lore.flags, RF_SIZE, RF_UNIQUE));
    assert!(!flag_has(&lore.flags, RF_SIZE, RF_INVISIBLE));
    assert_eq!(player.upkeep.redraw, 0x00200000);

    player.upkeep.redraw = 0;
    lore.sights = u16::MAX - 1;
    for _ in 0..2 {
        lore_record_sighting(&constants, Some(&mut lore), Some(&mut player), Some(&race));
    }
    assert_eq!(lore.sights, u16::MAX);
    assert_eq!(player.upkeep.redraw, 0);
}

#[test]
fn observed_absence_does_not_disclose_a_flag_or_request_redraw() {
    let constants = AngbandConstants::default();
    let mut race = MonsterRace {
        ridx: 2,
        ..MonsterRace::default()
    };
    flag_on(&mut race.flags, RF_SIZE, RF_INVISIBLE);
    flag_on(&mut race.flags, RF_SIZE, RF_MULTIPLY);
    let mut lore = MonsterLore::default();
    let mut player = Player::default();
    player.upkeep.monster_race = Some(MonsterRaceId(race.ridx));

    lore_learn_flag(
        &constants,
        Some(&mut lore),
        Some(&mut player),
        Some(&race),
        RF_COLD_BLOOD,
    );
    assert!(flag_has(&lore.flags, RF_SIZE, RF_COLD_BLOOD));
    assert_eq!(player.upkeep.redraw, 0);

    for expected_redraw in [0x00200000, 0] {
        player.upkeep.redraw = 0;
        lore_learn_flag(
            &constants,
            Some(&mut lore),
            Some(&mut player),
            Some(&race),
            RF_INVISIBLE,
        );
        assert_eq!(player.upkeep.redraw, expected_redraw);
    }

    let mut known = [0; RF_SIZE];
    monster_flags_known(Some(&lore), Some(&race), &mut known);
    assert!(flag_has(&known, RF_SIZE, RF_INVISIBLE));
    assert!(!flag_has(&known, RF_SIZE, RF_COLD_BLOOD));
    assert!(!flag_has(&known, RF_SIZE, RF_MULTIPLY));
}

#[test]
fn learning_multiple_flags_applies_the_whole_list_before_refreshing() {
    let mut data = GameData::default();
    data.constants.mon_blows_max = 0;
    let mut race = MonsterRace::default();
    flag_on(&mut race.flags, RF_SIZE, RF_INVISIBLE);
    flag_on(&mut race.flags, RF_SIZE, RF_MULTIPLY);
    let mut lore = MonsterLore {
        armour_known: true,
        drop_known: true,
        sleep_known: true,
        ..MonsterLore::default()
    };

    lore_learn_flags(
        &data,
        &mut GameState::default(),
        Some(&mut lore),
        None,
        Some(&race),
        &[
            VariadicArg::Signed(i64::from(RF_INVISIBLE)),
            VariadicArg::Signed(i64::from(RF_MULTIPLY)),
            VariadicArg::Signed(i64::from(RF_MAX)),
            VariadicArg::Signed(i64::from(i32::MAX)),
        ],
    );

    assert!(lore.all_known);
    assert!(flag_has(&lore.flags, RF_SIZE, RF_INVISIBLE));
    assert!(flag_has(&lore.flags, RF_SIZE, RF_MULTIPLY));
}

#[test]
fn full_knowledge_requires_observed_blows_and_casting() {
    let constants = AngbandConstants {
        mon_blows_max: 2,
        ..AngbandConstants::default()
    };
    let mut race = MonsterRace {
        freq_spell: 20,
        blow: vec![
            MonsterBlow {
                method: Some(BlowMethodId(1)),
                ..MonsterBlow::default()
            },
            MonsterBlow::default(),
        ],
        ..MonsterRace::default()
    };
    flag_on(&mut race.flags, RF_SIZE, RF_INVISIBLE);
    flag_on(&mut race.spell_flags, RSF_SIZE, RSF_BLINK);
    let mut lore = MonsterLore {
        armour_known: true,
        drop_known: true,
        sleep_known: true,
        blow_known: vec![false; 2],
        ..MonsterLore::default()
    };
    assert!(!lore_is_fully_known(&constants, Some(&lore), Some(&race)));

    lore.spell_freq_known = true;
    flag_on(&mut lore.spell_flags, RSF_SIZE, RSF_BLINK);
    flag_on(&mut lore.flags, RF_SIZE, RF_INVISIBLE);
    assert!(!lore_is_fully_known(&constants, Some(&lore), Some(&race)));

    lore.blow_known[0] = true;
    assert!(lore_is_fully_known(&constants, Some(&lore), Some(&race)));
    assert!(!lore.blow_known[1]);
    assert!(!lore.innate_freq_known);
}

#[test]
fn combat_observations_preserve_numeric_bounds() {
    let mut data = GameData::default();
    data.constants.mon_blows_max = 1;
    let race = MonsterRace::default();
    let mut lore = MonsterLore {
        blows: vec![MonsterBlow::default()],
        ..MonsterLore::default()
    };
    assert!(lore_record_blow(&data, Some(&mut lore), 0));
    assert_eq!(lore.blows[0].times_seen, 1);
    lore.blows[0].times_seen = i32::MAX;
    assert!(!lore_record_blow(&data, Some(&mut lore), 0));
    assert_eq!(lore.blows[0].times_seen, i32::MAX);

    lore.deaths = u16::MAX - 1;
    for _ in 0..2 {
        lore_record_player_death(Some(&mut lore), None, Some(&race));
    }
    assert_eq!(lore.deaths, u16::MAX);

    let mut state = GameState::default();
    lore_record_player_victory(&data, &mut state, Some(&mut lore), None, Some(&race));
    assert_eq!((lore.pkills, lore.tkills), (1, 1));
    assert!(lore.armour_known && lore.drop_known);
    lore.pkills = u16::MAX;
    lore.tkills = u16::MAX;
    lore_record_player_victory(&data, &mut state, Some(&mut lore), None, Some(&race));
    assert_eq!((lore.pkills, lore.tkills), (u16::MAX, u16::MAX));
}

#[test]
fn synthetic_flavor_uses_the_captured_textblock_structure() {
    let race = MonsterRace {
        text: Some(c"Synthetic field note.".to_owned()),
        ..MonsterRace::default()
    };
    let mut text = textblock_new();
    lore_append_flavor(Some(&mut text), Some(&race));

    let wide = textblock_text(&text);
    assert_eq!(wide.iter().position(|&ch| ch == 0), Some(22));
    for (&ch, &byte) in wide.iter().zip(b"Synthetic field note.\n") {
        assert_eq!(ch, i32::from(byte));
    }
    assert!(textblock_attrs(&text)[..22]
        .iter()
        .all(|&attr| attr == COLOUR_WHITE));
}

/// Port of `src/mon-lore.c:lore_describe_awareness:918-949`.
fn lore_describe_awareness(sleep: i16) -> &'static CStr {
    const DESCRIPTIONS: [(i16, &CStr); 10] = [
        (200, c"prefers to ignore"),
        (95, c"pays very little attention to"),
        (75, c"pays little attention to"),
        (45, c"tends to overlook"),
        (25, c"takes quite a while to see"),
        (10, c"takes a while to see"),
        (5, c"is fairly observant of"),
        (3, c"is observant of"),
        (1, c"is very observant of"),
        (0, c"is vigilant for"),
    ];
    DESCRIPTIONS
        .iter()
        .find_map(|&(threshold, text)| (sleep > threshold).then_some(text))
        .unwrap_or(c"is ever vigilant for")
}

/// Ports `src/mon-lore.c:lore_monster_sex:1055-1063` and
/// `src/mon-lore.c:lore_pronoun_nominative:1075-1092`.
fn lore_pronouns(race: &MonsterRace) -> (&'static CStr, &'static CStr) {
    if flag_has(&race.flags, RF_SIZE, RF_FEMALE) {
        (c"She", c"she")
    } else if flag_has(&race.flags, RF_SIZE, RF_MALE) {
        (c"He", c"he")
    } else {
        (c"It", c"it")
    }
}

/// Append the known alertness and hearing range.
/// Port of `src/mon-lore.c:lore_append_awareness:1820-1838`.
pub fn lore_append_awareness(
    tb: Option<&mut Textblock>,
    race: Option<&MonsterRace>,
    lore: Option<&MonsterLore>,
    known_flags: &mut [Bitflag],
) {
    let (Some(tb), Some(race), Some(lore)) = (tb, race, lore) else {
        return;
    };
    if !lore.sleep_known {
        return;
    }

    let (subject, lower_subject) = lore_pronouns(race);
    let hooks = TextHooks::default();
    textblock_append(
        tb,
        &hooks,
        c"%s %s intruders, which %s may notice from ",
        &[
            VariadicArg::Text(subject.into()),
            VariadicArg::Text(lore_describe_awareness(race.sleep as i16).into()),
            VariadicArg::Text(lower_subject.into()),
        ],
    );
    textblock_append_c(
        tb,
        &hooks,
        COLOUR_L_BLUE,
        c"%d",
        &[VariadicArg::Signed(10 * i64::from(race.hearing))],
    );
    textblock_append(tb, &hooks, c" feet.  ", &[]);
}

/// Append the presence of companions and known pack behaviour.
/// Port of `src/mon-lore.c:lore_append_friends:1850-1867`.
pub fn lore_append_friends(
    tb: Option<&mut Textblock>,
    race: Option<&MonsterRace>,
    lore: Option<&MonsterLore>,
    known_flags: &mut [Bitflag],
) {
    let (Some(tb), Some(race), Some(_)) = (tb, race, lore) else {
        return;
    };
    if race.friends.is_none() && race.friends_base.is_none() {
        return;
    }

    let (subject, _) = lore_pronouns(race);
    let hooks = TextHooks::default();
    textblock_append(
        tb,
        &hooks,
        c"%s may appear with other monsters",
        &[VariadicArg::Text(subject.into())],
    );
    if flag_has(known_flags, RF_SIZE, RF_GROUP_AI) {
        textblock_append(tb, &hooks, c" and hunts in packs", &[]);
    }
    textblock_append(tb, &hooks, c".  ", &[]);
}

/// Disclose all of a race's lore without requesting a UI redraw.
/// Port of `src/mon-lore.c:cheat_monster_lore:708-717`.
pub fn cheat_monster_lore(
    game_data: &GameData,
    _game_state: &mut GameState,
    lore: Option<&mut MonsterLore>,
    race: Option<&MonsterRace>,
) {
    let lore = lore.expect("a lore record");
    let race = race.expect("a monster race");
    lore.all_known = true;
    lore_update(&game_data.constants, Some(lore), None, Some(race));
}

/// Disclose the lore of the monster's current race.
/// Port of `src/mon-lore.c:lore_do_probe:780-786`.
pub fn lore_do_probe(
    game_data: &GameData,
    game_state: &mut GameState,
    player: Option<&mut Player>,
    monster: Option<&crate::mon::types::Monster>,
) {
    let Some(race_id) = monster.and_then(|monster| monster.race) else {
        return;
    };
    let Some(race) = game_data.monsters.records.get(race_id.0 as usize) else {
        return;
    };
    let Some(lore) = get_lore(&mut game_state.lore, race_id) else {
        return;
    };
    lore.all_known = true;
    lore_update(&game_data.constants, Some(lore), player, Some(race));
}

#[test]
fn lore_probing_matches_pinned_c_on_the_current_race() {
    use std::fmt::Write as _;

    use crate::list::mon_spells::{RSF_BLINK, RSF_HEAL};
    use crate::mon::types::Monster;
    use crate::types::misc::RandomValue;

    let fixture = include_str!("../../../parity/tests/fixtures/lore-probe.tsv");
    let mut cases = 0;
    for row in fixture.lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let current: u32 = fields[0].parse().unwrap();
        let tracking: u32 = fields[1].parse().unwrap();
        let known = fields[2] == "1";
        let other = 1 - current;
        let mut game_data = GameData::default();
        game_data.constants.mon_blows_max = 2;
        let mut game_state = GameState::default();
        for (index, spell) in [RSF_HEAL, RSF_BLINK].into_iter().enumerate() {
            let blow = |base| MonsterBlow {
                dice: RandomValue {
                    base,
                    ..RandomValue::default()
                },
                ..MonsterBlow::default()
            };
            let mut race = MonsterRace {
                ridx: index as u32,
                blow: vec![blow(3 + index as i32), blow(5 + index as i32)],
                ..MonsterRace::default()
            };
            flag_on(&mut race.spell_flags, RSF_SIZE, spell);
            game_data.monsters.records.push(race);
            game_state.lore.records.push(MonsterLore {
                sights: 10 + index as u16,
                blows: vec![
                    MonsterBlow {
                        times_seen: 2 + index as i32,
                        ..MonsterBlow::default()
                    },
                    MonsterBlow::default(),
                ],
                blow_known: vec![false; 2],
                all_known: known && index == current as usize,
                ..MonsterLore::default()
            });
        }
        let monster = Monster {
            race: Some(MonsterRaceId(current)),
            original_race: Some(MonsterRaceId(other)),
            ..Monster::default()
        };
        let mut player = Player::default();
        player.upkeep.redraw = 0x80;
        player.upkeep.monster_race = match tracking {
            1 => Some(MonsterRaceId(current)),
            2 => Some(MonsterRaceId(other)),
            _ => None,
        };
        lore_do_probe(
            &game_data,
            &mut game_state,
            (tracking != 3).then_some(&mut player),
            Some(&monster),
        );
        let lore = &game_state.lore.records[current as usize];
        let unrelated = &game_state.lore.records[other as usize];
        let mut actual = format!(
            "{}\t{}\t{}\t{}\t{}\t",
            player.upkeep.redraw,
            lore.sights,
            unrelated.sights,
            i32::from(lore.all_known),
            i32::from(unrelated.all_known)
        );
        for value in [
            lore.armour_known,
            lore.drop_known,
            lore.sleep_known,
            lore.innate_freq_known,
            lore.spell_freq_known,
        ] {
            write!(actual, "{}", u8::from(value)).unwrap();
        }
        write!(
            actual,
            "\t{}{}\t{}\t{}\t{}\t",
            u8::from(lore.blow_known[0]),
            u8::from(lore.blow_known[1]),
            lore.blows[0].dice.base,
            lore.blows[1].dice.base,
            lore.blows[0].times_seen
        )
        .unwrap();
        for flag in lore.flags {
            write!(actual, "{flag:02x}").unwrap();
        }
        actual.push('\t');
        for flag in lore.spell_flags {
            write!(actual, "{flag:02x}").unwrap();
        }
        assert_eq!(actual, fields[3..].join("\t"), "{row}");
        cases += 1;
    }
    assert_eq!(cases, 16);
}

/// Append remembered fights and victories against this race.
/// Port of `src/mon-lore.c:lore_append_kills:1230-1298`.
pub fn lore_append_kills(
    tb: Option<&mut Textblock>,
    race: Option<&MonsterRace>,
    lore: Option<&MonsterLore>,
    known_flags: &[Bitflag],
) {
    let (Some(tb), Some(race), Some(lore)) = (tb, race, lore) else {
        return;
    };
    let hooks = TextHooks::default();
    let (subject, lower_subject) = lore_pronouns(race);
    if flag_has(known_flags, RF_SIZE, RF_UNIQUE) {
        let dead = race.max_num == 0;
        if lore.deaths != 0 {
            textblock_append(
                tb,
                &hooks,
                c"%s has slain %d of your ancestors",
                &[
                    VariadicArg::Text(subject.into()),
                    VariadicArg::Signed(i64::from(lore.deaths)),
                ],
            );
            if dead {
                textblock_append(tb, &hooks, c", but you have taken revenge!  ", &[]);
            } else {
                let agreement = if lore.deaths == 1 {
                    c"remains"
                } else {
                    c"remain"
                };
                textblock_append(
                    tb,
                    &hooks,
                    c", who %s unavenged.  ",
                    &[VariadicArg::Text(agreement.into())],
                );
            }
        } else if dead {
            textblock_append(tb, &hooks, c"You have slain this foe.  ", &[]);
        } else {
            return;
        }
    } else if lore.deaths != 0 {
        let agreement = if lore.deaths == 1 { c"has" } else { c"have" };
        textblock_append(
            tb,
            &hooks,
            c"%d of your ancestors %s been killed by this creature, ",
            &[
                VariadicArg::Signed(i64::from(lore.deaths)),
                VariadicArg::Text(agreement.into()),
            ],
        );
        if lore.pkills != 0 {
            textblock_append(
                tb,
                &hooks,
                c"and you have exterminated at least %d of the creatures.  ",
                &[VariadicArg::Signed(i64::from(lore.pkills))],
            );
        } else if lore.tkills != 0 {
            textblock_append(
                tb,
                &hooks,
                c"and your ancestors have exterminated at least %d of the creatures.  ",
                &[VariadicArg::Signed(i64::from(lore.tkills))],
            );
        } else {
            textblock_append_c(
                tb,
                &hooks,
                COLOUR_RED,
                c"and %s is not ever known to have been defeated.  ",
                &[VariadicArg::Text(lower_subject.into())],
            );
        }
    } else if lore.pkills != 0 {
        textblock_append(
            tb,
            &hooks,
            c"You have killed at least %d of these creatures.  ",
            &[VariadicArg::Signed(i64::from(lore.pkills))],
        );
    } else if lore.tkills != 0 {
        textblock_append(
            tb,
            &hooks,
            c"Your ancestors have killed at least %d of these creatures.  ",
            &[VariadicArg::Signed(i64::from(lore.tkills))],
        );
    } else {
        textblock_append(tb, &hooks, c"No battles to the death are recalled.  ", &[]);
    }
    textblock_append(tb, &hooks, c"\n", &[]);
}

/// Append the race's experience reward at the player's current level.
/// Port of `src/mon-lore.c:lore_append_exp:1483-1541`.
pub fn lore_append_exp(
    player: &Player,
    tb: Option<&mut Textblock>,
    race: Option<&MonsterRace>,
    lore: Option<&MonsterLore>,
    known_flags: &mut [Bitflag],
) {
    let (Some(tb), Some(race), Some(_)) = (tb, race, lore) else {
        return;
    };
    if race.rarity == 0 {
        return;
    }
    let hooks = TextHooks::default();
    let intro = if flag_has(known_flags, RF_SIZE, RF_UNIQUE) {
        c"Killing this creature is worth "
    } else {
        c"A kill of this creature is worth "
    };
    textblock_append(tb, &hooks, intro, &[]);

    let level = i64::from(player.lev);
    let raw = i64::from(race.mexp) * i64::from(race.level);
    let integer = raw / level;
    let fraction = (raw % level * 1000 / level + 5) / 10;
    let display = if fraction == 0 {
        format!("{integer}")
    } else {
        format!("{integer}.{fraction:02}")
    };
    let unit = if integer == 1 && fraction == 0 {
        c""
    } else {
        c"s"
    };
    textblock_append_c(
        tb,
        &hooks,
        COLOUR_BLUE,
        c"%s point%s",
        &[
            VariadicArg::Text(std::ffi::CString::new(display).expect("ASCII experience")),
            VariadicArg::Text(unit.into()),
        ],
    );

    let ordinal = match (level / 10, level % 10) {
        (1, _) => c"th",
        (_, 1) => c"st",
        (_, 2) => c"nd",
        (_, 3) => c"rd",
        _ => c"th",
    };
    let article = if matches!(level, 8 | 11 | 18) {
        c"an"
    } else {
        c"a"
    };
    textblock_append(
        tb,
        &hooks,
        c" for %s %u%s level character.  ",
        &[
            VariadicArg::Text(article.into()),
            VariadicArg::Unsigned(level as u64),
            VariadicArg::Text(ordinal.into()),
        ],
    );
}

#[test]
fn lore_combat_clauses_match_pinned_c_text_and_colors() {
    fn hex(bytes: impl Iterator<Item = u8>) -> String {
        use std::fmt::Write as _;
        let mut result = String::new();
        for byte in bytes {
            write!(result, "{byte:02x}").unwrap();
        }
        if result.is_empty() {
            result.push('-');
        }
        result
    }

    let fixture = include_str!("../../../parity/tests/fixtures/monster-lore-combat.tsv");
    for row in fixture.lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let number = |column: usize| fields[column].parse::<i32>().unwrap();
        let mut race = MonsterRace {
            max_num: u8::from(number(3) == 0),
            level: number(8),
            mexp: number(9),
            rarity: number(10),
            ..MonsterRace::default()
        };
        let sex = number(1);
        if sex & 1 != 0 {
            flag_on(&mut race.flags, RF_SIZE, RF_MALE);
        }
        if sex & 2 != 0 {
            flag_on(&mut race.flags, RF_SIZE, RF_FEMALE);
        }
        let mut known = [0; RF_SIZE];
        if number(2) != 0 {
            flag_on(&mut known, RF_SIZE, RF_UNIQUE);
        }
        let lore = MonsterLore {
            deaths: number(4) as u16,
            pkills: number(5) as u16,
            tkills: number(6) as u16,
            ..MonsterLore::default()
        };
        let mut tb = textblock_new();
        if number(0) != 0 {
            lore_append_kills(Some(&mut tb), Some(&race), Some(&lore), &known);
        } else {
            let player = Player {
                lev: number(7) as i16,
                ..Player::default()
            };
            lore_append_exp(&player, Some(&mut tb), Some(&race), Some(&lore), &mut known);
        }
        let text = textblock_text(&tb);
        let text = &text[..text.iter().position(|&ch| ch == 0).unwrap()];
        let attrs = &textblock_attrs(&tb)[..text.len()];
        assert_eq!(hex(text.iter().map(|&ch| ch as u8)), fields[11], "{row}");
        assert_eq!(hex(attrs.iter().copied()), fields[12], "{row}");
    }
}

#[test]
fn spoiler_disclosure_refreshes_a_copy_of_the_tracked_lore() {
    let mut race = MonsterRace::default();
    flag_on(&mut race.flags, RF_SIZE, RF_UNIQUE);
    flag_on(&mut race.spell_flags, RSF_SIZE, RSF_BLINK);
    let mut state = GameState::default();
    state.lore.records.push(MonsterLore::default());
    let mut spoiler = state.lore.records[0].clone();
    cheat_monster_lore(
        &GameData::default(),
        &mut state,
        Some(&mut spoiler),
        Some(&race),
    );
    assert!(spoiler.all_known && spoiler.armour_known && spoiler.drop_known);
    assert!(spoiler.sleep_known && spoiler.spell_freq_known && spoiler.innate_freq_known);
    assert!(flag_has(&spoiler.flags, RF_SIZE, RF_UNIQUE));
    assert_eq!(spoiler.spell_flags, race.spell_flags);
    assert_eq!(state.lore.records[0], MonsterLore::default());
}

/// Describe the maximum general and specific drops when the player knows them.
/// Port of `src/mon-lore.c:lore_append_drop:1554-1636`.
pub fn lore_append_drop(
    drops: &[MonsterDrop],
    rng: &mut Rng,
    tb: Option<&mut Textblock>,
    race: Option<&MonsterRace>,
    lore: Option<&MonsterLore>,
    known_flags: &[Bitflag],
) {
    let (Some(tb), Some(race), Some(lore)) = (tb, race, lore) else {
        return;
    };
    if !lore.drop_known {
        return;
    }

    let mut specific = 0;
    let general = mon_create_drop_count(rng, race, drops, true, false, Some(&mut specific));
    if general == 0 && specific == 0 {
        return;
    }

    let hooks = TextHooks::default();
    let (subject, _) = lore_pronouns(race);
    textblock_append(
        tb,
        &hooks,
        c"%s may carry",
        &[VariadicArg::Text(subject.into())],
    );
    if general > 0 {
        match general {
            1 => textblock_append_c(tb, &hooks, COLOUR_BLUE, c" a single ", &[]),
            2 => textblock_append_c(tb, &hooks, COLOUR_BLUE, c" one or two ", &[]),
            _ => {
                textblock_append(tb, &hooks, c" up to ", &[]);
                textblock_append_c(
                    tb,
                    &hooks,
                    COLOUR_BLUE,
                    c"%d ",
                    &[VariadicArg::Signed(i64::from(general))],
                );
            }
        }
        if flag_has(known_flags, RF_SIZE, RF_DROP_GREAT) {
            textblock_append_c(tb, &hooks, COLOUR_BLUE, c"exceptional ", &[]);
        } else if flag_has(known_flags, RF_SIZE, RF_DROP_GOOD) {
            textblock_append_c(tb, &hooks, COLOUR_BLUE, c"good ", &[]);
        }
        let only_item = flag_has(known_flags, RF_SIZE, RF_ONLY_ITEM);
        let only_gold = flag_has(known_flags, RF_SIZE, RF_ONLY_GOLD);
        let (single, plural) = match (only_item, only_gold) {
            (true, true) => (c"error", c"errors"),
            (true, false) => (c"object", c"objects"),
            (false, true) => (c"treasure", c"treasures"),
            (false, false) => (c"object or treasure", c"objects or treasures"),
        };
        let noun = if general == 1 { single } else { plural };
        textblock_append_c(
            tb,
            &hooks,
            COLOUR_BLUE,
            c"%s",
            &[VariadicArg::Text(noun.into())],
        );
    }

    if specific > 0 {
        if general > 0 {
            textblock_append(tb, &hooks, c" and", &[]);
        }
        match specific {
            1 => textblock_append(tb, &hooks, c" a single", &[]),
            2 => textblock_append(tb, &hooks, c" one or two", &[]),
            _ => {
                textblock_append(tb, &hooks, c" up to", &[]);
                textblock_append_c(
                    tb,
                    &hooks,
                    COLOUR_BLUE,
                    c" %d",
                    &[VariadicArg::Signed(i64::from(specific))],
                );
            }
        }
        textblock_append(tb, &hooks, c" specific items", &[]);
    }
    textblock_append(tb, &hooks, c".  ", &[]);
}

/// `src/mon-lore.c:lore_pronoun_possessive:1104-1121`.
fn lore_possessive_pronoun(race: &MonsterRace) -> &'static CStr {
    if flag_has(&race.flags, RF_SIZE, RF_FEMALE) {
        c"her"
    } else if flag_has(&race.flags, RF_SIZE, RF_MALE) {
        c"his"
    } else {
        c"its"
    }
}

/// `src/mon-lore.c:lore_append_clause:1137-1165`.
fn lore_append_flag_clause(
    tb: &mut Textblock,
    hooks: &TextHooks,
    flags: &[Bitflag],
    color: u8,
    start: (&CStr, &CStr),
    conjunction: &CStr,
    end: &CStr,
) -> bool {
    use crate::base::bitflag::flag_count;
    use crate::mon::util::describe_race_flag;

    let mut names = (1..RF_MAX)
        .filter(|&flag| flag_has(flags, RF_SIZE, flag))
        .map(|flag| describe_race_flag(flag).expect("a race flag description"))
        .peekable();
    let Some(first) = names.next() else {
        return false;
    };
    textblock_append(
        tb,
        hooks,
        c"%s%s",
        &[
            VariadicArg::Text(start.0.into()),
            VariadicArg::Text(start.1.into()),
        ],
    );
    let append_name = |tb: &mut Textblock, name: &CStr| {
        textblock_append_c(tb, hooks, color, c"%s", &[VariadicArg::Text(name.into())]);
    };
    append_name(tb, first);
    let comma = flag_count(flags, RF_SIZE) > 2;
    while let Some(name) = names.next() {
        if comma {
            textblock_append(tb, hooks, c",", &[]);
        }
        if names.peek().is_none() {
            textblock_append(tb, hooks, c" %s", &[VariadicArg::Text(conjunction.into())]);
        }
        textblock_append(tb, hooks, c" ", &[]);
        append_name(tb, name);
    }
    textblock_append(tb, hooks, c"%s", &[VariadicArg::Text(end.into())]);
    true
}

/// Append the monster abilities (resists, weaknesses, other traits) to a
/// textblock.
///
/// Known race flags are passed in for simplicity/efficiency. Note the macros
/// that are used to simplify the code.
///
/// \param tb is the textblock we are adding to.
/// \param race is the monster race we are describing.
/// \param lore is the known information about the monster race.
/// \param known_flags is the preprocessed bitfield of race flags known to the
/// player.
/// Rust ownership signature.
/// Port of `src/mon-lore.c:lore_append_abilities:1653-1809`.
pub fn lore_append_abilities(
    tb: Option<&mut Textblock>,
    race: Option<&MonsterRace>,
    lore: Option<&MonsterLore>,
    known_flags: &[Bitflag],
) {
    use crate::base::bitflag::{flag_diff, flag_off};
    use crate::base::color::{COLOUR_L_UMBER, COLOUR_ORANGE, COLOUR_VIOLET, COLOUR_WHITE};
    use crate::list::mon_race_flags::{
        RF_IM_NETHER, RF_MULTIPLY, RF_REGENERATE, RF_UNAWARE, RF_UNDEAD,
    };
    use crate::mon::types::MonsterFlagType::{
        RFT_ALTER, RFT_DET, RFT_MAX, RFT_PROT, RFT_RES, RFT_VULN, RFT_VULN_I,
    };
    use crate::mon::util::describe_race_flag;
    use std::sync::OnceLock;

    let (Some(tb), Some(race), Some(lore)) = (tb, race, lore) else {
        return;
    };

    static MASKS: OnceLock<[[Bitflag; RF_SIZE]; 6]> = OnceLock::new();
    let [alter, detect, vulnerable, vulnerable_to_resistible, resistance, protection] = MASKS
        .get_or_init(|| {
            [RFT_ALTER, RFT_DET, RFT_VULN, RFT_VULN_I, RFT_RES, RFT_PROT].map(|category| {
                let mut mask = [0; RF_SIZE];
                create_mon_flag_mask(
                    &mut mask,
                    &[
                        VariadicArg::Signed(category as i64),
                        VariadicArg::Signed(RFT_MAX as i64),
                    ],
                );
                mask
            })
        });

    let hooks = TextHooks::default();
    let (subject, _) = lore_pronouns(race);
    let mut flags = *alter;
    flag_inter(&mut flags, known_flags, RF_SIZE);
    lore_append_flag_clause(
        tb,
        &hooks,
        &flags,
        COLOUR_WHITE,
        (subject, c" can "),
        c"and",
        c".  ",
    );

    flags = *detect;
    flag_inter(&mut flags, known_flags, RF_SIZE);
    lore_append_flag_clause(
        tb,
        &hooks,
        &flags,
        COLOUR_WHITE,
        (subject, c" is "),
        c"and",
        c".  ",
    );

    let subject_arg = || [VariadicArg::Text(subject.into())];
    if flag_has(known_flags, RF_SIZE, RF_UNAWARE) {
        textblock_append(
            tb,
            &hooks,
            c"%s disguises itself as something else.  ",
            &subject_arg(),
        );
    }
    if flag_has(known_flags, RF_SIZE, RF_MULTIPLY) {
        textblock_append_c(
            tb,
            &hooks,
            COLOUR_ORANGE,
            c"%s breeds explosively.  ",
            &subject_arg(),
        );
    }
    if flag_has(known_flags, RF_SIZE, RF_REGENERATE) {
        textblock_append(tb, &hooks, c"%s regenerates quickly.  ", &subject_arg());
    }

    let possession_args = || {
        [
            VariadicArg::Text(subject.into()),
            VariadicArg::Text(lore_possessive_pronoun(race).into()),
        ]
    };
    match race.light {
        2.. => textblock_append(
            tb,
            &hooks,
            c"%s illuminates %s surroundings.  ",
            &possession_args(),
        ),
        1 => textblock_append(tb, &hooks, c"%s is illuminated.  ", &subject_arg()),
        -1 => textblock_append(tb, &hooks, c"%s is darkened.  ", &subject_arg()),
        ..=-2 => textblock_append(
            tb,
            &hooks,
            c"%s shrouds %s surroundings in darkness.  ",
            &possession_args(),
        ),
        _ => {}
    }

    flags = *vulnerable;
    flag_union(&mut flags, vulnerable_to_resistible, RF_SIZE);
    flag_inter(&mut flags, known_flags, RF_SIZE);
    let mut previous = lore_append_flag_clause(
        tb,
        &hooks,
        &flags,
        COLOUR_VIOLET,
        (subject, c" is hurt by "),
        c"and",
        c"",
    );

    let mut absent_vulnerabilities = *vulnerable;
    flag_inter(&mut absent_vulnerabilities, &lore.flags, RF_SIZE);
    flag_diff(&mut absent_vulnerabilities, known_flags, RF_SIZE);
    flags = *resistance;
    flag_inter(&mut flags, known_flags, RF_SIZE);
    flag_union(&mut flags, &absent_vulnerabilities, RF_SIZE);
    let start = if previous {
        (c"", c", but resists ")
    } else {
        (subject, c" resists ")
    };
    previous =
        lore_append_flag_clause(tb, &hooks, &flags, COLOUR_L_UMBER, start, c"and", c"") || previous;

    flags = *resistance;
    flag_inter(&mut flags, &lore.flags, RF_SIZE);
    flag_diff(&mut flags, known_flags, RF_SIZE);
    let mut known_vulnerabilities = *vulnerable_to_resistible;
    flag_inter(&mut known_vulnerabilities, known_flags, RF_SIZE);
    for flag in 1..RF_MAX {
        if flag_has(&flags, RF_SIZE, flag)
            && (1..RF_MAX).any(|vulnerability| {
                flag_has(&known_vulnerabilities, RF_SIZE, vulnerability)
                    && describe_race_flag(vulnerability) == describe_race_flag(flag)
            })
        {
            flag_off(&mut flags, RF_SIZE, flag);
        }
    }
    if flag_has(known_flags, RF_SIZE, RF_UNDEAD) {
        flag_off(&mut flags, RF_SIZE, RF_IM_NETHER);
    }
    let start = if previous {
        (c"", c", and does not resist ")
    } else {
        (subject, c" does not resist ")
    };
    previous =
        lore_append_flag_clause(tb, &hooks, &flags, COLOUR_L_UMBER, start, c"or", c"") || previous;

    flags = *protection;
    flag_inter(&mut flags, known_flags, RF_SIZE);
    let start = if previous {
        (c"", c", and cannot be ")
    } else {
        (subject, c" cannot be ")
    };
    previous =
        lore_append_flag_clause(tb, &hooks, &flags, COLOUR_L_UMBER, start, c"or", c"") || previous;
    if previous {
        textblock_append(tb, &hooks, c".  ", &[]);
    }
}

/// Append the monster's attack spells to a textblock.
///
/// Known race flags are passed in for simplicity/efficiency. Note the macros
/// that are used to simplify the code.
///
/// \param tb is the textblock we are adding to.
/// \param race is the monster race we are describing.
/// \param lore is the known information about the monster race.
/// \param known_flags is the preprocessed bitfield of race flags known to the
/// player.
/// Rust ownership signature.
/// Port of `src/mon-lore.c:lore_append_spells:1881-2010`.
pub fn lore_append_spells(
    game_data: &GameData,
    player: &Player,
    rng: &mut Rng,
    tb: Option<&mut Textblock>,
    race: Option<&MonsterRace>,
    lore: Option<&MonsterLore>,
    known_flags: &[Bitflag],
) {
    use crate::base::bitflag::{flag_diff, flag_is_empty};
    use crate::base::color::COLOUR_L_RED;
    use crate::list::mon_race_flags::RF_SMART;
    use crate::mon::spell::{create_mon_spell_mask, RST_BREATH, RST_INNATE, RST_NONE};
    use std::sync::OnceLock;

    let (Some(tb), Some(race), Some(lore)) = (tb, race, lore) else {
        return;
    };
    static MASKS: OnceLock<([Bitflag; RSF_SIZE], [Bitflag; RSF_SIZE])> = OnceLock::new();
    let (innate_mask, breath_mask) = MASKS.get_or_init(|| {
        let mut innate = [0; RSF_SIZE];
        let mut breath = [0; RSF_SIZE];
        for (flags, kind) in [(&mut innate, RST_INNATE), (&mut breath, RST_BREATH)] {
            create_mon_spell_mask(
                flags,
                &[
                    VariadicArg::Signed(i64::from(kind)),
                    VariadicArg::Signed(i64::from(RST_NONE)),
                ],
            );
        }
        (innate, breath)
    });
    let hooks = TextHooks::default();
    let pronoun = lore_pronouns(race).0;
    let may_attack = |tb: &mut Textblock| {
        textblock_append(tb, &hooks, c"%s may ", &[VariadicArg::Text(pronoun.into())]);
    };

    let mut innate = lore.spell_flags;
    flag_inter(&mut innate, innate_mask, RSF_SIZE);
    flag_diff(&mut innate, breath_mask, RSF_SIZE);
    let knows_innate = !flag_is_empty(&innate, RSF_SIZE);
    if knows_innate {
        may_attack(tb);
        lore_append_spell_clause(
            game_data,
            player,
            rng,
            tb,
            &hooks,
            race,
            lore.armour_known,
            &innate,
        );
    }

    let mut breaths = lore.spell_flags;
    flag_inter(&mut breaths, breath_mask, RSF_SIZE);
    let knows_breaths = !flag_is_empty(&breaths, RSF_SIZE);
    if knows_breaths {
        if knows_innate {
            textblock_append(tb, &hooks, c", and may ", &[]);
        } else {
            may_attack(tb);
        }
        textblock_append_c(tb, &hooks, COLOUR_L_RED, c"breathe ", &[]);
        lore_append_spell_clause(
            game_data,
            player,
            rng,
            tb,
            &hooks,
            race,
            lore.armour_known,
            &breaths,
        );
    }
    if (knows_innate || knows_breaths) && race.freq_innate != 0 {
        lore_append_spell_frequency(
            tb,
            &hooks,
            race.freq_innate,
            lore.innate_freq_known,
            lore.cast_innate != 0,
        );
        textblock_append(tb, &hooks, c".  ", &[]);
    }

    let mut spells = lore.spell_flags;
    flag_diff(&mut spells, innate_mask, RSF_SIZE);
    flag_diff(&mut spells, breath_mask, RSF_SIZE);
    if !flag_is_empty(&spells, RSF_SIZE) {
        may_attack(tb);
        textblock_append_c(tb, &hooks, COLOUR_L_RED, c"cast spells", &[]);
        if flag_has(known_flags, RF_SIZE, RF_SMART) {
            textblock_append(tb, &hooks, c" intelligently", &[]);
        }
        textblock_append(tb, &hooks, c" which ", &[]);
        lore_append_spell_clause(
            game_data,
            player,
            rng,
            tb,
            &hooks,
            race,
            lore.armour_known,
            &spells,
        );
        if race.freq_spell != 0 {
            lore_append_spell_frequency(
                tb,
                &hooks,
                race.freq_spell,
                lore.spell_freq_known,
                lore.cast_spell != 0,
            );
        }
        textblock_append(tb, &hooks, c".  ", &[]);
    }
}

/// Port of `src/mon-lore.c:lore_append_spell_clause:1181-1216`.
fn lore_append_spell_clause(
    game_data: &GameData,
    player: &Player,
    rng: &mut Rng,
    tb: &mut Textblock,
    hooks: &TextHooks,
    race: &MonsterRace,
    know_hp: bool,
    flags: &[Bitflag],
) {
    use crate::base::bitflag::{flag_count, flag_next, FLAG_END, FLAG_START};
    use crate::mon::spell::{mon_spell_lore_damage, mon_spell_lore_description, spell_lore_color};

    let comma = flag_count(flags, RSF_SIZE) > 2;
    let first = flag_next(flags, RSF_SIZE, FLAG_START);
    let mut spell = first;
    while spell != FLAG_END {
        let color = spell_lore_color(game_data, player, race, spell);
        let damage = mon_spell_lore_damage(game_data, rng, spell, Some(race), know_hp);
        let next = flag_next(flags, RSF_SIZE, spell + 1);
        if spell != first {
            if comma {
                textblock_append(tb, hooks, c",", &[]);
            }
            if next == FLAG_END {
                textblock_append(tb, hooks, c" or", &[]);
            }
            textblock_append(tb, hooks, c" ", &[]);
        }
        let description = mon_spell_lore_description(game_data, spell, Some(race)).unwrap_or(c"");
        textblock_append_c(
            tb,
            hooks,
            color,
            c"%s",
            &[VariadicArg::Text(description.into())],
        );
        if damage > 0 {
            textblock_append_c(
                tb,
                hooks,
                color,
                c" (%d)",
                &[VariadicArg::Signed(i64::from(damage))],
            );
        }
        spell = next;
    }
}

fn lore_append_spell_frequency(
    tb: &mut Textblock,
    hooks: &TextHooks,
    frequency: i32,
    known: bool,
    observed: bool,
) {
    use crate::base::color::COLOUR_L_GREEN;

    let frequency = if known {
        textblock_append(tb, hooks, c"; ", &[]);
        frequency
    } else if observed {
        textblock_append(tb, hooks, c"; about ", &[]);
        (((frequency + 9) / 10) * 10).max(1)
    } else {
        return;
    };
    textblock_append_c(tb, hooks, COLOUR_L_GREEN, c"1", &[]);
    textblock_append(tb, hooks, c" time in ", &[]);
    textblock_append_c(
        tb,
        hooks,
        COLOUR_L_GREEN,
        c"%d",
        &[VariadicArg::Signed(i64::from(100 / frequency))],
    );
}

/// Append the monster type, location, and movement patterns to a textblock.
///
/// Known race flags are passed in for simplicity/efficiency.
///
/// \param tb is the textblock we are adding to.
/// \param race is the monster race we are describing.
/// \param lore is the known information about the monster race.
/// \param known_flags is the preprocessed bitfield of race flags known to the
/// player.
/// Port of `src/mon-lore.c:lore_append_movement:1324-1420`.
pub fn lore_append_movement(
    player: &crate::player::types::Player,
    tb: Option<&mut crate::base::textblock::Textblock>,
    race: Option<&crate::mon::types::MonsterRace>,
    lore: Option<&crate::mon::types::MonsterLore>,
    known_flags: &[crate::types::misc::Bitflag],
) {
    use crate::base::bitflag::{flag_next, FLAG_END, FLAG_START};
    use crate::base::color::COLOUR_L_GREEN;
    use crate::list::mon_race_flags::{RF_FORCE_DEPTH, RF_NEVER_MOVE, RF_RAND_25, RF_RAND_50};
    use crate::list::options::OPT_EFFECTIVE_SPEED;
    use crate::mon::types::MonsterFlagType::{RFT_MAX, RFT_RACE_A, RFT_RACE_N};
    use crate::mon::util::describe_race_flag;
    use std::sync::OnceLock;

    let (Some(tb), Some(race), Some(_)) = (tb, race, lore) else {
        return;
    };
    static MASKS: OnceLock<([Bitflag; RF_SIZE], [Bitflag; RF_SIZE])> = OnceLock::new();
    let (adjectives, nouns) = MASKS.get_or_init(|| {
        let mut adjectives = [0; RF_SIZE];
        let mut nouns = [0; RF_SIZE];
        for (flags, kind) in [(&mut adjectives, RFT_RACE_A), (&mut nouns, RFT_RACE_N)] {
            create_mon_flag_mask(
                flags,
                &[
                    VariadicArg::Signed(i64::from(kind as i32)),
                    VariadicArg::Signed(i64::from(RFT_MAX as i32)),
                ],
            );
        }
        (adjectives, nouns)
    });
    let hooks = TextHooks::default();
    textblock_append(tb, &hooks, c"This", &[]);

    let mut flags = race.flags;
    flag_inter(&mut flags, adjectives, RF_SIZE);
    let mut flag = flag_next(&flags, RF_SIZE, FLAG_START);
    while flag != FLAG_END {
        let description = describe_race_flag(flag).expect("a race adjective");
        textblock_append_c(
            tb,
            &hooks,
            COLOUR_L_BLUE,
            c" %s",
            &[VariadicArg::Text(description.into())],
        );
        flag = flag_next(&flags, RF_SIZE, flag + 1);
    }
    let mut flags = race.flags;
    flag_inter(&mut flags, nouns, RF_SIZE);
    let noun_flag = flag_next(&flags, RF_SIZE, FLAG_START);
    let noun = if noun_flag == FLAG_END {
        c"creature"
    } else {
        describe_race_flag(noun_flag).expect("a race noun")
    };
    textblock_append_c(
        tb,
        &hooks,
        COLOUR_L_BLUE,
        c" %s",
        &[VariadicArg::Text(noun.into())],
    );

    if race.level == 0 {
        textblock_append(tb, &hooks, c" lives in the town", &[]);
    } else {
        let depth = i64::from(race.level);
        let color = if depth > i64::from(player.max_depth) {
            COLOUR_RED
        } else {
            COLOUR_L_BLUE
        };
        let location = if flag_has(known_flags, RF_SIZE, RF_FORCE_DEPTH) {
            c" is found at depths of "
        } else {
            c" is normally found at depths of "
        };
        textblock_append(tb, &hooks, location, &[]);
        textblock_append_c(tb, &hooks, color, c"%d", &[VariadicArg::Signed(depth * 50)]);
        textblock_append(tb, &hooks, c" feet (level ", &[]);
        textblock_append_c(tb, &hooks, color, c"%d", &[VariadicArg::Signed(depth)]);
        textblock_append(tb, &hooks, c")", &[]);
    }

    textblock_append(tb, &hooks, c", and moves", &[]);
    let modifier = match (
        flag_has(known_flags, RF_SIZE, RF_RAND_50),
        flag_has(known_flags, RF_SIZE, RF_RAND_25),
    ) {
        (true, true) => Some(c" extremely erratically"),
        (true, false) => Some(c" somewhat erratically"),
        (false, true) => Some(c" a bit erratically"),
        (false, false) => None,
    };
    if let Some(modifier) = modifier {
        textblock_append(tb, &hooks, modifier, &[]);
        if race.speed != 110 {
            textblock_append(tb, &hooks, c", and", &[]);
        }
    }
    textblock_append(tb, &hooks, c" ", &[]);
    if player.opts.opt[OPT_EFFECTIVE_SPEED as usize] {
        lore_multiplier_speed(tb, &hooks, race, player);
    } else {
        lore_adjective_speed(tb, &hooks, race);
    }
    if flag_has(known_flags, RF_SIZE, RF_NEVER_MOVE) {
        textblock_append(tb, &hooks, c", but ", &[]);
        textblock_append_c(
            tb,
            &hooks,
            COLOUR_L_GREEN,
            c"does not deign to chase intruders",
            &[],
        );
    }
    textblock_append(tb, &hooks, c".  ", &[]);
}

/// Port of `src/mon-lore.c:lore_describe_speed:959-988`.
fn lore_describe_speed(speed: u8) -> &'static CStr {
    match speed {
        0 => c"erroneously",
        1..=89 => c"incredibly slowly",
        90..=99 => c"very slowly",
        100..=109 => c"slowly",
        110 => c"normal speed",
        111..=115 => c"fairly quickly",
        116..=120 => c"quickly",
        121..=130 => c"very quickly",
        131..=u8::MAX => c"incredibly quickly",
    }
}

/// Port of `src/mon-lore.c:lore_adjective_speed:996-1004`.
fn lore_adjective_speed(tb: &mut Textblock, hooks: &TextHooks, race: &MonsterRace) {
    use crate::base::color::COLOUR_GREEN;

    if race.speed == 110 {
        textblock_append(tb, hooks, c"at ", &[]);
    }
    let speed = lore_describe_speed(race.speed as u8);
    textblock_append_c(
        tb,
        hooks,
        COLOUR_GREEN,
        c"%s",
        &[VariadicArg::Text(speed.into())],
    );
}

/// Port of `src/mon-lore.c:lore_multiplier_speed:1012-1050`.
fn lore_multiplier_speed(
    tb: &mut Textblock,
    hooks: &TextHooks,
    race: &MonsterRace,
    player: &Player,
) {
    use crate::base::color::COLOUR_L_GREEN;
    use crate::game::world::EXTRACT_ENERGY;
    use std::cmp::Ordering;

    let player_speed = player.state.speed;
    let race_speed = race.speed;
    let energy = |speed: i32| i64::from(EXTRACT_ENERGY[speed as usize]);
    let relative_to_normal = 10 * energy(race_speed) / energy(110);
    textblock_append(tb, hooks, c"at ", &[]);
    textblock_append_c(
        tb,
        hooks,
        COLOUR_L_BLUE,
        c"%d.%dx",
        &[
            VariadicArg::Signed(relative_to_normal / 10),
            VariadicArg::Signed(relative_to_normal % 10),
        ],
    );
    textblock_append(tb, hooks, c" normal speed, which is ", &[]);
    let color = match player_speed.cmp(&race_speed) {
        Ordering::Greater => COLOUR_L_GREEN,
        Ordering::Less => COLOUR_RED,
        Ordering::Equal => {
            textblock_append(tb, hooks, c"the same as you", &[]);
            return;
        }
    };

    let relative_to_player = 100 * energy(race_speed) / energy(player_speed);
    let whole = VariadicArg::Signed(relative_to_player / 100);
    let hundredths = relative_to_player % 100;
    if hundredths == 0 {
        textblock_append_c(tb, hooks, color, c"%dx", &[whole]);
    } else if hundredths % 10 == 0 {
        textblock_append_c(
            tb,
            hooks,
            color,
            c"%d.%dx",
            &[whole, VariadicArg::Signed(hundredths / 10)],
        );
    } else {
        textblock_append_c(
            tb,
            hooks,
            color,
            c"%d.%02dx",
            &[whole, VariadicArg::Signed(hundredths)],
        );
    }
    textblock_append(tb, hooks, c" your speed", &[]);
}

/// Append the monster AC, HP, and hit chance to a textblock.
///
/// Known race flags are passed in for simplicity/efficiency.
///
/// \param tb is the textblock we are adding to.
/// \param race is the monster race we are describing.
/// \param lore is the known information about the monster race.
/// \param known_flags is the preprocessed bitfield of race flags known to the
/// player.
/// Port of `src/mon-lore.c:lore_append_toughness:1433-1470`.
pub fn lore_append_toughness(
    game_data: &GameData,
    player: &Player,
    tb: Option<&mut Textblock>,
    race: Option<&MonsterRace>,
    lore: Option<&MonsterLore>,
    known_flags: &[Bitflag],
) {
    use crate::base::rand::{random_chance_scaled, RandomChance};
    use crate::obj::gear::equipped_item_by_slot_name;
    use crate::player::attack::{chance_of_melee_hit_base, hit_chance};
    use VariadicArg::{Signed, Text};

    let (Some(tb), Some(race), Some(lore)) = (tb, race, lore) else {
        return;
    };
    if !lore.armour_known {
        return;
    }
    let weapon = equipped_item_by_slot_name(&game_data.bodies.slots, player, c"weapon")
        .and_then(|id| player.gear_object(id));
    let hooks = TextHooks::default();
    textblock_append(
        tb,
        &hooks,
        c"%s has a",
        &[Text(lore_pronouns(race).0.to_owned())],
    );
    if !flag_has(known_flags, RF_SIZE, RF_UNIQUE) {
        textblock_append(tb, &hooks, c"n average", &[]);
    }
    textblock_append(tb, &hooks, c" life rating of ", &[]);
    textblock_append_c(
        tb,
        &hooks,
        COLOUR_L_BLUE,
        c"%d",
        &[Signed(i64::from(race.avg_hp))],
    );
    textblock_append(tb, &hooks, c", and an armor rating of ", &[]);
    textblock_append_c(
        tb,
        &hooks,
        COLOUR_L_BLUE,
        c"%d",
        &[Signed(i64::from(race.ac))],
    );

    let mut chance = RandomChance::default();
    let score = chance_of_melee_hit_base(game_data, Some(player), weapon);
    hit_chance(Some(&mut chance), score, race.ac);
    let percent = random_chance_scaled(chance, 100);
    textblock_append(tb, &hooks, c".  You have a", &[]);
    if percent == 8 || percent / 10 == 8 {
        textblock_append(tb, &hooks, c"n", &[]);
    }
    textblock_append_c(
        tb,
        &hooks,
        COLOUR_L_BLUE,
        c" %d",
        &[Signed(i64::from(percent))],
    );
    textblock_append(
        tb,
        &hooks,
        c"%% chance to hit such a creature in melee (if you can see it).  ",
        &[],
    );
}

/// Choose the danger color from the player's known defenses and carried gear.
/// Port of `src/mon-lore.c:blow_color:178-276`.
fn blow_color(game_data: &GameData, player: &Player, blow: &crate::mon::types::BlowEffect) -> u8 {
    use crate::list::elements::{ELEM_ACID, ELEM_POIS};
    use crate::list::object_flags::{
        OF_NO_FUEL, OF_SUST_CON, OF_SUST_DEX, OF_SUST_INT, OF_SUST_STR, OF_SUST_WIS,
    };
    use crate::list::stats::STAT_DEX;
    use crate::obj::gear::equipped_item_by_slot_name;
    use crate::obj::tval::{tval_can_have_charges, tval_is_edible};
    use crate::obj::types::OF_SIZE;
    use crate::player::calcs::ADJ_DEX_SAFE;
    use crate::rules::project::proj_name_to_idx;

    if blow.lore_attr_resist == 0 && blow.lore_attr_immune == 0 {
        return blow.lore_attr;
    }
    let known = &player.known_state;
    if blow.lore_attr_immune != 0 {
        let projection = proj_name_to_idx(blow.name.as_deref());
        let element = if (ELEM_ACID..ELEM_POIS).contains(&projection) {
            projection
        } else {
            ELEM_POIS
        };
        return match known.el_info[element as usize].res_level {
            3 => blow.lore_attr_immune,
            level if level > 0 => blow.lore_attr_resist,
            _ => blow.lore_attr,
        };
    }

    let pack = || {
        player
            .upkeep
            .inven
            .iter()
            .take(usize::from(game_data.constants.pack_size))
            .flatten()
            .filter_map(|&id| player.gear_object(id))
    };
    let resisted = match blow.effect_type.as_deref().map(CStr::to_bytes) {
        Some(b"theft") => {
            i32::from(player.lev) + ADJ_DEX_SAFE[known.stat_ind[STAT_DEX as usize] as usize] >= 100
        }
        Some(b"drain") => !pack().any(|obj| tval_can_have_charges(Some(obj)) && obj.pval != 0),
        Some(b"eat-food") => !pack().any(|obj| tval_is_edible(Some(obj))),
        Some(b"eat-light") => {
            !equipped_item_by_slot_name(&game_data.bodies.slots, player, c"light")
                .and_then(|id| player.gear_object(id))
                .is_some_and(|obj| obj.timeout != 0 && !flag_has(&obj.flags, OF_SIZE, OF_NO_FUEL))
        }
        Some(b"element") => known.el_info[blow.resist as usize].res_level > 0,
        Some(b"flag") => flag_has(&known.flags, OF_SIZE, blow.resist),
        Some(b"all_sustains") => [
            OF_SUST_STR,
            OF_SUST_INT,
            OF_SUST_WIS,
            OF_SUST_DEX,
            OF_SUST_CON,
        ]
        .into_iter()
        .all(|flag| flag_has(&known.flags, OF_SIZE, flag)),
        _ => false,
    };
    if resisted {
        blow.lore_attr_resist
    } else {
        blow.lore_attr
    }
}

/// Append the monster's melee attacks to a textblock.
///
/// Known race flags are passed in for simplicity/efficiency.
///
/// \param tb is the textblock we are adding to.
/// \param race is the monster race we are describing.
/// \param lore is the known information about the monster race.
/// \param known_flags is the preprocessed bitfield of race flags known to the
/// player.
/// Port of `src/mon-lore.c:lore_append_attack:2023-2132`.
pub fn lore_append_attack(
    game_data: &GameData,
    player: &Player,
    rng: &mut Rng,
    tb: Option<&mut Textblock>,
    race: Option<&MonsterRace>,
    lore: Option<&MonsterLore>,
    known_flags: &[Bitflag],
) {
    use crate::base::color::{COLOUR_L_GREEN, COLOUR_ORANGE};
    use crate::base::rand::{randcalc, random_chance_scaled, RandomChance};
    use crate::list::mon_race_flags::RF_NEVER_BLOW;
    use crate::mon::attack::chance_of_monster_hit_base;
    use crate::player::attack::hit_chance;
    use crate::types::misc::Aspect;
    use VariadicArg::{Signed, Text};

    let (Some(tb), Some(race), Some(lore)) = (tb, race, lore) else {
        return;
    };
    let hooks = TextHooks::default();
    let subject = lore_pronouns(race).0;
    let possessive = lore_possessive_pronoun(race);
    if flag_has(known_flags, RF_SIZE, RF_NEVER_BLOW) {
        textblock_append(
            tb,
            &hooks,
            c"%s has no physical attacks.  ",
            &[Text(subject.into())],
        );
        return;
    }

    let defined = race
        .blow
        .iter()
        .take(usize::from(game_data.constants.mon_blows_max))
        .enumerate()
        .filter(|(_, blow)| blow.method.is_some());
    let total_attacks = defined.clone().count();
    let known = defined.filter(|(index, _)| lore.blow_known.get(*index).copied().unwrap_or(false));
    let known_attacks = known.clone().count();
    if known_attacks == 0 {
        textblock_append_c(
            tb,
            &hooks,
            COLOUR_ORANGE,
            c"Nothing is known about %s attack.  ",
            &[Text(possessive.into())],
        );
        return;
    }

    let mut total_centidamage = 99;
    for (described, (_, blow)) in known.enumerate() {
        let method = &game_data.blow_methods.records[usize::from(blow.method.unwrap().0)];
        if described == 0 {
            textblock_append(tb, &hooks, c"%s can ", &[Text(subject.into())]);
        } else if described < known_attacks - 1 {
            textblock_append(tb, &hooks, c", ", &[]);
        } else {
            textblock_append(tb, &hooks, c", and ", &[]);
        }
        let method_desc = method.desc.as_deref().expect("a blow method description");
        textblock_append(tb, &hooks, c"%s", &[Text(method_desc.into())]);

        let Some(effect) = blow
            .effect
            .and_then(|id| game_data.blow_effects.get(usize::from(id.0)))
        else {
            continue;
        };
        let Some(effect_desc) = effect.desc.as_deref().filter(|desc| !desc.is_empty()) else {
            continue;
        };
        textblock_append(tb, &hooks, c" to ", &[]);
        textblock_append_c(
            tb,
            &hooks,
            blow_color(game_data, player, effect),
            c"%s",
            &[Text(effect_desc.into())],
        );
        textblock_append(tb, &hooks, c" (", &[]);

        let dice = blow.dice;
        let has_dice = dice.dice != 0 && dice.sides != 0;
        if dice.base != 0 {
            textblock_append_c(
                tb,
                &hooks,
                COLOUR_L_GREEN,
                c"%d",
                &[Signed(i64::from(dice.base))],
            );
        }
        if has_dice {
            textblock_append_c(
                tb,
                &hooks,
                COLOUR_L_GREEN,
                c"%dd%d",
                &[Signed(i64::from(dice.dice)), Signed(i64::from(dice.sides))],
            );
        }
        if dice.m_bonus != 0 {
            textblock_append_c(
                tb,
                &hooks,
                COLOUR_L_GREEN,
                c"M%d",
                &[Signed(i64::from(dice.m_bonus))],
            );
        }
        if dice.base != 0 || has_dice || dice.m_bonus != 0 {
            textblock_append(tb, &hooks, c", ", &[]);
        }

        let mut chance = RandomChance::default();
        let score = chance_of_monster_hit_base(Some(race), Some(effect));
        hit_chance(
            Some(&mut chance),
            score,
            player.state.ac + player.state.to_a,
        );
        let percent = random_chance_scaled(chance, 100);
        textblock_append_c(
            tb,
            &hooks,
            COLOUR_L_BLUE,
            c"%d",
            &[Signed(i64::from(percent))],
        );
        textblock_append(tb, &hooks, c"%%)", &[]);
        total_centidamage += percent * randcalc(rng, dice, 0, Aspect::AVERAGE);
    }

    textblock_append(tb, &hooks, c", averaging", &[]);
    if known_attacks < total_attacks {
        textblock_append_c(tb, &hooks, COLOUR_ORANGE, c" at least", &[]);
    }
    textblock_append_c(
        tb,
        &hooks,
        COLOUR_L_GREEN,
        c" %d",
        &[Signed(i64::from(total_centidamage / 100))],
    );
    textblock_append(
        tb,
        &hooks,
        c" damage on each of %s turns.  ",
        &[Text(possessive.into())],
    );
}

fn visible_monster_race<'a>(
    game_data: &'a GameData,
    mon: Option<&crate::mon::types::Monster>,
) -> Option<&'a MonsterRace> {
    let race = mon
        .filter(|&mon| crate::mon::predicate::monster_is_visible(Some(mon)))?
        .race?;
    game_data.monsters.records.get(race.0 as usize)
}

/// Learn about a monster's spell flag.
///
/// \param lore points to the lore record to be updated for what is learned.
/// \param p points to the player doing the learning.
/// \param race points to the struct monster_race describing the monster doing
/// the casting.
/// \param flag is the spell flag, from list-mon-spells.h, for the spell.
/// \param incr will, if true, cause the casting count to be incremented.
///
/// Handles any side effects on the derived known fields in lore and marks
/// what needs to be redrawn in the user interface.
/// Port of `src/mon-lore.c:lore_learn_spell:291-326`.
pub fn lore_learn_spell(
    game_data: &crate::types::state::GameData,
    game_state: &mut crate::types::state::GameState,
    lore: Option<&mut crate::mon::types::MonsterLore>,
    p: Option<&mut crate::player::types::Player>,
    race: Option<&crate::mon::types::MonsterRace>,
    flag: i32,
    incr: bool,
) {
    use crate::mon::spell::mon_spell_is_innate;

    let (Some(lore), Some(race)) = (lore, race) else {
        return;
    };
    if !flag_on(&mut lore.spell_flags, RSF_SIZE, flag)
        || !flag_has(&race.spell_flags, RSF_SIZE, flag)
    {
        return;
    }

    if incr {
        let (count, known) = if mon_spell_is_innate(flag) {
            (&mut lore.cast_innate, &mut lore.innate_freq_known)
        } else {
            (&mut lore.cast_spell, &mut lore.spell_freq_known)
        };
        if let Some(next) = count.checked_add(1) {
            if u16::from(*count) == game_data.constants.lore_cast_threshold {
                *known = true;
            }
            *count = next;
        }
    }

    if flag_is_equal(&lore.spell_flags, &race.spell_flags, RSF_SIZE)
        && lore_is_fully_known(&game_data.constants, Some(lore), Some(race))
    {
        lore.all_known = true;
        lore_update(&game_data.constants, Some(lore), p, Some(race));
    } else {
        mark_lore_redraw(p, race);
    }
}
/// Learn about a monster's spell flag if the monster is visible.
///
/// \param lore points to the lore record to be updated for what is learned.
/// \param p points to the player doing the learning.
/// \param mon points to the monster casting the spell.
/// \param flag is the spell flag, from list-mon-spells.h, for the spell.
/// \param incr will, if true, cause the casting count to be incremented.
///
/// Handles any side effects on the derived known fields in lore and marks
/// what needs to be redrawn in the user interface.
/// Port of `src/mon-lore.c:lore_learn_spell_if_visible:340-347`.
pub fn lore_learn_spell_if_visible(
    game_data: &crate::types::state::GameData,
    game_state: &mut crate::types::state::GameState,
    lore: Option<&mut crate::mon::types::MonsterLore>,
    p: Option<&mut crate::player::types::Player>,
    mon: Option<&crate::mon::types::Monster>,
    flag: i32,
    incr: bool,
) {
    if let Some(race) = visible_monster_race(game_data, mon) {
        lore_learn_spell(game_data, game_state, lore, p, Some(race), flag, incr);
    }
}
/// Learn about a monster's flag if the monster is visible.
///
/// \param lore points to the lore record to be updated for what is learned.
/// \param p points to the player doing the learning.
/// \param mon points to the monster the player is learning about.
/// \param flag is the race flag, from list-mon-race-flags.h, that the player
/// is learning.
///
/// Handles any side effects on the derived known fields in lore and marks
/// what needs to be redrawn in the user interface.
/// Port of `src/mon-lore.c:lore_learn_flag_if_visible:434-440`.
pub fn lore_learn_flag_if_visible(
    game_data: &crate::types::state::GameData,
    game_state: &mut crate::types::state::GameState,
    lore: Option<&mut crate::mon::types::MonsterLore>,
    p: Option<&mut crate::player::types::Player>,
    mon: Option<&crate::mon::types::Monster>,
    flag: i32,
) {
    if let Some(race) = visible_monster_race(game_data, mon) {
        lore_learn_flag(&game_data.constants, lore, p, Some(race), flag);
    }
}
/// Learn about flags for a monster if the monster is visible.
///
/// \param lore points to the lore record to be updated for what is learned.
/// \param p points to the player doing the learning.
/// \param mon points to the monster the player is learning about.
///
/// The flags, from list-mon-race-flags.h, to be learned appear after race,
/// separated by commas and terminated with RF_MAX.  This can be a bit more
/// efficient than separate calls to lore_learn_flag_if_visible().
///
/// Handles any side effects on the derived known fields in lore and marks
/// what needs to be redrawn in the user interface.
/// Port of `src/mon-lore.c:lore_learn_flags_if_visible:456-483`.
pub fn lore_learn_flags_if_visible(
    game_data: &crate::types::state::GameData,
    game_state: &mut crate::types::state::GameState,
    lore: Option<&mut crate::mon::types::MonsterLore>,
    p: Option<&mut crate::player::types::Player>,
    mon: Option<&crate::mon::types::Monster>,
    args: &[crate::types::state::VariadicArg],
) {
    if let Some(race) = visible_monster_race(game_data, mon) {
        lore_learn_flags(game_data, game_state, lore, p, Some(race), args);
    }
}

/// Write observed lore to a file in the user directory.
/// Port of `src/mon-lore.c:lore_save:2306-2319`.
pub fn lore_save(
    paths: &crate::types::state::Paths,
    game_data: &GameData,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut GameState,
    name: Option<&CStr>,
) -> bool {
    use crate::base::file::{path_build, StdHost};
    use crate::base::textblock::{text_lines_to_file, TextOut};
    use crate::data::lore::write_lore_entries;
    use crate::game::message::msg;

    let Some(name) = name else {
        return false;
    };
    let mut buffer = [0; 1024];
    path_build(&StdHost, &mut buffer, 1024, Some(&paths.user), Some(name));
    let path = CStr::from_bytes_until_nul(&buffer).expect("a terminated path");
    let status = text_lines_to_file(&mut StdHost, &mut TextOut::default(), path, &mut |output| {
        let file = output.file.as_mut().expect("the text writer opened a file");
        write_lore_entries(file, game_data, &mut game_state.lore);
    });
    if status != 0 {
        msg(
            messages,
            event_bus,
            Some(c"Failed to create file %s.new"),
            &[VariadicArg::Text(path.to_owned())],
        );
    }
    status == 0
}

#[cfg(test)]
#[test]
fn lore_save_matches_c_file() {
    use crate::game::message::{message_str, messages_init};
    use crate::list::mon_race_flags::RF_OPEN_DOOR;
    use crate::list::mon_spells::{RSF_BLINK, RSF_HEAL};
    use crate::list::tvals::{TV_POTION, TV_RING};
    use crate::mon::types::{
        BlowEffect, BlowEffectId, BlowMethod, BlowMethodId, MonsterBase, MonsterBlow,
        MonsterDropId, MonsterFriends, MonsterFriendsBase, MonsterFriendsBaseId, MonsterFriendsId,
        MonsterGroupRole, MonsterMimic, MonsterMimicId,
    };
    use crate::obj::types::ObjectKind;
    use crate::types::misc::{MonsterBaseId, ObjectKindId, RandomValue};
    use crate::types::state::{EventBus, Messages, Paths};
    use std::ffi::CString;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    let mut data = GameData::default();
    data.constants.r_max = 4;
    data.constants.mon_blows_max = 2;
    data.monster_bases.push(MonsterBase {
        name: Some(c"Field".to_owned()),
        ..MonsterBase::default()
    });
    data.monsters.records = vec![
        MonsterRace::default(),
        MonsterRace {
            name: Some(c"Lumen".to_owned()),
            base: Some(MonsterBaseId(0)),
            ..MonsterRace::default()
        },
        MonsterRace {
            name: Some(c"Unseen".to_owned()),
            ..MonsterRace::default()
        },
        MonsterRace {
            name: Some(c"Quartz".to_owned()),
            base: Some(MonsterBaseId(0)),
            ..MonsterRace::default()
        },
    ];
    data.blow_methods.records.push(BlowMethod {
        name: Some(c"Tap".to_owned()),
        ..BlowMethod::default()
    });
    data.blow_effects.push(BlowEffect {
        name: Some(c"Ripple".to_owned()),
        ..BlowEffect::default()
    });
    data.object_kinds.records = vec![
        ObjectKind {
            name: Some(c"& Dummy~".to_owned()),
            tval: TV_POTION,
            ..ObjectKind::default()
        },
        ObjectKind {
            name: Some(c"& Token~".to_owned()),
            tval: TV_RING,
            ..ObjectKind::default()
        },
    ];
    flag_on(
        &mut data.monsters.records[1].spell_flags,
        RSF_SIZE,
        RSF_HEAL,
    );

    let blows = vec![
        MonsterBlow {
            method: Some(BlowMethodId(0)),
            effect: Some(BlowEffectId(0)),
            dice: RandomValue {
                base: 2,
                dice: 1,
                sides: 3,
                m_bonus: 5,
            },
            times_seen: 9,
            ..MonsterBlow::default()
        },
        MonsterBlow {
            method: Some(BlowMethodId(0)),
            effect: Some(BlowEffectId(0)),
            dice: RandomValue {
                base: 4,
                dice: 2,
                sides: 6,
                m_bonus: 0,
            },
            times_seen: 1,
            ..MonsterBlow::default()
        },
    ];
    let mut lore = LoreTable {
        records: vec![
            MonsterLore {
                sights: 1,
                ..MonsterLore::default()
            },
            MonsterLore {
                sights: 3,
                deaths: 4,
                tkills: 5,
                wake: 6,
                ignore: 7,
                cast_innate: 8,
                cast_spell: 9,
                blows: blows.clone(),
                blow_known: vec![true, false],
                drops: Some(MonsterDropId(0)),
                friends: Some(MonsterFriendsId(0)),
                friends_base: Some(MonsterFriendsBaseId(0)),
                mimic_kinds: Some(MonsterMimicId(0)),
                ..MonsterLore::default()
            },
            MonsterLore::default(),
            MonsterLore {
                all_known: true,
                blows,
                blow_known: vec![true, false],
                ..MonsterLore::default()
            },
        ],
        drops: vec![
            MonsterDrop {
                next: Some(MonsterDropId(1)),
                kind: Some(ObjectKindId(0)),
                percent_chance: 100,
                min: 2,
                max: 5,
                ..MonsterDrop::default()
            },
            MonsterDrop {
                tval: TV_RING as u32,
                percent_chance: 20,
                min: 1,
                max: 2,
                ..MonsterDrop::default()
            },
        ],
        friends: vec![
            MonsterFriends {
                next: Some(MonsterFriendsId(1)),
                race: Some(MonsterRaceId(3)),
                role: MonsterGroupRole::MON_GROUP_MEMBER,
                percent_chance: 70,
                number_dice: 1,
                number_side: 5,
                ..MonsterFriends::default()
            },
            MonsterFriends {
                race: Some(MonsterRaceId(2)),
                role: MonsterGroupRole::MON_GROUP_SERVANT,
                percent_chance: 30,
                number_dice: 2,
                number_side: 3,
                ..MonsterFriends::default()
            },
        ],
        friends_bases: vec![MonsterFriendsBase {
            base: Some(MonsterBaseId(0)),
            role: MonsterGroupRole::MON_GROUP_BODYGUARD,
            percent_chance: 85,
            number_dice: 1,
            number_side: 2,
            ..MonsterFriendsBase::default()
        }],
        mimics: vec![
            MonsterMimic {
                next: Some(MonsterMimicId(1)),
                kind: Some(ObjectKindId(0)),
            },
            MonsterMimic {
                next: None,
                kind: Some(ObjectKindId(1)),
            },
        ],
    };
    flag_on(&mut lore.records[1].flags, RF_SIZE, RF_OPEN_DOOR);
    flag_on(&mut lore.records[1].spell_flags, RSF_SIZE, RSF_HEAL);
    flag_on(&mut lore.records[1].spell_flags, RSF_SIZE, RSF_BLINK);
    let mut state = GameState {
        lore,
        ..GameState::default()
    };
    let mut messages = Messages::default();
    messages_init(&mut messages);
    let mut events = EventBus::default();

    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir =
        std::env::temp_dir().join(format!("angband-lore-save-{}-{nonce}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let path = dir.join("lore-synthetic.txt");
    fs::write(&path, b"stale").unwrap();
    let paths = Paths {
        user: CString::new(dir.as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let saved = lore_save(
        &paths,
        &data,
        &mut messages,
        &mut events,
        &mut state,
        Some(c"lore-synthetic.txt"),
    );
    let bytes = fs::read(&path).unwrap();
    let files = fs::read_dir(&dir).unwrap().count();
    let failed = !lore_save(
        &paths,
        &data,
        &mut messages,
        &mut events,
        &mut state,
        Some(c"missing/lore.txt"),
    );
    fs::remove_dir_all(&dir).unwrap();

    assert!(saved);
    assert_eq!(files, 1);
    assert_eq!(
        bytes,
        include_bytes!("../../../parity/tests/fixtures/lore-save.txt")
    );
    assert!(flag_has(
        &state.lore.records[1].spell_flags,
        RSF_SIZE,
        RSF_HEAL
    ));
    assert!(!flag_has(
        &state.lore.records[1].spell_flags,
        RSF_SIZE,
        RSF_BLINK
    ));
    assert!(failed);
    assert_eq!(
        message_str(&messages, 0).to_str().unwrap(),
        format!(
            "Failed to create file {}.new",
            dir.join("missing/lore.txt").display()
        )
    );
}

/// Forget the selected monster while keeping its blow storage allocated.
/// Port of `src/mon-lore.c:wipe_monster_lore:724-772`.
pub fn wipe_monster_lore(table: &mut LoreTable, race: MonsterRaceId) {
    let Some(lore) = table.records.get_mut(race.0 as usize) else {
        return;
    };

    let mut drop = lore.drops;
    while let Some(node) = drop.and_then(|id| table.drops.get_mut(id.0)) {
        drop = std::mem::take(node).next;
    }
    let mut friend = lore.friends;
    while let Some(node) = friend.and_then(|id| table.friends.get_mut(id.0)) {
        friend = std::mem::take(node).next;
    }
    let mut base = lore.friends_base;
    while let Some(node) = base.and_then(|id| table.friends_bases.get_mut(id.0)) {
        base = std::mem::take(node).next;
    }
    let mut mimic = lore.mimic_kinds;
    while let Some(node) = mimic.and_then(|id| table.mimics.get_mut(id.0)) {
        mimic = std::mem::take(node).next;
    }

    let mut blows = std::mem::take(&mut lore.blows);
    let mut blow_known = std::mem::take(&mut lore.blow_known);
    blows.fill_with(Default::default);
    blow_known.fill(false);
    *lore = MonsterLore {
        blows,
        blow_known,
        ..MonsterLore::default()
    };
}

#[test]
fn lore_wipe_matches_pinned_c_and_keeps_other_arena_entries() {
    use crate::mon::types::{
        MonsterDropId, MonsterFriends, MonsterFriendsBase, MonsterFriendsBaseId, MonsterFriendsId,
        MonsterMimic, MonsterMimicId,
    };
    use crate::types::misc::{MonsterBaseId, ObjectKindId};
    use std::fmt::Write;

    let expected = include_str!("../../../parity/tests/fixtures/wipe-monster-lore.tsv");
    let banner = "case\tblow_count\tstable_blows\tstable_known\tcleared_lore\tcleared_blows\tcleared_known\tpeer_unchanged";
    let mut actual = format!("{}\n", banner);
    for (scenario, count, populated) in [
        ("populated", 3, true),
        ("repeated", 3, true),
        ("empty", 2, false),
        ("no-blows", 0, true),
    ] {
        let race = MonsterRaceId(4);
        let peer = MonsterLore {
            ridx: 6,
            sights: 98,
            all_known: true,
            drops: Some(MonsterDropId(2)),
            friends: Some(MonsterFriendsId(2)),
            friends_base: Some(MonsterFriendsBaseId(2)),
            mimic_kinds: Some(MonsterMimicId(2)),
            ..MonsterLore::default()
        };
        let mut table = LoreTable {
            records: vec![MonsterLore::default(); 7],
            ..LoreTable::default()
        };
        table.records[6] = peer.clone();
        let treasure = MonsterDrop {
            min: 4,
            ..MonsterDrop::default()
        };
        let friend = MonsterFriends {
            name: Some(c"Neighbor".to_owned()),
            ..MonsterFriends::default()
        };
        let base_friend = MonsterFriendsBase {
            base: Some(MonsterBaseId(2)),
            ..MonsterFriendsBase::default()
        };
        let mimic = MonsterMimic {
            next: None,
            kind: Some(ObjectKindId(2)),
        };
        table.drops = vec![
            treasure.clone(),
            MonsterDrop {
                next: Some(MonsterDropId(0)),
                ..treasure.clone()
            },
            treasure.clone(),
        ];
        table.friends = vec![
            friend.clone(),
            MonsterFriends {
                next: Some(MonsterFriendsId(0)),
                ..friend.clone()
            },
            friend.clone(),
        ];
        table.friends_bases = vec![
            base_friend.clone(),
            MonsterFriendsBase {
                next: Some(MonsterFriendsBaseId(0)),
                ..base_friend.clone()
            },
            base_friend.clone(),
        ];
        table.mimics = vec![
            mimic.clone(),
            MonsterMimic {
                next: Some(MonsterMimicId(0)),
                ..mimic.clone()
            },
            mimic.clone(),
        ];
        let lore = &mut table.records[race.0 as usize];
        if populated {
            *lore = MonsterLore {
                ridx: 4,
                sights: 7,
                deaths: 4,
                pkills: 5,
                thefts: 2,
                tkills: 70,
                wake: 14,
                ignore: 11,
                drop_gold: 6,
                drop_item: 4,
                cast_innate: 12,
                cast_spell: 3,
                all_known: true,
                armour_known: true,
                drop_known: true,
                sleep_known: true,
                spell_freq_known: true,
                innate_freq_known: true,
                flags: [0xff; RF_SIZE],
                spell_flags: [0xff; RSF_SIZE],
                drops: Some(MonsterDropId(1)),
                friends: Some(MonsterFriendsId(1)),
                friends_base: Some(MonsterFriendsBaseId(1)),
                mimic_kinds: Some(MonsterMimicId(1)),
                ..MonsterLore::default()
            };
        }
        lore.blows = (1..=count)
            .map(|value| {
                let mut blow = MonsterBlow::default();
                if populated {
                    blow.dice.base = value;
                }
                blow
            })
            .collect();
        lore.blow_known = vec![populated; count as usize];
        let blows_ptr = lore.blows.as_ptr();
        let known_ptr = lore.blow_known.as_ptr();
        wipe_monster_lore(&mut table, race);
        if scenario == "repeated" {
            wipe_monster_lore(&mut table, race);
        }

        let lore = &table.records[race.0 as usize];
        assert_eq!(
            (lore.blows.len(), lore.blow_known.len()),
            (count as usize, count as usize)
        );
        let cleared = MonsterLore {
            blows: vec![MonsterBlow::default(); count as usize],
            blow_known: vec![false; count as usize],
            ..MonsterLore::default()
        };
        if populated {
            assert_eq!(
                table.drops[..2],
                [MonsterDrop::default(), MonsterDrop::default()]
            );
            assert_eq!(
                table.friends[..2],
                [MonsterFriends::default(), MonsterFriends::default()]
            );
            assert_eq!(
                table.friends_bases[..2],
                [MonsterFriendsBase::default(), MonsterFriendsBase::default()]
            );
            assert_eq!(
                table.mimics[..2],
                [MonsterMimic::default(), MonsterMimic::default()]
            );
        }
        assert_eq!(table.drops[2], treasure);
        assert_eq!(table.friends[2], friend);
        assert_eq!(table.friends_bases[2], base_friend);
        assert_eq!(table.mimics[2], mimic);
        writeln!(
            &mut actual,
            "{scenario}\t{count}\t{}\t{}\t{}\t{}\t{}\t{}",
            u8::from(lore.blows.as_ptr() == blows_ptr),
            u8::from(lore.blow_known.as_ptr() == known_ptr),
            u8::from(*lore == cleared),
            u8::from(lore.blows == cleared.blows),
            u8::from(lore.blow_known == cleared.blow_known),
            u8::from(table.records[6] == peer),
        )
        .unwrap();
    }
    assert_eq!(actual, expected);
}

// BEGIN GENERATED SIGNATURE STUBS

/// Port of `src/mon-lore.h:get_attack_colors:77-77`.
pub fn get_attack_colors(melee_colors: &mut [i32]) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
