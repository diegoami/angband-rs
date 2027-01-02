use std::ffi::{CStr, CString};
use std::fmt::Write;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use angband::base::rand::rand_state_init;
use angband::base::util::Log;
use angband::cave::{cave_new, list_object};
use angband::game::message::{
    message_count, message_str, message_type, messages_init, messages_num,
};
use angband::game::paths::Paths;
use angband::list::mon_temp_flags::MFLAG_AWARE;
use angband::list::mon_timed::MON_TMD_SLEEP;
use angband::list::player_timed::{TMD_ATT_RUN, TMD_BLIND};
use angband::list::terrain::{FEAT_FLOOR, FEAT_PERM};
use angband::list::tvals::{TV_FOOD, TV_GOLD};
use angband::mon::lore::get_lore;
use angband::mon::msg::show_monster_messages;
use angband::mon::types::Monster;
use angband::mon::util::{lookup_monster, steal_monster_item, MonsterTransition};
use angband::obj::make::object_prep;
use angband::obj::pile::pile_insert_end;
use angband::obj::types::Object;
use angband::obj::util::{lookup_kind, lookup_sval};
use angband::player::calcs::PlayerDisplay;
use angband::player::timed::LivePlayerTimedHooks;
use angband::player::types::{ChunkId, SKILL_STEALTH};
use angband::types::misc::{Aspect, Loc, MonsterId, MonsterRaceId, ObjectId};
use angband::types::state::Ui;
use angband::types::target::Target;
use angband_headless::stock_birth::{create_stock_character, StockBirth, StockCharacter};

const SIDE: usize = 40;

struct TestLog;
impl Log for TestLog {}

struct TestUi;
impl Ui for TestUi {}

fn add_monster(character: &mut StockCharacter, cave: ChunkId, midx: usize, name: &CStr, grid: Loc) {
    let data = &character.data;
    let found = lookup_monster(&data.monsters.records, Some(name)).unwrap();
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
        hp: 20,
        maxhp: 20,
        mspeed: found.speed as u8,
        ..Monster::default()
    });
    chunk.squares[grid.y as usize][grid.x as usize].mon = midx as i16;
    chunk.mon_max = midx as u16 + 1;
    chunk.mon_cnt += 1;
}

fn give(
    character: &mut StockCharacter,
    cave: ChunkId,
    midx: usize,
    tval: i32,
    name: &CStr,
    number: u8,
) -> ObjectId {
    let data = &character.data;
    let sval = lookup_sval(&data.object_kinds.records, tval, Some(name));
    let kind = lookup_kind(
        &data.object_kinds.records,
        &mut character.messages,
        &mut character.events,
        tval,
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
    let chunk = character.state.chunk(cave).unwrap();
    object.number = number;
    object.origin_race = chunk.monsters[midx].as_ref().unwrap().race;
    object.held_m_idx = midx as i16;
    let id = list_object(
        &mut character.state,
        &character.player,
        cave,
        &mut Some(object),
    )
    .unwrap();
    let chunk = character.state.chunk_mut(cave).unwrap();
    let holder = chunk.monsters[midx].as_mut().unwrap();
    pile_insert_end(&mut chunk.objects, &mut holder.held_obj, id);
    id
}

fn steal(mode: i32, paths: &Paths, character: &mut StockCharacter) -> String {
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

    let orc = mode == 4 || mode == 5;
    let name = if orc { c"cave orc" } else { c"kobold" };
    add_monster(character, cave, 1, name, Loc { x: 21, y: 20 });
    add_monster(
        character,
        cave,
        2,
        c"squint-eyed rogue",
        Loc { x: 22, y: 20 },
    );
    if mode != 0 && mode != 10 {
        if mode == 2 {
            let gold = give(character, cave, 1, TV_GOLD, c"copper", 1);
            let chunk = character.state.chunk_mut(cave).unwrap();
            chunk.objects[usize::from(gold.0)].as_mut().unwrap().pval = 50;
        } else {
            let id = give(character, cave, 1, TV_FOOD, c"Ration of Food", 2);
            let slays = character.data.slays.len();
            let chunk = character.state.chunk_mut(cave).unwrap();
            let object = chunk.objects[usize::from(id.0)].as_mut().unwrap();
            if mode == 3 {
                let kind =
                    &mut character.data.object_kinds.records[object.kind.unwrap().0 as usize];
                kind.aware = true;
                // `src/obj-ignore.h`: IGNORE_IF_AWARE.
                kind.ignore |= 0x01;
            }
            if mode == 13 {
                object.slays = (0..slays).map(|i| i != 0).collect();
            }
        }
    }
    if mode == 12 {
        give(character, cave, 2, TV_FOOD, c"Ration of Food", 1);
    }

    let player = &mut character.player;
    player.state.skills[SKILL_STEALTH] = match mode {
        5 => -10,
        4 => 12,
        _ => 30,
    };
    player.au = 100;
    if mode == 6 {
        player.timed[TMD_ATT_RUN as usize] = 10;
    }
    if mode == 7 {
        player.timed[TMD_BLIND as usize] = 5;
    }
    let chunk = character.state.chunk_mut(cave).unwrap();
    chunk.monsters[1].as_mut().unwrap().m_timed[MON_TMD_SLEEP as usize] = 100;

    messages_init(&mut character.messages);
    character.rng.state_i = 0;
    rand_state_init(&mut character.rng, 0x6712);
    character.rng.rand_quick = false;

    let map_is_visible = || true;
    let panel_contains = |_| true;
    let mut relocate = |_: &mut _, _: &mut _, _: &mut _, _: &mut _, _: &mut _, _, _, _| {
        panic!("theft relocated a monster")
    };
    let mut hooks = LivePlayerTimedHooks::for_timed_table(PlayerDisplay {
        character_generated: true,
        map_is_visible: &map_is_visible,
    });
    steal_monster_item(
        &mut MonsterTransition {
            data: &mut character.data,
            player: &mut character.player,
            rng: &mut character.rng,
            events: &mut character.events,
            state: &mut character.state,
            chunk: cave,
            monster: MonsterId(1),
            panel_contains: &panel_contains,
            relocate: &mut relocate,
        },
        paths,
        &mut character.messages,
        &mut character.commands,
        &mut Target::default(),
        &mut TestUi,
        &mut TestLog,
        &mut hooks,
        (mode >= 10).then_some(MonsterId(2)),
    );
    let mut queue = std::mem::take(&mut character.state.monster_messages);
    show_monster_messages(
        &character.data,
        &character.player,
        &mut character.messages,
        &mut character.events,
        &mut queue,
    );

    let race = character.state.chunk(cave).unwrap().monsters[1]
        .as_ref()
        .unwrap()
        .race
        .unwrap();
    let thefts = get_lore(&mut character.state.lore, race).unwrap().thefts;
    let player = &character.player;
    let chunk = character.state.chunk(cave).unwrap();
    let mut row = format!("{mode}\t{}\t{thefts}\tpack", player.au);
    let mut next = player.gear;
    while let Some(id) = next {
        let object = player.gear_object(id).unwrap();
        next = object.next;
        write!(row, ",{}:{}", object.tval, object.number).unwrap();
    }
    for (label, midx) in [("victim", 1), ("thief", 2)] {
        write!(row, "\t{label}").unwrap();
        let mut next = chunk.monsters[midx].as_ref().unwrap().held_obj;
        while let Some(id) = next {
            let object = chunk.object(id).unwrap();
            next = object.next;
            write!(
                row,
                ",{}:{}:{}:{}",
                object.oidx, object.tval, object.number, object.held_m_idx
            )
            .unwrap();
        }
    }
    row.push_str("\tlisted");
    for i in 1..chunk.obj_max {
        if let Some(object) = chunk.object(ObjectId(i)) {
            write!(row, ",{i}:{}:{}", object.tval, object.number).unwrap();
        }
    }
    let victim = chunk.monsters[1].as_ref().unwrap();
    let count = messages_num(&character.messages);
    write!(
        row,
        "\t{}\t{}\t{},{}\t{}\t{}\t{count}",
        victim.m_timed[MON_TMD_SLEEP as usize],
        u8::from(angband::base::bitflag::flag_has(
            &victim.mflag,
            victim.mflag.len(),
            MFLAG_AWARE
        )),
        player.grid.x,
        player.grid.y,
        player.timed[TMD_ATT_RUN as usize],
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
fn theft_from_monsters_matches_the_pinned_c() {
    let user = std::env::temp_dir().join(format!(
        "angband-monster-theft-{}-{}",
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
    let mut rows = include_str!("../../../parity/tests/fixtures/monster-theft.tsv").lines();
    for mode in (0..8).chain(10..14) {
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
        let row = steal(mode, &paths, &mut character);
        assert_eq!(Some(row.as_str()), rows.next(), "mode {mode}");
    }
    assert_eq!(rows.next(), None);
    std::fs::remove_dir_all(user).unwrap();
}
