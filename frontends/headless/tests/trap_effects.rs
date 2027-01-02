use std::ffi::{CStr, CString};
use std::fmt::Write;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use angband::base::bitflag::flag_on;
use angband::base::rand::rand_state_init;
use angband::base::util::Log;
use angband::cave::cave_new;
use angband::game::message::{
    message_count, message_str, message_type, messages_init, messages_num,
};
use angband::game::paths::Paths;
use angband::list::effects::{
    EF_DRAIN_LIGHT, EF_DRAIN_MANA, EF_DRAIN_STAT, EF_GRANITE, EF_RUBBLE, EF_TIMED_INC,
    EF_TIMED_INC_NO_RES,
};
use angband::list::mon_temp_flags::MFLAG_VISIBLE;
use angband::list::mon_timed::{MON_TMD_CONF, MON_TMD_DISEN};
use angband::list::object_flags::{OF_PROT_CONF, OF_SUST_STR};
use angband::list::options::OPT_SHOW_DAMAGE;
use angband::list::player_timed::{TMD_BLIND, TMD_CONFUSED};
use angband::list::stats::STAT_STR;
use angband::list::terrain::{FEAT_FLOOR, FEAT_PERM};
use angband::mon::msg::show_monster_messages;
use angband::mon::types::Monster;
use angband::mon::util::lookup_monster;
use angband::obj::gear::equipped_item_by_slot_name;
use angband::obj::source::{source_monster, source_trap};
use angband::player::calcs::PlayerDisplay;
use angband::player::timed::{LivePlayerTimedHooks, PlayerTimedContext};
use angband::player::types::ChunkId;
use angband::rules::effects::{effect_simple, EffectRuntime};
use angband::types::misc::{Loc, MonsterId, MonsterRaceId, OF_SIZE};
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
}

fn run(mode: i32, paths: &Paths, character: &mut StockCharacter) -> String {
    let cave = cave_new(&character.data, &mut character.state, 40, 40).unwrap();
    let known = cave_new(&character.data, &mut character.state, 40, 40).unwrap();
    character.state.cave = Some(cave);
    character.player.cave = Some(known);
    let depth = i32::from(mode != 10 && mode != 12);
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
    let chunk = character.state.chunk_mut(cave).unwrap();
    let caster = chunk.monsters[1].as_mut().unwrap();
    let size = caster.mflag.len();
    flag_on(&mut caster.mflag, size, MFLAG_VISIBLE);
    if mode == 5 || mode == 17 {
        caster.target.midx = 2;
    }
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
    let light = equipped_item_by_slot_name(&character.data.bodies.slots, player, c"light").unwrap();
    player.gear_object_and_known_mut(light).unwrap().0.timeout = 500;
    player.msp = 30;
    player.csp = match mode {
        2 => 0,
        4 => 5,
        _ => 20,
    };
    player.csp_frac = 9;
    (player.chp, player.mhp) = (100, 100);
    if mode == 1 {
        player.timed[TMD_BLIND as usize] = 3;
    }
    if mode == 7 {
        flag_on(&mut player.state.flags, OF_SIZE, OF_SUST_STR);
    }
    if mode == 8 {
        player.opts.opt[OPT_SHOW_DAMAGE as usize] = true;
    }
    if mode == 14 {
        player.timed[TMD_CONFUSED as usize] = 4;
    }
    if mode == 15 || mode == 16 {
        flag_on(&mut player.state.flags, OF_SIZE, OF_PROT_CONF);
    }

    player.upkeep.update = 0;
    player.upkeep.redraw = 0;
    messages_init(&mut character.messages);
    character.rng.state_i = 0;
    rand_state_init(&mut character.rng, 0x6712);
    character.rng.rand_quick = false;

    let from_monster = source_monster(MonsterId(1));
    let mut origin = source_trap(Some(&trap));
    let (mut subtype, mut other, mut dice): (i32, i32, &CStr) = (0, 0, c"7");
    let index = match mode {
        0 | 1 => {
            dice = if mode == 1 { c"1000" } else { c"100" };
            EF_DRAIN_LIGHT
        }
        2..=5 => {
            if mode >= 4 {
                origin = from_monster;
            }
            EF_DRAIN_MANA
        }
        6..=8 => {
            (subtype, dice) = (STAT_STR, c"2d4");
            EF_DRAIN_STAT
        }
        9 | 10 => EF_GRANITE,
        11 | 12 => EF_RUBBLE,
        _ => {
            (subtype, dice) = (TMD_CONFUSED, c"5+1d4");
            if mode == 14 {
                other = 3;
            }
            if mode == 17 {
                origin = from_monster;
            }
            if mode == 16 {
                EF_TIMED_INC_NO_RES
            } else {
                EF_TIMED_INC
            }
        }
    };

    let map_is_visible = || true;
    let panel_contains = |_| true;
    let mut relocate = |_: &mut _, _: &mut _, _: &mut _, _: &mut _, _: &mut _, _, _, _| {
        panic!("an effect relocated a monster")
    };
    let mut hooks = LivePlayerTimedHooks::for_timed_table(PlayerDisplay {
        character_generated: true,
        map_is_visible: &map_is_visible,
    });
    let mut ident = false;
    effect_simple(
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
        index,
        origin,
        Some(dice),
        subtype,
        0,
        other,
        0,
        0,
        Some(&mut ident),
    );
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
    let caster = chunk.monsters[1].as_ref().unwrap();
    let bystander = chunk.monsters[2].as_ref().unwrap();
    let mut row = format!(
        "{mode}\t{}\t{}\t{}\t{}\t{}\t{}\t{},{}\t{}\t{}\t{}\t",
        u8::from(ident),
        player.gear_object(light).unwrap().timeout,
        player.csp,
        player.csp_frac,
        caster.hp,
        bystander.m_timed[MON_TMD_DISEN as usize],
        player.stat_cur[STAT_STR as usize],
        player.stat_max[STAT_STR as usize],
        player.chp,
        player.timed[TMD_CONFUSED as usize],
        bystander.m_timed[MON_TMD_CONF as usize],
    );
    for squares in &chunk.squares[19..=22] {
        for square in &squares[19..=21] {
            write!(row, "{},", square.feat).unwrap();
        }
    }
    let count = messages_num(&character.messages);
    write!(
        row,
        "\t{}\t{}\t{}\t{count}",
        player.upkeep.update,
        player.upkeep.redraw,
        character.rng.randint0(100_000),
    )
    .unwrap();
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
fn seven_trap_effects_match_the_pinned_c() {
    let user = std::env::temp_dir().join(format!(
        "angband-trap-effects-{}-{}",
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
    let mut rows = include_str!("../../../parity/tests/fixtures/trap-effects.tsv").lines();
    for mode in 0..18 {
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
