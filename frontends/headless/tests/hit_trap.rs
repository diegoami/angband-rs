use std::ffi::CString;
use std::fmt::Write;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use angband::base::bitflag::{flag_has, flag_on};
use angband::base::rand::rand_state_init;
use angband::base::util::Log;
use angband::cave::cave_new;
use angband::cave::trap::hit_trap;
use angband::game::message::{
    message_count, message_str, message_type, messages_init, messages_num,
};
use angband::game::paths::Paths;
use angband::list::player_timed::{TMD_MAX, TMD_TRAPSAFE};
use angband::list::square_flags::SQUARE_TRAP;
use angband::list::terrain::{FEAT_FLOOR, FEAT_PERM};
use angband::list::trap_flags::TRF_VISIBLE;
use angband::mon::group::monster_group_start;
use angband::mon::msg::show_monster_messages;
use angband::mon::types::{Monster, MonsterGroupType};
use angband::mon::util::lookup_monster;
use angband::player::calcs::PlayerDisplay;
use angband::player::timed::{LivePlayerTimedHooks, PlayerTimedContext};
use angband::player::types::ChunkId;
use angband::types::cave::SQUARE_SIZE;
use angband::types::misc::{Loc, MonsterId, MonsterRaceId, TrapKindId, TRF_SIZE};
use angband::types::state::Ui;
use angband::types::target::Target;
use angband::types::trap::Trap;
use angband_headless::stock_birth::{create_stock_character, StockBirth, StockCharacter};

const SIDE: usize = 40;

struct TestLog;
impl Log for TestLog {}

struct TestUi;
impl Ui for TestUi {}

fn add_monster(character: &mut StockCharacter, cave: ChunkId, midx: usize, grid: Loc) {
    let data = &character.data;
    let found = lookup_monster(&data.monsters.records, Some(c"kobold")).unwrap();
    let race = data
        .monsters
        .records
        .iter()
        .position(|race| std::ptr::eq(race, found))
        .unwrap();
    let chunk = character.state.chunk_mut(cave).unwrap();
    if chunk.monsters.len() <= midx {
        chunk.monsters.resize_with(midx + 1, || None);
    }
    chunk.monsters[midx] = Some(Monster {
        race: Some(MonsterRaceId(race as u32)),
        midx: midx as i32,
        grid,
        hp: 200,
        maxhp: 200,
        mspeed: found.speed as u8,
        ..Monster::default()
    });
    chunk.squares[grid.y as usize][grid.x as usize].mon = midx as i16;
    chunk.mon_max = midx as u16 + 1;
    chunk.mon_cnt += 1;
    monster_group_start(
        &character.data,
        chunk,
        MonsterId(midx as i16),
        MonsterGroupType::PRIMARY_GROUP,
    );
}

fn run(kind: usize, case: i32, paths: &Paths, character: &mut StockCharacter) -> String {
    let cave = cave_new(&character.data, &mut character.state, 40, 40).unwrap();
    let known = cave_new(&character.data, &mut character.state, 40, 40).unwrap();
    character.state.cave = Some(cave);
    character.player.cave = Some(known);
    let depth = 5;
    let chunk = character.state.chunk_mut(cave).unwrap();
    for (y, row) in chunk.squares.iter_mut().enumerate() {
        for (x, square) in row.iter_mut().enumerate() {
            let edge = y == 0 || x == 0 || y == SIDE - 1 || x == SIDE - 1;
            square.feat = if edge { FEAT_PERM } else { FEAT_FLOOR } as u8;
        }
    }
    chunk.depth = depth;
    character.player.depth = depth as i16;
    character.player.grid = Loc { x: 20, y: 20 };
    chunk.squares[20][20].mon = -1;

    add_monster(character, cave, 1, Loc { x: 22, y: 20 });
    add_monster(character, cave, 2, Loc { x: 23, y: 20 });
    let grid = Loc {
        x: if case == 3 { 21 } else { 20 },
        y: 20,
    };
    let record = &character.data.traps.records[kind];
    let earthquake = record.desc.as_deref() == Some(c"earthquake trap");
    let trap = Trap {
        t_idx: kind as u8,
        kind: Some(TrapKindId(kind as u16)),
        next: None,
        grid,
        power: 0,
        timeout: 0,
        flags: record.flags,
    };
    let chunk = character.state.chunk_mut(cave).unwrap();
    let square = &mut chunk.squares[grid.y as usize][grid.x as usize];
    square.trap = Some(Box::new(trap));
    flag_on(&mut square.info, SQUARE_SIZE, SQUARE_TRAP);

    let player = &mut character.player;
    (player.chp, player.mhp) = (500, 500);
    (player.csp, player.msp) = (30, 30);
    player.au = 1000;
    if case == 4 {
        player.timed[TMD_TRAPSAFE as usize] = 10;
    }
    player.upkeep.update = 0;
    player.upkeep.redraw = 0;
    messages_init(&mut character.messages);
    character.rng.state_i = 0;
    rand_state_init(&mut character.rng, if case == 2 { 0x1234 } else { 0x6712 });
    character.rng.rand_quick = false;

    let map_is_visible = || true;
    let mut hooks = LivePlayerTimedHooks::for_timed_table(PlayerDisplay {
        character_generated: true,
        map_is_visible: &map_is_visible,
    });
    // The messages travel beside the context, as the direct callers pass them.
    hit_trap(
        paths,
        &mut PlayerTimedContext {
            data: &mut character.data,
            state: &mut character.state,
            player: &mut character.player,
            rng: &mut character.rng,
            commands: &mut character.commands,
            events: &mut character.events,
        },
        &mut character.messages,
        &mut Target::default(),
        &mut TestUi,
        &mut TestLog,
        &mut hooks,
        grid,
        if case == 5 { 0 } else { -1 },
    );
    if earthquake && case == 1 {
        // player-calcs.h:58,60 and effect-handler-attack.c:1606.
        const PR_MANA: u32 = 0x0080;
        const PR_HEALTH: u32 = 0x0200;
        assert_eq!(
            character.player.upkeep.redraw & (PR_HEALTH | PR_MANA),
            PR_HEALTH,
            "earthquake trap redraws the health bar"
        );
    }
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
    let mut row = format!(
        "{kind}\t{case}\t{}\t{}\t{},{}\t",
        player.chp, player.depth, player.grid.x, player.grid.y
    );
    for (effect, &duration) in player.timed.iter().take(TMD_MAX as usize).enumerate() {
        if duration != 0 {
            write!(row, "{effect}={duration},").unwrap();
        }
    }
    row.push('\t');
    for stat in &player.stat_cur {
        write!(row, "{stat},").unwrap();
    }
    write!(
        row,
        "\t{}\t{}\t{}\t{}\t",
        player.exp,
        player.csp,
        u8::from(player.upkeep.generate_level),
        chunk.mon_max
    )
    .unwrap();
    for squares in &chunk.squares[19..=21] {
        for square in &squares[19..=21] {
            write!(row, "{},", square.feat).unwrap();
        }
    }
    row.push('\t');
    let mut trap = chunk.squares[grid.y as usize][grid.x as usize]
        .trap
        .as_deref();
    while let Some(current) = trap {
        write!(
            row,
            "{}:{},",
            current.t_idx,
            u8::from(flag_has(&current.flags, TRF_SIZE, TRF_VISIBLE))
        )
        .unwrap();
        trap = current.next.as_deref();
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
    row
}

#[test]
fn every_trap_kind_matches_the_pinned_c() {
    let user = std::env::temp_dir().join(format!(
        "angband-hit-trap-{}-{}",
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
    let rows = include_str!("../../../parity/tests/fixtures/hit-trap.tsv");
    let mut failures = Vec::new();
    for expected in rows.lines() {
        let mut fields = expected.split('\t');
        let kind: usize = fields.next().unwrap().parse().unwrap();
        let case: i32 = fields.next().unwrap().parse().unwrap();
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
        let actual = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            run(kind, case, &paths, &mut character)
        }))
        .unwrap_or_else(|_| "panic".to_owned());
        if actual != expected {
            failures.push(format!("C    {expected}\nRust {actual}"));
        }
    }
    assert!(
        failures.is_empty(),
        "{} rows differ:\n{}",
        failures.len(),
        failures.join("\n")
    );
    assert_eq!(rows.lines().count(), 195);
    std::fs::remove_dir_all(user).unwrap();
}
