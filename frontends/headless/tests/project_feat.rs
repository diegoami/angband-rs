use std::ffi::CString;
use std::fmt::Write;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use angband::base::bitflag::flag_on;
use angband::base::rand::rand_state_init;
use angband::base::util::Log;
use angband::cave::square::{square_set_obj, square_set_trap};
use angband::cave::trap::{lookup_trap, place_trap, square_set_door_lock};
use angband::cave::{cave_new, list_object};
use angband::game::message::{
    message_count, message_str, message_type, messages_init, messages_num,
};
use angband::game::paths::Paths;
use angband::list::player_timed::TMD_BLIND;
use angband::list::square_flags::{SQUARE_GLOW, SQUARE_SEEN, SQUARE_VIEW};
use angband::list::terrain::{FEAT_FLOOR, FEAT_PERM};
use angband::list::trap_flags::TRF_VISIBLE;
use angband::list::tvals::TV_FOOD;
use angband::obj::make::object_prep;
use angband::obj::source::source_player;
use angband::obj::types::Object;
use angband::obj::util::{lookup_kind, lookup_sval};
use angband::player::calcs::PlayerDisplay;
use angband::player::timed::{LivePlayerTimedHooks, PlayerTimedContext};
use angband::player::types::ChunkId;
use angband::rules::effects::EffectRuntime;
use angband::rules::project::feat::project_f;
use angband::rules::project::proj_name_to_idx;
use angband::types::cave::SQUARE_SIZE;
use angband::types::misc::{Aspect, Loc, TRF_SIZE};
use angband::types::state::Ui;
use angband::types::target::Target;
use angband_headless::stock_birth::{create_stock_character, StockBirth, StockCharacter};

const SIDE: usize = 40;

struct TestLog;
impl Log for TestLog {}

struct TestUi;
impl Ui for TestUi {}

/// The inputs of one captured row.
struct Case<'a> {
    name: &'a str,
    feat: u8,
    trap: i32,
    object: i32,
    dam: i32,
    seed: u32,
    depth: i32,
    flags: i32,
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn set_up(case: &Case, character: &mut StockCharacter, grid: Loc) -> ChunkId {
    let cave = cave_new(&character.data, &mut character.state, 40, 40).unwrap();
    let known = cave_new(&character.data, &mut character.state, 40, 40).unwrap();
    character.state.cave = Some(cave);
    character.player.cave = Some(known);
    let chunk = character.state.chunk_mut(cave).unwrap();
    for (y, row) in chunk.squares.iter_mut().enumerate() {
        for (x, square) in row.iter_mut().enumerate() {
            let edge = y == 0 || x == 0 || y == SIDE - 1 || x == SIDE - 1;
            square.feat = if edge { FEAT_PERM } else { FEAT_FLOOR } as u8;
        }
    }
    chunk.depth = case.depth;
    chunk.squares[20][20].mon = -1;
    chunk.squares[grid.y as usize][grid.x as usize].feat = case.feat;
    character.player.depth = case.depth as i16;
    character.player.grid = Loc { x: 20, y: 20 };

    // 1 web, 2 hidden trap door, 3 visible trap door, 4 door lock
    if case.trap == 4 {
        square_set_door_lock(
            &mut character.data,
            &mut character.player,
            &mut character.rng,
            &mut character.messages,
            &mut character.events,
            &mut character.state,
            cave,
            grid,
            5,
        );
    } else if case.trap != 0 {
        let name = if case.trap == 1 { c"web" } else { c"trap door" };
        let kind = lookup_trap(&character.data, Some(name)).unwrap().tidx;
        place_trap(
            &mut character.data,
            &mut character.player,
            &mut character.rng,
            &mut character.messages,
            &mut character.events,
            &mut character.state,
            cave,
            grid,
            kind,
            0,
        );
        if case.trap == 3 {
            let chunk = character.state.chunk_mut(cave).unwrap();
            let square = &mut chunk.squares[grid.y as usize][grid.x as usize];
            let mut trap = square.trap.take().unwrap();
            flag_on(&mut trap.flags, TRF_SIZE, TRF_VISIBLE);
            square_set_trap(chunk, grid, Some(trap));
        }
    }
    if case.object != 0 {
        let data = &character.data;
        let sval = lookup_sval(&data.object_kinds.records, TV_FOOD, Some(c"Ration of Food"));
        let kind = lookup_kind(
            &data.object_kinds.records,
            &mut character.messages,
            &mut character.events,
            TV_FOOD,
            sval,
        )
        .unwrap();
        let mut object = Object::default();
        object_prep(
            data,
            &mut character.rng,
            &mut object,
            kind,
            0,
            Aspect::MINIMISE,
        );
        object.grid = grid;
        let id = list_object(
            &mut character.state,
            &character.player,
            cave,
            &mut Some(object),
        )
        .unwrap();
        square_set_obj(character.state.chunk_mut(cave).unwrap(), grid, Some(id));
    }
    let chunk = character.state.chunk_mut(cave).unwrap();
    let info = &mut chunk.squares[grid.y as usize][grid.x as usize].info;
    for (bit, flag) in [(1, SQUARE_VIEW), (2, SQUARE_SEEN), (8, SQUARE_GLOW)] {
        if case.flags & bit != 0 {
            flag_on(info, SQUARE_SIZE, flag);
        }
    }
    if case.flags & 4 != 0 {
        character.player.timed[TMD_BLIND as usize] = 5;
    }
    cave
}

fn run(case: &Case, paths: &Paths, character: &mut StockCharacter) -> String {
    let grid = Loc { x: 22, y: 20 };
    let cave = set_up(case, character, grid);

    character.player.upkeep.update = 0;
    character.player.upkeep.redraw = 0;
    messages_init(&mut character.messages);
    character.rng.state_i = 0;
    rand_state_init(&mut character.rng, case.seed);
    character.rng.rand_quick = false;

    let typ = proj_name_to_idx(Some(&CString::new(case.name).unwrap()));
    let map_is_visible = || true;
    let panel_contains = |_| true;
    let mut relocate = |_: &mut _, _: &mut _, _: &mut _, _: &mut _, _: &mut _, _, _, _| {
        panic!("a floor projection relocated a monster")
    };
    let mut hooks = LivePlayerTimedHooks::for_timed_table(PlayerDisplay {
        character_generated: true,
        map_is_visible: &map_is_visible,
    });
    let centre = character.player.grid;
    let obvious = project_f(
        &mut EffectRuntime {
            paths,
            context: &mut PlayerTimedContext {
                data: &mut character.data,
                state: &mut character.state,
                player: &mut character.player,
                rng: &mut character.rng,
                commands: &mut character.commands,
                events: &mut character.events,
            },
            messages: &mut character.messages,
            target: &mut Target::default(),
            ui: &mut TestUi,
            log: &mut TestLog,
            timed_hooks: &mut hooks,
            panel_contains: &panel_contains,
            relocate: &mut relocate,
        },
        &source_player(),
        centre,
        0,
        grid,
        case.dam,
        typ,
    );

    let chunk = character.state.chunk(cave).unwrap();
    let known = character
        .state
        .chunk(character.player.cave.unwrap())
        .unwrap();
    let square = &chunk.squares[grid.y as usize][grid.x as usize];
    let mut row = format!(
        "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t",
        case.name,
        case.feat,
        case.trap,
        case.object,
        case.dam,
        case.seed,
        case.depth,
        case.flags,
        u8::from(obvious),
        square.feat,
        hex(&square.info),
        known.squares[grid.y as usize][grid.x as usize].feat,
    );
    let mut trap = square.trap.as_deref();
    while let Some(current) = trap {
        write!(
            row,
            "{}:{}:{},",
            current.t_idx,
            current.timeout,
            hex(&current.flags)
        )
        .unwrap();
        trap = current.next.as_deref();
    }
    row.push('\t');
    for y in grid.y - 2..=grid.y + 2 {
        for x in grid.x - 2..=grid.x + 2 {
            let mut next = chunk.squares[y as usize][x as usize].obj;
            while let Some(id) = next {
                let object = chunk.object(id).unwrap();
                next = object.next;
                write!(
                    row,
                    "{x}:{y}:{}:{}:{},",
                    object.tval, object.number, object.pval
                )
                .unwrap();
            }
        }
    }
    let count = messages_num(&character.messages);
    write!(
        row,
        "\t{}\t{}\t{}\t{count}",
        character.player.upkeep.update,
        character.player.upkeep.redraw,
        character.rng.randint0(100_000),
    )
    .unwrap();
    for age in 0..count {
        write!(
            row,
            "\t{}:{}:{}",
            message_type(&character.messages, age),
            message_count(&character.messages, age),
            message_str(&character.messages, age)
                .to_str()
                .unwrap_or("?")
        )
        .unwrap();
    }
    row
}

#[test]
fn floor_projections_match_the_pinned_c() {
    let user = std::env::temp_dir().join(format!(
        "angband-project-feat-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&user).unwrap();
    let paths = Paths {
        gamedata: CString::new(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../engine/angband/lib/gamedata")
                .as_os_str()
                .as_encoded_bytes(),
        )
        .unwrap(),
        user: CString::new(user.as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let rows = include_str!("../../../parity/tests/fixtures/project-feat.tsv");
    assert!(rows.lines().count() > 100);
    for expected in rows.lines() {
        let fields: Vec<&str> = expected.split('\t').collect();
        let number = |i: usize| fields[i].parse::<i32>().unwrap();
        let case = Case {
            name: fields[0],
            feat: number(1) as u8,
            trap: number(2),
            object: number(3),
            dam: number(4),
            seed: number(5) as u32,
            depth: number(6),
            flags: number(7),
        };
        let mut character = create_stock_character(
            &paths,
            StockBirth {
                seed: 17,
                race: 0,
                class: 0,
                name: Some(c"M6Fixture"),
            },
            &mut TestLog,
        )
        .unwrap();
        assert_eq!(run(&case, &paths, &mut character), expected);
    }
    std::fs::remove_dir_all(user).unwrap();
}
