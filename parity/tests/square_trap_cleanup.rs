use angband::base::types::loc;
use angband::cave::trap::square_free_trap;
use angband::cave::{cave_free, cave_new};
use angband::data::gamedata::{GameData, GameState};
use angband::types::misc::{Loc, TRF_SIZE};
use angband::types::trap::Trap;

fn trap_chain(length: usize, grid: Loc) -> Option<Box<Trap>> {
    let mut head = None;
    for _ in 0..length {
        head = Some(Box::new(Trap {
            t_idx: 0,
            kind: None,
            next: head,
            grid,
            power: 0,
            timeout: 0,
            flags: [0; TRF_SIZE],
        }));
    }
    head
}

fn chain_length(mut head: Option<&Trap>) -> usize {
    let mut count = 0;
    while let Some(trap) = head {
        count += 1;
        head = trap.next.as_deref();
    }
    count
}

#[test]
fn direct_and_cave_cleanup_release_the_same_traps_as_pinned_c() {
    let data = GameData::default();
    let mut state = GameState::default();
    let mut rows = include_str!("fixtures/square-trap-cleanup.tsv").lines();
    assert_eq!(
        rows.next(),
        Some("left\tright\troute\tleft_remaining\tright_remaining\tchunk_released")
    );
    assert_eq!(rows.clone().count(), 12);
    for row in rows {
        let fields: Vec<usize> = row
            .split('\t')
            .map(|value| value.parse().unwrap())
            .collect();
        let &[left, right, route, left_remaining, right_remaining, released] = fields.as_slice()
        else {
            panic!("invalid oracle row {row}");
        };
        let chunk = cave_new(&data, &mut state, 1, 2).unwrap();
        let squares = &mut state.chunk_mut(chunk).unwrap().squares;
        squares[0][0].trap = trap_chain(left, loc(0, 0));
        squares[0][1].trap = trap_chain(right, loc(1, 0));
        match route {
            0 | 1 => square_free_trap(state.chunk_mut(chunk).unwrap(), loc(route as i32, 0)),
            2 => cave_free(&mut state, None, chunk),
            _ => panic!("invalid oracle route {route}"),
        }
        let remaining = state.chunk(chunk);
        assert_eq!(usize::from(remaining.is_none()), released, "{row}");
        let actual = remaining.map_or([0, 0], |chunk| {
            std::array::from_fn(|x| chain_length(chunk.squares[0][x].trap.as_deref()))
        });
        assert_eq!(actual, [left_remaining, right_remaining], "{row}");
        if remaining.is_some() {
            cave_free(&mut state, None, chunk);
        }
    }
}

#[test]
fn cave_cleanup_releases_a_long_trap_chain_on_a_small_stack() {
    std::thread::Builder::new()
        .stack_size(128 * 1024)
        .spawn(|| {
            let mut state = GameState::default();
            let chunk = cave_new(&GameData::default(), &mut state, 1, 1).unwrap();
            state.chunk_mut(chunk).unwrap().squares[0][0].trap = trap_chain(20_000, loc(0, 0));
            cave_free(&mut state, None, chunk);
            assert!(state.chunk(chunk).is_none());
        })
        .unwrap()
        .join()
        .unwrap();
}
