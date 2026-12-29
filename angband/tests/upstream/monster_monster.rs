//! Mechanical cases from src/tests/monster/monster.c and the placement lifecycle.

use std::{ffi::CString, path::Path};

use angband::base::bitflag::flag_on;
use angband::cave::cave_new;
use angband::cave::square::{square_monster, square_object, square_set_feat};
use angband::data::gamedata::{GameData, GameSeeds, GameState};
use angband::game::message::{message_str, messages_init};
use angband::list::mon_race_flags::{RF_DROP_1, RF_MULTIPLY, RF_ONLY_GOLD, RF_UNAWARE};
use angband::list::mon_timed::MON_TMD_COMMAND;
use angband::list::origins::ORIGIN_DROP;
use angband::list::player_timed::{TMD_COMMAND, TMD_MAX};
use angband::list::terrain::{FEAT_FLOOR, FEAT_PERM};
use angband::list::tvals::{TV_FOOD, TV_GOLD};
use angband::mon::make::{
    compact_monsters, delete_monster, pick_and_place_distant_monster, place_monster,
    place_new_monster, wipe_mon_list,
};
use angband::mon::types::{
    Monster, MonsterGroupInfo, MonsterMimic, MonsterMimicId, MonsterRace, RF_SIZE,
};
use angband::mon::util::{choose_nearby_injured_kin, lookup_monster, match_monster_bases};
use angband::obj::types::Object;
use angband::player::types::{ChunkId, Player};
use angband::types::misc::{
    Loc, MonsterId, MonsterRaceId, ObjectContainer, ObjectKindId, ObjectRef,
};
use angband::types::state::{CommandQueue, EventBus, Log, Messages, Paths, Rng, Ui, VariadicArg};
use angband::types::target::Target;

struct TestHost;
impl Ui for TestHost {}
impl Log for TestHost {}

fn load() -> (Paths, GameData, GameState) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let paths = Paths {
        gamedata: CString::new(
            root.join("engine/angband/lib/gamedata")
                .as_os_str()
                .as_encoded_bytes(),
        )
        .unwrap(),
        user: CString::new(std::env::temp_dir().as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let (data, state) = GameData::load(&paths, GameSeeds::default()).unwrap();
    (paths, data, state)
}

fn floor(data: &GameData, state: &mut GameState, side: i32) -> ChunkId {
    let cave = cave_new(data, state, side, side).unwrap();
    let arena = state.chunk_mut(cave).unwrap();
    for (y, row) in arena.squares.iter_mut().enumerate() {
        for (x, cell) in row.iter_mut().enumerate() {
            let feat = if x == 0 || y == 0 || x == side as usize - 1 || y == side as usize - 1 {
                FEAT_PERM
            } else {
                FEAT_FLOOR
            };
            cell.feat = feat as u8;
            arena.feat_count[feat as usize] += 1;
        }
    }
    cave
}

#[allow(clippy::too_many_arguments)]
fn spawn(
    paths: &Paths,
    data: &mut GameData,
    state: &mut GameState,
    player: &mut Player,
    rng: &mut Rng,
    cave: ChunkId,
    grid: Loc,
    race: MonsterRaceId,
    origin: u8,
) -> MonsterId {
    assert!(place_new_monster(
        paths,
        data,
        player,
        rng,
        &mut Messages::default(),
        &mut CommandQueue::default(),
        &mut EventBus::default(),
        state,
        &mut TestHost,
        cave,
        grid,
        race,
        false,
        false,
        MonsterGroupInfo::default(),
        origin,
        false
    ));
    let monster = square_monster(state.chunk(cave).unwrap(), grid).unwrap();
    MonsterId(monster.midx as i16)
}

#[test]
fn match_monster_bases_for_dog_and_questor() {
    let (_, data, _) = load();
    let canine = data.monsters.records[3].base.unwrap();
    let questor = lookup_monster(&data.monsters.records, Some(c"Morgoth, Lord of Darkness"))
        .unwrap()
        .base
        .unwrap();
    let matches = |base: angband::types::misc::MonsterBaseId, names: &[&std::ffi::CStr]| {
        let args: Vec<_> = names
            .iter()
            .map(|name| VariadicArg::Text((*name).to_owned()))
            .collect();
        match_monster_bases(&data, Some(&data.monster_bases[base.0 as usize]), &args)
    };
    assert!(matches(canine, &[c"canine"]));
    assert!(matches(canine, &[c"zephyr hound", c"canine"]));
    assert!(!matches(canine, &[c"ainu"]));
    assert!(!matches(canine, &[c"lich", c"vampire", c"wraith"]));
    assert!(matches(questor, &[c"person", c"Morgoth"]));
    assert!(matches(questor, &[c"Morgoth"]));
}

#[test]
fn nearby_kin_use_injury_base_range_and_line_of_sight() {
    let (paths, mut data, mut state) = load();
    let cave = floor(&data, &mut state, 20);
    let mut player = Player {
        grid: Loc { x: 1, y: 1 },
        ..Player::default()
    };
    let mut rng = Rng::default();
    rng.rand_value = 173;
    let cases = [
        (c"wolf", 5, 5),
        (c"wolf", 4, 5),
        (c"warg", 6, 5),
        (c"wild cat", 5, 6),
        (c"wolf", 9, 5),
        (c"warg", 2, 2),
        (c"wolf", 15, 5),
    ];
    let ids = cases.map(|(name, x, y)| {
        let race = MonsterRaceId(
            lookup_monster(&data.monsters.records, Some(name))
                .unwrap()
                .ridx,
        );
        spawn(
            &paths,
            &mut data,
            &mut state,
            &mut player,
            &mut rng,
            cave,
            Loc { x, y },
            race,
            ORIGIN_DROP as u8,
        )
    });
    let seen = |rng: &mut Rng, state: &GameState, origin| {
        choose_nearby_injured_kin(&data, rng, state.chunk(cave).unwrap(), origin)
    };
    let injure = |state: &mut GameState, id: MonsterId, adjustment| {
        state.chunk_mut(cave).unwrap().monsters[id.0 as usize]
            .as_mut()
            .unwrap()
            .hp += adjustment;
    };
    assert_eq!(seen(&mut rng, &state, ids[0]), None);
    for (index, expected) in [
        (1, Some(ids[1])),
        (2, Some(ids[2])),
        (3, None),
        (6, None),
        (4, Some(ids[4])),
    ] {
        injure(&mut state, ids[index], -1);
        assert_eq!(seen(&mut rng, &state, ids[0]), expected);
        if index != 4 {
            injure(&mut state, ids[index], 1);
        }
    }
    let wall = Loc { x: 8, y: 5 };
    state.chunk_mut(cave).unwrap().squares[wall.y as usize][wall.x as usize].feat = FEAT_PERM as u8;
    injure(&mut state, ids[0], -1);
    assert_eq!(seen(&mut rng, &state, ids[4]), None);
    injure(&mut state, ids[0], 1);
    injure(&mut state, ids[4], 1);
    square_set_feat(
        &mut data,
        &mut player,
        &mut rng,
        &mut Messages::default(),
        &mut EventBus::default(),
        &mut state,
        cave,
        wall,
        FEAT_FLOOR,
    );
    for id in &ids[1..7] {
        injure(&mut state, *id, -1);
    }
    let mut selected = [false; 4];
    let candidates = [ids[1], ids[2], ids[4], ids[5]];
    for _ in 0..1000 {
        let chosen =
            choose_nearby_injured_kin(&data, &mut rng, state.chunk(cave).unwrap(), ids[0]).unwrap();
        selected[candidates
            .iter()
            .position(|&id| id == chosen)
            .expect("reachable injured kin")] = true;
    }
    assert!(selected.into_iter().all(|seen| seen));
    wipe_mon_list(
        &mut data,
        &mut Target::default(),
        &mut state,
        cave,
        Some(&mut player),
    );
    assert_eq!(state.chunk(cave).unwrap().mon_cnt, 0);
}

#[test]
fn distant_placement_uses_the_pinned_coordinate_order() {
    let (paths, mut data, mut state) = load();
    let cave = floor(&data, &mut state, 9);
    let start = Loc { x: 1, y: 1 };
    let mut player = Player {
        grid: start,
        ..Player::default()
    };
    let mut rng = Rng::default();
    rng.rand_value = 1;
    assert!(pick_and_place_distant_monster(
        &paths,
        &mut data,
        &mut player,
        &mut rng,
        &mut Messages::default(),
        &mut CommandQueue::default(),
        &mut EventBus::default(),
        &mut state,
        &mut TestHost,
        cave,
        start,
        1,
        false,
        0,
        false,
    ));
    let arena = state.chunk(cave).unwrap();
    assert!(square_monster(arena, Loc { x: 5, y: 2 }).is_some());
}

#[test]
fn placement_drops_and_disguises_follow_the_monster_through_removal() {
    let (paths, mut data, mut state) = load();
    let food = data
        .object_kinds
        .records
        .iter()
        .find(|kind| kind.tval == TV_FOOD)
        .unwrap()
        .kidx;
    let mimics = MonsterMimicId(data.monsters.mimics.len());
    data.monsters.mimics.push(MonsterMimic {
        kind: Some(ObjectKindId(food)),
        next: None,
    });
    let race_id = MonsterRaceId(data.monsters.records.len() as u32);
    let mut race = MonsterRace {
        ridx: race_id.0,
        name: Some(c"fixture".to_owned()),
        level: 8,
        avg_hp: 10,
        speed: 110,
        light: 1,
        mimic_kinds: Some(mimics),
        ..MonsterRace::default()
    };
    for flag in [RF_DROP_1, RF_ONLY_GOLD, RF_MULTIPLY, RF_UNAWARE] {
        flag_on(&mut race.flags, RF_SIZE, flag);
    }
    data.monsters.records.push(race);
    let cave = floor(&data, &mut state, 9);
    let memory = floor(&data, &mut state, 9);
    state.cave = Some(cave);
    messages_init(&mut state.messages);
    let mut player = Player {
        cave: Some(memory),
        timed: vec![0; TMD_MAX as usize],
        grid: Loc { x: 1, y: 1 },
        ..Player::default()
    };
    let mut rng = Rng::default();
    rng.rand_value = 12345;
    let first = Loc { x: 3, y: 3 };
    let second = Loc { x: 4, y: 3 };
    let first_id = spawn(
        &paths,
        &mut data,
        &mut state,
        &mut player,
        &mut rng,
        cave,
        first,
        race_id,
        ORIGIN_DROP as u8,
    );
    let second_id = spawn(
        &paths,
        &mut data,
        &mut state,
        &mut player,
        &mut rng,
        cave,
        second,
        race_id,
        ORIGIN_DROP as u8,
    );
    let arena = state.chunk(cave).unwrap();
    let first_mon = square_monster(arena, first).unwrap();
    let first_gold = first_mon.held_obj.unwrap();
    let first_disguise = first_mon.mimicked_obj.unwrap();
    let gold = arena.object(first_gold).unwrap();
    assert_eq!(
        (i32::from(gold.tval), gold.origin_race, gold.held_m_idx),
        (TV_GOLD, Some(race_id), first_id.0)
    );
    assert_eq!(square_object(arena, first), Some(first_disguise));
    assert_eq!(
        arena.object(first_disguise).unwrap().mimicking_m_idx,
        first_id.0
    );
    assert_eq!(
        (
            arena.mon_cnt,
            arena.num_repro,
            data.monsters.records[race_id.0 as usize].cur_num
        ),
        (2, 2, 2)
    );
    assert_ne!(player.upkeep.update & 0x60, 0);

    let mut target = Target {
        grid: first,
        midx: i32::from(first_id.0),
        set: true,
        ..Target::default()
    };
    player.upkeep.health_who = Some(first_id);
    player.upkeep.object = Some(ObjectRef {
        container: ObjectContainer::Chunk,
        id: first_gold,
    });
    state.chunk_mut(cave).unwrap().objects[usize::from(first_gold.0)]
        .as_mut()
        .unwrap()
        .known = Some(first_gold);
    state.chunk_mut(memory).unwrap().objects[usize::from(first_gold.0)] = Some(Object {
        oidx: first_gold.0,
        ..Object::default()
    });
    player.timed[TMD_COMMAND as usize] = 4;
    state.chunk_mut(cave).unwrap().monsters[first_id.0 as usize]
        .as_mut()
        .unwrap()
        .m_timed[MON_TMD_COMMAND as usize] = 4;
    let mut messages = Messages::default();
    let mut commands = CommandQueue::default();
    let mut events = EventBus::default();
    delete_monster(
        &paths,
        &mut data,
        &mut player,
        &mut rng,
        &mut messages,
        &mut commands,
        &mut events,
        &mut target,
        &mut state,
        &mut TestHost,
        &mut TestHost,
        cave,
        first,
    );
    let arena = state.chunk(cave).unwrap();
    assert!(square_monster(arena, first).is_none());
    assert!(arena.object(first_gold).is_none());
    assert!(state.chunk(memory).unwrap().object(first_gold).is_none());
    assert!(arena.object(first_disguise).is_none());
    assert!(square_object(arena, first).is_none());
    assert_eq!(target, Target::default());
    assert_eq!(player.upkeep.health_who, None);
    assert_eq!(player.upkeep.object, None);
    assert_eq!(player.timed[TMD_COMMAND as usize], 0);
    assert_eq!(
        message_str(&state.messages, 0),
        c"You resume control of your own body."
    );
    assert_eq!(
        (
            arena.mon_cnt,
            arena.num_repro,
            data.monsters.records[race_id.0 as usize].cur_num
        ),
        (1, 1, 1)
    );

    player.upkeep.health_who = Some(second_id);
    compact_monsters(
        &paths,
        &mut data,
        &mut player,
        &mut rng,
        &mut messages,
        &mut commands,
        &mut events,
        &mut target,
        &mut state,
        &mut TestHost,
        &mut TestHost,
        cave,
        0,
    );
    let arena = state.chunk(cave).unwrap();
    let moved = square_monster(arena, second).unwrap();
    assert_eq!(moved.midx, i32::from(first_id.0));
    assert_eq!(
        arena.object(moved.held_obj.unwrap()).unwrap().held_m_idx,
        first_id.0
    );
    assert_eq!(
        arena
            .object(moved.mimicked_obj.unwrap())
            .unwrap()
            .mimicking_m_idx,
        first_id.0
    );
    assert_eq!(player.upkeep.health_who, Some(first_id));
    let group = arena.monster_groups[moved.group_info[0].index as usize]
        .as_ref()
        .unwrap();
    assert_eq!(group.member_list, [first_id]);
    assert_eq!(group.leader, i32::from(first_id.0));

    let held = moved.held_obj.unwrap();
    let disguise = moved.mimicked_obj.unwrap();
    wipe_mon_list(&mut data, &mut target, &mut state, cave, Some(&mut player));
    let arena = state.chunk(cave).unwrap();
    assert_eq!((arena.mon_max, arena.mon_cnt, arena.num_repro), (1, 0, 0));
    assert!(arena.monster_groups.iter().all(Option::is_none));
    assert!(arena.object(held).is_none());
    assert_eq!(square_object(arena, second), Some(disguise));

    let grid = Loc { x: 6, y: 6 };
    let mut saved = Monster {
        midx: 1,
        race: Some(race_id),
        hp: 7,
        ..Monster::default()
    };
    saved.group_info[0].index = 1;
    let rng_before_load = rng.clone();
    assert_eq!(
        place_monster(
            &paths,
            &mut data,
            &mut player,
            &mut rng,
            &mut messages,
            &mut commands,
            &mut events,
            &mut state,
            &mut TestHost,
            cave,
            grid,
            saved,
            0
        ),
        Some(first_id)
    );
    let arena = state.chunk(cave).unwrap();
    let loaded = square_monster(arena, grid).unwrap();
    assert_eq!(
        (loaded.hp, loaded.held_obj, loaded.mimicked_obj),
        (7, None, None)
    );
    assert_eq!(rng, rng_before_load);
}
