use std::ffi::{CStr, CString};
use std::fmt::Write;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use angband::base::rand::rand_state_init;
use angband::base::util::Log;
use angband::cave::cave_new;
use angband::game::message::{
    message_count, message_str, message_type, messages_init, messages_num,
};
use angband::game::paths::Paths;
use angband::list::effects::EF_SUMMON;
use angband::list::mon_timed::{MON_TMD_HOLD, MON_TMD_SLEEP};
use angband::list::player_timed::TMD_BLIND;
use angband::list::terrain::{FEAT_FLOOR, FEAT_PERM};
use angband::mon::group::monster_group_start;
use angband::mon::msg::show_monster_messages;
use angband::mon::summon::{summon_name_to_idx, summon_specific};
use angband::mon::types::{Monster, MonsterGroupType};
use angband::mon::util::lookup_monster;
use angband::obj::source::{source_monster, source_trap};
use angband::player::calcs::PlayerDisplay;
use angband::player::timed::{LivePlayerTimedHooks, PlayerTimedContext};
use angband::player::types::ChunkId;
use angband::rules::effects::{effect_simple, EffectRuntime};
use angband::types::misc::{Loc, MonsterId, MonsterRaceId};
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
        hp: 10,
        maxhp: 40,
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

fn run(mode: i32, paths: &Paths, character: &mut StockCharacter) -> String {
    let cave = cave_new(&character.data, &mut character.state, 40, 40).unwrap();
    let known = cave_new(&character.data, &mut character.state, 40, 40).unwrap();
    character.state.cave = Some(cave);
    character.player.cave = Some(known);
    let depth = if mode == 8 { 40 } else { 10 };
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
    let trap = Trap {
        t_idx: 0,
        kind: None,
        next: None,
        grid: Loc { x: 20, y: 21 },
        power: 0,
        timeout: 0,
        flags: Default::default(),
    };
    let player = &mut character.player;
    if mode == 2 {
        player.timed[TMD_BLIND as usize] = 5;
    }
    if mode == 5 {
        player.upkeep.arena_level = true;
    }
    if mode == 7 {
        // A called monster must be out of the caster's sight.
        let chunk = character.state.chunk_mut(cave).unwrap();
        for row in &mut chunk.squares[1..SIDE - 1] {
            row[21].feat = FEAT_PERM as u8;
        }
    }
    messages_init(&mut character.messages);
    character.rng.state_i = 0;
    rand_state_init(&mut character.rng, 0x6712 + u32::from(mode == 9));
    character.rng.rand_quick = false;

    let origin = if mode == 3 || mode == 4 {
        source_monster(MonsterId(1))
    } else {
        source_trap(Some(&trap))
    };
    let summons = &character.data.summons.records;
    let kind = match mode {
        4 => c"KIN",
        6 => c"UNDEAD",
        _ => c"MONSTER",
    };
    let kind = summon_name_to_idx(summons, Some(kind));
    let dice: &CStr = if mode == 6 { c"3" } else { c"1d2" };
    if mode == 3 {
        character.state.chunk_mut(cave).unwrap().mon_current = 1;
    }

    let map_is_visible = || true;
    let panel_contains = |_| true;
    let mut relocate = |_: &mut _, _: &mut _, _: &mut _, _: &mut _, _: &mut _, _, _, _| {
        panic!("summoning relocated a monster")
    };
    let mut hooks = LivePlayerTimedHooks::for_timed_table(PlayerDisplay {
        character_generated: true,
        map_is_visible: &map_is_visible,
    });
    let mut ident = false;
    let mut target = Target::default();
    let mut ui = TestUi;
    let mut log = TestLog;
    let grid = character.player.grid;
    let depth = i32::from(character.player.depth);
    let mut context = PlayerTimedContext {
        data: &mut character.data,
        state: &mut character.state,
        player: &mut character.player,
        rng: &mut character.rng,
        commands: &mut character.commands,
        events: &mut character.events,
    };
    let mut runtime = EffectRuntime {
        paths,
        context: &mut context,
        messages: &mut character.messages,
        target: &mut target,
        ui: &mut ui,
        log: &mut log,
        timed_hooks: &mut hooks,
        panel_contains: &panel_contains,
        relocate: &mut relocate,
    };
    if mode == 7 {
        ident = summon_specific(&mut runtime, grid, depth, kind, true, true) > 0;
    } else {
        effect_simple(
            &mut runtime,
            EF_SUMMON,
            origin,
            Some(dice),
            kind,
            0,
            if mode == 1 { 5 } else { 0 },
            0,
            0,
            Some(&mut ident),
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

    let chunk = character.state.chunk(cave).unwrap();
    let mut row = format!("{mode}\t{}\t{}\t", u8::from(ident), chunk.mon_max);
    for slot in chunk.monsters[..usize::from(chunk.mon_max)].iter().skip(1) {
        let Some(Monster {
            race: Some(race),
            grid,
            energy,
            m_timed,
            ..
        }) = slot
        else {
            continue;
        };
        let name = character.data.monsters.records[race.0 as usize]
            .name
            .as_ref()
            .unwrap()
            .to_str()
            .unwrap();
        write!(
            row,
            "{name}@{},{}:{energy}:{}:{};",
            grid.x, grid.y, m_timed[MON_TMD_HOLD as usize], m_timed[MON_TMD_SLEEP as usize]
        )
        .unwrap();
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
fn summoning_matches_the_pinned_c() {
    let user = std::env::temp_dir().join(format!(
        "angband-summoning-{}-{}",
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
    let mut rows = include_str!("../../../parity/tests/fixtures/summoning.tsv").lines();
    for mode in 0..10 {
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
        let row = run(mode, &paths, &mut character);
        assert_eq!(Some(row.as_str()), rows.next(), "mode {mode}");
    }
    assert_eq!(rows.next(), None);
    std::fs::remove_dir_all(user).unwrap();
}
