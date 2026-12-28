use std::ffi::CString;

use angband::base::rand::rand_state_init;
use angband::cave::cave_new;
use angband::data::gamedata::{GameData, GameSeeds};
use angband::list::mon_timed::MON_TMD_SLEEP;
use angband::list::terrain::{FEAT_FLOOR, FEAT_PERM};
use angband::mon::make::{get_mon_num_prep, pick_and_place_monster, wipe_mon_list};
use angband::player::types::Player;
use angband::types::misc::Loc;
use angband::types::state::{CommandQueue, EventBus, Log, Messages, Paths, Rng};
use angband::types::target::Target;
use angband_parity::json::JsonValue;
use angband_parity::reference::{build_engine_pin, VectorFile};

mod common;
use common::cave_capture::{number, object};
use common::{repository_root, TempDir};

struct QuietLog;
impl Log for QuietLog {}

fn int(input: &JsonValue, key: &str) -> i64 {
    match input.get(key).unwrap() {
        JsonValue::Number(number) => number.parse().unwrap(),
        other => panic!("expected numeric {key}, got {other:?}"),
    }
}

#[test]
fn seeded_monster_placement_matches_every_pinned_vector() {
    let root = repository_root();
    let user = TempDir::new("m6-monster-make");
    let paths = Paths {
        gamedata: CString::new(
            root.join("engine/angband/lib/gamedata")
                .as_os_str()
                .as_encoded_bytes(),
        )
        .unwrap(),
        user: CString::new(user.path().as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let vector =
        VectorFile::load(&root.join("parity/reference/character/vec-monmake.json.xz")).unwrap();
    assert_eq!(vector.name, "vec-monmake");
    assert_eq!(vector.case_count, 40);
    assert_eq!(
        build_engine_pin(&vector.value).unwrap(),
        angband::ENGINE_PIN
    );
    let (mut data, mut state) = GameData::load(&paths, GameSeeds::default()).unwrap();
    let mut log = QuietLog;

    for case in vector.value.get("cases").unwrap().as_array().unwrap() {
        let seed = int(case, "seed") as u32;
        let depth = int(case, "depth") as i32;
        let sleep = case.get("sleep_requested") == Some(&JsonValue::Bool(true));
        let cave = cave_new(&data, &mut state, 11, 11).unwrap();
        let memory = cave_new(&data, &mut state, 11, 11).unwrap();
        state.cave = Some(cave);
        for id in [cave, memory] {
            let arena = state.chunk_mut(id).unwrap();
            arena.depth = depth;
            for (y, row) in arena.squares.iter_mut().enumerate() {
                for (x, cell) in row.iter_mut().enumerate() {
                    let feat = if x == 0 || y == 0 || x == 10 || y == 10 {
                        FEAT_PERM
                    } else {
                        FEAT_FLOOR
                    };
                    cell.feat = feat as u8;
                    arena.feat_count[feat as usize] += 1;
                }
            }
        }
        let mut player = Player {
            cave: Some(memory),
            grid: Loc { x: 1, y: 1 },
            depth: depth as i16,
            ..Player::default()
        };
        let mut rng = Rng::default();
        rng.rand_value = seed;
        rand_state_init(&mut rng, seed);
        rng.rand_quick = false;
        get_mon_num_prep(&data, &mut state, None);
        let placed = pick_and_place_monster(
            &paths,
            &mut data,
            &mut player,
            &mut rng,
            &mut Messages::default(),
            &mut CommandQueue::default(),
            &mut EventBus::default(),
            &mut state,
            &mut log,
            cave,
            Loc { x: 5, y: 5 },
            depth,
            sleep,
            true,
            0,
            false,
        );
        let label = (seed, depth, sleep);
        assert_eq!(
            case.get("placed"),
            Some(&JsonValue::Bool(placed)),
            "{label:?}"
        );
        let arena = state.chunk(cave).unwrap();
        assert_eq!(
            int(case, "rating"),
            i64::from(arena.mon_rating),
            "{label:?}"
        );
        let members: Vec<_> = arena
            .monsters
            .iter()
            .filter_map(|entry| {
                let mon = entry.as_ref()?;
                let race = &data.monsters.records[mon.race?.0 as usize];
                let group = mon.group_info[0];
                Some(object(vec![
                    ("slot", number(i64::from(mon.midx))),
                    ("race_id", number(i64::from(race.ridx))),
                    ("race_depth", number(i64::from(race.level))),
                    (
                        "grid",
                        JsonValue::Array(vec![
                            number(i64::from(mon.grid.x)),
                            number(i64::from(mon.grid.y)),
                        ]),
                    ),
                    ("health", number(i64::from(mon.hp))),
                    ("max_hp", number(i64::from(mon.maxhp))),
                    (
                        "sleep",
                        number(i64::from(mon.m_timed[MON_TMD_SLEEP as usize])),
                    ),
                    ("speed", number(i64::from(mon.mspeed))),
                    ("energy", number(i64::from(mon.energy))),
                    ("group", number(i64::from(group.index))),
                    ("role", number(i64::from(group.role as i32))),
                ]))
            })
            .collect();
        assert_eq!(
            case.get("members").unwrap().as_array().unwrap(),
            &members,
            "{label:?}"
        );
        let expected = case.get("rng").unwrap();
        assert_eq!(
            expected.get("quick"),
            Some(&JsonValue::Bool(rng.rand_quick)),
            "{label:?}"
        );
        assert_eq!(
            int(expected, "value"),
            i64::from(rng.rand_value),
            "{label:?}"
        );
        assert_eq!(int(expected, "index"), i64::from(rng.state_i), "{label:?}");
        assert_eq!(
            expected.get("state").unwrap().as_array().unwrap(),
            &rng.state.map(|word| number(i64::from(word))),
            "{label:?}"
        );

        wipe_mon_list(
            &mut data,
            &mut Target::default(),
            &mut state,
            cave,
            Some(&mut player),
        );
        assert_eq!(state.chunk(cave).unwrap().mon_cnt, 0);
        assert!(data.monsters.records.iter().all(|race| race.cur_num == 0));
        state.chunks[cave.0] = None;
        state.chunks[memory.0] = None;
    }
}
