#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

/// Refresh the properties inferred from recorded monster observations.
/// Port of `src/mon-lore.c:lore_update:598-700`.
pub fn lore_update(
    constants: &crate::types::misc::AngbandConstants,
    lore: Option<&mut crate::mon::types::MonsterLore>,
    p: Option<&mut crate::player::types::Player>,
    race: Option<&crate::mon::types::MonsterRace>,
) {
    use super::util::create_mon_flag_mask;
    use crate::base::bitflag::{flag_copy, flag_is_equal, flag_is_subset, flag_setall, flag_union};
    use crate::mon::types::MonsterFlagType::{
        RFT_DISP, RFT_DROP, RFT_GEN, RFT_MAX, RFT_OBV, RFT_RACE_A, RFT_RACE_N,
    };
    use crate::types::misc::{Bitflag, MonsterRaceId, RF_SIZE, RSF_SIZE};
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

    if let Some(player) = p {
        if player.upkeep.monster_race == Some(MonsterRaceId(race.ridx)) {
            // src/player-calcs.h:PR_MONSTER:72.
            const PR_MONSTER: u32 = 0x00200000;
            player.upkeep.redraw |= PR_MONSTER;
        }
    }
}

// BEGIN GENERATED SIGNATURE STUBS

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
    todo!()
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
    todo!()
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
/// Rust ownership signature.
/// Port of `src/mon-lore.c:lore_learn_flag:362-379`.
pub fn lore_learn_flag(
    constants: &crate::types::misc::AngbandConstants,
    lore: Option<&mut crate::mon::types::MonsterLore>,
    p: Option<&mut crate::player::types::Player>,
    race: Option<&crate::mon::types::MonsterRace>,
    flag: i32,
) {
    todo!()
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
    game_data: &crate::types::state::GameData,
    game_state: &mut crate::types::state::GameState,
    lore: Option<&mut crate::mon::types::MonsterLore>,
    p: Option<&mut crate::player::types::Player>,
    race: Option<&crate::mon::types::MonsterRace>,
    args: &[crate::types::state::VariadicArg],
) {
    todo!()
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
    todo!()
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
    todo!()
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
    game_data: &crate::types::state::GameData,
    lore: Option<&mut crate::mon::types::MonsterLore>,
    blow_index: i32,
) -> bool {
    todo!()
}
/// Record in the lore that a player died due to a monster.
///
/// \param lore is the lore record for the type of monster that killed the
/// player.
/// \param p is the player that was killed.
/// \param race points to the race record for the monster that was killed.
/// Port of `src/mon-lore.c:lore_record_player_death:518-527`.
pub fn lore_record_player_death(
    lore: Option<&mut crate::mon::types::MonsterLore>,
    p: Option<&mut crate::player::types::Player>,
    race: Option<&crate::mon::types::MonsterRace>,
) {
    todo!()
}
/// Record in the lore that a player killed a monster.
///
/// \param lore is the lore record for the type of monster that was killed
/// by the player.
/// \param p is the player that killed the monster.
/// \param race points to the race record for the monster that was killed.
/// Port of `src/mon-lore.c:lore_record_player_victory:538-566`.
pub fn lore_record_player_victory(
    game_data: &crate::types::state::GameData,
    game_state: &mut crate::types::state::GameState,
    lore: Option<&mut crate::mon::types::MonsterLore>,
    p: Option<&mut crate::player::types::Player>,
    race: Option<&crate::mon::types::MonsterRace>,
) {
    todo!()
}
/// Record in the lore that a player sighted a monster.
///
/// \param lore is the lore record for the type of monster seen by the player.
/// \param p is the player of interest.
/// \param race points to the race record for the monster seen.
/// Rust ownership signature.
/// Port of `src/mon-lore.c:lore_record_sighting:576-586`.
pub fn lore_record_sighting(
    constants: &crate::types::misc::AngbandConstants,
    lore: Option<&mut crate::mon::types::MonsterLore>,
    p: Option<&mut crate::player::types::Player>,
    race: Option<&crate::mon::types::MonsterRace>,
) {
    todo!()
}
/// Learn everything about a monster.
///
/// Sets the all_known variable, all flags and all relevant spell flags.  Does
/// not mark what needs to be redrawn in the user interface.
/// Port of `src/mon-lore.c:cheat_monster_lore:708-717`.
pub fn cheat_monster_lore(
    game_data: &crate::types::state::GameData,
    game_state: &mut crate::types::state::GameState,
    lore: Option<&mut crate::mon::types::MonsterLore>,
    race: Option<&crate::mon::types::MonsterRace>,
) {
    todo!()
}
/// Forget everything about a monster.
///
/// Does not mark what needs to be redrawn in the user interface.
/// Port of `src/mon-lore.c:wipe_monster_lore:724-772`.
pub fn wipe_monster_lore(
    game_data: &mut crate::types::state::GameData,
    lore: Option<&mut crate::mon::types::MonsterLore>,
    race: Option<&crate::mon::types::MonsterRace>,
) {
    todo!()
}
/// Learn about a monster (by "probing" it).
///
/// \param mon points to the monster being probed.
/// \param p is the player doing the probing.
/// Port of `src/mon-lore.c:lore_do_probe:780-786`.
pub fn lore_do_probe(
    game_data: &crate::types::state::GameData,
    lore: &mut crate::types::state::Lore,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
    mon: Option<&crate::mon::types::Monster>,
) {
    todo!()
}
/// Determine whether the monster is fully known
///
/// \param lore points to the lore record to inspect for the monster.
/// \param race points to the race of the monster.
/// Rust ownership signature.
/// Port of `src/mon-lore.c:lore_is_fully_known:794-836`.
pub fn lore_is_fully_known(
    constants: &crate::types::misc::AngbandConstants,
    lore: Option<&crate::mon::types::MonsterLore>,
    race: Option<&crate::mon::types::MonsterRace>,
) -> bool {
    todo!()
}
/// Take note that the given monster just dropped some treasure
///
/// Note that learning the "GOOD"/"GREAT" flags gives information
/// about the treasure (even when the monster is killed for the first
/// time, such as uniques, and the treasure has not been examined yet).
///
/// This "indirect" method was used to prevent the player from learning
/// exactly how much treasure a monster can drop from observing only
/// a single example of a drop.  This method actually observes how much
/// gold and items are dropped, and remembers that information to be
/// described later by the monster recall code.  It gives the player a chance
/// to learn if a monster drops only objects or only gold.
/// Port of `src/mon-lore.c:lore_treasure:853-894`.
pub fn lore_treasure(
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    p: Option<&mut crate::player::types::Player>,
    mon: Option<&crate::mon::types::Monster>,
    num_item: i32,
    num_gold: i32,
) {
    todo!()
}
/// Copies into `flags` the flags of the given monster race that are known
/// to the given lore structure (usually the player's knowledge).
///
/// Known flags will be 1 for present, or 0 for not present. Unknown flags
/// will always be 0.
/// Port of `src/mon-lore.c:monster_flags_known:903-908`.
pub fn monster_flags_known(
    lore: Option<&crate::mon::types::MonsterLore>,
    race: Option<&crate::mon::types::MonsterRace>,
    flags: &mut [crate::types::misc::Bitflag],
) {
    todo!()
}
/// Append the kill history to a texblock for a given monster race.
///
/// Known race flags are passed in for simplicity/efficiency.
///
/// \param tb is the textblock we are adding to.
/// \param race is the monster race we are describing.
/// \param lore is the known information about the monster race.
/// \param known_flags is the preprocessed bitfield of race flags known to the
/// player.
/// Port of `src/mon-lore.c:lore_append_kills:1230-1298`.
pub fn lore_append_kills(
    tb: Option<&mut crate::base::textblock::Textblock>,
    race: Option<&crate::mon::types::MonsterRace>,
    lore: Option<&crate::mon::types::MonsterLore>,
    known_flags: &[crate::types::misc::Bitflag],
) {
    todo!()
}
/// Append the monster race description to a textblock.
///
/// \param tb is the textblock we are adding to.
/// \param race is the monster race we are describing.
/// Port of `src/mon-lore.c:lore_append_flavor:1306-1311`.
pub fn lore_append_flavor(
    tb: Option<&mut crate::base::textblock::Textblock>,
    race: Option<&crate::mon::types::MonsterRace>,
) {
    todo!()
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
    player: &mut crate::player::types::Player,
    game_state: &mut crate::types::state::GameState,
    tb: Option<&mut crate::base::textblock::Textblock>,
    race: Option<&crate::mon::types::MonsterRace>,
    lore: Option<&crate::mon::types::MonsterLore>,
    known_flags: &mut [crate::types::misc::Bitflag],
) {
    todo!()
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
    game_data: &crate::types::state::GameData,
    player: &crate::player::types::Player,
    tb: Option<&mut crate::base::textblock::Textblock>,
    race: Option<&crate::mon::types::MonsterRace>,
    lore: Option<&crate::mon::types::MonsterLore>,
    known_flags: &mut [crate::types::misc::Bitflag],
) {
    todo!()
}
/// Append the experience value description to a textblock.
///
/// Known race flags are passed in for simplicity/efficiency.
///
/// \param tb is the textblock we are adding to.
/// \param race is the monster race we are describing.
/// \param lore is the known information about the monster race.
/// \param known_flags is the preprocessed bitfield of race flags known to the
/// player.
/// Port of `src/mon-lore.c:lore_append_exp:1483-1541`.
pub fn lore_append_exp(
    player: &crate::player::types::Player,
    tb: Option<&mut crate::base::textblock::Textblock>,
    race: Option<&crate::mon::types::MonsterRace>,
    lore: Option<&crate::mon::types::MonsterLore>,
    known_flags: &mut [crate::types::misc::Bitflag],
) {
    todo!()
}
/// Append the monster drop description to a textblock.
///
/// Known race flags are passed in for simplicity/efficiency.
///
/// \param tb is the textblock we are adding to.
/// \param race is the monster race we are describing.
/// \param lore is the known information about the monster race.
/// \param known_flags is the preprocessed bitfield of race flags known to the
/// player.
/// Port of `src/mon-lore.c:lore_append_drop:1554-1638`.
pub fn lore_append_drop(
    rng: &mut crate::types::state::Rng,
    tb: Option<&mut crate::base::textblock::Textblock>,
    race: Option<&crate::mon::types::MonsterRace>,
    lore: Option<&crate::mon::types::MonsterLore>,
    known_flags: &mut [crate::types::misc::Bitflag],
) {
    todo!()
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
/// Port of `src/mon-lore.c:lore_append_abilities:1653-1809`.
pub fn lore_append_abilities(
    game_state: &mut crate::types::state::GameState,
    tb: Option<&mut crate::base::textblock::Textblock>,
    race: Option<&crate::mon::types::MonsterRace>,
    lore: Option<&crate::mon::types::MonsterLore>,
    known_flags: &mut [crate::types::misc::Bitflag],
) {
    todo!()
}
/// Append how the monster reacts to intruders and at what distance it does so.
///
/// \param tb is the textblock we are adding to.
/// \param race is the monster race we are describing.
/// \param lore is the known information about the monster race.
/// \param known_flags is the preprocessed bitfield of race flags known to the
/// player.
/// Port of `src/mon-lore.c:lore_append_awareness:1820-1838`.
pub fn lore_append_awareness(
    tb: Option<&mut crate::base::textblock::Textblock>,
    race: Option<&crate::mon::types::MonsterRace>,
    lore: Option<&crate::mon::types::MonsterLore>,
    known_flags: &mut [crate::types::misc::Bitflag],
) {
    todo!()
}
/// Append information about what other races the monster appears with and if
/// they work together.
///
/// \param tb is the textblock we are adding to.
/// \param race is the monster race we are describing.
/// \param lore is the known information about the monster race.
/// \param known_flags is the preprocessed bitfield of race flags known to the
/// player.
/// Port of `src/mon-lore.c:lore_append_friends:1850-1867`.
pub fn lore_append_friends(
    tb: Option<&mut crate::base::textblock::Textblock>,
    race: Option<&crate::mon::types::MonsterRace>,
    lore: Option<&crate::mon::types::MonsterLore>,
    known_flags: &mut [crate::types::misc::Bitflag],
) {
    todo!()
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
/// Port of `src/mon-lore.c:lore_append_spells:1881-2010`.
pub fn lore_append_spells(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    tb: Option<&mut crate::base::textblock::Textblock>,
    race: Option<&crate::mon::types::MonsterRace>,
    lore: Option<&crate::mon::types::MonsterLore>,
    known_flags: &mut [crate::types::misc::Bitflag],
) {
    todo!()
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
    game_data: &mut crate::types::state::GameData,
    player: &crate::player::types::Player,
    rng: &mut crate::types::state::Rng,
    tb: Option<&mut crate::base::textblock::Textblock>,
    race: Option<&crate::mon::types::MonsterRace>,
    lore: Option<&crate::mon::types::MonsterLore>,
    known_flags: &mut [crate::types::misc::Bitflag],
) {
    todo!()
}
/// Get the lore record for this monster race.
/// Rust ownership signature.
/// Port of `src/mon-lore.c:get_lore:2137-2141`.
pub fn get_lore(
    lore: &mut crate::data::lore::LoreTable,
    race: crate::types::misc::MonsterRaceId,
) -> Option<&mut crate::mon::types::MonsterLore> {
    todo!()
}
/// Save the lore to a file in the user directory.
///
/// \param name is the filename
///
/// \returns true on success, false otherwise.
/// Port of `src/mon-lore.c:lore_save:2306-2319`.
pub fn lore_save(
    paths: &crate::types::state::Paths,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    name: Option<&std::ffi::CStr>,
) -> bool {
    todo!()
}
/// Port of `src/mon-lore.h:get_attack_colors:77-77`.
pub fn get_attack_colors(melee_colors: &mut [i32]) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
