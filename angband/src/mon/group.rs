#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::{bitflag::flag_has, util::quit};
use crate::cave::{cave_monster, view::distance};
use crate::list::mon_temp_flags::{MFLAG_ACTIVE, MFLAG_AWARE, MFLAG_TRACKING};
use crate::list::mon_timed::MON_TMD_SLEEP;
use crate::mon::predicate::monster_is_unique;
use crate::mon::types::{
    Monster, MonsterGroup, MonsterGroupInfo, MonsterGroupRole, MonsterGroupType, GROUP_MAX,
    MFLAG_SIZE,
};
use crate::mon::util::{monster_can_see, monster_wake, MonsterTransition};
use crate::obj::types::Object;
use crate::types::cave::Chunk;
use crate::types::misc::{MonsterGroupId, MonsterId, MonsterRaceId};
use crate::types::state::{GameData, Log};
#[cfg(test)]
use crate::types::state::{GameState, Rng};

use MonsterGroupRole::{MON_GROUP_LEADER, MON_GROUP_MEMBER, MON_GROUP_SUMMON};
use MonsterGroupType::{PRIMARY_GROUP, SUMMON_GROUP};

fn group_id(index: i32) -> Option<MonsterGroupId> {
    u16::try_from(index)
        .ok()
        .filter(|&id| id != 0)
        .map(MonsterGroupId)
}

fn group_at(chunk: &Chunk<Object, Monster>, index: i32) -> Option<&MonsterGroup> {
    chunk
        .monster_groups
        .get(usize::from(group_id(index)?.0))?
        .as_ref()
}

fn live_monster(chunk: &Chunk<Object, Monster>, id: MonsterId) -> Option<&Monster> {
    cave_monster(chunk, i32::from(id.0)).filter(|mon| mon.race.is_some())
}

fn live_monster_mut(chunk: &mut Chunk<Object, Monster>, id: MonsterId) -> &mut Monster {
    let index = usize::try_from(id.0).expect("positive monster slot");
    chunk.monsters[index]
        .as_mut()
        .expect("occupied monster slot")
}

fn group_fault(log: &mut dyn Log, reason: &std::ffi::CStr) -> ! {
    std::panic::panic_any(quit(log, Some(reason)))
}

/// Preserve the head-first order when selecting the next leader.
/// Port of `src/mon-group.c:monster_group_remove_leader:96-146`.
fn replace_group_leader(
    game_data: &GameData,
    log: &mut dyn Log,
    chunk: &mut Chunk<Object, Monster>,
    group: MonsterGroupId,
    removed: MonsterId,
) {
    let removed_race = live_monster(chunk, removed).and_then(|mon| mon.race);
    let members = &group_at(chunk, i32::from(group.0))
        .expect("occupied group")
        .member_list;
    let mut successor = None;
    for &id in members {
        let Some(candidate) = live_monster(chunk, id) else {
            continue;
        };
        if (successor.is_none()
            && candidate.race == removed_race
            && candidate.group_info[PRIMARY_GROUP as usize].role != MON_GROUP_SUMMON)
            || monster_is_unique(&game_data.monsters.records, Some(candidate))
        {
            successor = Some(id);
        }
    }

    if let Some(id) = successor {
        monster_group_by_index(chunk, group)
            .expect("occupied group")
            .leader = i32::from(id.0);
        live_monster_mut(chunk, id).group_info[PRIMARY_GROUP as usize].role = MON_GROUP_LEADER;
    } else {
        split_monster_group(game_data, chunk, group);
        monster_group_free(chunk, group);
    }
    monster_groups_verify(game_data, log, chunk);
}

/// Keep the old slot occupied until the last replacement group has an ID.
/// Port of `src/mon-group.c:monster_group_split:54-90`.
fn split_monster_group(
    game_data: &GameData,
    chunk: &mut Chunk<Object, Monster>,
    group: MonsterGroupId,
) {
    let group_index = i32::from(group.0);
    let members = std::mem::take(
        &mut monster_group_by_index(chunk, group)
            .expect("occupied group")
            .member_list,
    );
    let mut replacements: Vec<(Option<MonsterRaceId>, MonsterGroupId)> = Vec::new();
    for member in members {
        let Some(mon) = live_monster(chunk, member) else {
            continue;
        };
        let race = mon.race;
        if let Some(&(_, replacement)) = replacements.iter().find(|(kind, _)| *kind == race) {
            let info = &mut live_monster_mut(chunk, member).group_info[PRIMARY_GROUP as usize];
            info.index = i32::from(replacement.0);
            info.role = MON_GROUP_MEMBER;
            monster_add_to_group(chunk, member, replacement);
        } else if mon.group_info[PRIMARY_GROUP as usize].index == group_index {
            monster_group_start(game_data, chunk, member, PRIMARY_GROUP);
            let new_index = live_monster(chunk, member)
                .expect("live monster")
                .group_info[PRIMARY_GROUP as usize]
                .index;
            replacements.push((race, group_id(new_index).expect("allocated group")));
        }
    }
}

/// Allocate a new monster group
/// Port of `src/mon-group.c:monster_group_new:30-34`.
pub fn monster_group_new() -> MonsterGroup {
    MonsterGroup::default()
}

/// Free a monster group
/// Port of `src/mon-group.c:monster_group_free:39-49`.
pub fn monster_group_free(chunk: &mut Chunk<Object, Monster>, group: MonsterGroupId) {
    if let Some(slot) = chunk.monster_groups.get_mut(usize::from(group.0)) {
        *slot = None;
    }
}

/// Remove a monster from a monster group, deleting the group if it's empty.
/// Deal with removal of the leader.
/// Port of `src/mon-group.c:monster_remove_from_groups:152-204`.
pub fn monster_remove_from_groups(
    game_data: &GameData,
    log: &mut dyn Log,
    chunk: &mut Chunk<Object, Monster>,
    monster: MonsterId,
) {
    let Some(monster_record) = live_monster(chunk, monster) else {
        return;
    };
    let group_info = monster_record.group_info;
    for info in group_info {
        let Some(group) = group_id(info.index) else {
            return;
        };
        let Some(record) = monster_group_by_index(chunk, group) else {
            return;
        };
        let Some(position) = record.member_list.iter().position(|&id| id == monster) else {
            if record.member_list.len() <= 1 {
                group_fault(log, c"Invalid monster group membership");
            }
            continue;
        };
        record.member_list.remove(position);
        if record.member_list.is_empty() {
            monster_group_free(chunk, group);
        } else if record.leader == i32::from(monster.0) {
            replace_group_leader(game_data, log, chunk, group, monster);
        }
    }
    monster_groups_verify(game_data, log, chunk);
}

/// Get the next available monster group index
/// Port of `src/mon-group.c:monster_group_index_new:209-219`.
pub fn monster_group_index_new(
    game_data: &GameData,
    chunk: &Chunk<Object, Monster>,
) -> Option<MonsterGroupId> {
    chunk
        .monster_groups
        .iter()
        .take(usize::from(game_data.constants.level_monster_max))
        .enumerate()
        .skip(1)
        .find_map(|(slot, entry)| entry.is_none().then_some(MonsterGroupId(slot as u16)))
}

/// Add a monster to an existing monster group
/// Port of `src/mon-group.c:monster_add_to_group:224-237`.
pub fn monster_add_to_group(
    chunk: &mut Chunk<Object, Monster>,
    monster: MonsterId,
    group: MonsterGroupId,
) {
    let record = live_monster(chunk, monster).expect("live group member");
    assert_eq!(
        record.group_info[PRIMARY_GROUP as usize].index,
        i32::from(group.0)
    );
    monster_group_by_index(chunk, group)
        .expect("occupied group")
        .member_list
        .insert(0, monster);
}

/// Make a monster group for a single monster
/// Port of `src/mon-group.c:monster_group_start:243-262`.
pub fn monster_group_start(
    game_data: &GameData,
    chunk: &mut Chunk<Object, Monster>,
    monster: MonsterId,
    which: MonsterGroupType,
) {
    let id = monster_group_index_new(game_data, chunk).expect("available monster group slot");
    let index = i32::from(id.0);
    let info = &mut live_monster_mut(chunk, monster).group_info[which as usize];
    *info = MonsterGroupInfo {
        index,
        role: MON_GROUP_LEADER,
    };
    chunk.monster_groups[usize::from(id.0)] = Some(MonsterGroup {
        index,
        leader: i32::from(monster.0),
        member_list: vec![monster],
    });
}

/// Assign a monster to a monster group
/// Port of `src/mon-group.c:monster_group_assign:267-317`.
pub fn monster_group_assign(
    game_data: &GameData,
    log: &mut dyn Log,
    chunk: &mut Chunk<Object, Monster>,
    monster: MonsterId,
    info: &[MonsterGroupInfo; GROUP_MAX],
    loading: bool,
) {
    if !loading {
        let primary = info[PRIMARY_GROUP as usize].index;
        if let Some(id) = group_id(primary).filter(|_| group_at(chunk, primary).is_some()) {
            monster_add_to_group(chunk, monster, id);
        } else {
            monster_group_start(game_data, chunk, monster, PRIMARY_GROUP);
        }
        return;
    }

    for (which, group_info) in info.iter().enumerate() {
        if group_info.index == 0 {
            if which == PRIMARY_GROUP as usize {
                group_fault(log, c"Loaded monster has no primary group");
            }
            break;
        }
        let Some(id) = group_id(group_info.index) else {
            group_fault(log, c"Invalid loaded monster group index");
        };
        let Some(slot) = chunk.monster_groups.get_mut(usize::from(id.0)) else {
            group_fault(log, c"Loaded monster group index is outside the chunk");
        };
        let group = slot.get_or_insert_with(|| MonsterGroup {
            index: group_info.index,
            ..monster_group_new()
        });
        if group_info.role == MON_GROUP_LEADER {
            group.leader = i32::from(monster.0);
        }
        group.member_list.insert(0, monster);
    }
}

/// Get the index of a monster group
/// Port of `src/mon-group.c:monster_group_index:322-325`.
pub fn monster_group_index(group: &MonsterGroup) -> MonsterGroupId {
    MonsterGroupId(u16::try_from(group.index).expect("monster group index"))
}

/// Get a monster group from its index
/// Port of `src/mon-group.c:monster_group_by_index:330-333`.
pub fn monster_group_by_index(
    chunk: &mut Chunk<Object, Monster>,
    group: MonsterGroupId,
) -> Option<&mut MonsterGroup> {
    if group.0 == 0 {
        return None;
    }
    chunk.monster_groups.get_mut(usize::from(group.0))?.as_mut()
}

/// Change the group record of the index of a monster (for one or two groups)
/// Port of `src/mon-group.c:monster_group_change_index:338-374`.
pub fn monster_group_change_index(
    chunk: &mut Chunk<Object, Monster>,
    new: MonsterId,
    old: MonsterId,
) -> bool {
    let Some(monster) = live_monster(chunk, old) else {
        return false;
    };
    let primary = monster.group_info[PRIMARY_GROUP as usize].index;
    let summon = monster.group_info[SUMMON_GROUP as usize].index;
    let Some(primary_id) = group_id(primary) else {
        return false;
    };
    let summon_id = group_id(summon).filter(|_| group_at(chunk, summon).is_some());
    let Some(primary) = monster_group_by_index(chunk, primary_id) else {
        return false;
    };
    if primary.leader == i32::from(old.0) {
        primary.leader = i32::from(new.0);
    }
    for member in &mut primary.member_list {
        if *member == old {
            *member = new;
            if summon_id.is_none() {
                return true;
            }
        }
    }

    let Some(summon) = summon_id.and_then(|id| monster_group_by_index(chunk, id)) else {
        return false;
    };
    if summon.leader == i32::from(old.0) {
        summon.leader = i32::from(new.0);
    }
    let Some(member) = summon.member_list.iter_mut().find(|id| **id == old) else {
        return false;
    };
    *member = new;
    true
}

/// Get the group of summons of a monster
/// Port of `src/mon-group.c:summon_group:379-401`.
pub fn summon_group(
    game_data: &GameData,
    chunk: &mut Chunk<Object, Monster>,
    monster: MonsterId,
) -> Option<MonsterGroupId> {
    let record = live_monster(chunk, monster)?;
    let primary = record.group_info[PRIMARY_GROUP as usize];
    let index = if primary.role == MON_GROUP_LEADER {
        primary.index
    } else {
        let current = record.group_info[SUMMON_GROUP as usize].index;
        if current == 0 {
            monster_group_start(game_data, chunk, monster, SUMMON_GROUP);
            live_monster(chunk, monster)?.group_info[SUMMON_GROUP as usize].index
        } else {
            current
        }
    };
    group_at(chunk, index).and_then(|_| group_id(index))
}

/// Get the size of a monster's primary group
/// Port of `src/mon-group.c:monster_primary_group_size:434-446`.
pub fn monster_primary_group_size(chunk: &Chunk<Object, Monster>, monster: MonsterId) -> i32 {
    live_monster(chunk, monster)
        .and_then(|mon| group_at(chunk, mon.group_info[PRIMARY_GROUP as usize].index))
        .map_or(0, |group| group.member_list.len() as i32)
}

/// Find a group monster which is tracking
/// Port of `src/mon-group.c:group_monster_tracking:451-469`.
pub fn group_monster_tracking(
    chunk: &Chunk<Object, Monster>,
    monster: MonsterId,
) -> Option<MonsterId> {
    let info = live_monster(chunk, monster)?.group_info[PRIMARY_GROUP as usize];
    group_at(chunk, info.index)?
        .member_list
        .iter()
        .copied()
        .find(|&id| {
            id != monster
                && live_monster(chunk, id).is_some_and(|candidate| {
                    flag_has(&candidate.mflag, MFLAG_SIZE, MFLAG_TRACKING)
                        && flag_has(&candidate.mflag, MFLAG_SIZE, MFLAG_ACTIVE)
                })
        })
}

/// Get the index of the leader of a monster group
/// Port of `src/mon-group.c:monster_group_leader_idx:474-477`.
pub fn monster_group_leader_idx(group: &MonsterGroup) -> Option<MonsterId> {
    i16::try_from(group.leader)
        .ok()
        .filter(|&id| id > 0)
        .map(MonsterId)
}

/// Get the leader of a monster group
/// Port of `src/mon-group.c:monster_group_leader:482-487`.
pub fn monster_group_leader(
    chunk: &Chunk<Object, Monster>,
    monster: MonsterId,
) -> Option<MonsterId> {
    let info = live_monster(chunk, monster)?.group_info[PRIMARY_GROUP as usize];
    let group = group_at(chunk, info.index)?;
    let leader = monster_group_leader_idx(group)?;
    live_monster(chunk, leader).map(|_| leader)
}

/// Verify the integrity of all the monster groups
/// Port of `src/mon-group.c:monster_groups_verify:492-522`.
pub fn monster_groups_verify(
    game_data: &GameData,
    log: &mut dyn Log,
    chunk: &Chunk<Object, Monster>,
) {
    for (index, group) in chunk
        .monster_groups
        .iter()
        .take(usize::from(game_data.constants.level_monster_max))
        .enumerate()
        .filter_map(|(index, slot)| slot.as_ref().map(|group| (index as i32, group)))
    {
        for &id in &group.member_list {
            let Some(mon) = live_monster(chunk, id) else {
                group_fault(log, c"Monster group refers to a vacant monster slot");
            };
            if mon.group_info[PRIMARY_GROUP as usize].index == index {
                continue;
            }
            let summon = mon.group_info[SUMMON_GROUP as usize];
            if summon.index == 0 || summon.index != index {
                group_fault(log, c"Monster group membership has an invalid index");
            }
            if summon.role != MON_GROUP_LEADER {
                group_fault(log, c"Monster summon group membership has an invalid role");
            }
        }
    }
}

#[cfg(test)]
struct TestLog;

#[cfg(test)]
impl Log for TestLog {}

#[cfg(test)]
fn group_fixture() -> (GameData, Chunk<Object, Monster>) {
    use crate::cave::cave_new;
    use crate::mon::types::MonsterRace;
    let mut data = GameData::default();
    data.constants.level_monster_max = 8;
    data.monsters.records = vec![MonsterRace::default(); 3];
    let mut state = GameState::default();
    let chunk = cave_new(&data, &mut state, 5, 5).unwrap();
    (data, state.chunks[chunk.0].take().unwrap())
}

#[cfg(test)]
fn put_group_monster(chunk: &mut Chunk<Object, Monster>, slot: i16, race: u32) -> MonsterId {
    chunk.monsters[slot as usize] = Some(Monster {
        midx: i32::from(slot),
        race: Some(MonsterRaceId(race)),
        ..Monster::default()
    });
    chunk.mon_max = chunk.mon_max.max(slot as u16 + 1);
    MonsterId(slot)
}

#[cfg(test)]
fn join_primary_group(
    chunk: &mut Chunk<Object, Monster>,
    member: MonsterId,
    group: MonsterGroupId,
) {
    live_monster_mut(chunk, member).group_info[PRIMARY_GROUP as usize] = MonsterGroupInfo {
        index: i32::from(group.0),
        role: MON_GROUP_MEMBER,
    };
    monster_add_to_group(chunk, member, group);
}

#[test]
fn leader_removal_uses_the_last_unique_in_head_first_order() {
    use crate::base::bitflag::flag_on;
    use crate::list::mon_race_flags::RF_UNIQUE;
    use crate::types::misc::RF_SIZE;

    let (mut data, mut chunk) = group_fixture();
    flag_on(&mut data.monsters.records[1].flags, RF_SIZE, RF_UNIQUE);
    let leader = put_group_monster(&mut chunk, 1, 0);
    let older_unique = put_group_monster(&mut chunk, 2, 1);
    let newer_unique = put_group_monster(&mut chunk, 3, 1);
    let independent = put_group_monster(&mut chunk, 4, 2);
    monster_group_start(&data, &mut chunk, leader, PRIMARY_GROUP);
    monster_group_start(&data, &mut chunk, independent, PRIMARY_GROUP);
    join_primary_group(&mut chunk, older_unique, MonsterGroupId(1));
    join_primary_group(&mut chunk, newer_unique, MonsterGroupId(1));

    let mut log = TestLog;
    monster_remove_from_groups(&data, &mut log, &mut chunk, leader);
    let group = group_at(&chunk, 1).unwrap();
    assert_eq!(group.member_list, [newer_unique, older_unique]);
    assert_eq!(
        monster_group_leader(&chunk, newer_unique),
        Some(older_unique)
    );
    assert_eq!(monster_group_leader(&chunk, independent), Some(independent));

    monster_remove_from_groups(&data, &mut log, &mut chunk, independent);
    assert_eq!(
        monster_group_index_new(&data, &chunk),
        Some(MonsterGroupId(2))
    );
    assert!(monster_group_by_index(&mut chunk, MonsterGroupId(0)).is_none());
    assert_eq!(monster_primary_group_size(&chunk, newer_unique), 2);
}

#[test]
fn group_fractures_by_race_without_reusing_the_old_slot_mid_split() {
    let (data, mut chunk) = group_fixture();
    let leader = put_group_monster(&mut chunk, 1, 0);
    let older = put_group_monster(&mut chunk, 2, 1);
    let different_race = put_group_monster(&mut chunk, 3, 2);
    let newer = put_group_monster(&mut chunk, 4, 1);
    monster_group_start(&data, &mut chunk, leader, PRIMARY_GROUP);
    join_primary_group(&mut chunk, older, MonsterGroupId(1));
    join_primary_group(&mut chunk, different_race, MonsterGroupId(1));
    join_primary_group(&mut chunk, newer, MonsterGroupId(1));

    let mut log = TestLog;
    monster_remove_from_groups(&data, &mut log, &mut chunk, leader);
    assert!(group_at(&chunk, 1).is_none());
    assert_eq!(group_at(&chunk, 2).unwrap().member_list, [older, newer]);
    assert_eq!(group_at(&chunk, 3).unwrap().member_list, [different_race]);
    assert_eq!(monster_group_leader(&chunk, older), Some(newer));
    assert_eq!(
        monster_group_index_new(&data, &chunk),
        Some(MonsterGroupId(1))
    );
}

#[test]
fn loaded_groups_keep_both_memberships_during_index_moves() {
    use crate::base::bitflag::flag_on;

    let (data, mut chunk) = group_fixture();
    let leader = put_group_monster(&mut chunk, 1, 0);
    let follower = put_group_monster(&mut chunk, 2, 0);
    let leader_info = [
        MonsterGroupInfo {
            index: 2,
            role: MON_GROUP_LEADER,
        },
        MonsterGroupInfo {
            index: 4,
            role: MON_GROUP_LEADER,
        },
    ];
    let follower_info = [
        MonsterGroupInfo {
            index: 2,
            role: MON_GROUP_MEMBER,
        },
        MonsterGroupInfo::default(),
    ];
    live_monster_mut(&mut chunk, leader).group_info = leader_info;
    let follower_record = live_monster_mut(&mut chunk, follower);
    follower_record.group_info = follower_info;
    flag_on(&mut follower_record.mflag, MFLAG_SIZE, MFLAG_ACTIVE);
    flag_on(&mut follower_record.mflag, MFLAG_SIZE, MFLAG_TRACKING);
    let mut log = TestLog;
    monster_group_assign(&data, &mut log, &mut chunk, leader, &leader_info, true);
    monster_group_assign(&data, &mut log, &mut chunk, follower, &follower_info, true);
    assert_eq!(monster_group_leader(&chunk, follower), Some(leader));
    assert_eq!(group_monster_tracking(&chunk, leader), Some(follower));
    assert_eq!(
        summon_group(&data, &mut chunk, leader),
        Some(MonsterGroupId(2))
    );

    let new_id = MonsterId(3);
    assert!(monster_group_change_index(&mut chunk, new_id, leader));
    let mut moved = chunk.monsters[leader.0 as usize].take().unwrap();
    moved.midx = i32::from(new_id.0);
    chunk.monsters[new_id.0 as usize] = Some(moved);
    chunk.mon_max = 4;
    assert_eq!(group_at(&chunk, 2).unwrap().member_list, [follower, new_id]);
    assert_eq!(group_at(&chunk, 4).unwrap().member_list, [new_id]);
    assert_eq!(
        monster_group_leader_idx(group_at(&chunk, 4).unwrap()),
        Some(new_id)
    );
    monster_groups_verify(&data, &mut log, &chunk);
}

#[test]
fn a_follower_reuses_its_separate_summon_group() {
    let (data, mut chunk) = group_fixture();
    let leader = put_group_monster(&mut chunk, 1, 0);
    let follower = put_group_monster(&mut chunk, 2, 0);
    monster_group_start(&data, &mut chunk, leader, PRIMARY_GROUP);
    join_primary_group(&mut chunk, follower, MonsterGroupId(1));

    assert_eq!(
        summon_group(&data, &mut chunk, follower),
        Some(MonsterGroupId(2))
    );
    assert_eq!(
        summon_group(&data, &mut chunk, follower),
        Some(MonsterGroupId(2))
    );
    assert_eq!(group_at(&chunk, 1).unwrap().member_list, [follower, leader]);
    assert_eq!(group_at(&chunk, 2).unwrap().member_list, [follower]);
    monster_groups_verify(&data, &mut TestLog, &chunk);
}

#[test]
fn group_fear_checks_consume_the_role_and_member_draws_in_order() {
    use crate::base::rand::rand_state_init;
    use crate::mon::predicate::monster_can_be_scared;

    let (data, mut chunk) = group_fixture();
    let leader = put_group_monster(&mut chunk, 1, 0);
    let member = put_group_monster(&mut chunk, 2, 0);
    let other = put_group_monster(&mut chunk, 3, 0);
    monster_group_start(&data, &mut chunk, leader, PRIMARY_GROUP);
    join_primary_group(&mut chunk, member, MonsterGroupId(1));
    join_primary_group(&mut chunk, other, MonsterGroupId(1));

    let mut rng = Rng::default();
    rand_state_init(&mut rng, 11);
    let mut expected = rng.clone();
    let expected_fear = (1..3).all(|_| !expected.one_in_(20));
    assert_eq!(
        monster_can_be_scared(
            &data.monsters.records,
            &chunk,
            &mut rng,
            live_monster(&chunk, member)
        ),
        expected_fear
    );
    assert_eq!(rng, expected);

    live_monster_mut(&mut chunk, member).group_info[PRIMARY_GROUP as usize].role =
        MonsterGroupRole::MON_GROUP_SERVANT;
    assert_eq!(
        monster_can_be_scared(
            &data.monsters.records,
            &chunk,
            &mut rng,
            live_monster(&chunk, member)
        ),
        !expected.one_in_(3)
    );
    assert_eq!(rng, expected);
    live_monster_mut(&mut chunk, member).group_info[PRIMARY_GROUP as usize].role =
        MonsterGroupRole::MON_GROUP_BODYGUARD;
    assert!(!monster_can_be_scared(
        &data.monsters.records,
        &chunk,
        &mut rng,
        live_monster(&chunk, member)
    ));
    assert_eq!(rng, expected);
}

/// An aware monster tries to wake sleeping members of its primary group.
/// Port of `src/mon-group.c:monster_group_rouse:407-429`.
pub fn monster_group_rouse(transition: &mut MonsterTransition<'_>, log: &mut dyn Log) {
    let Some(source) = transition.monster() else {
        return;
    };
    if !flag_has(&source.mflag, MFLAG_SIZE, MFLAG_AWARE) {
        return;
    }

    let source_grid = source.grid;
    let group_index = source.group_info[PRIMARY_GROUP as usize].index;
    let mut entry = 0;
    while let Some(arena) = transition.state.chunk(transition.chunk) {
        let Some(&member) =
            group_at(arena, group_index).and_then(|group| group.member_list.get(entry))
        else {
            break;
        };
        entry += 1;
        let Some(friend) = live_monster(arena, member) else {
            continue;
        };
        if friend.m_timed[MON_TMD_SLEEP as usize] == 0
            || !monster_can_see(transition.data, arena, transition.monster, friend.grid)
        {
            continue;
        }

        let dist = distance(source_grid, friend.grid);
        if transition.rng.one_in_(dist * 20) {
            monster_wake(
                &mut MonsterTransition {
                    data: transition.data,
                    player: transition.player,
                    rng: transition.rng,
                    events: transition.events,
                    state: transition.state,
                    chunk: transition.chunk,
                    monster: member,
                    panel_contains: transition.panel_contains,
                    relocate: transition.relocate,
                },
                log,
                true,
                50,
            );
        }
    }
}
