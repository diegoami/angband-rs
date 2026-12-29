use std::ffi::CString;
use std::fmt::Write;

use angband::base::rand::{rand_state_init, Rng};
use angband::base::util::Log;
use angband::cave::{cave_free, cave_monster, cave_monster_count, cave_monster_max};
use angband::data::gamedata::{GameData, GameSeeds};
use angband::game::cmd::core::CommandQueue;
use angband::game::event::EventBus;
use angband::game::message::{messages_init, Messages};
use angband::game::paths::Paths;
use angband::gen::cave::town_gen;
use angband::gen::chunk::{chunk_find_name, chunk_list_add, chunk_write};
use angband::gen::ChunkList;
use angband::list::mon_timed::MON_TMD_SLEEP;
use angband::mon::make::wipe_mon_list;
use angband::player::types::Player;
use angband::types::target::Target;
use angband_parity::transcript::sha256_hex;

mod common;

struct TestLog;
impl Log for TestLog {}

#[test]
fn stock_towns_match_c_before_and_after_a_saved_terrain_roundtrip() {
    let rows = include_str!("fixtures/town-generation.tsv").lines().skip(1);
    assert_eq!(rows.clone().count(), 20);
    for row in rows {
        let fields: Vec<_> = row.split('\t').collect();
        let [seed, daytime, route, width, height, x, y, update, redraw, residents, next_rng, tiles, resident_fields] =
            fields.as_slice()
        else {
            panic!("unexpected oracle row {row}");
        };
        let label = format!("seed {seed}, {daytime}, {route}");
        let user = common::TempDir::new("m6-town-generation");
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
        let (mut data, mut state) = GameData::load(&paths, GameSeeds::default()).unwrap();
        let profile = data
            .cave_profiles
            .iter()
            .find(|profile| profile.name.as_deref() == Some(c"town"))
            .expect("the loaded town profile")
            .str
            .clone();
        state.turn = match *daytime {
            "day" => 1,
            "night" => i32::from(data.constants.day_length) * 5 + 1,
            _ => panic!("unknown oracle time {daytime}"),
        };
        let restored = match *route {
            "fresh" => false,
            "saved" => true,
            _ => panic!("unknown oracle route {route}"),
        };
        let mut player = Player::default();
        let mut list = ChunkList::default();
        let mut rng = Rng::default();
        rand_state_init(&mut rng, seed.parse().unwrap());
        rng.rand_quick = false;
        let mut messages = Messages::default();
        messages_init(&mut messages);
        let mut commands = CommandQueue::default();
        let mut events = EventBus::default();
        let mut saved = None;
        let mut target = Target::default();

        for pass in 0..=usize::from(restored) {
            let town = town_gen(
                &paths,
                &mut data,
                &mut state,
                &mut player,
                &profile,
                &mut list,
                &mut rng,
                &mut messages,
                &mut commands,
                &mut events,
                &mut TestLog,
                0,
                0,
                None,
                false,
            )
            .unwrap()
            .expect("a generated town");
            if restored && pass == 0 {
                let snapshot = chunk_write(&data, &mut state, town).unwrap();
                state.chunk_mut(snapshot).unwrap().name = Some("Town".to_owned());
                chunk_list_add(&mut list, snapshot);
                saved = Some(snapshot);
                wipe_mon_list(&mut data, &mut target, &mut state, town, Some(&mut player));
                cave_free(&mut state, Some(&mut player), town);
                player.upkeep.update = 0;
                player.upkeep.redraw = 0;
                continue;
            }

            if let Some(snapshot) = saved {
                assert!(state.chunk(snapshot).is_none(), "{label}: old chunk freed");
                assert_eq!(
                    chunk_find_name(&list, &state, Some(c"Town")),
                    None,
                    "{label}"
                );
            }
            let chunk = state.chunk(town).unwrap();
            assert_eq!(chunk.width, width.parse::<i32>().unwrap(), "{label}");
            assert_eq!(chunk.height, height.parse::<i32>().unwrap(), "{label}");
            assert_eq!(player.grid.x, x.parse::<i32>().unwrap(), "{label}");
            assert_eq!(player.grid.y, y.parse::<i32>().unwrap(), "{label}");
            assert_eq!(
                player.upkeep.update,
                update.parse::<u32>().unwrap(),
                "{label}"
            );
            assert_eq!(
                player.upkeep.redraw,
                redraw.parse::<u32>().unwrap(),
                "{label}"
            );
            assert_eq!(
                cave_monster_count(chunk),
                residents.parse::<i32>().unwrap(),
                "{label}"
            );
            assert_eq!(
                rng.randint0(100_000),
                next_rng.parse::<i32>().unwrap(),
                "{label}"
            );

            let mut tile_records = String::new();
            for tile in chunk.squares.iter().flatten() {
                write!(tile_records, "tile\t{}\t{}\t", tile.feat, tile.mon).unwrap();
                for byte in tile.info {
                    write!(tile_records, "{byte:02x}").unwrap();
                }
                tile_records.push('\n');
            }
            assert_eq!(
                sha256_hex(tile_records.as_bytes()),
                *tiles,
                "{label}: tiles"
            );

            let monster_records = (1..cave_monster_max(chunk))
                .filter_map(|id| {
                    let mon = cave_monster(chunk, id)?;
                    let race = mon.race?;
                    Some(format!(
                        "{id},{},{},{},{},{},{},{}",
                        race.0,
                        mon.grid.x,
                        mon.grid.y,
                        mon.hp,
                        mon.maxhp,
                        mon.mspeed,
                        mon.m_timed[MON_TMD_SLEEP as usize]
                    ))
                })
                .collect::<Vec<_>>()
                .join(";");
            assert_eq!(monster_records, *resident_fields, "{label}: residents");
        }
    }
}
