use std::fmt::Write;

use angband::base::types::loc;
use angband::base::util::Log;
use angband::cave::cave_new;
use angband::gen::chunk::{chunk_copy, chunk_validate_objects};
use angband::mon::types::{Monster, MonsterGroup};
use angband::obj::types::Object;
use angband::player::types::Player;
use angband::types::cave::Chunk;
use angband::types::misc::{Loc, MonsterId, MonsterRaceId, ObjectId, TRF_SIZE};
use angband::types::state::{GameData, GameState};
use angband::types::trap::Trap;

struct TestLog;
impl Log for TestLog {}

fn add_monster(chunk: &mut Chunk<Object, Monster>, slot: i16, race: u32, grid: Loc, group: i32) {
    let mut monster = Monster {
        midx: i32::from(slot),
        grid,
        hp: 10 + slot,
        race: Some(MonsterRaceId(race)),
        ..Monster::default()
    };
    monster.group_info[0].index = group;
    chunk.squares[grid.y as usize][grid.x as usize].mon = slot;
    chunk.monsters[slot as usize] = Some(monster);
}

fn add_object(chunk: &mut Chunk<Object, Monster>, slot: u16, grid: Loc) -> &mut Object {
    chunk.objects[usize::from(slot)].insert(Object {
        oidx: slot,
        tval: 5 + slot as u8,
        grid,
        ..Object::default()
    })
}

fn fill_source(source: &mut Chunk<Object, Monster>, rich: bool) {
    for (y, row) in source.squares.iter_mut().enumerate() {
        for (x, square) in row.iter_mut().enumerate() {
            square.feat = (1 + x + y * source.width as usize) as u8;
            square.info[0] = (9 + x + y) as u8;
        }
    }
    source.feat_count[1] = 5;
    source.feat_count[3] = 2;
    source.obj_rating = 15;
    source.mon_rating = 25;
    source.good_item = true;
    if !rich {
        return;
    }

    source.squares[0][2].mon = -1;
    source.mon_max = 4;
    source.mon_cnt = 2;
    source.num_repro = 3;
    add_monster(source, 1, 1, loc(0, 2), 1);
    add_monster(source, 3, 3, loc(3, 2), 1);
    source.monster_groups[1] = Some(MonsterGroup {
        index: 1,
        leader: 1,
        member_list: vec![MonsterId(1), MonsterId(3)],
    });

    add_object(source, 1, loc(1, 1)).next = Some(ObjectId(2));
    let mimic = add_object(source, 2, loc(1, 1));
    mimic.prev = Some(ObjectId(1));
    mimic.mimicking_m_idx = 3;
    source.squares[1][1].obj = Some(ObjectId(1));
    source.monsters[3].as_mut().unwrap().mimicked_obj = Some(ObjectId(2));

    let held = add_object(source, 3, loc(0, 0));
    held.next = Some(ObjectId(4));
    held.held_m_idx = 1;
    let tail = add_object(source, 4, loc(0, 0));
    tail.prev = Some(ObjectId(3));
    tail.held_m_idx = 1;
    source.monsters[1].as_mut().unwrap().held_obj = Some(ObjectId(3));

    let grid = loc(2, 1);
    source.squares[1][2].trap = Some(Box::new(Trap {
        t_idx: 8,
        kind: None,
        next: Some(Box::new(Trap {
            t_idx: 9,
            kind: None,
            next: None,
            grid,
            power: 1,
            timeout: 6,
            flags: [0; TRF_SIZE],
        })),
        grid,
        power: 2,
        timeout: 4,
        flags: [0; TRF_SIZE],
    }));
}

fn fill_destination(dest: &mut Chunk<Object, Monster>, rich: bool) {
    dest.feat_count[1] = 2;
    dest.feat_count[3] = 5;
    dest.obj_rating = u32::MAX - 10;
    dest.mon_rating = u32::MAX - 10;
    if !rich {
        return;
    }
    dest.mon_max = 2;
    dest.mon_cnt = 1;
    dest.num_repro = 1;
    add_monster(dest, 1, 2, loc(1, 0), 3);
    dest.monster_groups[3] = Some(MonsterGroup {
        index: 3,
        leader: 1,
        member_list: vec![MonsterId(1)],
    });
    add_object(dest, 1, loc(2, 0));
    dest.squares[0][2].obj = Some(ObjectId(1));
}

fn print_chunk(output: &mut String, side: &str, chunk: &Chunk<Object, Monster>, groups: bool) {
    let object_id = |id: Option<ObjectId>| id.map_or(0, |id| id.0);
    writeln!(
        output,
        "chunk\t{side}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        chunk.width,
        chunk.height,
        chunk.obj_max,
        chunk.mon_max,
        chunk.mon_cnt,
        chunk.num_repro,
        chunk.obj_rating,
        chunk.mon_rating,
        u8::from(chunk.good_item),
        chunk.feat_count[1],
        chunk.feat_count[3],
    )
    .unwrap();
    for (y, row) in chunk.squares.iter().enumerate() {
        for (x, square) in row.iter().enumerate() {
            if square.feat == 0
                && square.info[0] == 0
                && square.mon == 0
                && square.obj.is_none()
                && square.trap.is_none()
            {
                continue;
            }
            write!(
                output,
                "square\t{side}\t{x}\t{y}\t{}\t{}\t{}\t{}",
                square.feat,
                square.info[0],
                square.mon,
                object_id(square.obj),
            )
            .unwrap();
            let mut next = square.trap.as_deref();
            while let Some(trap) = next {
                write!(
                    output,
                    "\t{},{},{},{},{}",
                    trap.t_idx, trap.grid.x, trap.grid.y, trap.power, trap.timeout
                )
                .unwrap();
                next = trap.next.as_deref();
            }
            output.push('\n');
        }
    }
    for object in chunk
        .objects
        .iter()
        .take(usize::from(chunk.obj_max))
        .flatten()
    {
        writeln!(
            output,
            "object\t{side}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            object.oidx,
            object_id(object.prev),
            object_id(object.next),
            object.tval,
            object.grid.x,
            object.grid.y,
            object.held_m_idx,
            object.mimicking_m_idx,
        )
        .unwrap();
    }
    for monster in chunk
        .monsters
        .iter()
        .take(usize::from(chunk.mon_max))
        .skip(1)
        .flatten()
    {
        let Some(race) = monster.race else { continue };
        writeln!(
            output,
            "monster\t{side}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            monster.midx,
            race.0,
            monster.grid.x,
            monster.grid.y,
            monster.hp,
            object_id(monster.held_obj),
            object_id(monster.mimicked_obj),
            monster.group_info[0].index,
        )
        .unwrap();
    }
    if groups {
        for group in chunk.monster_groups.iter().flatten() {
            write!(output, "group\t{side}\t{}\t{}", group.index, group.leader).unwrap();
            for id in &group.member_list {
                write!(output, "\t{}", id.0).unwrap();
            }
            output.push('\n');
        }
    }
}

#[test]
fn saved_chunk_copy_matches_the_pinned_c_entities_and_bounds() {
    let mut data = GameData::default();
    data.constants.level_monster_max = 32;
    let mut output = String::new();
    let cases = [
        (1, 2, 0, false, false),
        (2, 1, 1, true, true),
        (2, 2, 2, false, true),
        (1, 3, 3, false, true),
        (6, 1, 0, false, true),
    ];
    for (index, (y, x, rotate, reflect, rich)) in cases.into_iter().enumerate() {
        let mut state = GameState::default();
        let source = cave_new(&data, &mut state, 3, 4).unwrap();
        let dest = cave_new(&data, &mut state, 7, 8).unwrap();
        fill_source(state.chunk_mut(source).unwrap(), rich);
        fill_destination(state.chunk_mut(dest).unwrap(), rich);
        let mut player = Player {
            grid: loc(9, 9),
            ..Player::default()
        };
        let copied = chunk_copy(
            &data,
            &mut state,
            &mut TestLog,
            dest,
            Some(&mut player),
            source,
            y,
            x,
            rotate,
            reflect,
        );
        writeln!(
            output,
            "case\t{index}\t{}\t{}\t{}",
            u8::from(copied),
            player.grid.x,
            player.grid.y
        )
        .unwrap();
        let destination = state.chunk(dest).unwrap();
        chunk_validate_objects(destination);
        print_chunk(&mut output, "dest", destination, true);
        let original = state.chunk(source).unwrap();
        print_chunk(&mut output, "source", original, !copied);
        if copied {
            assert!(original.monster_groups.iter().all(Option::is_none));
        }
    }
    assert_eq!(output, include_str!("fixtures/saved-chunk-copy.tsv"));
}

#[test]
fn a_rotation_outside_the_destination_preserves_both_chunks() {
    let data = GameData::default();
    let mut state = GameState::default();
    let source = cave_new(&data, &mut state, 1, 3).unwrap();
    let dest = cave_new(&data, &mut state, 1, 3).unwrap();
    fill_source(state.chunk_mut(source).unwrap(), false);
    let mut before = String::new();
    print_chunk(&mut before, "source", state.chunk(source).unwrap(), true);
    print_chunk(&mut before, "dest", state.chunk(dest).unwrap(), true);
    assert!(!chunk_copy(
        &data,
        &mut state,
        &mut TestLog,
        dest,
        None,
        source,
        0,
        0,
        1,
        false
    ));
    let mut after = String::new();
    print_chunk(&mut after, "source", state.chunk(source).unwrap(), true);
    print_chunk(&mut after, "dest", state.chunk(dest).unwrap(), true);
    assert_eq!(before, after);
}
