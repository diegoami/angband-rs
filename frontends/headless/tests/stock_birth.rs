use std::ffi::CString;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use angband::base::util::Log;
use angband::game::paths::Paths;
use angband_headless::stock_birth::{write_stock_birth_dump, StockBirth};

const MATRIX: &str = include_str!("fixtures/stock-birth-dumps.tsv");
const SEEDS: [u32; 5] = [1, 17, 101, 2026, 65535];

struct TestLog;
impl Log for TestLog {}

fn paths() -> Paths {
    let frontend = Path::new(env!("CARGO_MANIFEST_DIR"));
    Paths {
        gamedata: CString::new(
            frontend
                .join("../../engine/angband/lib/gamedata")
                .as_os_str()
                .as_encoded_bytes(),
        )
        .unwrap(),
        user: CString::new(
            frontend
                .join("tests/fixtures")
                .as_os_str()
                .as_encoded_bytes(),
        )
        .unwrap(),
        ..Paths::default()
    }
}

fn digest(bytes: &[u8]) -> String {
    let mut command = Command::new("sha256sum")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("start sha256sum");
    command.stdin.take().unwrap().write_all(bytes).unwrap();
    let output = command.wait_with_output().unwrap();
    assert!(output.status.success());
    std::str::from_utf8(&output.stdout)
        .unwrap()
        .split_whitespace()
        .next()
        .unwrap()
        .to_owned()
}

#[test]
fn stock_birth_prepares_the_same_town_and_memory_as_pinned_c() {
    use std::fmt::Write as _;

    use angband::cave::cave_monster_count;
    use angband::gen::generate::prepare_next_level;
    use angband::gen::ChunkList;
    use angband::types::state::Ui;
    use angband::types::target::Target;
    use angband_headless::stock_birth::create_stock_character;

    #[derive(Default)]
    struct PreparationUi(u32);
    impl Ui for PreparationUi {
        fn check_break(&mut self, user_event: bool, messaging: i32) -> bool {
            assert!(!user_event);
            assert_eq!(messaging, 0);
            self.0 += 1;
            false
        }
    }

    let paths = paths();
    let rows = include_str!("fixtures/prepared-town.tsv").lines().skip(1);
    assert_eq!(rows.clone().count(), 5);
    for row in rows {
        let fields: Vec<_> = row.split('\t').collect();
        let [seed, race, class, map, state, connectors, next_rng] = fields.as_slice() else {
            panic!("invalid prepared town oracle row {row}");
        };
        let profile = StockBirth {
            seed: seed.parse().unwrap(),
            race: race.parse().unwrap(),
            class: class.parse().unwrap(),
            name: Some(c"M6Fixture"),
        };
        let mut character = create_stock_character(&paths, profile, &mut TestLog).unwrap();
        character.player.upkeep.autosave = false;
        let mut ui = PreparationUi::default();
        prepare_next_level(
            &paths,
            &mut character.data,
            &mut character.state,
            &mut character.player,
            &mut ChunkList::default(),
            &mut Target::default(),
            &mut character.rng,
            &mut character.messages,
            &mut character.commands,
            &mut character.events,
            &mut ui,
            &mut TestLog,
            false,
        )
        .unwrap();
        assert_eq!(ui.0, 1);

        let world = &character.state;
        let player = &character.player;
        let live = world.chunk(world.cave.unwrap()).unwrap();
        let remembered = world.chunk(player.cave.unwrap()).unwrap();
        let state_fields = format!(
            "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            world.turn,
            player.grid.x,
            player.grid.y,
            live.width,
            live.height,
            live.depth,
            live.obj_max,
            remembered.obj_max,
            live.name.as_deref().unwrap_or("-"),
            remembered.depth,
            cave_monster_count(live),
            u8::from(world.character_dungeon),
            player.noise_grid.x,
            player.noise_grid.y,
            player.upkeep.notice,
            player.upkeep.update,
        );
        let state_fields = format!("{state_fields},{}", player.upkeep.redraw);
        assert_eq!(state_fields, *state, "state for {seed}/{race}/{class}");

        let mut connector_fields = String::new();
        let mut connector = live.join;
        while let Some(id) = connector {
            let join = world.connectors[id.0 as usize].as_ref().unwrap();
            write!(
                connector_fields,
                "{},{},{},",
                join.grid.x, join.grid.y, join.feat
            )
            .unwrap();
            for byte in join.info {
                write!(connector_fields, "{byte:02x}").unwrap();
            }
            connector = join.next;
            if connector.is_some() {
                connector_fields.push(';');
            }
        }
        assert_eq!(
            connector_fields, *connectors,
            "connectors for {seed}/{race}/{class}"
        );

        let mut tiles = String::new();
        for (known, chunk) in [live, remembered].into_iter().enumerate() {
            for (y, row) in chunk.squares.iter().enumerate() {
                for (x, tile) in row.iter().enumerate() {
                    write!(
                        tiles,
                        "tile\t{known}\t{x}\t{y}\t{}\t{}\t{}\t",
                        tile.feat, tile.mon, tile.light
                    )
                    .unwrap();
                    for byte in tile.info {
                        write!(tiles, "{byte:02x}").unwrap();
                    }
                    tiles.push('\n');
                }
            }
        }
        assert_eq!(
            digest(tiles.as_bytes()),
            *map,
            "maps for {seed}/{race}/{class}"
        );
        assert_eq!(
            character.rng.randint0(100_000),
            next_rng.parse::<i32>().unwrap(),
            "RNG for {seed}/{race}/{class}"
        );
    }
}

#[test]
fn every_stock_birth_dump_matches_the_pinned_c_bytes() {
    let paths = paths();
    let mut cases = MATRIX.lines();
    assert_eq!(cases.next(), Some("seed\trace\tclass\trows\tsha256"));
    for seed in SEEDS {
        for race in 0..11 {
            for class in 0..9 {
                let case = cases.next().expect("missing stock birth profile");
                let fields: Vec<_> = case.split('\t').collect();
                let [c_seed, c_race, c_class, c_rows, c_digest] = fields.as_slice() else {
                    panic!("invalid stock birth profile {case}");
                };
                assert_eq!(
                    (seed, race, class),
                    (
                        c_seed.parse().unwrap(),
                        c_race.parse().unwrap(),
                        c_class.parse().unwrap()
                    )
                );
                let profile = StockBirth {
                    seed,
                    race,
                    class,
                    name: Some(c"M6Fixture"),
                };
                let mut out = Vec::new();
                write_stock_birth_dump(&mut out, &paths, profile, &mut TestLog).unwrap_or_else(
                    |error| panic!("stock birth {seed}/{race}/{class} failed: {error}"),
                );
                assert_eq!(
                    out.iter().filter(|&&byte| byte == b'\n').count(),
                    c_rows.parse::<usize>().unwrap(),
                    "rows for {case}"
                );
                assert_eq!(digest(&out), *c_digest, "bytes for {case}");
            }
        }
    }
    assert_eq!(cases.next(), None);
}

#[test]
fn the_headless_command_writes_the_stock_dump_to_stdout() {
    let paths = paths();
    let output = Command::new(env!("CARGO_BIN_EXE_angband-headless"))
        .args([
            "dump-player-at-birth",
            paths.gamedata.to_str().unwrap(),
            paths.user.to_str().unwrap(),
            "17",
            "0",
            "0",
            "M6Fixture",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let case = MATRIX
        .lines()
        .find(|line| line.starts_with("17\t0\t0\t"))
        .unwrap();
    assert_eq!(digest(&output.stdout), case.rsplit('\t').next().unwrap());
}

#[test]
fn replay_setup_matches_c_on_fresh_characters() {
    use angband::list::tvals::TV_LIGHT;
    use angband::obj::util::lookup_sval;
    use angband::player::calcs::PlayerDisplay;
    use angband::types::misc::ObjectKindId;
    use angband_headless::player_dump::write_player_dump;
    use angband_headless::stock_birth::create_stock_character;

    let paths = paths();
    let mut cases = include_str!("fixtures/stock-setup.tsv").lines();
    assert_eq!(cases.next(), Some("seed\trace\tclass\trows\tsha256"));
    let cases: Vec<_> = cases.collect();
    assert_eq!(cases.len(), 5);
    for case in cases {
        let fields: Vec<_> = case.split('\t').collect();
        let [seed, race, class, rows, expected] = fields.as_slice() else {
            panic!("invalid stock setup profile {case}");
        };
        let mut character = create_stock_character(
            &paths,
            StockBirth {
                seed: seed.parse().unwrap(),
                race: race.parse().unwrap(),
                class: class.parse().unwrap(),
                name: Some(c"M6Fixture"),
            },
            &mut TestLog,
        )
        .unwrap();
        let display = PlayerDisplay {
            character_generated: true,
            map_is_visible: &|| true,
        };
        character.set_replay_level(5, &display).unwrap();
        let kinds = &character.data.object_kinds.records;
        let sval = lookup_sval(kinds, TV_LIGHT, Some(c"Lantern"));
        let kind = kinds
            .iter()
            .find(|kind| kind.tval == TV_LIGHT && kind.sval == sval)
            .expect("the stock lantern");
        character
            .give_replay_object(ObjectKindId(kind.kidx), None, &display)
            .unwrap();

        let mut out = Vec::new();
        write_player_dump(
            &mut out,
            &character.data,
            &character.state,
            &character.player,
        )
        .unwrap();
        assert_eq!(
            out.iter().filter(|&&byte| byte == b'\n').count(),
            rows.parse::<usize>().unwrap(),
            "rows for {case}"
        );
        assert_eq!(digest(&out), *expected, "bytes for {case}");
    }
}

#[test]
fn level_entry_matches_pinned_c_housekeeping() {
    use std::cell::RefCell;

    use angband::cave::cave_monster;
    use angband::game::event::event_add_handler_set;
    use angband::game::message::message_str;
    use angband::game::world::on_new_level;
    use angband::gen::generate::prepare_next_level;
    use angband::gen::ChunkList;
    use angband::list::options::{OPT_BIRTH_FEELINGS, OPT_USE_SOUND};
    use angband::player::calcs::{health_track, PlayerDisplay};
    use angband::rules::target::{target_is_set, target_set_location};
    use angband::types::event::{
        GameEventType, EVENT_END, EVENT_EQUIPMENT, EVENT_HP, EVENT_INPUT_FLUSH, EVENT_INVENTORY,
        EVENT_MAP, EVENT_MESSAGE, EVENT_MESSAGE_FLUSH, EVENT_MONSTERHEALTH,
        EVENT_NEW_LEVEL_DISPLAY, EVENT_PLAYERMOVED, EVENT_REFRESH, EVENT_SOUND,
    };
    use angband::types::misc::MonsterId;
    use angband::types::state::Ui;
    use angband::types::target::Target;
    use angband_headless::player_dump::write_player_dump;
    use angband_headless::stock_birth::create_stock_character;

    thread_local! {
        static EVENTS: RefCell<Vec<GameEventType>> = const { RefCell::new(Vec::new()) };
    }

    struct EntryUi;
    impl Ui for EntryUi {}

    let observed = [
        EVENT_SOUND,
        EVENT_PLAYERMOVED,
        EVENT_MAP,
        EVENT_INPUT_FLUSH,
        EVENT_MESSAGE_FLUSH,
        EVENT_NEW_LEVEL_DISPLAY,
        EVENT_HP,
        EVENT_MONSTERHEALTH,
        EVENT_INVENTORY,
        EVENT_EQUIPMENT,
        EVENT_END,
        EVENT_REFRESH,
        EVENT_MESSAGE,
    ];
    let display = PlayerDisplay {
        character_generated: true,
        map_is_visible: &|| true,
    };
    let paths = paths();
    let rows = include_str!("fixtures/level-entry.tsv").lines().skip(1);
    assert_eq!(rows.clone().count(), 25);
    for row in rows {
        let fields: Vec<_> = row.split('\t').collect();
        let [seed, race, class, mode, state, events, message, expected] = fields.as_slice() else {
            panic!("invalid level entry oracle row {row}");
        };
        let profile = StockBirth {
            seed: seed.parse().unwrap(),
            race: race.parse().unwrap(),
            class: class.parse().unwrap(),
            name: Some(c"M6Fixture"),
        };
        let mode = mode.parse::<u8>().unwrap();
        let mut character = create_stock_character(&paths, profile, &mut TestLog).unwrap();
        character.player.upkeep.autosave = false;
        let mut target = Target::default();
        prepare_next_level(
            &paths,
            &mut character.data,
            &mut character.state,
            &mut character.player,
            &mut ChunkList::default(),
            &mut target,
            &mut character.rng,
            &mut character.messages,
            &mut character.commands,
            &mut character.events,
            &mut EntryUi,
            &mut TestLog,
            false,
        )
        .unwrap();

        let player = &mut character.player;
        let world = &mut character.state;
        let cave_id = world.cave.unwrap();
        if mode != 0 {
            let cave = world.chunk(cave_id).unwrap();
            player.opts.opt[OPT_USE_SOUND as usize] = true;
            player.energy = if mode == 2 { 200 } else { 20 };
            target_set_location(cave, &mut target, 1, 1);
            health_track(
                &mut player.upkeep,
                cave_monster(cave, 1).map(|monster| MonsterId(monster.midx.try_into().unwrap())),
            );
            player.upkeep.running = 3;
            player.max_lev = 0;
            player.upkeep.arena_level = mode == 3;
            if mode == 4 {
                player.depth = 5;
                player.max_depth = 1;
                player.recall_depth = 2;
                player.opts.opt[OPT_BIRTH_FEELINGS as usize] = true;
                let cave = world.chunk_mut(cave_id).unwrap();
                cave.feeling = 52;
                cave.feeling_squares = character.data.constants.feeling_need;
            }
        }
        event_add_handler_set(
            &mut character.events,
            &observed,
            observed.len(),
            |event, _, _| EVENTS.with_borrow_mut(|events| events.push(event)),
            None,
        );
        on_new_level(
            &mut character.data,
            world,
            player,
            &mut target,
            &mut character.rng,
            &mut character.messages,
            &mut character.commands,
            &mut character.events,
            &display,
            &mut |_, _, _, _, _| panic!("stock entry should not ask to drop gear"),
        );

        let label = format!("{seed}/{race}/{class}/{mode}");
        let actual = format!(
            "{},{},{},{},{},{},{},{},{},{},{},{}",
            player.energy,
            player.max_lev,
            player.max_depth,
            player.recall_depth,
            u8::from(target_is_set(&target)),
            player.upkeep.health_who.map_or(0, |id| id.0),
            u8::from(player.upkeep.only_partial),
            player.upkeep.running,
            player.upkeep.notice,
            player.upkeep.update,
            player.upkeep.redraw,
            character.rng.randint0(100_000),
        );
        assert_eq!(actual, *state, "state for {label}");
        let event_trace = EVENTS
            .take()
            .iter()
            .map(|event| (*event as i32).to_string())
            .collect::<Vec<_>>()
            .join(",");
        assert_eq!(event_trace, *events, "events for {label}");
        if *message != "-" {
            assert_eq!(
                message_str(&character.messages, 0).to_str().unwrap(),
                *message,
                "message for {label}"
            );
        }
        let mut dump = Vec::new();
        write_player_dump(&mut dump, &character.data, world, player).unwrap();
        assert_eq!(digest(&dump), *expected, "dump for {label}");
    }
}

#[test]
fn every_stock_terminal_dump_matches_the_pinned_c_bytes() {
    use angband_headless::player_dump::write_player_dump;
    use angband_headless::stock_terminal::{
        apply_stock_terminal_setup, start_stock_terminal_replay,
    };

    let paths = paths();
    let mut cases = include_str!("fixtures/stock-player-dumps.tsv").lines();
    assert_eq!(cases.next(), Some("seed\trace\tclass\tlevel\trows\tsha256"));
    let mut matches = 0;
    for seed in SEEDS {
        for race in 0..11 {
            for class in 0..9 {
                let profile = StockBirth {
                    seed,
                    race,
                    class,
                    name: Some(c"M6Fixture"),
                };
                let mut character = start_stock_terminal_replay(&paths, profile, &mut TestLog)
                    .unwrap_or_else(|error| panic!("stock town {seed}/{race}/{class}: {error}"));
                for level in [1, 5] {
                    let case = cases.next().expect("missing stock terminal profile");
                    let fields: Vec<_> = case.split('\t').collect();
                    let [c_seed, c_race, c_class, c_level, c_rows, c_digest] = fields.as_slice()
                    else {
                        panic!("invalid stock terminal profile {case}");
                    };
                    assert_eq!(
                        (seed, race, class, level),
                        (
                            c_seed.parse().unwrap(),
                            c_race.parse().unwrap(),
                            c_class.parse().unwrap(),
                            c_level.parse().unwrap()
                        )
                    );
                    if level == 5 {
                        apply_stock_terminal_setup(&mut character).unwrap_or_else(|error| {
                            panic!("stock setup {seed}/{race}/{class}: {error:?}")
                        });
                    }
                    let mut out = Vec::new();
                    write_player_dump(
                        &mut out,
                        &character.data,
                        &character.state,
                        &character.player,
                    )
                    .unwrap();
                    assert_eq!(
                        out.iter().filter(|&&byte| byte == b'\n').count(),
                        c_rows.parse::<usize>().unwrap(),
                        "rows for {case}"
                    );
                    assert_eq!(digest(&out), *c_digest, "bytes for {case}");
                    matches += 1;
                }
            }
        }
    }
    assert_eq!(matches, 990);
    assert_eq!(cases.next(), None);
}

#[test]
fn the_headless_command_writes_both_stock_terminal_boundaries() {
    let paths = paths();
    let manifest = include_str!("fixtures/stock-player-dumps.tsv");
    for level in ["1", "5"] {
        let output = Command::new(env!("CARGO_BIN_EXE_angband-headless"))
            .args([
                "dump-player-at-terminal",
                paths.gamedata.to_str().unwrap(),
                paths.user.to_str().unwrap(),
                "17",
                "0",
                "0",
                level,
                "M6Fixture",
            ])
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let case = manifest
            .lines()
            .find(|row| row.starts_with(&format!("17\t0\t0\t{level}\t")))
            .unwrap();
        assert_eq!(digest(&output.stdout), case.rsplit('\t').next().unwrap());
    }
}
