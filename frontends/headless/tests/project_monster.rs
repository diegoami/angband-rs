use std::ffi::{CStr, CString};
use std::fmt::Write;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use angband::base::bitflag::{flag_has, flag_on};
use angband::base::rand::rand_state_init;
use angband::base::util::Log;
use angband::cave::cave_new;
use angband::game::message::{
    message_count, message_str, message_type, messages_init, messages_num,
};
use angband::game::paths::Paths;
use angband::list::mon_temp_flags::{MFLAG_AWARE, MFLAG_VISIBLE};
use angband::list::options::OPT_SHOW_DAMAGE;
use angband::list::origins::ORIGIN_DROP;
use angband::list::player_flags::PF_CHARM;
use angband::list::projections::PROJ_MAX;
use angband::list::terrain::{
    FEAT_FLOOR, FEAT_GRANITE, FEAT_LAVA, FEAT_PASS_RUBBLE, FEAT_PERM, FEAT_RUBBLE,
};
use angband::mon::lore::get_lore;
use angband::mon::make::place_new_monster;
use angband::mon::msg::show_monster_messages;
use angband::mon::types::MonsterGroupInfo;
use angband::mon::util::lookup_monster;
use angband::obj::source::{source_monster, source_player, source_trap};
use angband::player::calcs::PlayerDisplay;
use angband::player::timed::{LivePlayerTimedHooks, PlayerTimedContext};
use angband::player::types::ChunkId;
use angband::rules::effects::EffectRuntime;
use angband::rules::project::mon::{project_m, thrust_away};
use angband::types::misc::{Loc, MonsterId, MonsterRaceId, PF_SIZE};
use angband::types::state::Ui;
use angband::types::target::Target;
use angband_headless::stock_birth::{create_stock_character, StockBirth, StockCharacter};

const SIDE: usize = 40;
const SCENARIOS: i32 = 7;
// `src/project.h`.
const PROJECT_STOP: i32 = 0x0008;
const PROJECT_KILL: i32 = 0x0040;
const PROJECT_AWARE: i32 = 0x0100;
const PROJECT_SAFE: i32 = 0x0200;

struct TestLog;
impl Log for TestLog {}

struct TestUi;
impl Ui for TestUi {}

fn add_monster(
    paths: &Paths,
    character: &mut StockCharacter,
    cave: ChunkId,
    name: &CStr,
    grid: Loc,
    hp: i16,
) -> (MonsterId, MonsterRaceId) {
    let records = &character.data.monsters.records;
    let found = lookup_monster(records, Some(name)).unwrap();
    let race = records
        .iter()
        .position(|race| std::ptr::eq(race, found))
        .unwrap();
    let race = MonsterRaceId(race as u32);
    assert!(place_new_monster(
        paths,
        &mut character.data,
        &mut character.player,
        &mut character.rng,
        &mut character.messages,
        &mut character.commands,
        &mut character.events,
        &mut character.state,
        &mut TestLog,
        cave,
        grid,
        race,
        false,
        false,
        MonsterGroupInfo::default(),
        ORIGIN_DROP as u8,
        false,
    ));
    let chunk = character.state.chunk_mut(cave).unwrap();
    let index = chunk.squares[grid.y as usize][grid.x as usize].mon;
    let mon = chunk.monsters[index as usize].as_mut().unwrap();
    (mon.hp, mon.maxhp) = (hp, hp);
    (MonsterId(index), race)
}

fn build_level(character: &mut StockCharacter) -> ChunkId {
    let cave = cave_new(&character.data, &mut character.state, 40, 40).unwrap();
    let known = cave_new(&character.data, &mut character.state, 40, 40).unwrap();
    character.state.cave = Some(cave);
    character.state.character_dungeon = true;
    character.player.cave = Some(known);
    let chunk = character.state.chunk_mut(cave).unwrap();
    for (y, row) in chunk.squares.iter_mut().enumerate() {
        for (x, square) in row.iter_mut().enumerate() {
            let edge = y == 0 || x == 0 || y == SIDE - 1 || x == SIDE - 1;
            square.feat = if edge { FEAT_PERM } else { FEAT_FLOOR } as u8;
        }
    }
    chunk.depth = 10;
    character.player.depth = 10;
    character.player.grid = Loc { x: 20, y: 20 };
    chunk.squares[20][20].mon = -1;
    cave
}

fn reseed(character: &mut StockCharacter) {
    character.player.upkeep.update = 0;
    character.player.upkeep.redraw = 0;
    messages_init(&mut character.messages);
    character.rng.state_i = 0;
    rand_state_init(&mut character.rng, 0x6712);
    character.rng.rand_quick = false;
}

/// Run one call with the live runtime.
fn with_runtime(
    paths: &Paths,
    character: &mut StockCharacter,
    call: impl FnOnce(&mut EffectRuntime<'_, '_>),
) {
    let map_is_visible = || true;
    let panel_contains = |_| true;
    let mut relocate = |_: &mut _, _: &mut _, _: &mut _, _: &mut _, _: &mut _, _, _, _| {
        panic!("a projection relocated a blocked shape")
    };
    let mut hooks = LivePlayerTimedHooks::for_timed_table(PlayerDisplay {
        character_generated: true,
        map_is_visible: &map_is_visible,
    });
    call(&mut EffectRuntime {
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
    });
}

fn describe(row: &mut String, character: &mut StockCharacter, cave: ChunkId) {
    let mut queue = std::mem::take(&mut character.state.monster_messages);
    show_monster_messages(
        &character.data,
        &character.player,
        &mut character.messages,
        &mut character.events,
        &mut queue,
    );
    let player = &character.player;
    let chunk = character.state.chunk(cave).unwrap();
    write!(
        row,
        "\t{}\t{}\t{}\t{},{}\t{}\t{}",
        player.exp,
        player.lev,
        player.chp,
        player.grid.x,
        player.grid.y,
        player.upkeep.redraw,
        chunk.mon_cnt,
    )
    .unwrap();
    let listed = chunk.monsters.iter().enumerate();
    for (i, mon) in listed.take(usize::from(chunk.mon_max)).skip(1) {
        let Some(mon) = mon.as_ref() else {
            continue;
        };
        let Some(race) = mon.race else {
            continue;
        };
        write!(
            row,
            "\t{i}:{}:{}:{},{}:{}{}:",
            character.data.monsters.records[race.0 as usize].ridx,
            mon.hp,
            mon.grid.x,
            mon.grid.y,
            u8::from(flag_has(&mon.mflag, mon.mflag.len(), MFLAG_AWARE)),
            u8::from(flag_has(&mon.mflag, mon.mflag.len(), MFLAG_VISIBLE)),
        )
        .unwrap();
        for timer in mon.m_timed {
            write!(row, "{timer},").unwrap();
        }
    }
    let count = messages_num(&character.messages);
    write!(row, "\t{}\t{count}", character.rng.randint0(100_000)).unwrap();
    for age in 0..count {
        write!(
            row,
            "\t{}:{}:{}",
            message_type(&character.messages, age),
            message_count(&character.messages, age),
            message_str(&character.messages, age).to_str().unwrap()
        )
        .unwrap();
    }
}

fn project_case(paths: &Paths, character: &mut StockCharacter, typ: i32, scenario: i32) -> String {
    let names = [
        c"kobold",
        c"skeleton kobold",
        c"baby blue dragon",
        c"cave orc",
        c"cave spider",
        c"Grip, Farmer Maggot's Dog",
        c"great wyrm of balance",
    ];
    let cave = build_level(character);
    let hp = if scenario == 6 { 500 } else { 30 };
    let at = Loc { x: 25, y: 20 };
    let (mon, race) = add_monster(paths, character, cave, names[scenario as usize], at, hp);
    let (caster, _) = add_monster(paths, character, cave, c"kobold", Loc { x: 22, y: 20 }, 20);
    let mut origin = source_trap(None);
    let (mut dam, mut flg, mut r) = (12, PROJECT_KILL, 0);
    if scenario != 3 {
        let chunk = character.state.chunk_mut(cave).unwrap();
        let mon = chunk.monsters[mon.0 as usize].as_mut().unwrap();
        let size = mon.mflag.len();
        flag_on(&mut mon.mflag, size, MFLAG_VISIBLE);
    }
    let player = &mut character.player;
    match scenario {
        1 => {
            origin = source_player();
            flg |= PROJECT_AWARE;
        }
        2 => {
            origin = source_player();
            dam = 200;
            player.opts.opt[OPT_SHOW_DAMAGE as usize] = true;
            player.upkeep.health_who = Some(mon);
        }
        3 => {
            origin = source_monster(caster);
            dam = 60;
            flg |= PROJECT_SAFE;
        }
        4 => {
            origin = source_player();
            (dam, r) = (24, 1);
            flag_on(&mut player.state.pflags, PF_SIZE, PF_CHARM);
            player.upkeep.monster_race = Some(race);
        }
        5 => {
            origin = source_player();
            dam = 100;
            flg |= PROJECT_STOP;
        }
        6 => {
            origin = source_player();
            dam = 60;
        }
        _ => {}
    }
    reseed(character);
    let (mut did_hit, mut obvious) = (false, false);
    with_runtime(paths, character, |runtime| {
        project_m(
            runtime,
            &origin,
            Loc { x: 25 - r, y: 20 },
            r,
            at,
            dam,
            typ,
            flg,
            &mut did_hit,
            &mut obvious,
        );
    });
    let mut row = format!(
        "p{typ}.{scenario}\t{}{}\t",
        u8::from(did_hit),
        u8::from(obvious)
    );
    let lore = get_lore(&mut character.state.lore, race).unwrap();
    for byte in lore.flags {
        write!(row, "{byte:02x}").unwrap();
    }
    row.push('\t');
    for byte in lore.spell_flags {
        write!(row, "{byte:02x}").unwrap();
    }
    describe(&mut row, character, cave);
    row
}

fn thrust_case(paths: &Paths, character: &mut StockCharacter, which: i32) -> String {
    let cave = build_level(character);
    let at = Loc { x: 25, y: 20 };
    add_monster(paths, character, cave, c"kobold", at, 30);
    let (mut centre, mut target, mut grids) = (Loc { x: 24, y: 20 }, at, 4);
    let next = Loc { x: 26, y: 20 };
    if which == 2 {
        add_monster(paths, character, cave, c"cave orc", next, 30);
    }
    if which == 3 {
        add_monster(paths, character, cave, c"kobold", next, 30);
        centre = target;
    }
    if which >= 4 {
        centre = Loc { x: 19, y: 20 };
        target = character.player.grid;
        grids = 3;
    }
    let chunk = character.state.chunk_mut(cave).unwrap();
    let mut set = |y: usize, x: usize, feat: i32| chunk.squares[y][x].feat = feat as u8;
    match which {
        1 => (17..=23).for_each(|y| set(y, 27, FEAT_GRANITE)),
        5 => [19, 20, 21].into_iter().for_each(|y| set(y, 23, FEAT_LAVA)),
        6 => (19..=21).for_each(|y| set(y, 21, FEAT_RUBBLE)),
        7 => {
            set(20, 26, FEAT_PASS_RUBBLE);
            set(19, 26, FEAT_GRANITE);
            set(21, 26, FEAT_GRANITE);
        }
        _ => {}
    }
    reseed(character);
    with_runtime(paths, character, |runtime| {
        thrust_away(runtime, centre, target, grids);
    });
    let mut row = format!("t{which}");
    describe(&mut row, character, cave);
    row
}

#[test]
fn projections_onto_monsters_match_the_pinned_c() {
    let user = std::env::temp_dir().join(format!(
        "angband-project-monster-{}-{}",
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
    let mut rows = include_str!("../../../parity/tests/fixtures/project-monster.tsv").lines();
    let projections = PROJ_MAX * SCENARIOS;
    let mut failures = Vec::new();
    for n in 0..projections + 8 {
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
        let row = if n < projections {
            project_case(&paths, &mut character, n / SCENARIOS, n % SCENARIOS)
        } else {
            thrust_case(&paths, &mut character, n - projections)
        };
        let expected = rows.next().unwrap();
        if row != expected {
            failures.push(format!("\n got {row}\nwant {expected}"));
        }
    }
    assert!(
        failures.is_empty(),
        "{} rows differ:{}",
        failures.len(),
        failures.iter().take(5).cloned().collect::<String>()
    );
    assert_eq!(rows.next(), None);
    std::fs::remove_dir_all(user).unwrap();
}
