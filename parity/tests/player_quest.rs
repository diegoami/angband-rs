use std::ffi::CString;

use angband::base::bitflag::{flag_has, flag_on};
use angband::cave::square::{square, square_object, square_set_feat, square_set_mon};
use angband::cave::{cave_monster, cave_new};
use angband::data::gamedata::{GameData, GameSeeds, GameState};
use angband::game::message::{message_count, message_str, messages_init, messages_num};
use angband::list::mon_race_flags::RF_UNAWARE;
use angband::list::mon_temp_flags::MFLAG_CAMOUFLAGE;
use angband::list::square_flags::SQUARE_TRAP;
use angband::list::terrain::{FEAT_FLOOR, FEAT_LESS, FEAT_MORE, FEAT_PERM};
use angband::list::trap_flags::{TRF_DELAY, TRF_TRAP};
use angband::mon::predicate::monster_is_camouflaged;
use angband::mon::types::{Monster, MFLAG_SIZE};
use angband::obj::make::object_prep;
use angband::obj::pile::{floor_carry, object_copy, push_object};
use angband::obj::types::{DetachedObject, Object, OBJ_NOTICE_IMAGINED};
use angband::player::quest::{
    check_defeated_monster, is_quest, player_quests_free, player_quests_reset,
};
use angband::player::types::{ChunkId, Player, Quest};
use angband::types::cave::SQUARE_SIZE;
use angband::types::misc::{Aspect, Loc, MonsterRaceId, ObjectId, RF_SIZE, TRF_SIZE};
use angband::types::state::{CommandQueue, EventBus, Log, Messages, Paths, Rng, Ui};
use angband::types::target::Target;
use angband::types::trap::Trap;

mod common;
use common::{repository_root, TempDir};

struct Quiet;
impl Log for Quiet {}
impl Ui for Quiet {}

const FIRST_RACE: MonsterRaceId = MonsterRaceId(1);
const LAST_RACE: MonsterRaceId = MonsterRaceId(2);
const MIMIC_RACE: MonsterRaceId = MonsterRaceId(3);
const FIRST_DEATH: Loc = Loc { x: 4, y: 4 };
const LAST_DEATH: Loc = Loc { x: 6, y: 6 };

struct QuestWorld {
    paths: Paths,
    data: GameData,
    state: GameState,
    cave: ChunkId,
    player: Player,
    rng: Rng,
    messages: Messages,
    commands: CommandQueue,
    events: EventBus,
    target: Target,
    _user: TempDir,
}

impl QuestWorld {
    fn new() -> Self {
        let user = TempDir::new("m6-player-quest");
        let paths = Paths {
            gamedata: CString::new(
                repository_root()
                    .join("engine/angband/lib/gamedata")
                    .as_os_str()
                    .as_encoded_bytes(),
            )
            .unwrap(),
            user: CString::new(user.path().as_os_str().as_encoded_bytes()).unwrap(),
            ..Paths::default()
        };
        let (data, mut state) = GameData::load(&paths, GameSeeds::default()).unwrap();
        let cave = cave_new(&data, &mut state, 11, 11).unwrap();
        let memory = cave_new(&data, &mut state, 11, 11).unwrap();
        state.cave = Some(cave);
        let chunk = state.chunk_mut(cave).unwrap();
        chunk.depth = 12;
        for (y, row) in chunk.squares.iter_mut().enumerate() {
            for (x, cell) in row.iter_mut().enumerate() {
                let edge = x == 0 || y == 0 || x == 10 || y == 10;
                let feat = if edge { FEAT_PERM } else { FEAT_FLOOR };
                cell.feat = feat as u8;
                chunk.feat_count[feat as usize] += 1;
            }
        }
        let player = Player {
            cave: Some(memory),
            grid: Loc { x: 1, y: 1 },
            ..Player::default()
        };
        square_set_mon(chunk, player.grid, -1);

        let mut messages = Messages::default();
        messages_init(&mut messages);
        let mut rng = Rng::default();
        rng.rand_value = 23;
        rng.rand_quick = true;
        Self {
            paths,
            data,
            state,
            cave,
            player,
            rng,
            messages,
            commands: CommandQueue::default(),
            events: EventBus::default(),
            target: Target::default(),
            _user: user,
        }
    }

    fn set_depth(&mut self, depth: i32) {
        self.state.chunk_mut(self.cave).unwrap().depth = depth;
    }

    fn check(&mut self, race: MonsterRaceId, grid: Loc) -> bool {
        check_defeated_monster(
            &self.paths,
            &mut self.data,
            &mut self.rng,
            &mut self.messages,
            &mut self.commands,
            &mut self.events,
            &mut self.target,
            &mut self.state,
            &mut Quiet,
            &mut Quiet,
            &mut self.player,
            race,
            grid,
        )
    }

    fn set_feat(&mut self, grid: Loc, feature: i32) {
        square_set_feat(
            &mut self.data,
            &mut self.player,
            &mut self.rng,
            &mut self.messages,
            &mut self.events,
            &mut self.state,
            self.cave,
            grid,
            feature,
        );
    }

    fn set_delayed_trap(&mut self, grid: Loc) {
        let chunk = self.state.chunk_mut(self.cave).unwrap();
        let square = &mut chunk.squares[grid.y as usize][grid.x as usize];
        let mut flags = [0; TRF_SIZE];
        flag_on(&mut flags, TRF_SIZE, TRF_TRAP);
        flag_on(&mut flags, TRF_SIZE, TRF_DELAY);
        flag_on(&mut square.info, SQUARE_SIZE, SQUARE_TRAP);
        square.trap = Some(Box::new(Trap {
            t_idx: 0,
            kind: None,
            grid,
            next: None,
            power: 0,
            timeout: 0,
            flags,
        }));
    }

    fn floor_item(&mut self, grid: Loc, mimic: i16, known: bool) -> ObjectId {
        let mut real = Object::default();
        let kind = self
            .data
            .object_kinds
            .records
            .iter()
            .find(|kind| kind.name.as_deref() == Some(c"& Ration~ of Food"))
            .unwrap();
        object_prep(
            &self.data,
            &mut self.rng,
            &mut real,
            kind,
            0,
            Aspect::MAXIMISE,
        );
        real.mimicking_m_idx = mimic;
        let mut item = Some(DetachedObject {
            known: known.then(|| {
                let mut copy = Object::default();
                object_copy(&mut copy, &real);
                copy
            }),
            real,
        });
        assert!(floor_carry(
            &mut self.data,
            &mut self.state,
            &mut self.player,
            &mut self.rng,
            &mut self.messages,
            &mut self.events,
            self.cave,
            grid,
            &mut item,
            None,
        ));
        square_object(self.state.chunk(self.cave).unwrap(), grid).unwrap()
    }
}

fn quest(level: u8, race: MonsterRaceId, max_num: i32) -> Quest {
    Quest {
        name: Some(CString::new(format!("Depth {level}")).unwrap()),
        level,
        race: Some(race),
        max_num,
        ..Quest::default()
    }
}

#[test]
fn quest_progress_uses_race_and_cave_depth_and_finishes_in_order() {
    let mut world = QuestWorld::new();
    world.data.quests = vec![quest(12, FIRST_RACE, 2), quest(18, LAST_RACE, 1)];
    player_quests_reset(&world.data, &mut world.player);
    assert!(!is_quest(&world.data, Some(&mut world.player), 0));
    assert!(!is_quest(&world.data, Some(&mut world.player), 13));
    assert!(is_quest(&world.data, Some(&mut world.player), 12));

    assert!(!world.check(LAST_RACE, FIRST_DEATH));
    world.set_depth(13);
    assert!(!world.check(FIRST_RACE, FIRST_DEATH));
    world.set_depth(12);

    assert!(!world.check(FIRST_RACE, FIRST_DEATH));
    assert_eq!(world.player.quests[0].cur_num, 1);
    assert_eq!(messages_num(&world.messages), 0);
    assert_eq!(world.player.upkeep.update, 0);
    let known_id = world.floor_item(FIRST_DEATH, 0, true);
    world.player.upkeep.redraw = 0;

    assert!(world.check(FIRST_RACE, FIRST_DEATH));
    assert_eq!(world.player.quests[0].cur_num, 2);
    assert!(!is_quest(&world.data, Some(&mut world.player), 12));
    assert!(is_quest(&world.data, Some(&mut world.player), 18));
    assert_eq!(world.player.total_winner, 0);
    assert_eq!(world.player.upkeep.redraw & 2, 0);
    assert_eq!(world.player.upkeep.update, 0x60);
    assert_eq!(messages_num(&world.messages), 1);
    assert_eq!(
        message_str(&world.messages, 0),
        c"A magical staircase appears..."
    );
    let arena = world.state.chunk(world.cave).unwrap();
    assert_eq!(square(arena, FIRST_DEATH).unwrap().feat, FEAT_MORE as u8);
    assert!(square_object(arena, FIRST_DEATH).is_none());
    let original = arena.object(known_id).unwrap();
    assert_eq!(original.grid, Loc::default());
    let (new_id, new_object) = arena
        .objects
        .iter()
        .flatten()
        .find_map(|obj| (obj.grid != Loc::default()).then_some((ObjectId(obj.oidx), obj)))
        .unwrap();
    assert_ne!(new_id, known_id);
    assert_eq!(new_object.grid, Loc { x: 4, y: 3 });
    assert_eq!(new_object.known, Some(new_id));
    let memory = world.state.chunk(world.player.cave.unwrap()).unwrap();
    assert_ne!(
        memory.object(known_id).unwrap().notice & OBJ_NOTICE_IMAGINED as u8,
        0
    );
    assert_eq!(
        memory.object(new_id).unwrap().notice & OBJ_NOTICE_IMAGINED as u8,
        0
    );

    assert!(!world.check(FIRST_RACE, FIRST_DEATH));
    world.set_depth(18);
    assert!(world.check(LAST_RACE, LAST_DEATH));
    assert_eq!(world.player.quests[1].cur_num, 1);
    assert!(!is_quest(&world.data, Some(&mut world.player), 18));
    assert_eq!(world.player.total_winner, 1);
    assert_eq!(world.player.upkeep.redraw & 2, 2);
    assert_eq!(messages_num(&world.messages), 4);
    assert_eq!(message_count(&world.messages, 3), 2);
    assert_eq!(
        message_str(&world.messages, 3),
        c"A magical staircase appears..."
    );
    assert_eq!(message_str(&world.messages, 2), c"*** CONGRATULATIONS ***");
    assert_eq!(message_str(&world.messages, 1), c"You have won the game!");
    assert_eq!(
        message_str(&world.messages, 0),
        c"You may retire (key is shift-q) when you are ready."
    );

    player_quests_free(&world.data, Some(&mut world.player));
    assert!(world.player.quests.is_empty());
    assert_eq!(world.data.quests[0], quest(12, FIRST_RACE, 2));
    player_quests_reset(&world.data, &mut world.player);
    assert_eq!(world.player.quests, world.data.quests);
}

#[test]
fn one_stair_completes_simultaneous_quests_and_preserves_existing_stairs() {
    let mut world = QuestWorld::new();
    world.data.quests = vec![quest(12, FIRST_RACE, 1), quest(12, FIRST_RACE, 1)];
    player_quests_reset(&world.data, &mut world.player);
    world.set_feat(FIRST_DEATH, FEAT_LESS);

    assert!(world.check(FIRST_RACE, FIRST_DEATH));
    let arena = world.state.chunk(world.cave).unwrap();
    assert_eq!(arena.feat_count[FEAT_LESS as usize], 1);
    assert_eq!(arena.feat_count[FEAT_MORE as usize], 1);
    assert_eq!(
        square(arena, Loc { x: 5, y: 5 }).unwrap().feat,
        FEAT_MORE as u8
    );
    assert_eq!(square(arena, FIRST_DEATH).unwrap().feat, FEAT_LESS as u8);
    assert_eq!(
        world
            .player
            .quests
            .iter()
            .map(|q| (q.level, q.cur_num))
            .collect::<Vec<_>>(),
        [(0, 1), (0, 1)]
    );
    assert_eq!(messages_num(&world.messages), 4);
}

#[test]
fn an_ordinary_push_restores_original_terrain() {
    let mut world = QuestWorld::new();
    let item = world.floor_item(FIRST_DEATH, 0, false);
    world.set_feat(FIRST_DEATH, FEAT_LESS);
    push_object(
        &mut world.data,
        &mut world.state,
        &mut world.player,
        &mut world.rng,
        &mut world.messages,
        &mut world.events,
        FIRST_DEATH,
    );

    let arena = world.state.chunk(world.cave).unwrap();
    assert_eq!(arena.feat_count[FEAT_LESS as usize], 1);
    assert_eq!(arena.object(item).unwrap().number, 1);
    assert_eq!(arena.object(item).unwrap().grid, Loc { x: 4, y: 3 });
    assert!(square_object(arena, FIRST_DEATH).is_none());
}

#[test]
fn a_quest_stair_moves_or_deletes_its_mimic_before_restoring_terrain() {
    let nearest = Loc { x: 5, y: 5 };
    for (destination, can_see, traps) in [
        (Some(nearest), true, false),
        (Some(nearest), false, false),
        (None, false, false),
        (Some(Loc { x: 4, y: 5 }), true, true),
    ] {
        let mut world = QuestWorld::new();
        world.data.quests = vec![quest(12, FIRST_RACE, 1)];
        player_quests_reset(&world.data, &mut world.player);
        if destination.is_none() {
            for y in 1..10 {
                for x in 1..10 {
                    let grid = Loc { x, y };
                    if grid != FIRST_DEATH && grid != world.player.grid {
                        world.set_feat(grid, FEAT_PERM);
                    }
                }
            }
        }
        if destination.is_some() && !can_see {
            for x in 1..10 {
                world.set_feat(Loc { x, y: 2 }, FEAT_PERM);
            }
        }
        // Keep the mimic's known twin to exercise paired relocation and orphaning.
        let disguise = world.floor_item(FIRST_DEATH, 1, true);
        let mut monster = Monster {
            midx: 1,
            race: Some(MIMIC_RACE),
            mimicked_obj: Some(disguise),
            grid: FIRST_DEATH,
            ..Monster::default()
        };
        flag_on(&mut monster.mflag, MFLAG_SIZE, MFLAG_CAMOUFLAGE);
        let chunk = world.state.chunk_mut(world.cave).unwrap();
        chunk.monsters[1] = Some(monster);
        chunk.mon_max = 2;
        chunk.mon_cnt = 1;
        square_set_mon(chunk, FIRST_DEATH, 1);
        let index = MIMIC_RACE.0 as usize;
        flag_on(
            &mut world.data.monsters.records[index].flags,
            RF_SIZE,
            RF_UNAWARE,
        );
        world.data.monsters.records[index].cur_num = 1;
        world.target.midx = 1;
        if traps {
            world.state.character_dungeon = true;
            world.set_delayed_trap(FIRST_DEATH);
            world.set_delayed_trap(nearest);
        }

        assert!(world.check(FIRST_RACE, FIRST_DEATH));
        let chunk = world.state.chunk(world.cave).unwrap();
        assert_eq!(square(chunk, FIRST_DEATH).unwrap().feat, FEAT_MORE as u8);
        assert!(square_object(chunk, FIRST_DEATH).is_none());
        assert_eq!(square(chunk, FIRST_DEATH).unwrap().mon, 0);
        let old = chunk.object(disguise).unwrap();
        assert_eq!(old.grid, Loc::default());
        assert_eq!(old.mimicking_m_idx, 0);

        if traps {
            assert!(square(chunk, FIRST_DEATH).unwrap().trap.is_none());
            assert!(square(chunk, nearest).unwrap().trap.is_some());
        }
        let mimic = cave_monster(chunk, 1).unwrap();
        if let Some(destination) = destination {
            assert_eq!(mimic.grid, destination);
            assert_eq!(square(chunk, mimic.grid).unwrap().mon, 1);
            let new_disguise = square_object(chunk, mimic.grid).unwrap();
            assert_eq!(mimic.mimicked_obj, Some(new_disguise));
            let new = chunk.object(new_disguise).unwrap();
            assert_eq!(new.known, Some(new_disguise));
            assert_eq!(new.mimicking_m_idx, 1);
            assert_eq!(monster_is_camouflaged(Some(mimic)), !can_see);
            assert_eq!(
                flag_has(&world.state.lore.records[index].flags, RF_SIZE, RF_UNAWARE),
                can_see
            );
            assert_eq!(world.target.midx, 1);
            assert_eq!(chunk.mon_cnt, 1);
        } else {
            assert!(mimic.race.is_none());
            assert_eq!(world.target, Target::default());
            assert_eq!(chunk.mon_cnt, 0);
            assert_eq!(world.data.monsters.records[index].cur_num, 0);
            assert_eq!(chunk.objects.iter().flatten().count(), 1);
        }
    }
}
