use std::ffi::CString;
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
use angband::list::elements::ELEM_MAX;
use angband::list::mon_temp_flags::MFLAG_VISIBLE;
use angband::list::object_flags::{OF_HOLD_LIFE, OF_PROT_STUN};
use angband::list::options::OPT_SHOW_DAMAGE;
use angband::list::player_timed::{TMD_BLIND, TMD_MAX};
use angband::list::stats::STAT_COUNT;
use angband::list::terrain::{FEAT_FLOOR, FEAT_PERM};
use angband::mon::msg::show_monster_messages;
use angband::mon::types::Monster;
use angband::mon::util::lookup_monster;
use angband::obj::gear::{equipped_item_by_slot_name, object_is_equipped};
use angband::obj::source::{
    source_chest_trap, source_monster, source_none, source_object, source_player, source_trap,
};
use angband::obj::types::ChestTrapId;
use angband::player::calcs::PlayerDisplay;
use angband::player::timed::{LivePlayerTimedHooks, PlayerTimedContext};
use angband::rules::effects::EffectRuntime;
use angband::rules::project::player::project_p;
use angband::types::misc::{
    Loc, MonsterId, MonsterRaceId, ObjectContainer, ObjectRef, TrapKindId, OF_SIZE,
};
use angband::types::state::Ui;
use angband::types::target::Target;
use angband::types::trap::Trap;
use angband_headless::stock_birth::{create_stock_character, StockBirth, StockCharacter};

const SIDE: usize = 40;

struct TestLog;
impl Log for TestLog {}

struct TestUi;
impl Ui for TestUi {}

fn run(typ: i32, variant: i32, seed: u32, paths: &Paths, character: &mut StockCharacter) -> String {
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
    chunk.depth = 5;
    chunk.squares[20][20].mon = -1;

    let data = &character.data;
    let found = lookup_monster(&data.monsters.records, Some(c"kobold")).unwrap();
    let race = data
        .monsters
        .records
        .iter()
        .position(|race| std::ptr::eq(race, found))
        .unwrap();
    let mut mon = Monster {
        race: Some(MonsterRaceId(race as u32)),
        midx: 1,
        grid: Loc { x: 23, y: 20 },
        hp: 40,
        maxhp: 40,
        mspeed: found.speed as u8,
        ..Monster::default()
    };
    if variant != 3 {
        let size = mon.mflag.len();
        flag_on(&mut mon.mflag, size, MFLAG_VISIBLE);
    }
    let chunk = character.state.chunk_mut(cave).unwrap();
    if chunk.monsters.len() <= 1 {
        chunk.monsters.resize_with(2, || None);
    }
    chunk.monsters[1] = Some(mon);
    chunk.squares[20][23].mon = 1;
    chunk.mon_max = 2;
    chunk.mon_cnt = 1;

    let player = &mut character.player;
    player.depth = 5;
    player.max_depth = 5;
    player.grid = Loc { x: 20, y: 20 };
    let hp = if variant == 7 { 5 } else { 30000 };
    (player.chp, player.mhp) = (hp, hp);
    (player.msp, player.csp) = (100, 100);
    (player.exp, player.max_exp) = (5000, 5000);
    (player.lev, player.max_lev) = (10, 10);
    player.energy = 50;
    let slots = &character.data.bodies.slots;
    let mut next = player.gear;
    while let Some(id) = next {
        next = player.gear_object(id).unwrap().next;
        if object_is_equipped(slots, &player.body, id) {
            let (object, known) = player.gear_object_and_known_mut(id).unwrap();
            let known = known.unwrap();
            (object.to_h, object.to_d, object.to_a) = (8, 8, 8);
            (known.to_h, known.to_d, known.to_a) = (8, 8, 8);
        }
    }
    if variant == 1 {
        if typ < ELEM_MAX {
            player.state.el_info[typ as usize].res_level = 1;
        }
        flag_on(&mut player.state.flags, OF_SIZE, OF_HOLD_LIFE);
        flag_on(&mut player.state.flags, OF_SIZE, OF_PROT_STUN);
    }
    if variant == 4 && typ < ELEM_MAX {
        player.state.el_info[typ as usize].res_level = 3;
    }
    if variant == 3 {
        player.timed[TMD_BLIND as usize] = 5;
        player.opts.opt[OPT_SHOW_DAMAGE as usize] = true;
    }
    player.upkeep.update = 0;
    player.upkeep.redraw = 0;
    messages_init(&mut character.messages);
    character.rng.state_i = 0;
    rand_state_init(&mut character.rng, seed);
    character.rng.rand_quick = false;

    let weapon = equipped_item_by_slot_name(slots, player, c"weapon").unwrap();
    let grid = player.grid;
    let trap = Trap {
        t_idx: 0,
        kind: Some(TrapKindId(5)),
        next: None,
        grid,
        power: 0,
        timeout: 0,
        flags: Default::default(),
    };
    let dam = if variant == 2 || variant == 3 {
        600
    } else {
        1600
    };
    let origin = match variant {
        2 | 3 => source_monster(MonsterId(1)),
        5 | 6 => source_player(),
        9 => source_object(Some(ObjectRef {
            container: ObjectContainer::Gear,
            id: weapon,
        })),
        10 => source_chest_trap(Some(ChestTrapId(1))),
        11 => source_none(),
        _ => source_trap(Some(&trap)),
    };
    let target_grid = if variant == 8 {
        Loc { x: 21, y: 20 }
    } else {
        grid
    };

    let map_is_visible = || true;
    let panel_contains = |_| true;
    let mut relocate = |_: &mut _, _: &mut _, _: &mut _, _: &mut _, _: &mut _, _, _, _| {
        panic!("a projection onto the player relocated a monster")
    };
    let mut hooks = LivePlayerTimedHooks::for_timed_table(PlayerDisplay {
        character_generated: true,
        map_is_visible: &map_is_visible,
    });
    let obvious = project_p(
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
        &origin,
        target_grid,
        0,
        target_grid,
        dam,
        typ,
        100,
        variant == 5,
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
    let mut row = format!(
        "{typ}\t{variant}\t{seed}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        u8::from(obvious),
        player.chp,
        player.csp,
        player.exp,
        player.max_exp,
        player.lev,
        player.energy
    );
    row.push('\t');
    for stat in 0..STAT_COUNT {
        write!(row, "{}:{},", player.stat_cur[stat], player.stat_max[stat]).unwrap();
    }
    row.push('\t');
    for (i, &duration) in player.timed.iter().take(TMD_MAX as usize).enumerate() {
        if duration != 0 {
            write!(row, "{i}={duration},").unwrap();
        }
    }
    row.push('\t');
    let mut next = player.gear;
    while let Some(id) = next {
        let object = player.gear_object(id).unwrap();
        next = object.next;
        write!(
            row,
            "{}:{}:{}:{}:{},",
            object.tval, object.number, object.to_h, object.to_d, object.to_a
        )
        .unwrap();
    }
    let died_from = if player.is_dead {
        std::ffi::CStr::from_bytes_until_nul(&player.died_from.0)
            .unwrap()
            .to_str()
            .unwrap()
    } else {
        "-"
    };
    let count = messages_num(&character.messages);
    write!(
        row,
        "\t{},{}\t{}\t{}\t{}\t{died_from}\t{}\t{count}",
        player.grid.x,
        player.grid.y,
        player.depth,
        u8::from(player.upkeep.generate_level),
        u8::from(player.is_dead),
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
fn projections_onto_the_player_match_the_pinned_c() {
    let user = std::env::temp_dir().join(format!(
        "angband-project-player-{}-{}",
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
    let mut failures = Vec::new();
    for expected in include_str!("../../../parity/tests/fixtures/project-player.tsv").lines() {
        let mut fields = expected.split('\t').map(|field| field.parse::<i64>());
        let mut next = || fields.next().unwrap().unwrap();
        let (typ, variant, seed) = (next() as i32, next() as i32, next() as u32);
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
        let row = run(typ, variant, seed, &paths, &mut character);
        if row != expected {
            failures.push(format!("got  {row}\nwant {expected}"));
        }
    }
    assert!(
        failures.is_empty(),
        "{} rows differ:\n{}",
        failures.len(),
        failures[..failures.len().min(6)].join("\n")
    );
    std::fs::remove_dir_all(user).unwrap();
}
