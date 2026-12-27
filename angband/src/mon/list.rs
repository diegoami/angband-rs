#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::bitflag::flag_has;
use crate::base::color::{COLOUR_RED, COLOUR_VIOLET, COLOUR_WHITE};
use crate::cave::cave_monster;
use crate::list::mon_race_flags::RF_UNIQUE;
use crate::list::mon_timed::MON_TMD_SLEEP;
use crate::mon::predicate::monster_is_obvious;
use crate::mon::types::{MonsterRace, RF_SIZE};
use crate::player::types::Player;
use crate::rules::project::{projectable, PROJECT_NONE};
use crate::types::misc::MonsterRaceId;
use crate::types::state::{GameData, GameState};

/// Monster list sections (`src/mon-list.h:monster_list_section_t:25-29`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum MonsterListSection {
    Los = 0,
    Esp = 1,
}

impl MonsterListSection {
    pub const COUNT: usize = Self::Esp as usize + 1;
}

/// A race counted by section (`src/mon-list.h:monster_list_entry_t:31-37`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MonsterListEntry {
    /// An absent race marks an unused entry.
    pub race: Option<MonsterRaceId>,
    pub count: [u16; MonsterListSection::COUNT],
    pub asleep: [u16; MonsterListSection::COUNT],
    pub dx: [i16; MonsterListSection::COUNT],
    pub dy: [i16; MonsterListSection::COUNT],
    pub attr: u8,
}

/// List entries and collection metadata (`src/mon-list.h:monster_list_t:39-47`).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct MonsterList {
    /// Includes unused entries. Its length is the C array's `entries_size`.
    pub entries: Vec<MonsterListEntry>,
    pub distinct_entries: u16,
    pub creation_turn: i32,
    pub sorted: bool,
    pub total_entries: [u16; MonsterListSection::COUNT],
    pub total_monsters: [u16; MonsterListSection::COUNT],
}

/// Initialize the monster list module.
/// Port of `src/mon-list.c:monster_list_init:75-78`.
pub fn monster_list_init(game_state: &mut GameState) {
    game_state.monster_list_subwindow = None;
}

/// Allocate a new monster list based on the size of the current cave's monster
/// array.
/// Rust ownership signature.
/// Port of `src/mon-list.c:monster_list_new:30-48`.
pub fn monster_list_new(monster_bound: u16) -> Option<MonsterList> {
    let size = usize::from(monster_bound);
    if size == 0 {
        return None;
    }
    let mut entries = Vec::new();
    entries.try_reserve_exact(size).ok()?;
    entries.resize(size, MonsterListEntry::default());
    Some(MonsterList {
        entries,
        ..MonsterList::default()
    })
}
/// Free a monster list.
/// Rust ownership signature.
/// Port of `src/mon-list.c:monster_list_free:53-65`.
pub fn monster_list_free(list: Option<MonsterList>) {
    drop(list);
}
/// Tear down the monster list module.
/// Rust ownership signature.
/// Port of `src/mon-list.c:monster_list_finalize:83-86`.
pub fn monster_list_finalize(game_state: &mut GameState) {
    monster_list_free(game_state.monster_list_subwindow.take());
}
/// Return a common monster list instance.
/// Rust ownership signature.
/// Port of `src/mon-list.c:monster_list_shared_instance:91-98`.
pub fn monster_list_shared_instance(game_state: &mut GameState) -> Option<&mut MonsterList> {
    if game_state.monster_list_subwindow.is_none() {
        let monster_bound = game_state.chunk(game_state.cave?)?.mon_max;
        game_state.monster_list_subwindow = monster_list_new(monster_bound);
    }
    game_state.monster_list_subwindow.as_mut()
}
/// Zero out the contents of a monster list. If needed, this function will
/// reallocate the entry list if the number of monsters has changed.
/// Rust ownership signature.
/// Port of `src/mon-list.c:monster_list_reset:116-133`.
pub fn monster_list_reset(monster_bound: u16, list: Option<&mut MonsterList>) {
    let Some(list) = list.filter(|list| !list.entries.is_empty()) else {
        return;
    };
    let size = list.entries.len().max(usize::from(monster_bound));
    list.entries.resize(size, MonsterListEntry::default());
    list.entries.fill(MonsterListEntry::default());
    *list = MonsterList {
        entries: std::mem::take(&mut list.entries),
        ..MonsterList::default()
    };
}
/// Collect monster information from the current cave's monster list.
/// Rust ownership signature.
/// Port of `src/mon-list.c:monster_list_collect:138-222`.
pub fn monster_list_collect(
    game_data: &GameData,
    game_state: &GameState,
    player: &Player,
    list: Option<&mut MonsterList>,
) {
    let (Some(list), Some(cave)) = (list, game_state.cave) else {
        return;
    };
    let Some(chunk) = game_state.chunk(cave) else {
        return;
    };
    // The pinned C checks the allocation against the monster-slot bound.
    // `src/mon-list.c:monster_list_can_update:104-110`.
    if list.entries.is_empty() || list.entries.len() < usize::from(chunk.mon_max) {
        return;
    }

    for slot in 1..chunk.mon_max {
        let Some(monster) = cave_monster(chunk, i32::from(slot)) else {
            continue;
        };
        let Some(race) = monster.race.filter(|_| monster_is_obvious(Some(monster))) else {
            continue;
        };
        let Some(entry) = list
            .entries
            .iter_mut()
            .find(|entry| entry.race.is_none() || entry.race == Some(race))
        else {
            continue;
        };
        if entry.race.is_none() {
            *entry = MonsterListEntry {
                race: Some(race),
                ..MonsterListEntry::default()
            };
        }

        entry.attr = monster.attr;
        let section = if projectable(
            game_data,
            game_state,
            player,
            cave,
            player.grid,
            monster.grid,
            PROJECT_NONE,
        ) {
            MonsterListSection::Los
        } else {
            MonsterListSection::Esp
        } as usize;
        entry.count[section] = entry.count[section].wrapping_add(1);
        if monster.m_timed[MON_TMD_SLEEP as usize] > 0 {
            entry.asleep[section] = entry.asleep[section].wrapping_add(1);
        }
        entry.dx[section] = monster.grid.x.wrapping_sub(player.grid.x) as i16;
        entry.dy[section] = monster.grid.y.wrapping_sub(player.grid.y) as i16;
    }

    for entry in list.entries.iter().filter(|entry| entry.race.is_some()) {
        for (index, &count) in entry.count.iter().enumerate() {
            list.total_entries[index] =
                list.total_entries[index].wrapping_add(u16::from(count > 0));
            list.total_monsters[index] = list.total_monsters[index].wrapping_add(count);
        }
        list.distinct_entries = list.distinct_entries.wrapping_add(1);
    }
    list.creation_turn = game_state.turn;
    list.sorted = false;
}

fn entry_race<'a>(races: &'a [MonsterRace], entry: &MonsterListEntry) -> Option<&'a MonsterRace> {
    races.get(entry.race?.0 as usize)
}

/// Compare monster list entries by descending native depth.
/// Rust ownership signature.
/// Port of `src/mon-list.c:monster_list_standard_compare:228-245`.
pub fn monster_list_standard_compare(
    races: &[MonsterRace],
    a: &MonsterListEntry,
    b: &MonsterListEntry,
) -> i32 {
    let (Some(a), Some(b)) = (entry_race(races, a), entry_race(races, b)) else {
        return 1;
    };
    b.level.cmp(&a.level) as i32
}
/// Compare the integer part of each monster's kill experience.
/// Rust ownership signature.
/// Port of `src/mon-list.c:monster_list_compare_exp:250-273`.
pub fn monster_list_compare_exp(
    races: &[MonsterRace],
    player: &Player,
    a: &MonsterListEntry,
    b: &MonsterListEntry,
) -> i32 {
    let (Some(a), Some(b)) = (entry_race(races, a), entry_race(races, b)) else {
        return 1;
    };
    let level = i64::from(player.lev);
    if level == 0 {
        return 0;
    }
    let experience = |race: &MonsterRace| i64::from(race.mexp) * i64::from(race.level) / level;
    experience(b).cmp(&experience(a)) as i32
}
/// Sort the monster list with the given sort function.
/// Rust ownership signature.
/// Port of `src/mon-list.c:monster_list_sort:278-296`.
pub fn monster_list_sort(
    list: Option<&mut MonsterList>,
    compare: &mut dyn FnMut(&MonsterListEntry, &MonsterListEntry) -> i32,
) {
    let Some(list) = list else { return };
    if list.entries.is_empty() || list.sorted || list.distinct_entries <= 1 {
        return;
    }
    let size = usize::from(list.distinct_entries).min(list.entries.len());
    // Keep collection order for ties, as with the pinned qsort.
    list.entries[..size].sort_by(|a, b| compare(a, b).cmp(&0));
    list.sorted = true;
}
/// Return the color used to display a monster list entry.
/// Rust ownership signature.
/// Port of `src/mon-list.c:monster_list_entry_line_color:304-313`.
pub fn monster_list_entry_line_color(
    races: &[MonsterRace],
    player: &Player,
    entry: &MonsterListEntry,
) -> u8 {
    let Some(race) = entry_race(races, entry) else {
        return COLOUR_WHITE;
    };
    if flag_has(&race.flags, RF_SIZE, RF_UNIQUE) {
        COLOUR_VIOLET
    } else if race.level > i32::from(player.depth) {
        COLOUR_RED
    } else {
        COLOUR_WHITE
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::base::bitflag::flag_on;
    use crate::cave::cave_new;
    use crate::list::mon_temp_flags::{MFLAG_CAMOUFLAGE, MFLAG_VISIBLE};
    use crate::list::terrain_flags::{TF_PASSABLE, TF_PROJECT};
    use crate::mon::types::{Monster, MFLAG_SIZE};
    use crate::types::cave::Feature;
    use crate::types::misc::Loc;

    #[test]
    fn collection_preserves_slot_order_and_sections() {
        let mut data = GameData::default();
        data.constants.level_monster_max = 9;
        data.constants.max_range = 10;
        data.features = vec![Feature::default(), Feature::default()];
        let floor = &mut data.features[0].flags;
        let size = floor.len();
        flag_on(floor, size, TF_PROJECT);
        flag_on(floor, size, TF_PASSABLE);
        data.monsters.records.resize(5, MonsterRace::default());

        let mut state = GameState {
            turn: 319,
            ..GameState::default()
        };
        let cave = cave_new(&data, &mut state, 7, 8).unwrap();
        state.cave = Some(cave);
        let chunk = state.chunk_mut(cave).unwrap();
        chunk.mon_max = 8;
        chunk.monsters[2] = None;
        chunk.squares[3][4].feat = 1;

        for (slot, race, grid, attr, asleep) in [
            (1, 0, Loc { x: 2, y: 2 }, 1, false),
            (3, 1, Loc { x: 1, y: 4 }, 4, false),
            (4, 0, Loc { x: 6, y: 3 }, 3, true),
            (5, 2, Loc { x: 2, y: 4 }, 8, false),
            (6, 3, Loc { x: 2, y: 5 }, 6, false),
            (7, 0, Loc { x: 3, y: 3 }, 9, true),
            (8, 4, Loc { x: 1, y: 5 }, 5, false),
        ] {
            let mut monster = Monster {
                race: Some(MonsterRaceId(race)),
                midx: slot as i32,
                grid,
                attr,
                ..Monster::default()
            };
            monster.m_timed[MON_TMD_SLEEP as usize] = i16::from(asleep);
            if slot != 6 {
                flag_on(&mut monster.mflag, MFLAG_SIZE, MFLAG_VISIBLE);
            }
            if slot == 5 {
                flag_on(&mut monster.mflag, MFLAG_SIZE, MFLAG_CAMOUFLAGE);
            }
            chunk.monsters[slot] = Some(monster);
        }

        let player = Player {
            grid: Loc { x: 2, y: 3 },
            ..Player::default()
        };
        let mut small = monster_list_new(7).unwrap();
        monster_list_collect(&data, &state, &player, Some(&mut small));
        assert_eq!(small.distinct_entries, 0);
        assert_eq!(small.creation_turn, 0);

        let mut list = monster_list_new(8).unwrap();
        list.sorted = true;
        monster_list_collect(&data, &state, &player, Some(&mut list));
        assert_eq!(
            list.entries[0],
            MonsterListEntry {
                race: Some(MonsterRaceId(0)),
                count: [2, 1],
                asleep: [1, 1],
                dx: [1, 4],
                dy: [0, 0],
                attr: 9,
            }
        );
        assert_eq!(
            list.entries[1],
            MonsterListEntry {
                race: Some(MonsterRaceId(1)),
                count: [1, 0],
                dx: [-1, 0],
                dy: [1, 0],
                attr: 4,
                ..MonsterListEntry::default()
            }
        );
        assert!(list.entries[2..]
            .iter()
            .all(|entry| *entry == MonsterListEntry::default()));
        assert_eq!(list.total_entries, [2, 1]);
        assert_eq!(list.total_monsters, [3, 1]);
        assert_eq!(list.distinct_entries, 2);
        assert_eq!(list.creation_turn, 319);
        assert!(!list.sorted);
    }

    #[test]
    fn reset_grows_the_list_and_empty_collection_updates_its_turn() {
        let mut state = GameState::default();
        let mut data = GameData::default();
        data.constants.level_monster_max = 4;
        assert!(monster_list_new(0).is_none());
        assert!(monster_list_shared_instance(&mut state).is_none());

        let cave = cave_new(&data, &mut state, 1, 1).unwrap();
        state.cave = Some(cave);
        let list = monster_list_shared_instance(&mut state).unwrap();
        assert_eq!(list.entries.len(), 1);
        list.entries[0].race = Some(MonsterRaceId(0));
        list.entries[0].count = [1, 1];
        list.total_entries = [1, 1];
        list.total_monsters = [1, 1];
        list.distinct_entries = 1;
        list.creation_turn = 50;
        list.sorted = true;

        state.chunk_mut(cave).unwrap().mon_max = 4;
        assert_eq!(
            monster_list_shared_instance(&mut state)
                .unwrap()
                .entries
                .len(),
            1
        );
        let mut list = state.monster_list_subwindow.take().unwrap();
        monster_list_reset(4, Some(&mut list));
        monster_list_reset(2, Some(&mut list));
        assert_eq!(
            list,
            MonsterList {
                entries: vec![MonsterListEntry::default(); 4],
                ..MonsterList::default()
            }
        );

        state.turn = 51;
        monster_list_collect(&data, &state, &Player::default(), Some(&mut list));
        assert_eq!(list.creation_turn, 51);
        assert_eq!(list.distinct_entries, 0);
        state.monster_list_subwindow = Some(list);
        monster_list_finalize(&mut state);
        assert!(state.monster_list_subwindow.is_none());
    }

    #[test]
    fn sorting_preserves_depth_and_integer_experience_ties() {
        let mut races = [(5, 2), (10, 2), (10, 5), (3, 7)].map(|(level, mexp)| MonsterRace {
            level,
            mexp,
            ..MonsterRace::default()
        });
        flag_on(&mut races[0].flags, RF_SIZE, RF_UNIQUE);
        let player = Player {
            depth: 5,
            lev: 6,
            ..Player::default()
        };
        let entries = [3, 1, 2, 0].map(|id| MonsterListEntry {
            race: Some(MonsterRaceId(id)),
            ..MonsterListEntry::default()
        });
        let mut list = MonsterList {
            entries: entries.to_vec(),
            distinct_entries: 4,
            ..MonsterList::default()
        };
        list.entries.push(MonsterListEntry::default());
        let order = |list: &MonsterList| {
            list.entries[..4]
                .iter()
                .map(|entry| entry.race.unwrap().0)
                .collect::<Vec<_>>()
        };

        monster_list_sort(Some(&mut list), &mut |a, b| {
            monster_list_standard_compare(&races, a, b)
        });
        assert_eq!(order(&list), [1, 2, 0, 3]);
        assert!(list.sorted);
        monster_list_sort(Some(&mut list), &mut |_, _| unreachable!());
        assert_eq!(list.entries[4], MonsterListEntry::default());

        list.entries[..4].copy_from_slice(&entries);
        list.sorted = false;
        monster_list_sort(Some(&mut list), &mut |a, b| {
            monster_list_compare_exp(&races, &player, a, b)
        });
        assert_eq!(order(&list), [2, 3, 1, 0]);
        assert_eq!(
            monster_list_entry_line_color(&races, &player, &entries[3]),
            COLOUR_VIOLET
        );
        assert_eq!(
            monster_list_entry_line_color(&races, &player, &entries[1]),
            COLOUR_RED
        );
        assert_eq!(
            monster_list_entry_line_color(&races, &player, &entries[0]),
            COLOUR_WHITE
        );
    }
}
