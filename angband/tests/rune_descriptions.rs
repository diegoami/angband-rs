use angband::obj::knowledge::{rune_desc, Rune, RuneVariety};
use angband::obj::types::Curse;
use angband::types::state::{GameData, GameState};
use std::ffi::CStr;
use std::io::Write;

#[test]
fn rune_descriptions_match_pinned_c() {
    use RuneVariety::{Brand, Combat, Curse as CurseRune, Flag, Modifier, Resistance, Slay};

    let mut game_data = GameData::default();
    game_data.curses.records = vec![
        Curse::default(),
        Curse {
            desc: Some(c"changes a separate record".to_owned()),
            ..Curse::default()
        },
        Curse {
            desc: Some(c"temporarily reduces power".to_owned()),
            ..Curse::default()
        },
    ];
    let runes: [(RuneVariety, i32, Option<&CStr>); 12] = [
        (Combat, 0, Some(c"armor")),
        (Combat, 1, Some(c"hit")),
        (Combat, 2, Some(c"damage")),
        (Combat, 3, Some(c"unknown")),
        (Modifier, 0, Some(c"agility")),
        (Resistance, 0, Some(c"cold")),
        (Brand, 1, Some(c"frost")),
        (Slay, 1, Some(c"insects")),
        (CurseRune, 2, Some(c"test curse")),
        (Flag, 1, Some(c"steady balance")),
        (Modifier, 1, None),
        (CurseRune, 0, Some(c"missing description")),
    ];
    let game_state = GameState {
        runes: runes
            .into_iter()
            .map(|(variety, index, name)| Rune {
                variety,
                index,
                note: 0,
                name: name.map(CStr::to_owned),
            })
            .collect(),
        ..GameState::default()
    };

    let mut actual = Vec::new();
    for i in 0..game_state.runes.len() {
        write!(actual, "{i}\t").unwrap();
        let description = rune_desc(&game_data, &game_state, i);
        actual.extend_from_slice(description.as_deref().map_or(b"<none>", CStr::to_bytes));
        actual.push(b'\n');
    }
    assert_eq!(
        actual,
        include_bytes!("../../parity/tests/fixtures/rune-descriptions.tsv")
    );
    assert_eq!(rune_desc(&game_data, &game_state, runes.len()), None);
}
