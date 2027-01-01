#![allow(clippy::ptr_arg)]
#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use std::cmp::Ordering;

use crate::base::bitflag::flag_has;
use crate::base::util::{my_strcat, my_strcpy};
use crate::cave::cave_monster;
use crate::list::options::OPT_BIRTH_PERCENT_DAMAGE;
use crate::mon::lore::{get_lore, lore_learn_flag};
use crate::mon::predicate::monster_is_visible;
use crate::mon::types::{Monster, MonsterRace, RF_SIZE};
use crate::obj::gear::slot_object;
use crate::obj::knowledge::{
    player_knows_brand, player_knows_slay, player_learn_brand, player_learn_slay,
};
use crate::obj::tval::{tval_is_launcher, tval_is_weapon};
use crate::obj::types::{Brand, Object, ObjectLocation, Slay};
use crate::player::types::{ChunkId, Player};
use crate::types::misc::{MonsterId, MonsterRaceId, ObjectContainer};
use crate::types::state::{EventBus, GameData, GameState, Messages};

fn slay_target_matches(left: &Slay, right: &Slay) -> bool {
    left.race_flag == right.race_flag && left.base == right.base
}

fn compare_slays(left: &Slay, right: &Slay) -> Option<Ordering> {
    slay_target_matches(left, right).then(|| left.multiplier.cmp(&right.multiplier))
}

fn compare_brands(left: &Brand, right: &Brand) -> Option<Ordering> {
    (left.name == right.name).then(|| left.multiplier.cmp(&right.multiplier))
}

fn copy_modifiers<T>(
    definitions: &[T],
    dest: &mut Vec<bool>,
    source: Option<&[bool]>,
    compare: impl Fn(&T, &T) -> Option<Ordering>,
) {
    let Some(source) = source else {
        return;
    };
    dest.resize(dest.len().max(definitions.len()), false);
    for (selected, &incoming) in dest[..definitions.len()].iter_mut().zip(source) {
        *selected |= incoming;
    }

    for (index, definition) in definitions.iter().enumerate() {
        for (previous, other) in definitions[..index].iter().enumerate() {
            if !dest[index] {
                break;
            }
            if dest[previous] {
                match compare(definition, other) {
                    Some(Ordering::Less) => dest[index] = false,
                    Some(_) => dest[previous] = false,
                    None => (),
                }
            }
        }
    }
}

fn append_modifier<T>(
    definitions: &[T],
    current: &mut Vec<bool>,
    pick: i32,
    compare: impl Fn(&T, &T) -> Option<Ordering>,
) -> bool {
    let pick = pick as usize;
    let Some(definition) = definitions.get(pick) else {
        return false;
    };

    for (index, (other, selected)) in definitions
        .iter()
        .zip(current.iter_mut())
        .enumerate()
        .skip(1)
    {
        if !*selected {
            continue;
        }
        let Some(order) = compare(definition, other) else {
            continue;
        };
        if order != Ordering::Greater {
            return false;
        }
        *selected = false;
        break;
    }
    current.resize(current.len().max(definitions.len()), false);
    current[pick] = true;
    true
}

/// Check whether two slays affect the same set of monsters.
/// Port of `src/obj-slays.c:same_monsters_slain:40-48`.
pub fn same_monsters_slain(game_data: &GameData, slay1: i32, slay2: i32) -> bool {
    match (
        game_data.slays.get(slay1 as usize),
        game_data.slays.get(slay2 as usize),
    ) {
        (Some(left), Some(right)) => slay_target_matches(left, right),
        _ => false,
    }
}

/// Merge selected slays, retaining the strongest slay for each target.
/// Equal multipliers favor the higher index.
/// Port of `src/obj-slays.c:copy_slays:56-83`.
pub fn copy_slays(game_data: &GameData, dest: &mut Vec<bool>, source: Option<&[bool]>) {
    copy_modifiers(&game_data.slays, dest, source, compare_slays);
}

/// Merge selected brands, retaining the strongest brand for each element.
/// Equal multipliers favor the higher index.
/// Port of `src/obj-slays.c:copy_brands:91-117`.
pub fn copy_brands(game_data: &GameData, dest: &mut Vec<bool>, source: Option<&[bool]>) {
    copy_modifiers(&game_data.brands, dest, source, compare_brands);
}

/// Add a brand if its element is absent or its multiplier improves the current one.
/// Assumes the current selection has at most one brand per element.
/// Port of `src/obj-slays.c:append_brand:132-165`.
pub fn append_brand(game_data: &GameData, current: &mut Vec<bool>, pick: i32) -> bool {
    append_modifier(&game_data.brands, current, pick, compare_brands)
}

/// Add a slay if its target is absent or its multiplier improves the current one.
/// Assumes the current selection has at most one slay per target.
/// Port of `src/obj-slays.c:append_slay:180-215`.
pub fn append_slay(game_data: &GameData, current: &mut Vec<bool>, pick: i32) -> bool {
    append_modifier(&game_data.slays, current, pick, compare_slays)
}

/// Count the selected positions in the brand table.
/// Port of `src/obj-slays.c:brand_count:223-235`.
pub fn brand_count(game_data: &GameData, brands_on: &[bool]) -> i32 {
    brands_on
        .iter()
        .take(game_data.brands.len())
        .filter(|&&selected| selected)
        .count() as i32
}

/// Count the selected positions in the slay table.
/// Port of `src/obj-slays.c:slay_count:244-256`.
pub fn slay_count(game_data: &GameData, slays_on: &[bool]) -> i32 {
    slays_on
        .iter()
        .take(game_data.slays.len())
        .filter(|&&selected| selected)
        .count() as i32
}

fn monster_race<'a>(game_data: &'a GameData, mon: Option<&Monster>) -> Option<&'a MonsterRace> {
    game_data.monsters.records.get(mon?.race?.0 as usize)
}

// src/obj-slays.c:react_to_specific_slay:264-278.
fn react_to_specific_slay(game_data: &GameData, slay: &Slay, race: &MonsterRace) -> bool {
    let Some(base) = race
        .base
        .and_then(|id| game_data.monster_bases.get(id.0 as usize))
    else {
        return false;
    };
    slay.name.is_some()
        && (flag_has(&race.flags, RF_SIZE, slay.race_flag)
            || (slay.base.is_some() && slay.base == base.name))
}

/// Check whether an active timed effect supplies the given brand.
/// Port of `src/obj-slays.c:player_has_temporary_brand:287-298`.
pub fn player_has_temporary_brand(game_data: &GameData, p: Option<&Player>, idx: i32) -> bool {
    p.is_some_and(|p| {
        game_data
            .timed_effects
            .records
            .iter()
            .zip(&p.timed)
            .any(|(effect, &turns)| turns != 0 && effect.temp_brand == idx)
    })
}

/// Check whether an active timed effect supplies the given slay.
/// Port of `src/obj-slays.c:player_has_temporary_slay:306-317`.
pub fn player_has_temporary_slay(game_data: &GameData, p: Option<&Player>, idx: i32) -> bool {
    p.is_some_and(|p| {
        game_data
            .timed_effects
            .records
            .iter()
            .zip(&p.timed)
            .any(|(effect, &turns)| turns != 0 && effect.temp_slay == idx)
    })
}

fn brand_multiplier(brand: &Brand, race: Option<&MonsterRace>, percent_damage: bool) -> i32 {
    let vulnerable = race.is_some_and(|race| flag_has(&race.flags, RF_SIZE, brand.vuln_flag));
    match (percent_damage, vulnerable) {
        (true, true) => 2 * (brand.o_multiplier - 10) + 10,
        (true, false) => brand.o_multiplier,
        (false, true) => 2 * brand.multiplier,
        (false, false) => brand.multiplier,
    }
}

fn slay_multiplier(slay: &Slay, percent_damage: bool) -> i32 {
    if percent_damage {
        slay.o_multiplier
    } else {
        slay.multiplier
    }
}

/// Return a brand's multiplier, including the target's vulnerability bonus.
/// Port of `src/obj-slays.c:get_monster_brand_multiplier:323-341`.
pub fn get_monster_brand_multiplier(
    game_data: &GameData,
    mon: Option<&Monster>,
    b: Option<&Brand>,
    is_o_combat: bool,
) -> i32 {
    match b {
        Some(brand) => brand_multiplier(brand, monster_race(game_data, mon), is_o_combat),
        None if is_o_combat => 10,
        None => 1,
    }
}

/// Update the supplied selection when an available modifier improves the attack.
/// An object supplies the candidates when present. An unarmed attack uses timed effects.
/// Port of `src/obj-slays.c:improve_attack_modifier:354-426`.
pub fn improve_attack_modifier(
    game_data: &GameData,
    p: Option<&Player>,
    obj: Option<&Object>,
    mon: Option<&Monster>,
    brand_used: Option<&mut i32>,
    slay_used: Option<&mut i32>,
    verb: &mut [u8],
    range: bool,
) {
    let Some(race) = monster_race(game_data, mon) else {
        return;
    };
    let percent_damage = p.is_some_and(|p| p.opts.opt[OPT_BIRTH_PERCENT_DAMAGE as usize]);
    let mut default_brand = 0;
    let mut default_slay = 0;
    let brand_used = brand_used.unwrap_or(&mut default_brand);
    let slay_used = slay_used.unwrap_or(&mut default_slay);
    let previous_multiplier = if *brand_used != 0 {
        game_data
            .brands
            .get(*brand_used as usize)
            .map(|brand| brand_multiplier(brand, Some(race), percent_damage))
    } else if *slay_used != 0 {
        game_data
            .slays
            .get(*slay_used as usize)
            .map(|slay| slay_multiplier(slay, percent_damage))
    } else {
        None
    };
    let mut best = previous_multiplier.unwrap_or(1).max(1);
    let verb_size = verb.len().min(20);

    for (index, brand) in game_data.brands.iter().enumerate().skip(1) {
        let available = match obj {
            Some(obj) => obj.brands.get(index).copied().unwrap_or(false),
            None => player_has_temporary_brand(game_data, p, index as i32),
        };
        if !available || flag_has(&race.flags, RF_SIZE, brand.resist_flag) {
            continue;
        }
        let multiplier = brand_multiplier(brand, Some(race), percent_damage);
        if multiplier > best {
            best = multiplier;
            *brand_used = index as i32;
            if let Some(text) = brand.verb.as_deref() {
                my_strcpy(verb, text, verb_size);
                if range && verb_size > 0 {
                    my_strcat(verb, c"s", verb_size);
                }
            }
        }
    }

    for (index, slay) in game_data.slays.iter().enumerate().skip(1) {
        let available = match obj {
            Some(obj) => obj.slays.get(index).copied().unwrap_or(false),
            None => player_has_temporary_slay(game_data, p, index as i32),
        };
        if !available || !react_to_specific_slay(game_data, slay, race) {
            continue;
        }
        let multiplier = slay_multiplier(slay, percent_damage);
        if multiplier > best {
            best = multiplier;
            *brand_used = 0;
            *slay_used = index as i32;
            let text = if range {
                &slay.range_verb
            } else {
                &slay.melee_verb
            };
            if let Some(text) = text.as_deref() {
                my_strcpy(verb, text, verb_size);
            }
        }
    }
}

/// Check whether any of the object's slays applies to the target.
/// Port of `src/obj-slays.c:react_to_slay:435-449`.
pub fn react_to_slay(game_data: &GameData, obj: Option<&Object>, mon: Option<&Monster>) -> bool {
    match (obj, monster_race(game_data, mon)) {
        (Some(obj), Some(race)) => obj
            .slays
            .iter()
            .zip(&game_data.slays)
            .any(|(&selected, slay)| selected && react_to_specific_slay(game_data, slay, race)),
        _ => false,
    }
}

fn attack_object<'a>(
    state: &'a GameState,
    player: &'a Player,
    location: &'a ObjectLocation<'_>,
) -> Option<&'a Object> {
    match location {
        ObjectLocation::Listed(target) => match target.container {
            ObjectContainer::Chunk => state.chunk(state.cave?)?.object(target.id),
            ObjectContainer::Gear => player.gear_object(target.id),
            _ => None,
        },
        ObjectLocation::Stock { store, id } => state.stores.get(store.0)?.stock_object(*id),
        ObjectLocation::Detached(item) => item.as_ref().map(|item| &item.real),
    }
}

fn attack_has_modifier(
    data: &GameData,
    state: &GameState,
    player: &Player,
    direct: [Option<&ObjectLocation<'_>>; 2],
    melee: bool,
    index: usize,
    modifiers: fn(&Object) -> &[bool],
) -> bool {
    let has_modifier = |item: &Object| modifiers(item).get(index) == Some(&true);
    direct
        .into_iter()
        .flatten()
        .filter_map(|location| attack_object(state, player, location))
        .any(has_modifier)
        || (melee
            && (0..i32::from(player.body.count))
                .filter_map(|slot| slot_object(&data.bodies.slots, player, slot))
                .filter_map(|id| player.gear_object(id))
                .any(|item| {
                    has_modifier(item)
                        && !tval_is_weapon(Some(item))
                        && !tval_is_launcher(Some(item))
                }))
}

fn remember_attack_flag(
    data: &GameData,
    state: &mut GameState,
    player: &mut Player,
    race: MonsterRaceId,
    flag: i32,
) {
    if flag != 0 {
        lore_learn_flag(
            &data.constants,
            get_lore(&mut state.lore, race),
            Some(player),
            data.monsters.records.get(race.0 as usize),
            flag,
        );
    }
}

/// Port of `src/obj-slays.c:learn_brand_slay_helper:463-584`.
fn learn_brand_slay_helper(
    data: &mut GameData,
    state: &mut GameState,
    messages: &mut Messages,
    events: &mut EventBus,
    player: &mut Player,
    direct: [Option<&ObjectLocation<'_>>; 2],
    melee: bool,
    chunk: ChunkId,
    monster: MonsterId,
) {
    let Some(target) = state
        .chunk(chunk)
        .and_then(|chunk| cave_monster(chunk, i32::from(monster.0)))
    else {
        return;
    };
    let Some(race) = target.race else {
        return;
    };
    let race_index = race.0 as usize;
    if data.monsters.records.get(race_index).is_none() {
        return;
    }
    let visible = monster_is_visible(Some(target));

    for index in 1..data.brands.len() {
        let learn = attack_has_modifier(data, state, player, direct, melee, index, |item| {
            &item.brands
        });
        let index = index as i32;
        if !(learn || melee && player_has_temporary_brand(data, Some(player), index)) {
            continue;
        }

        let brand = &data.brands[index as usize];
        let resist = brand.resist_flag;
        let vuln = brand.vuln_flag;
        if resist == 0 || !flag_has(&data.monsters.records[race_index].flags, RF_SIZE, resist) {
            if learn {
                player_learn_brand(data, messages, events, state, Some(player), index);
            }
            if visible {
                remember_attack_flag(data, state, player, race, resist);
                remember_attack_flag(data, state, player, race, vuln);
            }
        } else if visible && player_knows_brand(Some(player), index) {
            remember_attack_flag(data, state, player, race, resist);
        }
    }

    if !visible {
        return;
    }
    for index in 1..data.slays.len() {
        let learn = attack_has_modifier(data, state, player, direct, melee, index, |item| {
            &item.slays
        });
        let index = index as i32;
        if !(learn || melee && player_has_temporary_slay(data, Some(player), index)) {
            continue;
        }

        let slay = &data.slays[index as usize];
        let flag = slay.race_flag;
        let applies = react_to_specific_slay(data, slay, &data.monsters.records[race_index]);
        if applies || player_knows_slay(Some(player), index) {
            remember_attack_flag(data, state, player, race, flag);
        }
        if applies && learn {
            player_learn_slay(data, messages, events, state, Some(player), index);
        }
    }
}

/// Learn from a melee weapon, other equipment, and active timed effects.
/// An unarmed attack can still learn from the latter two sources.
/// Port of `src/obj-slays.c:learn_brand_slay_from_melee:597-601`.
pub fn learn_brand_slay_from_melee(
    game_data: &mut GameData,
    game_state: &mut GameState,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    player: &mut Player,
    weapon: Option<ObjectLocation<'_>>,
    chunk: ChunkId,
    monster: MonsterId,
) {
    learn_brand_slay_helper(
        game_data,
        game_state,
        messages,
        event_bus,
        player,
        [weapon.as_ref(), None],
        true,
        chunk,
        monster,
    );
}

/// Learn from the ammunition and launcher used in a shot.
/// Port of `src/obj-slays.c:learn_brand_slay_from_launch:614-619`.
pub fn learn_brand_slay_from_launch(
    game_data: &mut GameData,
    game_state: &mut GameState,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    player: &mut Player,
    missile: ObjectLocation<'_>,
    launcher: ObjectLocation<'_>,
    chunk: ChunkId,
    monster: MonsterId,
) {
    learn_brand_slay_helper(
        game_data,
        game_state,
        messages,
        event_bus,
        player,
        [Some(&missile), Some(&launcher)],
        false,
        chunk,
        monster,
    );
}

/// Learn from the object used in a throw.
/// Port of `src/obj-slays.c:learn_brand_slay_from_throw:630-635`.
pub fn learn_brand_slay_from_throw(
    game_data: &mut GameData,
    game_state: &mut GameState,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    player: &mut Player,
    missile: ObjectLocation<'_>,
    chunk: ChunkId,
    monster: MonsterId,
) {
    learn_brand_slay_helper(
        game_data,
        game_state,
        messages,
        event_bus,
        player,
        [Some(&missile), None],
        false,
        chunk,
        monster,
    );
}

#[cfg(test)]
mod tests;
