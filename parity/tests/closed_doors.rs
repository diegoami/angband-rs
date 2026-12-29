use std::ffi::CString;
use std::fmt::Write as _;
use std::path::Path;

use angband::base::bitflag::flag_on;
use angband::base::rand::{rand_state_init, Rng};
use angband::base::types::loc;
use angband::cave::cave_new;
use angband::cave::square::square_set_feat;
use angband::cave::trap::square_door_power;
use angband::data::gamedata::{GameData, GameSeeds, GameState};
use angband::game::event::EventBus;
use angband::game::message::{messages_init, Messages};
use angband::game::paths::Paths;
use angband::gen::util::place_closed_door;
use angband::list::square_flags::SQUARE_SEEN;
use angband::player::types::Player;
use angband::types::misc::SQUARE_SIZE;
use angband_parity::isolation::TempHome;

#[test]
fn closed_door_placement_matches_pinned_c() {
    let user = TempHome::new("closed-doors").unwrap();
    let paths = Paths {
        gamedata: CString::new(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../engine/angband/lib/gamedata")
                .as_os_str()
                .as_encoded_bytes(),
        )
        .unwrap(),
        user: CString::new(user.path().as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let (mut data, _) = GameData::load(&paths, GameSeeds::default()).unwrap();
    let grid = loc(1, 1);
    let rows = include_str!("fixtures/closed-doors.tsv").lines().skip(1);
    assert_eq!(rows.clone().count(), 256);
    let mut lock_powers = [false; 8];
    for row in rows {
        let fields: Vec<_> = row.split('\t').collect();
        let [seed, input, active, feature, lock, redraw, next_rng, known, info, trap] =
            fields.as_slice()
        else {
            panic!("invalid oracle row {row}");
        };
        let mut player = Player {
            depth: 30,
            ..Player::default()
        };
        let mut state = GameState::default();
        let live = cave_new(&data, &mut state, 3, 3).unwrap();
        state.chunk_mut(live).unwrap().depth = 30;
        let mut rng = Rng::default();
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
            live,
            grid,
            input.parse().unwrap(),
        );
        if *active != "0" {
            state.cave = Some(live);
            player.cave = Some(cave_new(&data, &mut state, 3, 3).unwrap());
            state.character_dungeon = true;
        }
        if *active == "2" {
            let square = &mut state.chunk_mut(live).unwrap().squares[1][1];
            flag_on(&mut square.info, SQUARE_SIZE, SQUARE_SEEN);
        }
        rand_state_init(&mut rng, seed.parse().unwrap());
        rng.rand_quick = false;
        place_closed_door(
            &mut data,
            &mut player,
            &mut rng,
            &mut messages,
            &mut events,
            &mut state,
            live,
            grid,
        );

        let cave = state.chunk(live).unwrap();
        let square = &cave.squares[1][1];
        assert_eq!(square.feat, feature.parse::<u8>().unwrap(), "{row}");
        let power = square_door_power(&data, cave, grid);
        assert_eq!(power, lock.parse::<i32>().unwrap(), "{row}");
        lock_powers[power as usize] = true;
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
        let remembered_feature = player
            .cave
            .and_then(|id| state.chunk(id))
            .map_or(0, |memory| memory.squares[1][1].feat);
        assert_eq!(remembered_feature, known.parse::<u8>().unwrap(), "{row}");
        let mut info_bytes = String::new();
        for byte in square.info {
            write!(info_bytes, "{byte:02x}").unwrap();
        }
        assert_eq!(info_bytes, *info, "{row}");
        let trap_bytes = square.trap.as_deref().map_or_else(
            || "-".to_owned(),
            |placed| {
                assert!(placed.next.is_none(), "{row}");
                let mut bytes = format!("{},{},", placed.t_idx, placed.power);
                for byte in placed.flags {
                    write!(bytes, "{byte:02x}").unwrap();
                }
                bytes
            },
        );
        assert_eq!(trap_bytes, *trap, "{row}");
    }
    assert!(lock_powers.into_iter().all(|tested| tested));
}
