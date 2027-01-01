use std::ffi::{CStr, CString};
use std::fmt::Write;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use angband::base::bitflag::{flag_has, flag_on};
use angband::base::rand::rand_state_init;
use angband::base::util::Log;
use angband::cave::cave_new;
use angband::cave::square::square_know_pile;
use angband::game::message::{
    message_count, message_str, message_type, messages_init, messages_num,
};
use angband::game::paths::Paths;
use angband::list::elements::ELEM_FIRE;
use angband::list::mon_temp_flags::MFLAG_CAMOUFLAGE;
use angband::list::projections::{
    PROJ_ACID, PROJ_COLD, PROJ_ELEC, PROJ_FIRE, PROJ_KILL_TRAP, PROJ_MANA, PROJ_METEOR,
    PROJ_PLASMA, PROJ_POIS, PROJ_SHARD,
};
use angband::list::square_flags::{SQUARE_SEEN, SQUARE_VIEW};
use angband::list::terrain::{FEAT_FLOOR, FEAT_PERM};
use angband::list::tvals::{TV_CHEST, TV_FOOD, TV_GOLD, TV_POTION, TV_SCROLL, TV_WAND};
use angband::mon::types::Monster;
use angband::mon::util::lookup_monster;
use angband::obj::make::object_prep;
use angband::obj::pile::floor_carry;
use angband::obj::source::source_player;
use angband::obj::types::{DetachedObject, Object, EL_INFO_IGNORE, OBJ_NOTICE_IMAGINED};
use angband::obj::util::{lookup_kind, lookup_sval};
use angband::player::calcs::PlayerDisplay;
use angband::player::timed::{LivePlayerTimedHooks, PlayerTimedContext};
use angband::player::types::ChunkId;
use angband::rules::effects::EffectRuntime;
use angband::rules::project::obj::project_o;
use angband::types::misc::{Aspect, Loc, MonsterRaceId, ObjectContainer, ObjectId, ObjectRef};
use angband::types::state::Ui;
use angband::types::target::Target;
use angband_headless::stock_birth::{create_stock_character, StockBirth, StockCharacter};

const SIDE: usize = 40;

struct TestLog;
impl Log for TestLog {}

struct TestUi;
impl Ui for TestUi {}

fn put(
    character: &mut StockCharacter,
    cave: ChunkId,
    grid: Loc,
    tval: i32,
    name: &CStr,
    number: u8,
) -> ObjectId {
    let data = &mut character.data;
    let sval = lookup_sval(&data.object_kinds.records, tval, Some(name));
    let kind = lookup_kind(
        &data.object_kinds.records,
        &mut character.messages,
        &mut character.events,
        tval,
        sval,
    )
    .unwrap();
    let mut real = Object::default();
    object_prep(
        data,
        &mut character.rng,
        &mut real,
        kind,
        0,
        Aspect::MINIMISE,
    );
    real.number = number;
    let mut drop = Some(DetachedObject { real, known: None });
    let mut note = false;
    assert!(floor_carry(
        data,
        &mut character.state,
        &mut character.player,
        &mut character.rng,
        &mut character.messages,
        &mut character.events,
        cave,
        grid,
        &mut drop,
        Some(&mut note),
    ));
    // The new object ends the pile.
    let chunk = character.state.chunk(cave).unwrap();
    let mut last = chunk.squares[grid.y as usize][grid.x as usize].obj.unwrap();
    while let Some(next) = chunk.object(last).unwrap().next {
        last = next;
    }
    last
}

fn pile(row: &mut String, label: &str, objects: &[Option<Object>], mut next: Option<ObjectId>) {
    write!(row, "\t{label}").unwrap();
    while let Some(id) = next {
        let obj = objects[usize::from(id.0)].as_ref().unwrap();
        next = obj.next;
        write!(
            row,
            ",{}:{}:{}:{}:{}",
            obj.oidx,
            obj.tval,
            obj.number,
            obj.pval,
            u8::from(i32::from(obj.notice) & i32::from(OBJ_NOTICE_IMAGINED) != 0)
        )
        .unwrap();
    }
}

fn run(mode: usize, paths: &Paths, character: &mut StockCharacter) -> String {
    let types = [
        PROJ_FIRE,
        PROJ_COLD,
        PROJ_ELEC,
        PROJ_ACID,
        PROJ_PLASMA,
        PROJ_METEOR,
        PROJ_MANA,
        PROJ_FIRE,
        PROJ_FIRE,
        PROJ_FIRE,
        PROJ_FIRE,
        PROJ_KILL_TRAP,
        PROJ_FIRE,
        PROJ_MANA,
        PROJ_POIS,
        PROJ_FIRE,
        PROJ_SHARD,
        PROJ_KILL_TRAP,
    ];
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
    chunk.depth = 1;
    character.player.depth = 1;
    character.player.grid = Loc { x: 20, y: 20 };
    chunk.squares[20][20].mon = -1;
    let grid = if mode == 12 {
        character.player.grid
    } else {
        Loc { x: 20, y: 22 }
    };
    if mode != 9 {
        let square = &mut chunk.squares[grid.y as usize][grid.x as usize];
        let size = square.info.len();
        flag_on(&mut square.info, size, SQUARE_SEEN);
        flag_on(&mut square.info, size, SQUARE_VIEW);
    }

    let first = if mode == 13 {
        let first = put(character, cave, grid, TV_GOLD, c"copper", 1);
        let data = &character.data;
        let found = lookup_monster(&data.monsters.records, Some(c"creeping copper coins")).unwrap();
        let race = data
            .monsters
            .records
            .iter()
            .position(|race| std::ptr::eq(race, found))
            .unwrap();
        let mut mimic = Monster {
            race: Some(MonsterRaceId(race as u32)),
            midx: 1,
            grid,
            hp: 10,
            maxhp: 10,
            mimicked_obj: Some(first),
            ..Monster::default()
        };
        let size = mimic.mflag.len();
        flag_on(&mut mimic.mflag, size, MFLAG_CAMOUFLAGE);
        let chunk = character.state.chunk_mut(cave).unwrap();
        if chunk.monsters.len() <= 1 {
            chunk.monsters.resize_with(2, || None);
        }
        chunk.monsters[1] = Some(mimic);
        chunk.objects[usize::from(first.0)]
            .as_mut()
            .unwrap()
            .mimicking_m_idx = 1;
        chunk.squares[grid.y as usize][grid.x as usize].mon = 1;
        chunk.mon_max = 2;
        chunk.mon_cnt = 1;
        first
    } else if mode == 11 || mode == 17 {
        let first = put(character, cave, grid, TV_CHEST, c"Small wooden chest", 1);
        let chunk = character.state.chunk_mut(cave).unwrap();
        chunk.objects[usize::from(first.0)].as_mut().unwrap().pval =
            if mode == 11 { 5 } else { -5 };
        first
    } else {
        let first = put(character, cave, grid, TV_SCROLL, c"Phase Door", 1);
        put(character, cave, grid, TV_POTION, c"Cure Light Wounds", 1);
        put(character, cave, grid, TV_WAND, c"Magic Missile", 1);
        put(character, cave, grid, TV_FOOD, c"Ration of Food", 2);
        first
    };
    let chunk = character.state.chunk_mut(cave).unwrap();
    let object = chunk.objects[usize::from(first.0)].as_mut().unwrap();
    if mode == 8 {
        object.el_info[ELEM_FIRE as usize].flags |= EL_INFO_IGNORE as u8;
    }
    if mode == 10 {
        let kind = &mut character.data.object_kinds.records[object.kind.unwrap().0 as usize];
        kind.aware = true;
        // `src/obj-ignore.h`: IGNORE_IF_AWARE.
        kind.ignore |= 0x01;
    }
    if mode != 15 {
        square_know_pile(
            &mut character.data,
            &mut character.state,
            &mut character.player,
            &mut character.rng,
            &mut character.messages,
            &mut character.events,
            cave,
            grid,
            None,
        );
    }
    if mode == 11 {
        let chunk = character.state.chunk(cave).unwrap();
        if let Some(id) = chunk.object(first).unwrap().known {
            let remembered = character.state.chunk_mut(known).unwrap();
            remembered.objects[usize::from(id.0)].as_mut().unwrap().pval = 0;
        }
    }

    messages_init(&mut character.messages);
    character.rng.state_i = 0;
    rand_state_init(&mut character.rng, 0x6712);
    character.rng.rand_quick = false;

    let map_is_visible = || true;
    let panel_contains = |_| true;
    let mut relocate = |_: &mut _, _: &mut _, _: &mut _, _: &mut _, _: &mut _, _, _, _| {
        panic!("an object projection relocated a monster")
    };
    let mut hooks = LivePlayerTimedHooks::for_timed_table(PlayerDisplay {
        character_generated: true,
        map_is_visible: &map_is_visible,
    });
    let obvious = project_o(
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
        grid,
        0,
        grid,
        100,
        types[mode],
        (mode == 7).then_some(ObjectRef {
            container: ObjectContainer::Chunk,
            id: first,
        }),
    );

    let chunk = character.state.chunk(cave).unwrap();
    let remembered = character.state.chunk(known).unwrap();
    let mut row = format!("{mode}\t{}", u8::from(obvious));
    let (y, x) = (grid.y as usize, grid.x as usize);
    pile(&mut row, "floor", &chunk.objects, chunk.squares[y][x].obj);
    pile(
        &mut row,
        "known",
        &remembered.objects,
        remembered.squares[y][x].obj,
    );
    row.push_str("\tremembered");
    for i in 1..remembered.obj_max {
        if let Some(obj) = remembered.object(ObjectId(i)) {
            write!(
                row,
                ",{i}:{}:{}",
                obj.tval,
                u8::from(i32::from(obj.notice) & i32::from(OBJ_NOTICE_IMAGINED) != 0)
            )
            .unwrap();
        }
    }
    let camouflaged = if mode == 13 {
        let mimic = chunk.monsters[1].as_ref().unwrap();
        i32::from(flag_has(&mimic.mflag, mimic.mflag.len(), MFLAG_CAMOUFLAGE))
    } else {
        -1
    };
    let count = messages_num(&character.messages);
    write!(
        row,
        "\t{camouflaged}\t{}\t{count}",
        character.rng.randint0(100_000)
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
fn projections_onto_floor_objects_match_the_pinned_c() {
    let user = std::env::temp_dir().join(format!(
        "angband-project-objects-{}-{}",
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
    let mut rows = include_str!("../../../parity/tests/fixtures/project-objects.tsv").lines();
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
