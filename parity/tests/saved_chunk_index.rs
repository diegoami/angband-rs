use std::ffi::CString;
use std::fmt::Write;

use angband::cave::cave_new;
use angband::gen::chunk::{chunk_find_name, chunk_list_add, chunk_list_remove, chunk_write};
use angband::types::state::{ChunkList, GameData, GameState};

fn capture_index(data: &GameData, output: &mut String) {
    let mut state = GameState::default();
    let mut list = ChunkList::default();
    let names = [
        "Town", "A", "B", "Town", "C", "D", "E", "F", "G", "H", "Town", "J",
    ];
    let mut chunks = Vec::new();
    for (index, name) in names.into_iter().enumerate() {
        let id = cave_new(data, &mut state, 1, 1).unwrap();
        let chunk = state.chunk_mut(id).unwrap();
        chunk.name = Some(name.to_owned());
        chunk.depth = i32::try_from(index + 1).unwrap();
        chunk_list_add(&mut list, id);
        chunks.push(id);
    }
    let steps = [
        ("find", "J"),
        ("find", "town"),
        ("find", "Town"),
        ("remove", "Town"),
        ("retained", ""),
        ("find", "Town"),
        ("remove", "E"),
        ("find", "E"),
        ("remove", "Town"),
        ("find", "Town"),
        ("remove", "Town"),
        ("find", "Town"),
        ("remove", "Town"),
        ("find", "J"),
    ];
    for (action, name) in steps {
        let input = CString::new(name).unwrap();
        match action {
            "find" => {
                let depth = chunk_find_name(&list, &state, Some(&input))
                    .and_then(|id| state.chunk(id))
                    .map_or(0, |chunk| chunk.depth);
                writeln!(output, "find\t{name}\t{depth}").unwrap();
            }
            "remove" => {
                let removed = chunk_list_remove(&mut list, &state, Some(&input));
                writeln!(output, "remove\t{name}\t{}", u8::from(removed)).unwrap();
            }
            "retained" => {
                let first = state.chunk(chunks[0]).unwrap();
                writeln!(output, "retained\t{}", first.depth).unwrap();
            }
            _ => unreachable!(),
        }
    }
    assert_eq!(chunk_find_name(&list, &state, None), None);
    assert!(!chunk_list_remove(&mut list, &state, None));
}

fn capture_write(data: &GameData, output: &mut String, index: i32, height: i32, width: i32) {
    let mut state = GameState {
        turn: 10 + index,
        ..GameState::default()
    };
    let id = cave_new(data, &mut state, height, width).unwrap();
    let source = state.chunk_mut(id).unwrap();
    source.depth = 8;
    source.name = Some("Source".to_owned());
    source.good_item = true;
    source.feat_count[1] = 9;
    for (y, row) in source.squares.iter_mut().enumerate() {
        for (x, square) in row.iter_mut().enumerate() {
            let cell = x + y * width as usize + index as usize;
            square.feat = (1 + cell % 20) as u8;
            for (position, flag) in square.info.iter_mut().enumerate() {
                *flag = ((65 + cell + 7 * position) % 251) as u8;
            }
            square.light = 2;
            square.mon = -1;
        }
    }
    state.turn = 20 + index;
    let snapshot = chunk_write(data, &mut state, id).unwrap();
    assert_ne!(id, snapshot);
    let saved = state.chunk(snapshot).unwrap();
    writeln!(
        output,
        "write\t{index}\t{}\t{}\t{}\t{}\t{}\t{}",
        saved.height,
        saved.width,
        saved.turn,
        saved.depth,
        u8::from(saved.name.is_some()),
        u8::from(saved.good_item),
    )
    .unwrap();
    writeln!(output, "count\t{}", saved.feat_count[1]).unwrap();
    for (y, row) in saved.squares.iter().enumerate() {
        for (x, square) in row.iter().enumerate() {
            write!(output, "square\t{x}\t{y}\t{}\t", square.feat).unwrap();
            for flag in square.info {
                write!(output, "{flag:02x}").unwrap();
            }
            writeln!(output, "\t{}\t{}", square.light, square.mon).unwrap();
        }
    }
    state.chunk_mut(snapshot).unwrap().squares[0][0].feat = 0;
    assert_eq!(
        state.chunk(id).unwrap().squares[0][0].feat,
        (1 + index) as u8
    );
}

#[test]
fn saved_chunk_terrain_and_index_match_pinned_c() {
    let data = GameData::default();
    let mut output = String::new();
    capture_index(&data, &mut output);
    for (index, height, width) in [(0, 1, 1), (1, 3, 5), (2, 5, 4)] {
        capture_write(&data, &mut output, index, height, width);
    }
    assert_eq!(output, include_str!("fixtures/saved-chunk-index.tsv"));
}
