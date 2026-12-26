#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]
// The generator places its stub block after the hand-written items.
#![cfg_attr(test, allow(clippy::items_after_test_module))]

use crate::base::file::AngFile;
use crate::base::rand::{randcalc_max, randcalc_min};
use crate::base::textblock::Textblock;
use crate::base::util::{
    my_rational_construct, my_rational_product, my_rational_sum, my_rational_to_uint,
};
use crate::list::stats::{STAT_DEX, STAT_STR};
use crate::obj::gear::{equipped_item_by_slot_name, slot_object};
use crate::obj::knowledge::object_effect_is_known;
use crate::obj::pile::object_copy;
use crate::obj::slays::{
    append_brand, append_slay, copy_brands, copy_slays, player_has_temporary_brand,
    player_has_temporary_slay,
};
use crate::obj::tval::{
    tval_is_edible, tval_is_melee_weapon, tval_is_potion, tval_is_rod, tval_is_scroll,
    tval_is_useable, tval_is_wand,
};
use crate::obj::types::{DetachedObject, EgoItemId, Object, ObjectLocation};
use crate::obj::util::{
    get_use_device_chance, object_effect, object_to_dam, object_to_hit, object_weight_one,
};
use crate::player::attack::{
    apply_deadliness, chance_of_melee_hit_base, chance_of_missile_hit_base,
};
use crate::player::calcs::calc_bonuses;
use crate::player::types::{
    Player, PlayerState, SKILL_TO_HIT_BOW, SKILL_TO_HIT_MELEE, SKILL_TO_HIT_THROW,
};
use crate::rules::effects::{effect_aim, EffectStore};
use crate::types::misc::{
    AngbandConstants, CriticalLevel, EffectId, MyRational, OCriticalLevel, ObjectContainer,
    ObjectId,
};
use crate::types::slots;
use crate::types::state::{GameData, GameState, Rng};

/// The affine critical expectation and its unrounded remainder terms.
#[derive(Debug, PartialEq, Eq)]
struct CriticalExpectation {
    mult: i32,
    add: i32,
    div: i32,
    mult_round: i32,
    add_round: i32,
    scl_round: i32,
}

/// Expected dice conditional on an alternate critical occurring.
/// `src/obj-info.c:sum_o_criticals:435-459` (static).
fn sum_o_criticals(mut level: Option<&OCriticalLevel>) -> MyRational {
    let mut remaining = my_rational_construct(1, 1);
    let mut dice = my_rational_construct(0, 1);
    while let Some(current) = level {
        level = current.next.as_deref();
        let chance = if level.is_some() { current.chance } else { 1 };
        let level_dice = my_rational_construct(current.added_dice, chance);
        dice = my_rational_sum(&dice, &my_rational_product(&level_dice, &remaining));
        if level.is_some() {
            let missed = my_rational_construct(chance - 1, chance);
            remaining = my_rational_product(&remaining, &missed);
        }
    }
    dice
}

fn standard_critical_expectation(
    chance: i32,
    chance_range: i32,
    weight: i32,
    power_weight_scale: i32,
    random_power: i32,
    levels: Option<&CriticalLevel>,
) -> CriticalExpectation {
    let chance = chance.max(0).min(chance_range);
    const DIV: i32 = 100;
    let mut result = CriticalExpectation {
        mult: DIV,
        add: 0,
        div: DIV,
        mult_round: 0,
        add_round: 0,
        scl_round: 1,
    };
    let Some(first) = levels.filter(|_| chance > 0) else {
        return result;
    };

    // A cutoff belongs to the next band. The final band takes the rest of
    // the power interval regardless of its recorded cutoff.
    let mut start = power_weight_scale * weight + 1;
    let stop = start + random_power;
    let mut mult_sum = 0;
    let mut add_sum = 0;
    for level in std::iter::successors(Some(first), |level| level.next.as_deref()) {
        let level_stop = if level.next.is_some() {
            stop.min(level.cutoff)
        } else {
            stop
        };
        if level_stop > start {
            let weight = level_stop - start;
            mult_sum += weight * (level.mult - 1);
            add_sum += weight * level.add;
            start = level_stop;
        }
        if start >= stop {
            break;
        }
    }

    let scale = (chance_range / DIV) * random_power;
    let mult = chance * mult_sum;
    let add = chance * add_sum;
    result.mult += mult / scale;
    result.add = add / scale;
    result.mult_round = mult % scale;
    result.add_round = add % scale;
    result.scl_round = scale;
    result
}

/// Estimate the affine contribution of standard melee criticals.
/// `src/obj-info.c:calculate_melee_crits:468-554` (static).
fn calculate_melee_crits(
    config: &AngbandConstants,
    p: &Player,
    state: Option<&PlayerState>,
    weight: i32,
    plus: i32,
) -> CriticalExpectation {
    let state = state.unwrap_or(&p.state);
    let chance = config.m_crit_chance_weight_scl * weight
        + config.m_crit_chance_toh_scl * (state.to_h + plus)
        + config.m_crit_chance_level_scl * i32::from(p.lev)
        + config.m_crit_chance_toh_skill_scl * state.skills[SKILL_TO_HIT_MELEE]
        + config.m_crit_chance_offset;
    standard_critical_expectation(
        chance,
        config.m_crit_chance_range,
        weight,
        config.m_crit_power_weight_scl,
        config.m_crit_power_random,
        config.m_crit_level_head.as_deref(),
    )
}

/// Estimate the affine contribution of standard launched or thrown criticals.
/// `src/obj-info.c:calculate_missile_crits:635-727` (static).
fn calculate_missile_crits(
    config: &AngbandConstants,
    p: &Player,
    state: Option<&PlayerState>,
    weight: i32,
    plus: i32,
    launched: bool,
) -> CriticalExpectation {
    let state = state.unwrap_or(&p.state);
    let skill = if launched {
        config.r_crit_chance_launched_toh_skill_scl * state.skills[SKILL_TO_HIT_BOW]
    } else {
        config.r_crit_chance_thrown_toh_skill_scl * state.skills[SKILL_TO_HIT_THROW]
    };
    let chance = config.r_crit_chance_weight_scl * weight
        + config.r_crit_chance_toh_scl * (state.to_h + plus)
        + config.r_crit_chance_level_scl * i32::from(p.lev)
        + config.r_crit_chance_offset
        + skill;
    standard_critical_expectation(
        chance,
        config.r_crit_chance_range,
        weight,
        config.r_crit_power_weight_scl,
        config.r_crit_power_random,
        config.r_crit_level_head.as_deref(),
    )
}

// The base hit queries only read PlayerState. A temporary projection keeps
// the same query rules when evaluating a hypothetical state.
fn critical_hit_score(
    p: &Player,
    state: Option<&PlayerState>,
    hit: impl FnOnce(&Player) -> i32,
) -> i32 {
    match state {
        Some(state) => hit(&Player {
            state: state.clone(),
            ..Player::default()
        }),
        None => hit(p),
    }
}

fn alternate_critical_dice(
    numerator: i32,
    denominator: i32,
    levels: &OCriticalLevel,
    cached: MyRational,
) -> (u32, MyRational) {
    if numerator <= 0 || denominator <= 0 {
        return (0, my_rational_construct(0, 1));
    }
    let maximum = if cached.n == 0 {
        sum_o_criticals(Some(levels))
    } else {
        cached
    };
    let expected = if numerator < denominator {
        let chance = my_rational_construct(numerator as u32, denominator as u32);
        my_rational_product(&chance, &maximum)
    } else {
        maximum
    };
    let mut remainder = 0;
    let dice = my_rational_to_uint(&expected, 100, Some(&mut remainder));
    (dice, my_rational_construct(remainder, expected.d))
}

/// Return the scaled alternate melee dice contribution and its exact fraction.
/// `src/obj-info.c:o_calculate_melee_crits:568-630` (static).
fn o_calculate_melee_crits(
    data: &GameData,
    p: &Player,
    state: Option<&PlayerState>,
    obj: &Object,
) -> (u32, MyRational) {
    let config = &data.constants;
    let Some(levels) = config.o_m_crit_level_head.as_deref() else {
        return (0, my_rational_construct(0, 1));
    };
    let hit = critical_hit_score(p, state, |p| {
        chance_of_melee_hit_base(data, Some(p), Some(obj))
    });
    let power = hit * config.o_m_crit_power_toh_scl_num / config.o_m_crit_power_toh_scl_den;
    alternate_critical_dice(
        power * config.o_m_crit_chance_power_scl_num,
        power * config.o_m_crit_chance_power_scl_den + config.o_m_crit_chance_add_den,
        levels,
        config.o_m_max_added,
    )
}

/// Return the scaled alternate missile dice contribution and its exact fraction.
/// `src/obj-info.c:o_calculate_missile_crits:741-812` (static).
fn o_calculate_missile_crits(
    data: &GameData,
    p: &Player,
    state: Option<&PlayerState>,
    obj: &Object,
    launcher: Option<&Object>,
) -> (u32, MyRational) {
    let config = &data.constants;
    let Some(levels) = config.o_r_crit_level_head.as_deref() else {
        return (0, my_rational_construct(0, 1));
    };
    let hit = critical_hit_score(p, state, |p| {
        chance_of_missile_hit_base(data, Some(p), Some(obj), launcher)
    });
    let power = if launcher.is_some() {
        hit * config.o_r_crit_power_launched_toh_scl_num
            / config.o_r_crit_power_launched_toh_scl_den
    } else {
        hit * config.o_r_crit_power_thrown_toh_scl_num / config.o_r_crit_power_thrown_toh_scl_den
    };
    alternate_critical_dice(
        power * config.o_r_crit_chance_power_scl_num,
        power * config.o_r_crit_chance_power_scl_den + config.o_r_crit_chance_add_den,
        levels,
        config.o_r_max_added,
    )
}

#[cfg(test)]
mod critical_tests {
    use super::*;
    use crate::base::bitflag::flag_on;
    use crate::list::object_flags::OF_THROWING;
    use crate::obj::types::OF_SIZE;

    fn levels(values: &[(i32, i32, i32)]) -> Option<Box<CriticalLevel>> {
        values
            .iter()
            .rev()
            .fold(None, |next, &(cutoff, mult, add)| {
                Some(Box::new(CriticalLevel {
                    next,
                    cutoff,
                    mult,
                    add,
                    msgt: 0,
                }))
            })
    }

    fn o_levels(values: &[(u32, u32)]) -> Option<Box<OCriticalLevel>> {
        values
            .iter()
            .rev()
            .fold(None, |next, &(chance, added_dice)| {
                Some(Box::new(OCriticalLevel {
                    next,
                    chance,
                    added_dice,
                    msgt: 0,
                }))
            })
    }

    fn config() -> AngbandConstants {
        AngbandConstants {
            m_crit_chance_weight_scl: 2,
            m_crit_chance_toh_scl: 3,
            m_crit_chance_level_scl: 5,
            m_crit_chance_toh_skill_scl: 7,
            m_crit_chance_offset: -10,
            m_crit_chance_range: 350,
            m_crit_power_weight_scl: 1,
            m_crit_power_random: 8,
            m_crit_level_head: levels(&[(10, 2, 3), (15, 4, 8), (0, 5, 11)]),
            r_crit_chance_weight_scl: 1,
            r_crit_chance_toh_scl: 2,
            r_crit_chance_level_scl: 3,
            r_crit_chance_launched_toh_skill_scl: 4,
            r_crit_chance_thrown_toh_skill_scl: 7,
            r_crit_chance_offset: -30,
            r_crit_chance_range: 510,
            r_crit_power_weight_scl: 2,
            r_crit_power_random: 5,
            r_crit_level_head: levels(&[(7, 2, -2), (12, 3, 5), (0, 6, 17)]),
            o_m_crit_power_toh_scl_num: 2,
            o_m_crit_power_toh_scl_den: 3,
            o_m_crit_chance_power_scl_num: 3,
            o_m_crit_chance_power_scl_den: 2,
            o_m_crit_chance_add_den: 23,
            o_m_crit_level_head: o_levels(&[(3, 1), (5, 2), (0, 4)]),
            o_r_crit_power_launched_toh_scl_num: 3,
            o_r_crit_power_launched_toh_scl_den: 5,
            o_r_crit_power_thrown_toh_scl_num: 2,
            o_r_crit_power_thrown_toh_scl_den: 7,
            o_r_crit_chance_power_scl_num: 2,
            o_r_crit_chance_power_scl_den: 1,
            o_r_crit_chance_add_den: 43,
            o_r_crit_level_head: o_levels(&[(2, 1), (4, 4), (0, 6)]),
            ..AngbandConstants::default()
        }
    }

    fn player_state(to_h: i32, melee: i32, bow: i32, throw: i32, bless_wield: bool) -> PlayerState {
        let mut state = PlayerState {
            to_h,
            bless_wield,
            ..PlayerState::default()
        };
        state.skills[SKILL_TO_HIT_MELEE] = melee;
        state.skills[SKILL_TO_HIT_BOW] = bow;
        state.skills[SKILL_TO_HIT_THROW] = throw;
        state
    }

    fn fixture_player() -> Player {
        Player {
            state: player_state(2, 9, 11, 5, false),
            lev: 6,
            ..Player::default()
        }
    }

    fn print_standard(label: &str, result: CriticalExpectation) {
        println!(
            "critical-case {label} {} {} {} {} {} {}",
            result.mult,
            result.add,
            result.div,
            result.mult_round,
            result.add_round,
            result.scl_round
        );
    }

    fn print_alternate(label: &str, result: (u32, MyRational)) {
        println!(
            "critical-case {label} {} {} {}",
            result.0, result.1.n, result.1.d
        );
    }

    #[test]
    fn conditional_dice_include_the_final_level_and_stop_after_certain_levels() {
        let config = config();
        let certain = o_levels(&[(1, 7), (0, 9)]);
        for (label, levels, expected) in [
            ("sum-none", None, MyRational { n: 0, d: 1 }),
            (
                "sum-melee",
                config.o_m_crit_level_head.as_deref(),
                MyRational { n: 41, d: 15 },
            ),
            (
                "sum-missile",
                config.o_r_crit_level_head.as_deref(),
                MyRational { n: 13, d: 4 },
            ),
            ("sum-certain", certain.as_deref(), MyRational { n: 7, d: 1 }),
        ] {
            let actual = sum_o_criticals(levels);
            assert_eq!(actual, expected);
            println!("critical-case {label} {} {}", actual.n, actual.d);
        }
    }

    #[test]
    fn standard_critical_projections_cover_cutoffs_rounding_and_state_overrides() {
        let mut config = config();
        let player = fixture_player();
        let state = player_state(-1, 3, 1, 8, true);
        assert_eq!(
            calculate_melee_crits(&config, &player, None, 8, 4),
            CriticalExpectation {
                mult: 217,
                add: 316,
                div: 100,
                mult_round: 0,
                add_round: 21,
                scl_round: 24
            },
        );
        assert_eq!(
            calculate_missile_crits(&config, &player, None, 0, 0, true),
            CriticalExpectation {
                mult: 107,
                add: -14,
                div: 100,
                mult_round: 5,
                add_round: -10,
                scl_round: 25
            },
        );
        for (label, weight, plus, use_override) in [
            ("melee-zero", 3, -50, false),
            ("melee-below", 0, 0, false),
            ("melee-crossings", 8, 4, false),
            ("melee-cutoff", 9, 4, false),
            ("melee-cap", 20, 90, false),
            ("melee-override", 8, 4, true),
        ] {
            print_standard(
                label,
                calculate_melee_crits(
                    &config,
                    &player,
                    use_override.then_some(&state),
                    weight,
                    plus,
                ),
            );
        }
        for (label, weight, plus, launched, use_override) in [
            ("missile-zero", 3, -200, false, false),
            ("missile-negative-add", 0, 0, true, false),
            ("missile-launched", 4, 3, true, false),
            ("missile-thrown", 4, 3, false, false),
            ("missile-cutoff", 3, 3, true, false),
            ("missile-cap", 6, 400, true, false),
            ("missile-override", 4, 3, false, true),
        ] {
            print_standard(
                label,
                calculate_missile_crits(
                    &config,
                    &player,
                    use_override.then_some(&state),
                    weight,
                    plus,
                    launched,
                ),
            );
        }

        config.m_crit_level_head = None;
        config.r_crit_level_head = None;
        for (label, actual) in [
            (
                "melee-no-levels",
                calculate_melee_crits(&config, &player, None, 8, 4),
            ),
            (
                "missile-no-levels",
                calculate_missile_crits(&config, &player, None, 4, 3, true),
            ),
        ] {
            assert_eq!(
                actual,
                CriticalExpectation {
                    mult: 100,
                    add: 0,
                    div: 100,
                    mult_round: 0,
                    add_round: 0,
                    scl_round: 1
                }
            );
            print_standard(label, actual);
        }
    }

    #[test]
    fn alternate_critical_projections_use_read_only_state_and_nonzero_caches() {
        let mut data = GameData {
            constants: config(),
            ..GameData::default()
        };
        let player = fixture_player();
        let before = player.state.clone();
        let state = player_state(-1, 3, 1, 8, true);
        let weapon = Object {
            to_h: 3,
            ..Object::default()
        };
        assert_eq!(
            o_calculate_melee_crits(&data, &player, None, &weapon),
            (238, MyRational { n: 6, d: 11 })
        );
        assert_eq!(
            o_calculate_melee_crits(&data, &player, Some(&state), &weapon),
            (190, MyRational { n: 30, d: 43 })
        );
        for (label, hit, use_override, cached) in [
            ("o-melee-zero", -5, false, false),
            ("o-melee-partial", 3, false, false),
            ("o-melee-override", 3, true, false),
            ("o-melee-cap", 30, false, false),
            ("o-melee-cached", 3, false, true),
        ] {
            let cache = if cached {
                my_rational_construct(5, 7)
            } else {
                MyRational::default()
            };
            data.constants.o_m_max_added = cache;
            let obj = Object {
                to_h: hit,
                ..Object::default()
            };
            print_alternate(
                label,
                o_calculate_melee_crits(&data, &player, use_override.then_some(&state), &obj),
            );
            assert_eq!(data.constants.o_m_max_added, cache);
        }
        for (label, hit, launch_hit, throwing, use_override, cached) in [
            ("o-missile-zero", -40, None, true, false, false),
            ("o-missile-launched", 5, Some(4), false, false, false),
            ("o-missile-thrown", 5, None, true, false, false),
            ("o-missile-unflagged", 5, None, false, false, false),
            ("o-missile-override", 5, None, true, true, false),
            ("o-missile-cap", 5, Some(60), false, false, false),
            ("o-missile-cached", 5, Some(60), false, false, true),
        ] {
            let cache = if cached {
                my_rational_construct(9, 7)
            } else {
                MyRational::default()
            };
            data.constants.o_r_max_added = cache;
            let mut obj = Object {
                to_h: hit,
                ..Object::default()
            };
            if throwing {
                flag_on(&mut obj.flags, OF_SIZE, OF_THROWING);
            }
            let launcher = launch_hit.map(|to_h| Object {
                to_h,
                ..Object::default()
            });
            print_alternate(
                label,
                o_calculate_missile_crits(
                    &data,
                    &player,
                    use_override.then_some(&state),
                    &obj,
                    launcher.as_ref(),
                ),
            );
            assert_eq!(data.constants.o_r_max_added, cache);
        }
        assert_eq!(player.state, before);

        data.constants.o_m_crit_level_head = None;
        data.constants.o_r_crit_level_head = None;
        let obj = Object {
            to_h: 6,
            ..Object::default()
        };
        for (label, actual) in [
            (
                "o-melee-no-levels",
                o_calculate_melee_crits(&data, &player, None, &obj),
            ),
            (
                "o-missile-no-levels",
                o_calculate_missile_crits(&data, &player, None, &obj, None),
            ),
        ] {
            assert_eq!(actual, (0, MyRational { n: 0, d: 1 }));
            print_alternate(label, actual);
        }
    }
}

fn known_in_arena<'a>(arena: &'a [Option<Object>], real: &Object) -> Option<&'a Object> {
    slots::get(arena, usize::from(real.known?.0))
}

fn merge_damage_properties(
    data: &GameData,
    known: &Object,
    brands: &mut Vec<bool>,
    slays: &mut Vec<bool>,
) {
    copy_brands(
        data,
        brands,
        (!known.brands.is_empty()).then_some(&known.brands),
    );
    copy_slays(
        data,
        slays,
        (!known.slays.is_empty()).then_some(&known.slays),
    );
}

fn damage_target_pair<'a>(
    game_state: &'a GameState,
    player: &Player,
    obj: &'a ObjectLocation<'_>,
    gear_snapshot: &'a mut Option<DetachedObject>,
) -> Option<(&'a Object, &'a Object)> {
    let pair = match obj {
        ObjectLocation::Listed(target) => match target.container {
            ObjectContainer::Gear => {
                let real = player.gear_object(target.id)?;
                // Bonus calculation borrows the player mutably while evaluating
                // the weapon. Keep an independent copy of the listed pair.
                let copy = |source| {
                    let mut destination = Object::default();
                    object_copy(&mut destination, source);
                    destination
                };
                *gear_snapshot = Some(DetachedObject {
                    real: copy(real),
                    known: known_in_arena(&player.known_gear_slots, real).map(copy),
                });
                let snapshot = gear_snapshot.as_ref()?;
                Some((&snapshot.real, snapshot.known.as_ref()))
            }
            ObjectContainer::Chunk => game_state.cave.and_then(|cave| {
                let real = game_state.chunk(cave)?.object(target.id)?;
                let known = real
                    .known
                    .and_then(|id| game_state.chunk(player.cave?)?.object(id));
                Some((real, known))
            }),
            _ => None,
        },
        ObjectLocation::Stock { store, id } => game_state.stores.get(store.0).and_then(|store| {
            let real = store.stock_object(*id)?;
            Some((real, known_in_arena(&store.known_stock_slots, real)))
        }),
        ObjectLocation::Detached(detached) => detached
            .as_ref()
            .map(|detached| (&detached.real, detached.known.as_ref())),
    };
    let (real, known) = pair?;
    Some((real, known?))
}

fn damage_state(
    game_data: &GameData,
    game_state: &GameState,
    player: &mut Player,
    real: &Object,
    known: &Object,
    throw: bool,
) -> (PlayerState, bool, Option<ObjectId>) {
    let slots = &game_data.bodies.slots;
    let launcher = equipped_item_by_slot_name(slots, player, c"shooting").filter(|&id| {
        player.state.ammo_tval == i32::from(real.tval) && !throw && player.gear_object(id).is_some()
    });
    let weapon = tval_is_melee_weapon(Some(real)) && !throw;

    let mut state = player.state.clone();
    state.stat_ind[STAT_STR as usize] = 0;
    state.stat_ind[STAT_DEX as usize] = 0;
    calc_bonuses(
        game_data,
        game_state,
        weapon.then_some((real, Some(known))),
        player,
        &mut state,
        true,
        false,
    );

    (state, weapon, launcher)
}

fn damage_properties(
    game_data: &GameData,
    player: &Player,
    known: &Object,
    launcher: Option<&Object>,
    weapon: bool,
    nonweap_slay: &mut bool,
) -> (Vec<bool>, Vec<bool>) {
    let brand_count = usize::from(game_data.constants.brand_max);
    let slay_count = usize::from(game_data.constants.slay_max);
    let mut brands = vec![false; brand_count];
    let mut slays = vec![false; slay_count];
    merge_damage_properties(game_data, known, &mut brands, &mut slays);
    if let Some(known) = launcher {
        merge_damage_properties(game_data, known, &mut brands, &mut slays);
    }

    *nonweap_slay = false;
    if weapon {
        let slots = &game_data.bodies.slots;
        for slot in 2..i32::from(player.body.count) {
            let known = slot_object(slots, player, slot)
                .and_then(|id| player.gear_object(id))
                .and_then(|gear| known_in_arena(&player.known_gear_slots, gear));
            if let Some(known) =
                known.filter(|known| !known.brands.is_empty() || !known.slays.is_empty())
            {
                *nonweap_slay = true;
                merge_damage_properties(game_data, known, &mut brands, &mut slays);
            }
        }
        for index in 1..brand_count as i32 {
            if player_has_temporary_brand(game_data, Some(player), index)
                && append_brand(game_data, &mut brands, index)
            {
                *nonweap_slay = true;
            }
        }
        for index in 1..slay_count as i32 {
            if player_has_temporary_slay(game_data, Some(player), index)
                && append_slay(game_data, &mut slays, index)
            {
                *nonweap_slay = true;
            }
        }
    }

    brands.truncate(brand_count);
    slays.truncate(slay_count);
    (brands, slays)
}

fn project_property_damage<T>(
    selected: &[bool],
    properties: &[T],
    output: &mut [i32],
    project: impl Fn(&T) -> i32,
) -> bool {
    let mut has_property = false;
    for (index, (&active, property)) in selected.iter().zip(properties).enumerate().skip(1) {
        if active {
            has_property = true;
            if let Some(damage) = output.get_mut(index) {
                *damage = project(property);
            }
        }
    }
    has_property
}

/// Gets information about the average damage/turn that can be inflicted if
/// the player uses the given weapon.  Uses the standard (not O) damage
/// calculations.
///
/// \param obj is the melee weapon or launched/thrown missile to evaluate.
/// \param normal_damage is dereferenced and set to the average damage per
/// turn times ten if no brands or slays are effective.
/// \param brand_damage must point to z_info->brand_max ints.  brand_damage[i]
/// is set to the average damage per turn times ten with the ith brand from the
/// global brands array if that brand is present and is not overridden by a
/// more powerful brand that is also present for the same element; otherwise,
/// brand_damage[i] is not modified.
/// \param slay_damage must point to z_info->slay_max ints.  slay_damage[i]
/// is set to the average damage per turn times ten with the ith slay from the
/// global slays array if that slay is present and is not overridden by a
/// more powerful slay that is also present for the same monsters; otherwise,
/// slay_damage[i] is not modified.
/// \param nonweap_slay is dereferenced and set to true if an off-weapon slay
/// or brand affects the damage or to false if no off-weapon slay or brand
/// affects the damage.
/// \param throw causes, if true, the damage to be calculated as if obj is
/// thrown.
/// \return true if there is at least one known brand or slay that could
/// affect the damage; otherwise, return false.
///
/// Note that the results are meaningless if called on a fake ego object as
/// the actual ego may have different properties.
/// Port of `src/obj-info.c:obj_known_damage:1046-1256`.
pub fn obj_known_damage(
    game_data: &GameData,
    game_state: &GameState,
    player: &mut Player,
    obj: ObjectLocation<'_>,
    normal_damage: &mut i32,
    brand_damage: &mut [i32],
    slay_damage: &mut [i32],
    nonweap_slay: &mut bool,
    throw: bool,
) -> bool {
    let mut gear_snapshot = None;
    let Some((real, known)) = damage_target_pair(game_state, player, &obj, &mut gear_snapshot)
    else {
        return false;
    };
    let (state, weapon, launcher_id) =
        damage_state(game_data, game_state, player, real, known, throw);
    let ammo = launcher_id.is_some();

    let (dice, sides) = (i32::from(known.dd), i32::from(known.ds));
    if dice == 0 || sides == 0 {
        return false;
    }

    let mut damage = (sides + 1) * dice * 5;
    let plus = object_to_hit(game_data, Some(known));
    let weight = i32::from(object_weight_one(game_data, Some(real)));
    let bonus_damage = object_to_dam(game_data, Some(known)) * 10;
    let launcher_known = launcher_id
        .and_then(|id| player.gear_object(id))
        .and_then(|bow| known_in_arena(&player.known_gear_slots, bow));
    let mut pre_critical = 0;
    let mut post_critical = 0;
    let crit = if weapon {
        pre_critical = bonus_damage;
        post_critical = state.to_d * 10;
        calculate_melee_crits(&game_data.constants, player, Some(&state), weight, plus)
    } else {
        damage += bonus_damage;
        if ammo {
            damage += object_to_dam(game_data, launcher_known) * 10;
        } else {
            damage *= 2 + weight / 12;
        }
        calculate_missile_crits(&game_data.constants, player, None, weight, plus, ammo)
    };

    let multiplier = if ammo { player.state.ammo_mult } else { 1 };
    let melee_adjustment = i32::from(!ammo && !throw);
    let project = |multiplier, slay| {
        let before = damage * multiplier + pre_critical;
        let after = before * crit.mult
            + 10 * crit.add
            + (before * crit.mult_round + 10 * crit.add_round) / crit.scl_round;
        let total = after / crit.div + post_critical;
        let remainder = after % crit.div;
        if weapon {
            let blows = state.num_blows;
            let scaled = total * blows + (remainder * blows) / crit.div;
            scaled / 100 + i32::from(scaled % 100 >= 50)
        } else if ammo {
            let shots = player.state.num_shots;
            let scaled = total * shots + (remainder * shots) / crit.div;
            scaled / 10 + i32::from(scaled % 10 >= 5)
        } else {
            // Thrown slays use inclusive halfway rounding in the pinned query.
            let halfway = (crit.div + 1) / 2;
            total + i32::from(remainder > halfway || (slay && remainder == halfway))
        }
    };

    let (brands, slays) = damage_properties(
        game_data,
        player,
        known,
        launcher_known,
        weapon,
        nonweap_slay,
    );
    let has_brand = project_property_damage(&brands, &game_data.brands, brand_damage, |brand| {
        project(multiplier + brand.multiplier - melee_adjustment, false)
    });
    let has_slay = project_property_damage(&slays, &game_data.slays, slay_damage, |slay| {
        project(multiplier + slay.multiplier - melee_adjustment, true)
    });
    *normal_damage = project(multiplier, false);
    has_brand || has_slay
}

/// Gets information about the average damage/turn that can be inflicted if
/// the player uses the given weapon.  Uses the OAngband damage calculations.
///
/// \param obj is the melee weapon or launched/thrown missile to evaluate.
/// \param normal_damage is dereferenced and set to the average damage per
/// turn times ten if no brands or slays are effective.
/// \param brand_damage must point to z_info->brand_max ints.  brand_damage[i]
/// is set to the average damage per turn times ten with the ith brand from the
/// global brands array if that brand is present and is not overridden by a
/// more power brand that is also present for the same element; otherwise,
/// brand_damage[i] is not modified.
/// \param slay_damage must point to z_info->slay_max ints.  slay_damage[i]
/// is set to the average damage times ten per turn with the ith slay from the
/// global slays array if that slay is present and is not overridden by a
/// more powerful slay that is also present for the same monsters; otherwise,
/// slay_damage[i] is not modified.
/// \param nonweap_slay is dereferenced and set to true if an off-weapon slay
/// or brand affects the damage or to false if no off-weapon slay or brand
/// affects the damage.
/// \param throw causes, if true, the damage to be calculated as if obj is
/// thrown.
/// \return true if there is at least one known brand or slay that could
/// affect the damage; otherwise, return false.
///
/// Note that the results are meaningless if called on a fake ego object as
/// the actual ego may have different properties.
/// Port of `src/obj-info.c:o_obj_known_damage:1287-1537`.
pub fn o_obj_known_damage(
    game_data: &GameData,
    game_state: &GameState,
    player: &mut Player,
    obj: ObjectLocation<'_>,
    normal_damage: &mut i32,
    brand_damage: &mut [i32],
    slay_damage: &mut [i32],
    nonweap_slay: &mut bool,
    throw: bool,
) -> bool {
    let mut gear_snapshot = None;
    let Some((real, known)) = damage_target_pair(game_state, player, &obj, &mut gear_snapshot)
    else {
        return false;
    };
    let (state, weapon, launcher_id) =
        damage_state(game_data, game_state, player, real, known, throw);
    let launcher = launcher_id.and_then(|id| player.gear_object(id));
    let ammo = launcher.is_some();

    let (mut dice, sides) = (100 * i32::from(known.dd), i32::from(known.ds));
    if dice == 0 || sides == 0 {
        return false;
    }

    let (added_dice, mut frac_dice) = if weapon {
        o_calculate_melee_crits(game_data, player, Some(&state), real)
    } else {
        o_calculate_missile_crits(game_data, player, None, real, launcher)
    };
    dice += added_dice as i32;
    if !weapon && !ammo {
        let thrown_scale = (2 + i32::from(object_weight_one(game_data, Some(real))) / 12) as u32;
        let mut remainder = 0;
        dice = dice * thrown_scale as i32
            + my_rational_to_uint(&frac_dice, thrown_scale, Some(&mut remainder)) as i32;
        frac_dice = my_rational_construct(remainder, frac_dice.d);
    }

    let mut die_average = 5 * (sides + 1);
    let launcher_known = launcher.and_then(|bow| known_in_arena(&player.known_gear_slots, bow));
    let mut deadliness = object_to_dam(game_data, Some(known)) + state.to_d;
    if ammo {
        die_average *= player.state.ammo_mult;
        deadliness += object_to_dam(game_data, launcher_known);
    }
    apply_deadliness(&mut die_average, deadliness);

    // Per-property damage carries an extra decimal place compared with normal damage.
    let per_turn = |whole, remainder, scale| {
        let (damage, divisor) = if weapon {
            let blows = state.num_blows;
            (blows * whole + blows * remainder / 1000, 1000 * scale)
        } else if ammo {
            let shots = player.state.num_shots;
            (shots * whole + shots * remainder / 1000, 100 * scale)
        } else {
            (whole, 10 * scale)
        };
        damage / divisor + i32::from(damage % divisor >= divisor / 2)
    };

    let project_property = |multiplier| {
        let scaled_average = die_average * multiplier;
        let average = scaled_average / 1000;
        let dice_remainder = dice * (scaled_average % 1000);
        let mut remainder = 0;
        let whole = dice * average
            + dice_remainder / 1000
            + my_rational_to_uint(&frac_dice, average as u32, Some(&mut remainder)) as i32;
        let fraction = my_rational_construct(remainder, frac_dice.d);
        let partial = my_rational_to_uint(&fraction, 1000, Some(&mut remainder)) as i32;
        let round = dice_remainder % 1000
            + partial
            + i32::from(remainder >= fraction.d.wrapping_add(1) / 2);

        let add = multiplier - 10;
        let flat_damage = if weapon {
            add * state.num_blows / 10
        } else if ammo {
            add * player.state.num_shots
        } else {
            add * 10
        };
        per_turn(whole, round, 10) + flat_damage
    };

    let (brands, slays) = damage_properties(
        game_data,
        player,
        known,
        launcher_known,
        weapon,
        nonweap_slay,
    );
    let has_brand = project_property_damage(&brands, &game_data.brands, brand_damage, |brand| {
        project_property(brand.o_multiplier)
    });
    let has_slay = project_property_damage(&slays, &game_data.slays, slay_damage, |slay| {
        project_property(slay.o_multiplier)
    });

    let mut remainder = 0;
    let normal = dice * die_average
        + my_rational_to_uint(&frac_dice, die_average as u32, Some(&mut remainder)) as i32
        + i32::from(remainder >= frac_dice.d.wrapping_add(1) / 2);
    *normal_damage = per_turn(normal / 1000, normal % 1000, 1);
    has_brand || has_slay
}

/// The effect information available to the item description.
#[derive(Default)]
struct KnownItemEffect<'a> {
    effect: Option<(&'a EffectStore, EffectId)>,
    aimed: bool,
    min_recharge: i32,
    max_recharge: i32,
    failure_chance: i32,
}

/// Determine what the item reveals about its effect, recharge and failure rate.
/// `in_store` indicates actual stock membership outside the player's home.
/// `src/obj-info.c:obj_known_effect:2037-2079` (static).
fn obj_known_effect<'a>(
    game_data: &'a GameData,
    effect_store: &'a EffectStore,
    p: &Player,
    obj: Option<&Object>,
    known: Option<&Object>,
    in_store: bool,
) -> Option<KnownItemEffect<'a>> {
    let item = obj?;
    let effect = object_effect(game_data, effect_store, obj);
    let store_consumable = in_store && tval_is_useable(obj);
    if !(object_effect_is_known(item, known) || store_consumable) {
        effect?;
        return Some(KnownItemEffect {
            aimed: tval_is_wand(obj) || tval_is_rod(obj),
            ..KnownItemEffect::default()
        });
    }

    let aimed = effect.is_some_and(|(owner, id)| effect_aim(owner, Some(id)));
    let max = randcalc_max(item.time);
    let (min_recharge, max_recharge) = if max > 0 {
        (randcalc_min(item.time), max)
    } else {
        (0, 0)
    };
    let failure_chance = if tval_is_edible(obj) || tval_is_potion(obj) || tval_is_scroll(obj) {
        0
    } else {
        get_use_device_chance(game_data, p, obj)
    };
    Some(KnownItemEffect {
        effect,
        aimed,
        min_recharge,
        max_recharge,
        failure_chance,
    })
}

#[cfg(test)]
mod known_item_effect_tests {
    use super::*;
    use crate::list::effects::{EF_BOLT, EF_HEAL_HP};
    use crate::list::tvals::{
        TV_FOOD, TV_MAX, TV_POTION, TV_RING, TV_ROD, TV_SCROLL, TV_STAFF, TV_WAND,
    };
    use crate::obj::types::{Activation, ActivationId, Artifact, ArtifactId, Effect, ObjectKind};
    use crate::player::types::SKILL_DEVICE;
    use crate::types::misc::{ObjectKindId, RandomValue};

    const AIMED: Option<EffectId> = Some(EffectId(0));
    const PLAIN: Option<EffectId> = Some(EffectId(1));
    const CHAIN: Option<EffectId> = Some(EffectId(2));
    const ACTIVATION: Option<ActivationId> = Some(ActivationId(0));
    const NULL_ACTIVATION: Option<ActivationId> = Some(ActivationId(1));

    #[derive(Clone, Copy)]
    struct Sample {
        tval: i32,
        effect: Option<EffectId>,
        known: Option<EffectId>,
        activation: Option<ActivationId>,
        artifact: Option<ArtifactId>,
        in_store: bool,
        time: RandomValue,
    }

    const STANDARD: Sample = Sample {
        tval: TV_WAND,
        effect: AIMED,
        known: AIMED,
        activation: None,
        artifact: None,
        in_store: false,
        time: RandomValue {
            base: 5,
            dice: 2,
            sides: 4,
            m_bonus: 3,
        },
    };

    fn setup() -> (GameData, EffectStore, Player) {
        let mut game_data = GameData::default();
        game_data.object_kinds.records = (0..TV_MAX)
            .map(|tval| ObjectKind {
                kidx: tval as u32,
                tval,
                level: 22,
                ..ObjectKind::default()
            })
            .collect();
        game_data.artifacts.records.push(Artifact {
            level: 55,
            ..Artifact::default()
        });
        let mut usual = EffectStore::default();
        for (index, next, expected) in [
            (EF_BOLT, None, AIMED),
            (EF_HEAL_HP, None, PLAIN),
            (EF_HEAL_HP, AIMED, CHAIN),
        ] {
            assert_eq!(
                usual.insert_effect(Effect {
                    index: index as u16,
                    next,
                    ..Effect::default()
                }),
                expected
            );
        }
        let activation_effect = game_data.activations.effects.insert_effect(Effect {
            index: EF_HEAL_HP as u16,
            ..Effect::default()
        });
        // The activation and the usual effect share a slot number in separate stores.
        assert_eq!(activation_effect, AIMED);
        game_data.activations.records = vec![
            Activation {
                level: 40,
                effect: activation_effect,
                ..Activation::default()
            },
            Activation {
                level: 14,
                ..Activation::default()
            },
        ];
        let mut player = Player::default();
        player.state.skills[SKILL_DEVICE] = 30;
        (game_data, usual, player)
    }

    fn row(
        result: Option<KnownItemEffect<'_>>,
        usual: &EffectStore,
        activation: &EffectStore,
    ) -> [i32; 7] {
        let Some(result) = result else { return [0; 7] };
        let (owner, index) = result.effect.map_or((0, 0), |(store, id)| {
            let owner = if std::ptr::eq(store, usual) {
                1
            } else {
                assert!(std::ptr::eq(store, activation));
                2
            };
            (owner, i32::from(store.effect(id).unwrap().index))
        });
        [
            1,
            owner,
            index,
            i32::from(result.aimed),
            result.min_recharge,
            result.max_recharge,
            result.failure_chance,
        ]
    }

    #[test]
    fn effects_preserve_knowledge_ownership_device_rates_and_recharge_bounds() {
        let (game_data, usual, player) = setup();
        for (label, sample, expected) in [
            ("known-aimed-wand", STANDARD, [1, 1, EF_BOLT, 1, 7, 16, 95]),
            (
                "known-plain-wand",
                Sample {
                    effect: PLAIN,
                    known: PLAIN,
                    ..STANDARD
                },
                [1, 1, EF_HEAL_HP, 0, 7, 16, 95],
            ),
            (
                "unknown-wand",
                Sample {
                    effect: PLAIN,
                    known: None,
                    ..STANDARD
                },
                [1, 0, 0, 1, 0, 0, 0],
            ),
            (
                "unknown-rod",
                Sample {
                    tval: TV_ROD,
                    effect: PLAIN,
                    known: None,
                    ..STANDARD
                },
                [1, 0, 0, 1, 0, 0, 0],
            ),
            (
                "unknown-staff",
                Sample {
                    tval: TV_STAFF,
                    known: None,
                    ..STANDARD
                },
                [1, 0, 0, 0, 0, 0, 0],
            ),
            (
                "unknown-potion",
                Sample {
                    tval: TV_POTION,
                    known: None,
                    ..STANDARD
                },
                [1, 0, 0, 0, 0, 0, 0],
            ),
            (
                "store-potion",
                Sample {
                    tval: TV_POTION,
                    known: None,
                    in_store: true,
                    ..STANDARD
                },
                [1, 1, EF_BOLT, 1, 7, 16, 0],
            ),
            (
                "home-potion",
                Sample {
                    tval: TV_POTION,
                    known: None,
                    ..STANDARD
                },
                [1, 0, 0, 0, 0, 0, 0],
            ),
            (
                "store-wand",
                Sample {
                    effect: PLAIN,
                    known: None,
                    in_store: true,
                    ..STANDARD
                },
                [1, 1, EF_HEAL_HP, 0, 7, 16, 95],
            ),
            (
                "store-ring",
                Sample {
                    tval: TV_RING,
                    known: None,
                    activation: ACTIVATION,
                    in_store: true,
                    ..STANDARD
                },
                [1, 0, 0, 0, 0, 0, 0],
            ),
            (
                "known-activation",
                Sample {
                    tval: TV_RING,
                    activation: ACTIVATION,
                    ..STANDARD
                },
                [1, 2, EF_HEAL_HP, 0, 7, 16, 672],
            ),
            (
                "artifact-difficulty",
                Sample {
                    tval: TV_RING,
                    activation: ACTIVATION,
                    artifact: Some(ArtifactId(0)),
                    ..STANDARD
                },
                [1, 2, EF_HEAL_HP, 0, 7, 16, 715],
            ),
            (
                "unknown-null",
                Sample {
                    effect: None,
                    ..STANDARD
                },
                [0; 7],
            ),
            (
                "known-null",
                Sample {
                    effect: None,
                    known: None,
                    ..STANDARD
                },
                [1, 0, 0, 0, 7, 16, 95],
            ),
            (
                "null-activation",
                Sample {
                    tval: TV_RING,
                    activation: NULL_ACTIVATION,
                    ..STANDARD
                },
                [1, 0, 0, 0, 7, 16, 59],
            ),
            (
                "negative-minimum",
                Sample {
                    time: RandomValue {
                        base: -3,
                        dice: 2,
                        sides: 4,
                        m_bonus: 1,
                    },
                    ..STANDARD
                },
                [1, 1, EF_BOLT, 1, -1, 6, 95],
            ),
            (
                "signed-bonus",
                Sample {
                    time: RandomValue {
                        base: 3,
                        dice: 2,
                        sides: 4,
                        m_bonus: 65_535,
                    },
                    ..STANDARD
                },
                [1, 1, EF_BOLT, 1, 5, 10, 95],
            ),
            (
                "no-positive-recharge",
                Sample {
                    time: RandomValue {
                        base: 2,
                        dice: 1,
                        sides: 1,
                        m_bonus: 32_768,
                    },
                    ..STANDARD
                },
                [1, 1, EF_BOLT, 1, 0, 0, 95],
            ),
            (
                "known-scroll",
                Sample {
                    tval: TV_SCROLL,
                    ..STANDARD
                },
                [1, 1, EF_BOLT, 1, 7, 16, 0],
            ),
            (
                "known-food",
                Sample {
                    tval: TV_FOOD,
                    ..STANDARD
                },
                [1, 1, EF_BOLT, 1, 7, 16, 0],
            ),
            (
                "known-chain",
                Sample {
                    effect: CHAIN,
                    known: CHAIN,
                    ..STANDARD
                },
                [1, 1, EF_HEAL_HP, 1, 7, 16, 95],
            ),
        ] {
            let object = Object {
                tval: sample.tval as u8,
                kind: Some(ObjectKindId(sample.tval as u32)),
                effect: sample.effect,
                activation: sample.activation,
                artifact: sample.artifact,
                time: sample.time,
                ..Object::default()
            };
            let known = Object {
                effect: sample.known,
                ..Object::default()
            };
            let result = obj_known_effect(
                &game_data,
                &usual,
                &player,
                Some(&object),
                Some(&known),
                sample.in_store,
            );
            let actual = row(result, &usual, &game_data.activations.effects);
            println!("known-item-effect {label} {actual:?}");
            assert_eq!(actual, expected, "{label}");
        }

        assert!(obj_known_effect(&game_data, &usual, &player, None, None, false).is_none());
        let missing_known = Object {
            tval: TV_WAND as u8,
            effect: AIMED,
            ..Object::default()
        };
        let result = obj_known_effect(
            &game_data,
            &usual,
            &player,
            Some(&missing_known),
            None,
            false,
        );
        assert_eq!(
            row(result, &usual, &game_data.activations.effects),
            [1, 0, 0, 1, 0, 0, 0]
        );
    }
}

// BEGIN GENERATED SIGNATURE STUBS

/// Provide information on an item, including how it would affect the current
/// player's state.
///
/// returns true if anything is printed.
/// Rust ownership signature.
/// Port of `src/obj-info.c:object_info:2417-2421`.
pub fn object_info(
    game_data: &mut GameData,
    game_state: &GameState,
    player: &mut Player,
    rng: &mut Rng,
    obj: ObjectLocation<'_>,
    mode: u32,
) -> Textblock {
    todo!()
}
/// Provide information on an ego-item type
/// Rust ownership signature.
/// Port of `src/obj-info.c:object_info_ego:2426-2469`.
pub fn object_info_ego(
    game_data: &mut GameData,
    game_state: &GameState,
    player: &mut Player,
    rng: &mut Rng,
    ego: EgoItemId,
) -> Textblock {
    todo!()
}
/// Provide information on an item suitable for writing to the character dump
/// - keep it brief.
/// Rust ownership signature.
/// Port of `src/obj-info.c:object_info_chardump:2477-2483`.
pub fn object_info_chardump(
    game_data: &mut GameData,
    game_state: &GameState,
    player: &mut Player,
    rng: &mut Rng,
    f: &mut AngFile,
    obj: ObjectLocation<'_>,
    indent: i32,
    wrap: i32,
) {
    todo!()
}
/// Provide spoiler information on an item.
///
/// Practically, this means that we should not print anything which relies upon
/// the player's current state, since that is not suitable for spoiler material.
/// Rust ownership signature.
/// Port of `src/obj-info.c:object_info_spoil:2492-2497`.
pub fn object_info_spoil(
    game_data: &mut GameData,
    game_state: &GameState,
    player: &mut Player,
    rng: &mut Rng,
    f: &mut AngFile,
    obj: ObjectLocation<'_>,
    wrap: i32,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
