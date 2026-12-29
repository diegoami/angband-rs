use std::ffi::CString;
use std::fmt::Write;

use angband::base::bitflag::flag_on;
use angband::base::rand::{rand_state_init, Rng};
use angband::base::types::loc;
use angband::cave::cave_new;
use angband::cave::square::square_set_feat;
use angband::cave::trap::{lookup_trap, place_trap, square_set_door_lock};
use angband::data::gamedata::{GameData, GameSeeds, GameState};
use angband::game::event::EventBus;
use angband::game::message::{messages_init, Messages};
use angband::game::paths::Paths;
use angband::list::options::OPT_BIRTH_LEVELS_PERSIST;
use angband::list::square_flags::SQUARE_SEEN;
use angband::player::quest::player_quests_reset;
use angband::player::types::{Player, TMD_MAX};
use angband::types::cave::SQUARE_SIZE;

mod common;

#[test]
fn stock_trap_placement_and_door_locks_match_pinned_c() {
    let user = common::TempDir::new("m6-trap-placement");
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
    let (mut data, _) = GameData::load(&paths, GameSeeds::default()).unwrap();
    let trapdoor = lookup_trap(&data, Some(c"trap door")).unwrap().tidx;
    let lock = lookup_trap(&data, Some(c"door lock")).unwrap().tidx;
    let glyph = lookup_trap(&data, Some(c"glyph of warding")).unwrap().tidx;
    let grid = loc(1, 1);
    let rows = include_str!("fixtures/trap-placement.tsv").lines().skip(1);
    assert_eq!(rows.clone().count(), 90);
    for row in rows {
        let fields: Vec<_> = row.split('\t').collect();
        let [seed, mode, feature, depth, level, persist, quest, arena, active, redraw, next_rng, flags, traps] =
            fields.as_slice()
        else {
            panic!("invalid oracle row {row}");
        };
        let mode = mode.parse::<i32>().unwrap();
        let level = level.parse::<i32>().unwrap();
        let mut player = Player {
            depth: depth.parse().unwrap(),
            timed: vec![0; TMD_MAX],
            ..Player::default()
        };
        player.upkeep.arena_level = *arena == "1";
        player.opts.opt[OPT_BIRTH_LEVELS_PERSIST as usize] = *persist == "1";
        player_quests_reset(&data, &mut player);
        if *quest == "1" {
            player.quests[0].level = player.depth as u8;
        }
        let mut state = GameState::default();
        let chunk = cave_new(&data, &mut state, 3, 3).unwrap();
        state.chunk_mut(chunk).unwrap().depth = i32::from(player.depth);
        let mut rng = Rng::default();
        rand_state_init(&mut rng, seed.parse().unwrap());
        rng.rand_quick = false;
        let mut events = EventBus::default();
        let mut messages = Messages::default();
        messages_init(&mut messages);
        square_set_feat(
            &mut data,
            &mut player,
            &mut rng,
            &mut messages,
            &mut events,
            &mut state,
            chunk,
            grid,
            feature.parse().unwrap(),
        );
        if *active != "0" {
            state.cave = Some(chunk);
            player.cave = Some(cave_new(&data, &mut state, 3, 3).unwrap());
            state.character_dungeon = true;
        }
        if *active == "2" {
            let tile = &mut state.chunk_mut(chunk).unwrap().squares[1][1];
            flag_on(&mut tile.info, SQUARE_SIZE, SQUARE_SEEN);
        }

        let requested = match mode {
            1 => trapdoor,
            2 => glyph,
            4 => lock,
            6 => i32::from(data.constants.trap_max),
            _ => 0,
        };
        let repetitions = match mode {
            3 => 0,
            4 | 5 => 2,
            _ => 1,
        };
        for _ in 0..repetitions {
            place_trap(
                &mut data,
                &mut player,
                &mut rng,
                &mut messages,
                &mut events,
                &mut state,
                chunk,
                grid,
                requested,
                if mode == 4 { 0 } else { level },
            );
        }
        if matches!(mode, 3 | 4) {
            square_set_door_lock(
                &mut data,
                &mut player,
                &mut rng,
                &mut messages,
                &mut events,
                &mut state,
                chunk,
                grid,
                level,
            );
        }
        assert_eq!(
            player.upkeep.redraw,
            redraw.parse::<u32>().unwrap(),
            "{row}"
        );
        assert_eq!(
            rng.randint0(100_000),
            next_rng.parse::<i32>().unwrap(),
            "{row}"
        );
        let tile = &state.chunk(chunk).unwrap().squares[1][1];
        let mut actual_flags = String::new();
        for byte in tile.info {
            write!(actual_flags, "{byte:02x}").unwrap();
        }
        assert_eq!(actual_flags, *flags, "{row}");
        let mut actual_traps = String::new();
        let mut trap = tile.trap.as_deref();
        while let Some(node) = trap {
            write!(
                actual_traps,
                "{},{},{},",
                node.t_idx, node.power, node.timeout
            )
            .unwrap();
            for byte in node.flags {
                write!(actual_traps, "{byte:02x}").unwrap();
            }
            trap = node.next.as_deref();
            if trap.is_some() {
                actual_traps.push(';');
            }
        }
        assert_eq!(
            actual_traps,
            if *traps == "-" { "" } else { *traps },
            "{row}"
        );
    }
}
