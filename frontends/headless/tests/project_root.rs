use std::cell::RefCell;
use std::ffi::{CStr, CString};
use std::fmt::Write;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use angband::base::bitflag::flag_on;
use angband::base::rand::rand_state_init;
use angband::base::util::Log;
use angband::cave::{cave_new, list_object};
use angband::game::event::event_add_handler;
use angband::game::message::{
    message_count, message_str, message_type, messages_init, messages_num,
};
use angband::game::paths::Paths;
use angband::list::effects::{EF_BALL, EF_PROJECT_LOS, EF_SPOT};
use angband::list::elements::{ELEM_ACID, ELEM_COLD, ELEM_ELEC, ELEM_FIRE, ELEM_POIS};
use angband::list::mon_temp_flags::MFLAG_VISIBLE;
use angband::list::player_timed::TMD_BLIND;
use angband::list::projections::{PROJ_ARROW, PROJ_LIGHT_WEAK};
use angband::list::square_flags::SQUARE_VIEW;
use angband::list::terrain::{FEAT_FLOOR, FEAT_GRANITE, FEAT_PERM};
use angband::list::tvals::TV_POTION;
use angband::mon::group::monster_group_start;
use angband::mon::msg::show_monster_messages;
use angband::mon::types::{Monster, MonsterGroupType};
use angband::mon::util::lookup_monster;
use angband::obj::make::object_prep;
use angband::obj::pile::pile_insert_end;
use angband::obj::source::{source_monster, source_player, source_trap};
use angband::obj::types::Object;
use angband::obj::util::{lookup_kind, lookup_sval};
use angband::player::calcs::PlayerDisplay;
use angband::player::timed::{LivePlayerTimedHooks, PlayerTimedContext};
use angband::player::types::ChunkId;
use angband::rules::effects::{effect_simple, EffectRuntime};
use angband::rules::project::{
    project, PROJECT_ARC, PROJECT_BEAM, PROJECT_GRID, PROJECT_ITEM, PROJECT_KILL, PROJECT_PLAY,
    PROJECT_STOP, PROJECT_THRU,
};
use angband::types::cave::SQUARE_SIZE;
use angband::types::event::GameEventType::{EVENT_BOLT, EVENT_EXPLOSION};
use angband::types::event::{GameEventData, GameEventType};
use angband::types::misc::{Aspect, HostDataId, Loc, MonsterId, MonsterRaceId, TrapKindId};
use angband::types::state::Ui;
use angband::types::target::Target;
use angband::types::trap::Trap;
use angband_headless::stock_birth::{create_stock_character, StockBirth, StockCharacter};

thread_local! {
    static DRAWN: RefCell<String> = const { RefCell::new(String::new()) };
}

fn draw(_: GameEventType, data: Option<&mut GameEventData>, _: Option<HostDataId>) {
    DRAWN.with_borrow_mut(|out| match data {
        Some(GameEventData::Bolt(b)) => write!(
            out,
            "b{}:{},{}>{},{}:{}{};",
            b.proj_type,
            b.ox,
            b.oy,
            b.x,
            b.y,
            u8::from(b.seen),
            u8::from(b.beam)
        )
        .unwrap(),
        Some(GameEventData::Explosion(e)) => {
            write!(out, "e{}@{},{}:", e.proj_type, e.centre.x, e.centre.y).unwrap();
            for i in 0..e.num_grids as usize {
                write!(
                    out,
                    "{},{}/{}{} ",
                    e.blast_grid[i].x,
                    e.blast_grid[i].y,
                    e.distance_to_grid[i],
                    u8::from(e.player_sees_grid[i])
                )
                .unwrap();
            }
            out.push(';');
        }
        _ => panic!("a projection event"),
    });
}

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

fn run(mode: i32, paths: &Paths, character: &mut StockCharacter) -> String {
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
    let chunk = character.state.chunk_mut(cave).unwrap();
    for midx in [1, 2] {
        let mon = chunk.monsters[midx].as_mut().unwrap();
        let size = mon.mflag.len();
        flag_on(&mut mon.mflag, size, MFLAG_VISIBLE);
    }
    if mode == 4 {
        chunk.monsters[1].as_mut().unwrap().target.midx = 2;
    }
    for row in &mut chunk.squares {
        for square in row {
            flag_on(&mut square.info, SQUARE_SIZE, SQUARE_VIEW);
        }
    }
    // A wall stub, so that blasts have something to stop at.
    chunk.squares[19][21].feat = FEAT_GRANITE as u8;
    chunk.squares[21][21].feat = FEAT_GRANITE as u8;

    let data = &character.data;
    let sval = lookup_sval(
        &data.object_kinds.records,
        TV_POTION,
        Some(c"Cure Light Wounds"),
    );
    let kind = lookup_kind(
        &data.object_kinds.records,
        &mut character.messages,
        &mut character.events,
        TV_POTION,
        sval,
    )
    .unwrap();
    let mut potion = Object::default();
    object_prep(
        data,
        &mut character.rng,
        &mut potion,
        kind,
        0,
        Aspect::MINIMISE,
    );
    potion.grid = Loc { x: 21, y: 20 };
    let id = list_object(
        &mut character.state,
        &character.player,
        cave,
        &mut Some(potion),
    )
    .unwrap();
    let chunk = character.state.chunk_mut(cave).unwrap();
    pile_insert_end(&mut chunk.objects, &mut chunk.squares[20][21].obj, id);

    let player = &mut character.player;
    (player.chp, player.mhp) = (500, 500);
    if mode == 11 {
        player.timed[TMD_BLIND as usize] = 5;
    }
    player.upkeep.update = 0;
    player.upkeep.redraw = 0;
    messages_init(&mut character.messages);
    character.rng.state_i = 0;
    rand_state_init(&mut character.rng, 0x6712);
    character.rng.rand_quick = false;
    DRAWN.with_borrow_mut(String::clear);
    event_add_handler(&mut character.events, EVENT_BOLT, draw, None);
    event_add_handler(&mut character.events, EVENT_EXPLOSION, draw, None);

    let trap = Trap {
        t_idx: 10,
        kind: Some(TrapKindId(10)),
        next: None,
        grid: Loc { x: 20, y: 21 },
        power: 0,
        timeout: 0,
        flags: Default::default(),
    };
    let from_trap = source_trap(Some(&trap));
    let from_monster = source_monster(MonsterId(1));

    let map_is_visible = || true;
    let panel_contains = |_| true;
    let mut relocate = |_: &mut _, _: &mut _, _: &mut _, _: &mut _, _: &mut _, _, _, _| {
        panic!("a projection relocated a monster")
    };
    let mut hooks = LivePlayerTimedHooks::for_timed_table(PlayerDisplay {
        character_generated: true,
        map_is_visible: &map_is_visible,
    });
    let mut target = Target::default();
    let mut ui = TestUi;
    let mut log = TestLog;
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
    let mut ident = false;
    let effect = |runtime: &mut EffectRuntime<'_, '_>,
                  index,
                  origin,
                  dice: &CStr,
                  subtype: i32,
                  radius,
                  ident: &mut bool| {
        effect_simple(
            runtime,
            index,
            origin,
            Some(dice),
            subtype,
            radius,
            0,
            0,
            0,
            Some(ident),
        );
    };
    let far = Loc { x: 30, y: 20 };
    let player_source = source_player();
    match mode {
        0..=2 | 11 => {
            let (kind, radius) = if mode == 1 {
                (ELEM_POIS, 0)
            } else {
                (ELEM_FIRE, 2)
            };
            effect(
                &mut runtime,
                EF_SPOT,
                from_trap,
                c"20",
                kind,
                radius,
                &mut ident,
            );
            if mode == 2 {
                effect(
                    &mut runtime,
                    EF_BALL,
                    source_trap(Some(&trap)),
                    c"30",
                    ELEM_ACID,
                    3,
                    &mut ident,
                );
            }
        }
        3 | 4 => effect(
            &mut runtime,
            EF_BALL,
            from_monster,
            c"30",
            ELEM_COLD,
            2,
            &mut ident,
        ),
        5 => effect(
            &mut runtime,
            EF_BALL,
            source_player(),
            c"30",
            ELEM_ELEC,
            2,
            &mut ident,
        ),
        6 => effect(
            &mut runtime,
            EF_PROJECT_LOS,
            source_player(),
            c"5",
            ELEM_FIRE,
            0,
            &mut ident,
        ),
        7 => {
            ident = project(
                &mut runtime,
                &player_source,
                0,
                far,
                25,
                PROJ_LIGHT_WEAK,
                PROJECT_BEAM | PROJECT_THRU | PROJECT_KILL | PROJECT_GRID,
                0,
                0,
                None,
            );
        }
        8 => {
            ident = project(
                &mut runtime,
                &player_source,
                6,
                Loc { x: 26, y: 20 },
                40,
                ELEM_FIRE,
                PROJECT_ARC | PROJECT_KILL | PROJECT_ITEM | PROJECT_GRID,
                60,
                0,
                None,
            );
        }
        9 => {
            ident = project(
                &mut runtime,
                &from_trap,
                4,
                Loc { x: 22, y: 21 },
                50,
                ELEM_FIRE,
                PROJECT_KILL | PROJECT_PLAY | PROJECT_GRID,
                0,
                3,
                None,
            );
        }
        _ => {
            ident = project(
                &mut runtime,
                &player_source,
                0,
                far,
                25,
                PROJ_ARROW,
                PROJECT_STOP | PROJECT_KILL,
                0,
                0,
                None,
            );
        }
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
    let hp = |midx: usize| {
        chunk.monsters[midx]
            .as_ref()
            .filter(|mon| mon.race.is_some())
            .map_or(-999, |mon| i32::from(mon.hp))
    };
    let mut row = format!("{mode}\t{}", DRAWN.with_borrow(String::clone));
    write!(
        row,
        "\t{}\t{}\t{}\t{}\t",
        u8::from(ident),
        player.chp,
        hp(1),
        hp(2)
    )
    .unwrap();
    for squares in &chunk.squares[18..=22] {
        for square in &squares[19..=23] {
            let pile = if square.obj.is_some() { "o" } else { "" };
            write!(row, "{}{pile},", square.feat).unwrap();
        }
    }
    let count = messages_num(&character.messages);
    write!(
        row,
        "\t{}\t{}\t{count}",
        character.rng.randint0(100_000),
        player.upkeep.redraw,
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
fn projections_match_the_pinned_c() {
    let user = std::env::temp_dir().join(format!(
        "angband-project-root-{}-{}",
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
    let mut rows = include_str!("../../../parity/tests/fixtures/project-root.tsv").lines();
    for mode in 0..12 {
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
