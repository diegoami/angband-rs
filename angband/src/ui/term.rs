#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::color::COLOUR_WHITE;
use crate::types::misc::{Errr, Wchar};
use crate::types::state::GameState;
use crate::ui::terminals::TerminalLayout;
use crate::ui::types::{Term, TermWin, UiEvent};

const BLANK_ATTRIBUTE: i32 = COLOUR_WHITE as i32;
const BLANK_CHARACTER: Wchar = b' ' as Wchar;

fn active_terminal_mut(terminals: &mut crate::types::state::Terminals) -> Option<&mut Term> {
    terminals
        .windows
        .get_mut(terminals.active?.0)?
        .as_deref_mut()
}

/// Flush changed picture cells as contiguous rows of four-layer data.
/// Port of `src/ui-term.c:Term_fresh_row_pict:809-893`.
fn term_fresh_row_pict(terminal: &mut Term, row: usize, first: usize, last: usize) {
    refresh_picture_row(terminal, row, first, last, |_, _, _, changed| changed);
}

/// Redraw double-height tiles that overlap a changed adjacent row.
/// Port of `src/ui-term.c:Term_fresh_row_pict_dblh:901-1074`.
fn term_fresh_row_pict_dblh(
    terminal: &mut Term,
    row: usize,
    first: usize,
    last: usize,
    tile_height: u8,
    previous_drawn: &mut [bool],
) {
    let Some(double_height) = terminal.dblh_hook else {
        return;
    };
    let next_row = row + usize::from(tile_height);
    let next_row = (next_row < terminal.hgt as usize).then_some(next_row);
    previous_drawn[..first].fill(false);
    previous_drawn[last + 1..terminal.wid as usize].fill(false);
    refresh_picture_row(
        terminal,
        row,
        first,
        last,
        |screen, old, column, changed| {
            let draw = changed
                || double_height_overlap(
                    screen,
                    old,
                    row,
                    next_row,
                    column,
                    previous_drawn[column],
                    double_height,
                );
            previous_drawn[column] = draw;
            draw
        },
    );
}

fn double_height_overlap(
    screen: &TermWin,
    old: &TermWin,
    row: usize,
    next_row: Option<usize>,
    column: usize,
    previous_drawn: bool,
    double_height: fn(i32, Wchar) -> i32,
) -> bool {
    let is_double = |[attr, character, terrain, terrain_character]: [i32; 4]| {
        double_height(attr, character) != 0 || double_height(terrain, terrain_character) != 0
    };
    let current = screen_tile(screen, row, column);
    if previous_drawn && is_double(current) {
        return true;
    }
    let (previous_below, desired_below) = next_row.map_or((current, current), |below| {
        (
            screen_tile(old, below, column),
            screen_tile(screen, below, column),
        )
    });
    is_double(previous_below) && desired_below != previous_below
}

fn refresh_picture_row(
    terminal: &mut Term,
    row: usize,
    first: usize,
    last: usize,
    mut redraw: impl FnMut(&TermWin, &TermWin, usize, bool) -> bool,
) {
    let Some(screen) = terminal.scr.as_deref() else {
        return;
    };
    let draw = picture_run_output(terminal, row, screen);
    let Some(old) = terminal.old.as_deref_mut() else {
        return;
    };
    let mut pending = None;
    for column in first..=last {
        let values = screen_tile(screen, row, column);
        let changed = values != screen_tile(old, row, column);
        if !redraw(screen, old, column, changed) {
            if let Some(start) = pending.take() {
                draw(start, column);
            }
        } else {
            save_screen_tile(old, row, column, values);
            pending.get_or_insert(column);
        }
    }
    if let Some(start) = pending {
        draw(start, last + 1);
    }
}

/// Test whether any padding cell of a large tile changes on the new screen.
/// Port of `src/ui-term.c:is_padding_changed:1086-1114`.
fn is_padding_changed(
    terminal: &Term,
    row: usize,
    column: usize,
    tile_width: u8,
    tile_height: u8,
) -> bool {
    let (Some(screen), Some(old)) = (terminal.scr.as_deref(), terminal.old.as_deref()) else {
        return false;
    };
    padding_changed(
        screen,
        old,
        row,
        column,
        tile_width,
        tile_height,
        (terminal.wid as usize, terminal.hgt as usize),
    )
}

fn padding_changed(
    screen: &TermWin,
    old: &TermWin,
    row: usize,
    column: usize,
    tile_width: u8,
    tile_height: u8,
    (width, height): (usize, usize),
) -> bool {
    let right = (column + usize::from(tile_width)).min(width);
    let bottom = (row + usize::from(tile_height.max(1))).min(height);
    for y in row..bottom {
        let left = column + usize::from(y == row);
        for x in left..right {
            let values = screen_tile(screen, y, x);
            if values[0] == 255 && values != screen_tile(old, y, x) {
                return true;
            }
        }
    }
    false
}

fn screen_tile(screen: &TermWin, row: usize, column: usize) -> [i32; 4] {
    [
        screen.a[row][column],
        screen.c[row][column],
        screen.ta[row][column],
        screen.tc[row][column],
    ]
}

fn save_screen_tile(old: &mut TermWin, row: usize, column: usize, values: [i32; 4]) {
    [
        old.a[row][column],
        old.c[row][column],
        old.ta[row][column],
        old.tc[row][column],
    ] = values;
}

fn picture_run_output<'a>(
    terminal: &Term,
    row: usize,
    screen: &'a TermWin,
) -> impl Fn(usize, usize) + 'a {
    let picture = terminal.pict_hook;
    move |start, end| {
        if let Some(picture) = picture {
            picture(
                start as i32,
                row as i32,
                (end - start) as i32,
                Some(&screen.a[row][start..end]),
                Some(&screen.c[row][start..end]),
                Some(&screen.ta[row][start..end]),
                Some(&screen.tc[row][start..end]),
            );
        }
    }
}

fn text_run_output<'a>(
    terminal: &Term,
    row: usize,
    characters: &'a [Wchar],
) -> impl Fn(usize, usize, i32) + 'a {
    let (text, wipe, always_text) = (terminal.text_hook, terminal.wipe_hook, terminal.always_text);
    move |start, end, attribute| {
        let count = (end - start) as i32;
        if attribute != 0 || always_text {
            if let Some(text) = text {
                text(
                    start as i32,
                    row as i32,
                    count,
                    attribute,
                    Some(&characters[start..end]),
                );
            }
        } else if let Some(wipe) = wipe {
            wipe(start as i32, row as i32, count);
        }
    }
}

/// Refresh a row containing text, pictures, or large tile padding.
/// Port of `src/ui-term.c:Term_fresh_row_both:1122-1275`.
fn term_fresh_row_both(
    terminal: &mut Term,
    row: usize,
    first: usize,
    last: usize,
    layout: TerminalLayout,
) {
    refresh_mixed_row(terminal, row, first, last, layout, None);
}

/// Refresh a mixed row and update which columns the next row overlaps.
/// Port of `src/ui-term.c:Term_fresh_row_both_dblh:1285-1523`.
fn term_fresh_row_both_dblh(
    terminal: &mut Term,
    row: usize,
    first: usize,
    last: usize,
    layout: TerminalLayout,
    previous_drawn: &mut [bool],
) {
    refresh_mixed_row(terminal, row, first, last, layout, Some(previous_drawn));
}

fn refresh_mixed_row(
    terminal: &mut Term,
    row: usize,
    first: usize,
    last: usize,
    layout: TerminalLayout,
    mut previous_drawn: Option<&mut [bool]>,
) {
    let Some(screen) = terminal.scr.as_deref() else {
        return;
    };
    let draw_text = text_run_output(terminal, row, &screen.c[row]);
    let draw_picture = picture_run_output(terminal, row, screen);
    let Some(old) = terminal.old.as_deref_mut() else {
        return;
    };
    let (width, height) = (terminal.wid as usize, terminal.hgt as usize);
    let below = row + usize::from(layout.tile_height);
    let below = (below < height).then_some(below);
    if let Some(flags) = previous_drawn.as_deref_mut() {
        flags[..first].fill(false);
        flags[last + 1..width].fill(false);
    }

    let mut pending = None;
    for column in first..=last {
        let tile = screen_tile(screen, row, column);
        let attribute = tile[0];
        let picture = attribute & 0x80 != 0;
        let padding = attribute == 255;
        let previous = previous_drawn.as_deref().map(|flags| flags[column]);
        let overlap = terminal.dblh_hook.zip(previous);
        let draw = tile != screen_tile(old, row, column)
            || overlap.is_some_and(|(hook, previous)| {
                double_height_overlap(screen, old, row, below, column, previous, hook)
            })
            || (picture
                && !padding
                && padding_changed(
                    screen,
                    old,
                    row,
                    column,
                    layout.tile_width,
                    layout.tile_height,
                    (width, height),
                ));
        if let Some(flags) = previous_drawn.as_deref_mut() {
            flags[column] = draw;
        }
        if draw {
            save_screen_tile(old, row, column, tile);
        }
        if let Some((start, run_attribute)) =
            pending.filter(|&(_, run_attribute)| !draw || picture || run_attribute != attribute)
        {
            draw_text(start, column, run_attribute);
            pending = None;
        }
        if !draw {
            continue;
        }
        if picture {
            if !padding {
                draw_picture(column, column + 1);
            }
        } else {
            pending.get_or_insert((column, attribute));
        }
    }
    if let Some((start, attribute)) = pending {
        draw_text(start, last + 1, attribute);
    }
}

#[cfg(test)]
thread_local! {
    static PICTURE_TRACE: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

#[cfg(test)]
fn record_test_picture(
    x: i32,
    y: i32,
    count: i32,
    attrs: Option<&[i32]>,
    chars: Option<&[Wchar]>,
    terrain_attrs: Option<&[i32]>,
    terrain_chars: Option<&[Wchar]>,
) -> Errr {
    use std::fmt::Write;

    let layers = [
        attrs.unwrap(),
        chars.unwrap(),
        terrain_attrs.unwrap(),
        terrain_chars.unwrap(),
    ];
    assert!(layers.iter().all(|values| values.len() == count as usize));
    PICTURE_TRACE.with_borrow_mut(|calls| {
        write!(calls, "P\t{x}\t{y}\t{count}").unwrap();
        for i in 0..count as usize {
            let [a, c, ta, tc] = layers.map(|values| values[i]);
            write!(calls, "\t{a},{c},{ta},{tc}").unwrap();
        }
        calls.push('\n');
    });
    -1
}

#[cfg(test)]
fn picture_test_terminal(game: &GameState) -> Term {
    let mut term = Term::default();
    assert_eq!(term_init(game, Some(&mut term), 6, 4, 3), 0);
    term.pict_hook = Some(record_test_picture);
    term
}

#[cfg(test)]
fn seed_picture_screens(term: &mut Term) {
    for screen in [
        term.old.as_deref_mut().unwrap(),
        term.scr.as_deref_mut().unwrap(),
    ] {
        for row in 0..4 {
            for column in 0..6 {
                screen.a[row][column] = 1;
                screen.c[row][column] = i32::from(b'A') + column as i32;
                screen.ta[row][column] = 2;
                screen.tc[row][column] = i32::from(b'a') + column as i32;
            }
        }
    }
}

#[test]
fn terminal_picture_rows_and_padding_match_pinned_c() {
    use std::fmt::Write;

    let game = GameState::default();
    let mut actual = String::new();
    for (scenario, (start, end)) in [(0, 5), (1, 4), (0, 5), (5, 4)].into_iter().enumerate() {
        let mut term = picture_test_terminal(&game);
        seed_picture_screens(&mut term);
        if scenario != 2 {
            let screen = term.scr.as_deref_mut().unwrap();
            screen.a[2][0] = 3;
            screen.c[2][1] = '★' as Wchar;
            screen.ta[2][3] = 129;
            screen.tc[2][4] = i32::from(b'z');
            screen.a[2][5] = 255;
        }
        writeln!(actual, "C\t{scenario}").unwrap();
        term_fresh_row_pict(&mut term, 2, start, end);
        PICTURE_TRACE.with_borrow_mut(|calls| actual.push_str(&std::mem::take(calls)));
        let old = term.old.as_deref().unwrap();
        for column in 0..6 {
            let [a, c, ta, tc] = screen_tile(old, 2, column);
            writeln!(actual, "O\t{column}\t{a}\t{c}\t{ta}\t{tc}").unwrap();
        }
    }
    let padding = [
        ((0, 1), (0, 2), 0, true, (2, 1)),
        ((0, 1), (1, 1), 1, true, (1, 2)),
        ((1, 2), (2, 3), 2, true, (2, 2)),
        ((0, 2), (0, 3), 3, true, (2, 3)),
        ((0, 1), (0, 1), 0, true, (3, 2)),
        ((0, 1), (1, 1), 2, false, (1, 2)),
        ((3, 4), (3, 5), 1, true, (4, 4)),
        ((3, 5), (3, 5), 1, true, (4, 4)),
        ((0, 0), (2, 0), 0, true, (2, 2)),
        ((0, 0), (1, 0), 4, true, (2, 2)),
        ((0, 0), (0, 1), 0, true, (2, 0)),
    ];
    for (id, ((row, column), (changed_row, changed_col), layer, padding, (width, height))) in
        padding.into_iter().enumerate()
    {
        let mut term = picture_test_terminal(&game);
        let old = term.old.as_deref_mut().unwrap();
        old.a[changed_row][changed_col] = if layer == 0 { 254 } else { 255 };
        let screen = term.scr.as_deref_mut().unwrap();
        screen.a[changed_row][changed_col] = if padding { 255 } else { 1 };
        match layer {
            1 => screen.c[changed_row][changed_col] = 41,
            2 => screen.ta[changed_row][changed_col] = 42,
            3 => screen.tc[changed_row][changed_col] = 43,
            _ => {}
        }
        let changed = is_padding_changed(&term, row, column, width, height);
        writeln!(actual, "D\t{id}\t{}", u8::from(changed)).unwrap();
    }
    let expected = include_str!("../../../parity/tests/fixtures/terminal-picture-row.tsv");
    assert_eq!(actual, expected);
}

#[cfg(test)]
fn record_test_double_height(attr: i32, character: Wchar) -> i32 {
    use std::fmt::Write;

    PICTURE_TRACE.with_borrow_mut(|trace| writeln!(trace, "H\t{attr}\t{character}").unwrap());
    if attr < 140 {
        0
    } else if attr & 1 != 0 {
        -1
    } else {
        1
    }
}

#[test]
fn double_height_picture_rows_match_pinned_c() {
    use std::fmt::Write;

    let game = GameState::default();
    let mut trace = String::new();
    for (scenario, (row, first, last, height)) in [
        (1, 1, 5, 1u8),
        (1, 1, 4, 1),
        (1, 1, 5, 2),
        (3, 1, 5, 2),
        (1, 4, 3, 1),
    ]
    .into_iter()
    .enumerate()
    {
        let mut terminal = picture_test_terminal(&game);
        seed_picture_screens(&mut terminal);
        terminal.dblh_hook = Some(record_test_double_height);
        let old = terminal.old.as_deref_mut().unwrap();
        let screen = terminal.scr.as_deref_mut().unwrap();
        let mut previous = [true, true, true, false, true, true];
        match scenario {
            0 => {
                screen.a[row][1] = 3;
                screen.c[row][2] = '★' as Wchar;
                screen.ta[row][4] = 131;
            }
            1 => {
                old.a[row][1] = 140;
                screen.a[row][1] = 140;
                old.ta[row][2] = 141;
                screen.ta[row][2] = 141;
                old.a[row][3] = 142;
                screen.a[row][3] = 142;
            }
            2 => {
                let next_row = row + usize::from(height);
                old.ta[next_row][1] = 142;
                screen.a[next_row][2] = 144;
                old.a[next_row][3] = 143;
                screen.a[next_row][3] = 143;
                screen.c[next_row][3] = i32::from(b'z');
                old.a[row + 1][4] = 145;
            }
            3 => {
                old.a[row][1] = 140;
                screen.a[row][1] = 140;
                previous[1] = false;
                old.ta[row][2] = 141;
                screen.ta[row][2] = 141;
                screen.tc[row][5] = i32::from(b'z');
            }
            _ => {}
        }
        writeln!(trace, "C\t{scenario}").unwrap();
        term_fresh_row_pict_dblh(&mut terminal, row, first, last, height, &mut previous);
        PICTURE_TRACE.with_borrow_mut(|calls| trace.push_str(&std::mem::take(calls)));
        let old = terminal.old.as_deref().unwrap();
        for (column, drawn) in previous.into_iter().enumerate() {
            let [a, c, ta, tc] = screen_tile(old, row, column);
            writeln!(
                trace,
                "O\t{column}\t{}\t{a}\t{c}\t{ta}\t{tc}",
                u8::from(drawn)
            )
            .unwrap();
        }
    }
    assert_eq!(
        trace,
        include_str!("../../../parity/tests/fixtures/terminal-double-height-picture.tsv")
    );
}

#[test]
fn mixed_terminal_rows_match_pinned_c() {
    use std::fmt::Write;

    fn text(x: i32, y: i32, count: i32, attr: i32, characters: Option<&[Wchar]>) -> Errr {
        let characters = characters.unwrap();
        assert_eq!(characters.len(), count as usize);
        PICTURE_TRACE.with_borrow_mut(|trace| {
            write!(trace, "T\t{x}\t{y}\t{count}\t{attr}").unwrap();
            for character in characters {
                write!(trace, "\t{character}").unwrap();
            }
            trace.push('\n');
        });
        -1
    }

    fn wipe(x: i32, y: i32, count: i32) -> Errr {
        PICTURE_TRACE.with_borrow_mut(|trace| writeln!(trace, "W\t{x}\t{y}\t{count}").unwrap());
        -1
    }

    let game = GameState::default();
    let mut trace = String::new();
    let layout = TerminalLayout {
        tile_width: 2,
        tile_height: 2,
        ..TerminalLayout::default()
    };
    for (scenario, (row, first, last, tall, always_text)) in [
        (1, 0, 5, false, false),
        (1, 1, 4, false, true),
        (1, 0, 5, false, false),
        (1, 1, 5, true, false),
        (1, 0, 4, true, false),
        (3, 1, 5, true, true),
        (1, 4, 3, true, false),
    ]
    .into_iter()
    .enumerate()
    {
        let mut terminal = picture_test_terminal(&game);
        seed_picture_screens(&mut terminal);
        terminal.text_hook = Some(text);
        terminal.wipe_hook = Some(wipe);
        terminal.dblh_hook = Some(record_test_double_height);
        terminal.always_text = always_text;
        let old = terminal.old.as_deref_mut().unwrap();
        let screen = terminal.scr.as_deref_mut().unwrap();
        let mut previous = [true, true, true, false, true, true];
        match scenario {
            0 | 1 => {
                screen.a[row].copy_from_slice(&[0, 0, 3, 3, 140, 255]);
                screen.c[row][2] = '★' as Wchar;
            }
            2 => {
                screen.a[row][0] = 3;
                old.a[row][1] = 140;
                screen.a[row][1] = 140;
                old.a[row + 1][2] = 255;
                screen.a[row + 1][2] = 255;
                screen.ta[row + 1][2] = 142;
                old.a[row][4] = 255;
                screen.a[row][4] = 255;
            }
            3 => {
                old.a[row][1] = 140;
                screen.a[row][1] = 140;
                old.ta[row + 2][3] = 141;
                old.a[row + 1][4] = 145;
                screen.a[row][4] = 0;
                screen.a[row][5] = 0;
            }
            4 => {
                old.a[row][3] = 140;
                screen.a[row][3] = 140;
                old.a[row][4] = 255;
                screen.a[row][4] = 255;
                screen.c[row][4] = '★' as Wchar;
            }
            5 => {
                old.a[row][1] = 140;
                screen.a[row][1] = 140;
                previous[1] = false;
                old.ta[row][2] = 141;
                screen.ta[row][2] = 141;
                screen.a[row][4] = 0;
                screen.a[row][5] = 0;
            }
            _ => {}
        }
        writeln!(trace, "C\t{scenario}").unwrap();
        if tall {
            term_fresh_row_both_dblh(&mut terminal, row, first, last, layout, &mut previous);
        } else {
            term_fresh_row_both(&mut terminal, row, first, last, layout);
        }
        PICTURE_TRACE.with_borrow_mut(|calls| trace.push_str(&std::mem::take(calls)));
        let old = terminal.old.as_deref().unwrap();
        for (column, drawn) in previous.into_iter().enumerate() {
            let flag = if tall { i32::from(drawn) } else { -1 };
            let [a, c, ta, tc] = screen_tile(old, row, column);
            writeln!(trace, "O\t{column}\t{flag}\t{a}\t{c}\t{ta}\t{tc}").unwrap();
        }
    }
    assert_eq!(
        trace,
        include_str!("../../../parity/tests/fixtures/terminal-mixed-rows.tsv")
    );
}

#[test]
fn terminal_clearing_operations_match_pinned_c() {
    use crate::types::state::Terminals;
    use crate::ui::terminals::TerminalId;
    use crate::ui::types::TermWin;

    const WIDTH: usize = 4;
    const HEIGHT: usize = 2;
    let fixture = include_str!("../../../parity/tests/fixtures/terminal-clearing.tsv");
    let mut cases = 0;
    for row in fixture.lines().skip(1) {
        let fields: Vec<i32> = row
            .split('\t')
            .map(|value| value.parse().unwrap())
            .collect();
        let [clear, x, y, count, expected @ ..] = fields.as_slice() else {
            panic!("invalid fixture row {row}");
        };
        let mut screen = TermWin {
            cu: true,
            cv: true,
            cx: 2,
            cy: 1,
            cnx: 3,
            cny: 4,
            a: vec![vec![0; WIDTH]; HEIGHT],
            c: vec![vec![0; WIDTH]; HEIGHT],
            ta: vec![vec![0; WIDTH]; HEIGHT],
            tc: vec![vec![0; WIDTH]; HEIGHT],
            ..TermWin::default()
        };
        for row in 0..HEIGHT {
            for col in 0..WIDTH {
                let offset = (row * WIDTH + col) as i32;
                let coordinate_sum = (row + col) as i32;
                (screen.a[row][col], screen.c[row][col]) = if col == 1 {
                    (BLANK_ATTRIBUTE, BLANK_CHARACTER)
                } else {
                    (4 + coordinate_sum, i32::from(b'A') + offset)
                };
                screen.ta[row][col] = 10 + coordinate_sum;
                screen.tc[row][col] = i32::from(b'a') + offset;
            }
        }
        let terminal = Term {
            wid: WIDTH as i32,
            hgt: HEIGHT as i32,
            old: Some(Box::new(TermWin {
                a: vec![vec![42; WIDTH]; HEIGHT],
                ..TermWin::default()
            })),
            scr: Some(Box::new(screen)),
            x1: vec![WIDTH as i32; HEIGHT],
            x2: vec![-1; HEIGHT],
            y1: HEIGHT as i32,
            y2: -1,
            ..Term::default()
        };
        let mut terminals = Terminals {
            active: Some(TerminalId(0)),
            ..Terminals::default()
        };
        terminals.windows[0] = Some(Box::new(terminal));
        let result = if *clear == 1 {
            term_clear(&mut terminals)
        } else {
            term_erase(&mut terminals, *x, *y, *count)
        };
        let terminal = terminals.windows[0].as_deref().unwrap();
        let screen = terminal.scr.as_deref().unwrap();
        let mut actual = vec![
            result,
            screen.cx,
            screen.cy,
            i32::from(screen.cu),
            i32::from(screen.cv),
            screen.cnx,
            screen.cny,
            terminal.y1,
            terminal.y2,
            i32::from(terminal.total_erase),
            terminal.old.as_deref().unwrap().a[0][0],
        ];
        for row in 0..HEIGHT {
            actual.extend([terminal.x1[row], terminal.x2[row]]);
            for col in 0..WIDTH {
                actual.extend([
                    screen.a[row][col],
                    screen.c[row][col],
                    screen.ta[row][col],
                    screen.tc[row][col],
                ]);
            }
        }
        assert_eq!(actual, expected, "{row}");
        cases += 1;
    }
    assert_eq!(cases, 10);
}

/// Clear the active terminal's requested screen and mark its rows dirty.
/// Port of `src/ui-term.c:Term_clear:2390-2430`.
pub fn term_clear(terminals: &mut crate::types::state::Terminals) -> Errr {
    let Some(terminal) = active_terminal_mut(terminals) else {
        return -1;
    };
    let (Ok(width), Ok(height), Some(screen)) = (
        usize::try_from(terminal.wid),
        usize::try_from(terminal.hgt),
        terminal.scr.as_mut(),
    ) else {
        return -1;
    };
    let layers = [
        (&mut screen.a, BLANK_ATTRIBUTE),
        (&mut screen.c, BLANK_CHARACTER),
        (&mut screen.ta, 0),
        (&mut screen.tc, 0),
    ];
    if terminal.x1.len() < height
        || terminal.x2.len() < height
        || layers.iter().any(|(rows, _)| {
            rows.len() < height || rows[..height].iter().any(|row| row.len() < width)
        })
    {
        return -1;
    }
    for (rows, blank) in layers {
        for row in &mut rows[..height] {
            row[..width].fill(blank);
        }
    }
    screen.cu = false;
    (screen.cx, screen.cy) = (0, 0);
    terminal.x1[..height].fill(0);
    terminal.x2[..height].fill(terminal.wid - 1);
    (terminal.y1, terminal.y2) = (0, terminal.hgt - 1);
    0
}

/// Erase changed foreground cells in a row of the requested screen.
/// Port of `src/ui-term.c:Term_erase:2320-2384`.
pub fn term_erase(terminals: &mut crate::types::state::Terminals, x: i32, y: i32, n: i32) -> Errr {
    let Some(terminal) = active_terminal_mut(terminals) else {
        return -1;
    };
    if term_gotoxy(terminal, x, y) != 0 {
        return -1;
    }
    let count = n.clamp(0, terminal.wid - x);
    if count == 0 {
        return 0;
    }
    let row = y as usize;
    let start = x as usize;
    let end = start + count as usize;
    let screen = terminal
        .scr
        .as_mut()
        .expect("cursor moved on the requested screen");
    let layers = [&mut screen.a, &mut screen.c, &mut screen.ta, &mut screen.tc];
    if row >= terminal.x1.len()
        || row >= terminal.x2.len()
        || layers
            .iter()
            .any(|rows| rows.get(row).is_none_or(|row| row.len() < end))
    {
        return -1;
    }
    let [attributes, characters, terrain_attributes, terrain_characters] =
        layers.map(|rows| &mut rows[row][start..end]);
    let mut dirty: Option<(i32, i32)> = None;
    for (offset, attribute) in attributes.iter_mut().enumerate() {
        if *attribute == BLANK_ATTRIBUTE && characters[offset] == BLANK_CHARACTER {
            continue;
        }
        *attribute = BLANK_ATTRIBUTE;
        characters[offset] = BLANK_CHARACTER;
        terrain_attributes[offset] = 0;
        terrain_characters[offset] = 0;
        let column = x + offset as i32;
        let first = dirty.map_or(column, |(first, _)| first);
        dirty = Some((first, column));
    }
    if let Some((first, last)) = dirty {
        mark_requested_range(terminal, row, first, last);
    }
    0
}

fn mark_requested_range(terminal: &mut Term, row: usize, first: i32, last: i32) {
    terminal.x1[row] = terminal.x1[row].min(first);
    terminal.x2[row] = terminal.x2[row].max(last);
    terminal.y1 = terminal.y1.min(row as i32);
    terminal.y2 = terminal.y2.max(row as i32);
}

/// Convert and queue a multibyte string at the requested screen's cursor.
/// Port of `src/ui-term.c:Term_addstr:2185-2230`.
pub fn term_addstr(
    terminals: &mut crate::types::state::Terminals,
    hooks: &crate::base::util::TextHooks,
    n: i32,
    a: i32,
    buf: Option<&std::ffi::CStr>,
) -> Errr {
    use crate::base::util::text_mbstowcs;

    let (Some(terminal), Some(buf)) = (active_terminal_mut(terminals), buf) else {
        return -1;
    };
    let Some(screen) = terminal.scr.as_deref() else {
        return -1;
    };
    let (x, y) = (screen.cx, screen.cy);
    if screen.cu
        || terminal.wid <= 0
        || !(0..=terminal.wid).contains(&x)
        || !(0..terminal.hgt).contains(&y)
    {
        return -1;
    }
    let remaining = terminal.wid - x;
    let mut s = [0; 1024];
    let converted = text_mbstowcs(hooks, Some(&mut s), buf, 1024);
    if converted > s.len() {
        return -1;
    }
    if converted == 0 {
        return 0;
    }

    let requested = if n < 0 {
        converted
    } else {
        converted.min(n as usize)
    };
    let written = requested.min(remaining as usize) as i32;
    let result = if requested >= remaining as usize {
        remaining
    } else {
        0
    };
    term_queue_chars(terminals, x, y, written, a, &s);
    let screen = active_terminal_mut(terminals)
        .and_then(|terminal| terminal.scr.as_deref_mut())
        .expect("the requested screen remains active after queuing text");
    screen.cx += written;
    if result != 0 {
        screen.cu = true;
    }
    result
}

#[test]
fn terminal_multibyte_strings_match_pinned_c() {
    use crate::base::util::TextHooks;
    use crate::types::state::Terminals;
    use crate::ui::terminals::TerminalId;
    use std::ffi::{CStr, CString};
    use std::fmt::Write;

    let mut actual = String::new();
    let game = GameState::default();
    let hooks = TextHooks::default();
    let mut bound = vec![b'L'; 1024];
    bound.push(0xff);
    let bound = CString::new(bound).unwrap();
    let cases: [(i32, i32, i32, bool, &CStr); 9] = [
        (7, 2, -1, false, c""),
        (7, 2, 0, false, c"ABC"),
        (7, 1, 2, false, c"AΩé"),
        (7, 4, -1, false, c"xyz"),
        (7, 5, -1, false, c"ABCDE"),
        (7, 1, -1, true, c"skip"),
        (7, 2, 0, false, c"A\xff"),
        (1026, 0, -1, false, &bound),
        (7, 3, -1, false, c"🙂"),
    ];
    for (id, (width, cursor, limit, unusable, input)) in cases.into_iter().enumerate() {
        let mut term = Box::new(Term::default());
        assert_eq!(term_init(&game, Some(&mut term), width, 2, 3), 0);
        let screen = term.scr.as_deref_mut().unwrap();
        screen.cx = cursor;
        screen.cy = 1;
        screen.cu = unusable;
        term.y1 = 2;
        term.y2 = -1;
        term.x1.fill(width);
        term.x2.fill(-1);
        for y in 0..2 {
            for x in 0..width as usize {
                screen.a[y][x] = 1;
                screen.c[y][x] = i32::from(b'a') + (x % 26) as i32;
                screen.ta[y][x] = 9;
                screen.tc[y][x] = i32::from(b't');
            }
        }
        let mut terminals = Terminals {
            active: Some(TerminalId(3)),
            ..Terminals::default()
        };
        terminals.windows[3] = Some(term);
        let result = term_addstr(&mut terminals, &hooks, limit, 5, Some(input));
        let repeat = if id == 3 {
            term_addstr(&mut terminals, &hooks, -1, 3, Some(c"next"))
        } else {
            -9
        };
        let term = terminals.windows[3].as_deref().unwrap();
        let screen = term.scr.as_deref().unwrap();
        writeln!(
            actual,
            "C\t{id}\t{result}\t{repeat}\t{}\t{}\t{}\t{}\t{}",
            screen.cx,
            screen.cy,
            u8::from(screen.cu),
            term.y1,
            term.y2
        )
        .unwrap();
        for y in 0..2 {
            writeln!(actual, "B\t{y}\t{}\t{}", term.x1[y], term.x2[y]).unwrap();
            for x in 0..width as usize {
                if width <= 7 || x < 3 || x >= width as usize - 4 {
                    writeln!(
                        actual,
                        "S\t{y}\t{x}\t{}\t{}\t{}\t{}",
                        screen.a[y][x], screen.c[y][x], screen.ta[y][x], screen.tc[y][x]
                    )
                    .unwrap();
                }
            }
        }
    }
    let expected = include_str!("../../../parity/tests/fixtures/terminal-multibyte-strings.tsv");
    assert_eq!(actual, expected);
}

/// Queue text and affected row bounds on the active requested screen.
/// Port of `src/ui-term.c:Term_queue_chars:751-794`.
pub fn term_queue_chars(
    terminals: &mut crate::types::state::Terminals,
    x: i32,
    y: i32,
    n: i32,
    attr: i32,
    s: &[Wchar],
) {
    let (Ok(start), Ok(row), Ok(count)) =
        (usize::try_from(x), usize::try_from(y), usize::try_from(n))
    else {
        return;
    };
    let (Some(text), Some(right)) = (s.get(..count), x.checked_add(n)) else {
        return;
    };
    let Some(terminal) = active_terminal_mut(terminals) else {
        return;
    };
    if y >= terminal.hgt
        || right > terminal.wid
        || row >= terminal.x1.len()
        || row >= terminal.x2.len()
    {
        return;
    }
    let Some(screen) = terminal.scr.as_mut() else {
        return;
    };
    let end = right as usize;
    let layers = [&mut screen.a, &mut screen.c, &mut screen.ta, &mut screen.tc];
    if layers
        .iter()
        .any(|rows| rows.get(row).is_none_or(|row| row.len() < end))
    {
        return;
    }
    let [attributes, characters, terrain_attributes, terrain_characters] =
        layers.map(|rows| &mut rows[row][start..end]);

    let mut dirty: Option<(i32, i32)> = None;
    for (offset, &character) in text.iter().enumerate() {
        if attributes[offset] == attr
            && characters[offset] == character
            && terrain_attributes[offset] == 0
            && terrain_characters[offset] == 0
        {
            continue;
        }
        attributes[offset] = attr;
        characters[offset] = character;
        terrain_attributes[offset] = 0;
        terrain_characters[offset] = 0;
        let column = x + offset as i32;
        let first = dirty.map_or(column, |(first, _)| first);
        dirty = Some((first, column));
    }
    if let Some((first, last)) = dirty {
        mark_requested_range(terminal, row, first, last);
    }
}

#[cfg(test)]
#[test]
fn queued_terminal_text_matches_pinned_c() {
    use crate::types::state::Terminals;
    use crate::ui::terminals::TerminalId;
    use std::fmt::Write as _;

    const WIDTH: usize = 5;
    const HEIGHT: usize = 3;
    let cases = [
        (0, 0, 2, "ABCD"),
        (0, 0, 2, "AZCD"),
        (1, 1, 2, "BCD"),
        (1, 1, 6, "BCDE"),
        (4, 2, 2, "Ω"),
        (0, 2, 3, ""),
        (0, 0, 2, "AXCYE"),
    ];
    let mut actual = String::from("case\ty1\ty2\tcx\tcy\tcu\tcv\trow0\trow1\trow2\n");
    let game = GameState::default();
    for (scenario, (x, y, attr, text)) in cases.into_iter().enumerate() {
        let mut term = Box::new(Term::default());
        assert_eq!(
            term_init(&game, Some(&mut term), WIDTH as i32, HEIGHT as i32, 3),
            0
        );
        let screen = term.scr.as_mut().unwrap();
        screen.cx = 1;
        screen.cy = 2;
        screen.cu = true;
        screen.cv = false;
        (term.y1, term.y2) = (HEIGHT as i32, -1);
        term.x1.fill(WIDTH as i32);
        term.x2.fill(-1);
        for row in 0..HEIGHT {
            for column in 0..WIDTH {
                screen.a[row][column] = 2;
                screen.c[row][column] = i32::from(b'A') + column as i32;
                screen.ta[row][column] = 0;
                screen.tc[row][column] = 0;
            }
        }
        if scenario == 2 {
            screen.ta[1][2] = 8;
            screen.tc[1][2] = i32::from(b't');
        }
        if scenario == 3 {
            (term.y1, term.y2) = (2, 2);
            (term.x1[2], term.x2[2]) = (4, 4);
        }
        let mut terminals = Terminals {
            active: Some(TerminalId(3)),
            ..Terminals::default()
        };
        terminals.windows[3] = Some(term);
        let text: Vec<Wchar> = text.chars().map(|glyph| glyph as Wchar).collect();

        term_queue_chars(&mut terminals, x, y, text.len() as i32, attr, &text);

        let term = terminals.windows[3].as_ref().unwrap();
        let screen = term.scr.as_ref().unwrap();
        write!(
            actual,
            "{scenario}\t{}\t{}\t{}\t{}\t{}\t{}",
            term.y1,
            term.y2,
            screen.cx,
            screen.cy,
            u8::from(screen.cu),
            u8::from(screen.cv),
        )
        .unwrap();
        for row in 0..HEIGHT {
            write!(actual, "\t{},{}", term.x1[row], term.x2[row]).unwrap();
            for column in 0..WIDTH {
                write!(
                    actual,
                    ";{},{},{},{}",
                    screen.a[row][column],
                    screen.c[row][column],
                    screen.ta[row][column],
                    screen.tc[row][column],
                )
                .unwrap();
            }
        }
        actual.push('\n');
    }
    assert_eq!(
        actual,
        include_str!("../../../parity/tests/fixtures/terminal-queue-text.tsv")
    );
}

/// Set the cursor visibility
/// Port of `src/ui-term.c:Term_set_cursor:2059-2069`.
pub fn term_set_cursor(term: &mut Term, v: bool) -> Errr {
    let Some(screen) = term.scr.as_mut() else {
        return -1;
    };
    let unchanged = screen.cv == v;
    screen.cv = v;
    i32::from(unchanged)
}

/// Place the cursor at a given location
///
/// Note -- "illegal" requests do not move the cursor.
/// Port of `src/ui-term.c:Term_gotoxy:2077-2095`.
pub fn term_gotoxy(term: &mut Term, x: i32, y: i32) -> Errr {
    if x < 0 || x >= term.wid || y < 0 || y >= term.hgt {
        return -1;
    }
    let Some(screen) = term.scr.as_mut() else {
        return -1;
    };
    (screen.cx, screen.cy) = (x, y);
    screen.cu = false;
    0
}

/// Extract the cursor visibility
/// Port of `src/ui-term.c:Term_get_cursor:2507-2514`.
pub fn term_get_cursor(term: &Term, v: &mut bool) -> Errr {
    let Some(screen) = term.scr.as_ref() else {
        return -1;
    };
    *v = screen.cv;
    0
}

/// Extract the current window size
/// Port of `src/ui-term.c:Term_get_size:2520-2525`.
pub fn term_get_size(term: Option<&Term>, w: &mut i32, h: &mut i32) -> Errr {
    (*w, *h) = term.map_or((80, 24), |term| (term.wid, term.hgt));
    0
}

/// Extract the current cursor location
/// Port of `src/ui-term.c:Term_locate:2531-2542`.
pub fn term_locate(term: &Term, x: &mut i32, y: &mut i32) -> Errr {
    let Some(screen) = term.scr.as_ref() else {
        return -1;
    };
    (*x, *y) = (screen.cx, screen.cy);
    i32::from(screen.cu)
}

/// At a given location, determine the "current" attr and char
/// Note that this refers to what will be on the window after the
/// next call to "Term_fresh()".  It may or may not already be there.
/// Port of `src/ui-term.c:Term_what:2550-2565`.
pub fn term_what(term: &Term, x: i32, y: i32, a: &mut i32, c: &mut Wchar) -> Errr {
    if x < 0 || x >= term.wid || y < 0 || y >= term.hgt {
        return -1;
    }
    let Some(screen) = term.scr.as_ref() else {
        return -1;
    };
    let attribute = screen.a.get(y as usize).and_then(|row| row.get(x as usize));
    let character = screen.c.get(y as usize).and_then(|row| row.get(x as usize));
    let (Some(&attribute), Some(&character)) = (attribute, character) else {
        return -1;
    };
    (*a, *c) = (attribute, character);
    0
}

fn allocate_repeated<T: Clone>(length: usize, value: T) -> Option<Vec<T>> {
    let mut values = Vec::new();
    values.try_reserve_exact(length).ok()?;
    values.resize(length, value);
    Some(values)
}

/// Allocate row storage for a terminal screen.
/// Port of `src/ui-term.c:term_win_init:356-387`.
fn term_win_init(width: usize, height: usize) -> Option<TermWin> {
    fn rows(width: usize, height: usize) -> Option<Vec<Vec<i32>>> {
        let mut rows = Vec::new();
        rows.try_reserve_exact(height).ok()?;
        for _ in 0..height {
            rows.push(allocate_repeated(width, 0)?);
        }
        Some(rows)
    }

    Some(TermWin {
        a: rows(width, height)?,
        c: rows(width, height)?,
        ta: rows(width, height)?,
        tc: rows(width, height)?,
        ..TermWin::default()
    })
}

/// Initialize an empty terminal with new displayed and requested screens.
/// Port of `src/ui-term.c:term_init:3224-3283`.
pub fn term_init(_game_state: &GameState, t: Option<&mut Term>, w: i32, h: i32, k: i32) -> Errr {
    fn build_term(w: i32, h: i32, k: i32) -> Option<Term> {
        let width = usize::try_from(w).ok()?;
        let height = usize::try_from(h).ok()?;
        let key_size = u16::try_from(k).ok()?;
        width
            .checked_mul(height)?
            .checked_mul(4 * std::mem::size_of::<i32>())?;
        Some(Term {
            wid: w,
            hgt: h,
            y2: h - 1,
            x1: allocate_repeated(height, 0)?,
            x2: allocate_repeated(height, w - 1)?,
            old: Some(Box::new(term_win_init(width, height)?)),
            scr: Some(Box::new(term_win_init(width, height)?)),
            key_queue: allocate_repeated(usize::from(key_size), UiEvent::default())?,
            key_size,
            total_erase: true,
            ..Term::default()
        })
    }

    let Some(terminal) = t else {
        return -1;
    };
    let Some(initialized) = build_term(w, h, k) else {
        return -1;
    };
    *terminal = initialized;
    0
}

/// Notify the frontend and drop the terminal's temporary and screen storage.
/// Port of `src/ui-term.c:term_nuke:3161-3215`.
/// The owned screen's drop replaces `src/ui-term.c:term_win_nuke:330-350`.
pub fn term_nuke(_game_state: &mut GameState, t: Option<&mut Term>) -> Errr {
    let Some(terminal) = t else {
        return -1;
    };
    if terminal.active_flag {
        if let Some(hook) = terminal.nuke_hook {
            hook(Some(terminal));
        }
        terminal.active_flag = false;
        terminal.mapped_flag = false;
    }
    terminal.old = None;
    terminal.scr = None;
    terminal.mem = None;
    terminal.tmp = None;
    terminal.x1 = Vec::new();
    terminal.x2 = Vec::new();
    terminal.key_queue = Vec::new();
    0
}

const TERM_XTRA_EVENT: i32 = 1;
const TERM_XTRA_BORED: i32 = 9;

fn request_terminal_input(
    terminals: &mut crate::types::state::Terminals,
    op: i32,
    value: i32,
) -> bool {
    if let Some(hook) = terminals.input_hook {
        hook(terminals, op, value);
        return true;
    }
    if active_terminal_mut(terminals).is_some_and(|term| term.xtra_hook.is_some()) {
        term_xtra(terminals, op, value);
        return true;
    }
    false
}

/// Record the most recent nonzero keyboard events received by the game.
/// Port of `src/ui-term.c:log_keypress:2597-2605`.
fn log_keypress(terminals: &mut crate::types::state::Terminals, event: UiEvent) {
    let UiEvent::Key(key) = event else {
        return;
    };
    if key.r#type != crate::ui::types::UiEventType::EVT_KBRD || key.code == 0 {
        return;
    }
    const KEYLOG_SIZE: usize = 8;
    while terminals.recent_keys.len() >= KEYLOG_SIZE {
        terminals.recent_keys.pop_front();
    }
    terminals.recent_keys.push_back(key);
}

/// Check for and optionally take a queued or newly received input event.
/// Port of `src/ui-term.c:Term_inkey:2740-2787`.
pub fn term_inkey(
    terminals: &mut crate::types::state::Terminals,
    ch: &mut UiEvent,
    wait: bool,
    take: bool,
) -> Errr {
    *ch = UiEvent::default();
    if !terminals.disconnecting && input_terminal(terminals).is_some_and(|term| !term.never_bored) {
        request_terminal_input(terminals, TERM_XTRA_BORED, 0);
    }
    let mut polled = false;
    loop {
        if let Some(term) = input_terminal(terminals).filter(|term| term.key_head != term.key_tail)
        {
            *ch = term.key_queue[usize::from(term.key_tail)];
            if take {
                term.key_tail = (term.key_tail + 1) % term.key_size;
            }
            log_keypress(terminals, *ch);
            return 0;
        }
        if polled && !wait {
            return 1;
        }
        if terminals.disconnecting {
            *ch = UiEvent::Other(crate::ui::types::UiEventType::EVT_DISCONNECT);
            return 0;
        }
        if input_terminal(terminals).is_none()
            || !request_terminal_input(terminals, TERM_XTRA_EVENT, i32::from(wait))
        {
            return 1;
        }
        polled = true;
    }
}

#[test]
fn terminal_event_polling_matches_pinned_c() {
    use crate::ui::terminals::{TerminalId, Terminals};
    use crate::ui::types::{Keypress, UiEventType};
    use std::sync::Mutex;

    struct Frontend {
        scenario: i32,
        event_requests: usize,
        calls: Vec<(i32, i32)>,
    }

    static FRONTEND: Mutex<Frontend> = Mutex::new(Frontend {
        scenario: 0,
        event_requests: 0,
        calls: Vec::new(),
    });

    fn input(terminals: &mut Terminals, operation: i32, value: i32) -> Errr {
        let mut frontend = FRONTEND.lock().unwrap();
        frontend.calls.push((operation, value));
        if operation == TERM_XTRA_EVENT {
            frontend.event_requests += 1;
        }
        let (scenario, requests) = (frontend.scenario, frontend.event_requests);
        drop(frontend);
        match (scenario, operation, requests) {
            (2, TERM_XTRA_EVENT, _) => term_mousepress(terminals, 3, 1, 1),
            (3, TERM_XTRA_EVENT, 2) => term_keypress(terminals, u32::from(b'w'), 0),
            (5 | 6, TERM_XTRA_EVENT, _) => {
                terminals.disconnecting = true;
                0
            }
            (7, TERM_XTRA_BORED, _) => term_keypress(terminals, u32::from(b'B'), 0),
            _ => 0,
        }
    }

    fn row(terminals: &mut Terminals, scenario: i32, step: i32, wait: bool, take: bool) -> String {
        let mut event = UiEvent::Other(UiEventType::EVT_ESCAPE);
        let status = term_inkey(terminals, &mut event, wait, take);
        let (kind, value) = match event {
            UiEvent::Key(key) => (key.r#type, format!("{},{}", key.code, key.mods)),
            UiEvent::Mouse(mouse) => (
                mouse.r#type,
                format!("{},{},{},{}", mouse.x, mouse.y, mouse.button, mouse.mods),
            ),
            UiEvent::Other(kind) => (kind, "-".to_owned()),
        };
        let terminal = terminals.windows[0].as_ref().unwrap();
        let head = terminal.key_head;
        let tail = terminal.key_tail;
        let disconnect = u8::from(terminals.disconnecting);
        let calls = std::mem::take(&mut FRONTEND.lock().unwrap().calls);
        let hooks = if calls.is_empty() {
            "-".to_owned()
        } else {
            calls
                .iter()
                .map(|(op, value)| format!("{op}:{value}"))
                .collect::<Vec<_>>()
                .join(",")
        };
        let recent = if terminals.recent_keys.is_empty() {
            "-".to_owned()
        } else {
            terminals
                .recent_keys
                .iter()
                .map(|key| format!("{}:{}", key.code, key.mods))
                .collect::<Vec<_>>()
                .join(",")
        };
        format!("{scenario}\t{step}\t{status}\t{}\t{value}\t{head}\t{tail}\t{disconnect}\t{hooks}\t{recent}", kind as u32)
    }

    let pinned = include_str!("../../../parity/tests/fixtures/terminal-event-polling.tsv");
    let mut rows = pinned.lines();
    assert_eq!(
        rows.next(),
        Some("case\tstep\tstatus\ttype\tvalue\thead\ttail\tdisconnect\thooks\trecent")
    );
    for scenario in 0..10 {
        *FRONTEND.lock().unwrap() = Frontend {
            scenario,
            event_requests: 0,
            calls: Vec::new(),
        };
        let mut terminals = Terminals {
            active: Some(TerminalId(0)),
            input_hook: Some(input),
            ..Terminals::default()
        };
        let mut terminal = Box::<Term>::default();
        assert_eq!(
            term_init(&GameState::default(), Some(&mut terminal), 8, 2, 16),
            0
        );
        terminal.never_bored = scenario == 8;
        terminals.windows[0] = Some(terminal);
        let mut compare = |step, wait, take, terminals: &mut Terminals| {
            let observed = row(terminals, scenario, step, wait, take);
            assert_eq!(Some(observed.as_str()), rows.next());
        };
        match scenario {
            0 => {
                term_keypress(&mut terminals, u32::from(b'a'), 0);
                compare(0, false, false, &mut terminals);
                compare(1, false, true, &mut terminals);
                compare(2, false, true, &mut terminals);
            }
            1 | 2 | 7 => compare(0, false, true, &mut terminals),
            3 | 5 => compare(0, true, true, &mut terminals),
            4 => {
                term_keypress(&mut terminals, u32::from(b'd'), 0);
                terminals.disconnecting = true;
                compare(0, true, true, &mut terminals);
                compare(1, true, true, &mut terminals);
            }
            6 => {
                compare(0, false, true, &mut terminals);
                compare(1, false, true, &mut terminals);
            }
            8 => {
                let zero = UiEvent::Key(Keypress {
                    r#type: UiEventType::EVT_KBRD,
                    code: 0,
                    mods: 0,
                });
                term_event_push(&mut terminals, Some(&zero));
                compare(0, false, true, &mut terminals);
            }
            9 => {
                for step in 0..18 {
                    term_keypress(&mut terminals, u32::from(b'a') + step as u32, 0);
                    compare(step, false, true, &mut terminals);
                }
            }
            _ => unreachable!(),
        }
    }
    assert_eq!(rows.next(), None);

    fn xtra(operation: i32, value: i32) -> Errr {
        FRONTEND.lock().unwrap().calls.push((operation, value));
        0
    }
    let mut legacy = Terminals {
        active: Some(TerminalId(0)),
        ..Terminals::default()
    };
    let mut terminal = Box::<Term>::default();
    assert_eq!(
        term_init(&GameState::default(), Some(&mut terminal), 8, 2, 16),
        0
    );
    terminal.xtra_hook = Some(xtra);
    legacy.windows[0] = Some(terminal);
    let fallback = row(&mut legacy, 1, 0, false, true);
    assert_eq!(
        Some(fallback.as_str()),
        pinned.lines().find(|line| line.starts_with("1\t0\t"))
    );
}

fn input_terminal(terminals: &mut crate::ui::terminals::Terminals) -> Option<&mut Term> {
    let terminal = terminals
        .windows
        .get_mut(terminals.active?.0)?
        .as_deref_mut()?;
    (terminal.key_head < terminal.key_size
        && terminal.key_tail < terminal.key_size
        && usize::from(terminal.key_size) <= terminal.key_queue.len())
    .then_some(terminal)
}

fn append_input(terminal: &mut Term, event: UiEvent) -> Errr {
    terminal.key_queue[usize::from(terminal.key_head)] = event;
    terminal.key_head += 1;
    if terminal.key_head == terminal.key_size {
        terminal.key_head = 0;
    }
    i32::from(terminal.key_head == terminal.key_tail)
}

fn keyboard_event(code: crate::ui::types::Keycode, mods: u8) -> UiEvent {
    use crate::ui::types::{Keypress, UiEventType};

    UiEvent::Key(Keypress {
        r#type: UiEventType::EVT_KBRD,
        code,
        mods,
    })
}

/// Append a keyboard event to the active queue.
/// Port of `src/ui-term.c:Term_keypress:2611-2653`.
pub fn term_keypress(
    terminals: &mut crate::ui::terminals::Terminals,
    key: crate::ui::types::Keycode,
    mods: u8,
) -> Errr {
    use crate::ui::event::{KEY_BACKSPACE, KEY_ENTER, KEY_ESCAPE, KEY_TAB};

    if key == 0 {
        return -1;
    }
    let Some(terminal) = input_terminal(terminals) else {
        return -1;
    };
    let code = if terminal.complex_input {
        key
    } else {
        match key {
            10 | 13 => KEY_ENTER,
            8 => KEY_BACKSPACE,
            9 => KEY_TAB,
            27 => KEY_ESCAPE,
            _ => key,
        }
    };
    append_input(terminal, keyboard_event(code, mods))
}

/// Append a mouse event using the button byte's two nibbles.
/// Port of `src/ui-term.c:Term_mousepress:2658-2687`.
pub fn term_mousepress(
    terminals: &mut crate::ui::terminals::Terminals,
    x: i32,
    y: i32,
    button: i8,
) -> Errr {
    use crate::ui::types::{Mouseclick, UiEventType};

    let Some(terminal) = input_terminal(terminals) else {
        return -1;
    };
    let packed = button as u8;
    append_input(
        terminal,
        UiEvent::Mouse(Mouseclick {
            r#type: UiEventType::EVT_MOUSE,
            x: x as u8,
            y: y as u8,
            button: packed & 15,
            mods: packed >> 4,
        }),
    )
}

/// Push a raw keyboard event at the front of the active queue.
/// Port of `src/ui-term.c:Term_key_push:2693-2700`.
pub fn term_key_push(
    terminals: &mut crate::ui::terminals::Terminals,
    key: crate::ui::types::Keycode,
    mods: u8,
) -> Errr {
    if key == 0 {
        return -1;
    }
    term_event_push(terminals, Some(&keyboard_event(key, mods)))
}

/// Push an existing event at the front of the active queue.
/// Port of `src/ui-term.c:Term_event_push:2702-2719`.
pub fn term_event_push(
    terminals: &mut crate::ui::terminals::Terminals,
    event: Option<&UiEvent>,
) -> Errr {
    let Some(&event) = event else {
        return -1;
    };
    let Some(terminal) = input_terminal(terminals) else {
        return -1;
    };
    if terminal.key_tail == 0 {
        terminal.key_tail = terminal.key_size;
    }
    terminal.key_tail -= 1;
    terminal.key_queue[usize::from(terminal.key_tail)] = event;
    i32::from(terminal.key_head == terminal.key_tail)
}

#[cfg(test)]
#[test]
fn terminal_input_queue_matches_c() {
    use crate::ui::terminals::{TerminalId, Terminals};
    use crate::ui::types::UiEventType;
    use std::fmt::Write as _;

    enum Input {
        Key(u32, u8),
        Mouse(i32, i32, u8),
        FrontKey(u32, u8),
        FrontEvent(Option<UiEvent>),
    }

    let cases = [
        ("zero", Input::Key(0, 0x11)),
        ("ascii", Input::Key(u32::from(b'A'), 2)),
        ("linefeed", Input::Key(10, 3)),
        ("return", Input::Key(13, 4)),
        ("backspace", Input::Key(8, 5)),
        ("tab-overflow", Input::Key(9, 6)),
        ("escape", Input::Key(27, 7)),
        ("mouse", Input::Mouse(-1, 511, 0xe3)),
        ("front-raw", Input::FrontKey(13, 8)),
        (
            "front-resize",
            Input::FrontEvent(Some(UiEvent::Other(UiEventType::EVT_RESIZE))),
        ),
        ("front-null", Input::FrontEvent(None)),
        ("front-zero", Input::FrontKey(0, 9)),
        ("front-overflow", Input::FrontKey(u32::from(b'Z'), 10)),
        ("front-wrap", Input::FrontKey(0x10ffff, 11)),
        ("mouse-again", Input::Mouse(3, 5, 0x62)),
    ];
    let mut actual =
        String::from("complex\toperation\tstatus\thead\ttail\tslot0\tslot1\tslot2\tslot3\tslot4\n");
    let state = GameState::default();
    for complex in [false, true] {
        let mut terminals = Terminals::default();
        let mut terminal = Box::new(Term::default());
        assert_eq!(term_init(&state, Some(&mut terminal), 7, 4, 5), 0);
        terminal.complex_input = complex;
        terminals.windows[3] = Some(terminal);
        terminals.active = Some(TerminalId(3));

        for (operation, input) in &cases {
            let status = match *input {
                Input::Key(key, mods) => term_keypress(&mut terminals, key, mods),
                Input::Mouse(x, y, button) => term_mousepress(&mut terminals, x, y, button as i8),
                Input::FrontKey(key, mods) => term_key_push(&mut terminals, key, mods),
                Input::FrontEvent(event) => term_event_push(&mut terminals, event.as_ref()),
            };
            let terminal = terminals.windows[3].as_ref().unwrap();
            write!(
                actual,
                "{}\t{operation}\t{status}\t{}\t{}",
                u8::from(complex),
                terminal.key_head,
                terminal.key_tail
            )
            .unwrap();
            for event in &terminal.key_queue {
                match event {
                    UiEvent::Key(key) => {
                        write!(actual, "\t{},{},{}", key.r#type as i32, key.code, key.mods).unwrap()
                    }
                    UiEvent::Mouse(mouse) => write!(
                        actual,
                        "\t{},{},{},{},{}",
                        mouse.r#type as i32, mouse.x, mouse.y, mouse.button, mouse.mods
                    )
                    .unwrap(),
                    UiEvent::Other(event) => write!(actual, "\t{}", *event as i32).unwrap(),
                }
            }
            actual.push('\n');
        }
    }
    assert_eq!(
        actual,
        include_str!("../../../parity/tests/fixtures/terminal-input-queue.tsv")
    );

    let mut unavailable = Terminals::default();
    assert_eq!(term_keypress(&mut unavailable, u32::from(b'B'), 0), -1);
    assert_eq!(term_mousepress(&mut unavailable, 0, 0, 1), -1);
    assert_eq!(
        term_event_push(&mut unavailable, Some(&UiEvent::default())),
        -1
    );
}

#[test]
fn virtual_terminal_lifecycle_matches_pinned_c() {
    use std::fmt::Write as _;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NUKE_CALLS: AtomicUsize = AtomicUsize::new(0);

    fn observe_nuke(terminal: Option<&mut Term>) {
        let terminal = terminal.unwrap();
        assert!(terminal.active_flag);
        assert!(terminal.scr.is_some() && terminal.old.is_some());
        NUKE_CALLS.fetch_add(1, Ordering::Relaxed);
    }

    fn empty_screen(screen: &TermWin, width: usize, height: usize) -> bool {
        !screen.cu
            && !screen.cv
            && (screen.cx, screen.cy, screen.cnx, screen.cny) == (0, 0, 0, 0)
            && [&screen.a, &screen.c, &screen.ta, &screen.tc]
                .into_iter()
                .all(|rows| {
                    rows.len() == height
                        && rows
                            .iter()
                            .all(|row| row.len() == width && row.iter().all(|&cell| cell == 0))
                })
    }

    let fixture = include_str!("../../../parity/tests/fixtures/terminal-lifecycle.tsv");
    let mut game = GameState::default();
    let mut cases = 0;
    for row in fixture.lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let w: i32 = fields[0].parse().unwrap();
        let h: i32 = fields[1].parse().unwrap();
        let key_count: i32 = fields[2].parse().unwrap();
        let active = fields[3] == "1";
        let mut terminal = Term::default();
        assert_eq!(term_init(&game, Some(&mut terminal), w, h, key_count), 0);
        let (mut width, mut height, mut visible) = (0, 0, true);
        assert_eq!(term_get_size(Some(&terminal), &mut width, &mut height), 0);
        assert_eq!(term_get_cursor(&terminal, &mut visible), 0);
        assert_eq!(terminal.x1.len(), h as usize);
        assert_eq!(terminal.x2.len(), h as usize);
        assert_eq!(terminal.key_queue.len(), key_count as usize);
        let dirty = terminal.y1 == 0
            && terminal.y2 == h - 1
            && terminal.x1.iter().all(|&x| x == 0)
            && terminal.x2.iter().all(|&x| x == w - 1);
        let queue_empty = terminal.key_head == 0
            && terminal.key_tail == 0
            && terminal
                .key_queue
                .iter()
                .all(|&event| event == UiEvent::default());
        let old_zero = empty_screen(terminal.old.as_deref().unwrap(), w as usize, h as usize);
        let scr_zero = empty_screen(terminal.scr.as_deref().unwrap(), w as usize, h as usize);
        let mut actual = format!(
            "{width}\t{height}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            terminal.key_size,
            i32::from(visible),
            i32::from(dirty),
            i32::from(queue_empty),
            i32::from(terminal.total_erase),
            i32::from(old_zero),
            i32::from(scr_zero),
        );
        terminal.active_flag = active;
        terminal.mapped_flag = active;
        terminal.nuke_hook = Some(observe_nuke);
        let cleanup = term_nuke(&mut game, Some(&mut terminal));
        let calls = NUKE_CALLS.swap(0, Ordering::Relaxed);
        write!(
            actual,
            "\t{cleanup}\t{calls}\t{}\t{}",
            i32::from(terminal.active_flag),
            i32::from(terminal.mapped_flag),
        )
        .unwrap();
        assert_eq!(actual, fields[4..].join("\t"), "{row}");
        assert!(terminal.scr.is_none() && terminal.old.is_none());
        assert!(terminal.key_queue.is_empty() && terminal.x1.is_empty() && terminal.x2.is_empty());
        cases += 1;
    }
    assert_eq!(cases, 5);
}

/// Flush pending input in the active frontend and forget queued events.
/// Port of `src/ui-term.c:Term_flush:2578-2591`.
pub fn term_flush(terminals: &mut crate::types::state::Terminals) -> Errr {
    const TERM_XTRA_FLUSH: i32 = 2;

    term_xtra(terminals, TERM_XTRA_FLUSH, 0);
    if let Some(terminal) = active_terminal_mut(terminals) {
        terminal.key_head = 0;
        terminal.key_tail = 0;
    }
    0
}

#[cfg(test)]
#[test]
fn terminal_flush_matches_pinned_c() {
    use crate::types::state::Terminals;
    use crate::ui::terminals::TerminalId;
    use crate::ui::types::{Keypress, UiEventType};
    use std::fmt::Write as _;
    use std::sync::atomic::{AtomicI32, Ordering};

    static CALLS: AtomicI32 = AtomicI32::new(0);
    static OPERATION: AtomicI32 = AtomicI32::new(-1);
    static VALUE: AtomicI32 = AtomicI32::new(-1);
    static HOOK_STATUS: AtomicI32 = AtomicI32::new(0);

    fn hook(operation: i32, value: i32) -> Errr {
        CALLS.fetch_add(1, Ordering::Relaxed);
        OPERATION.store(operation, Ordering::Relaxed);
        VALUE.store(value, Ordering::Relaxed);
        HOOK_STATUS.load(Ordering::Relaxed)
    }

    let mut actual =
        String::from("case\tstatus\tcalls\toperation\tvalue\thead\ttail\textra\tslots\n");
    for scenario in 0..4 {
        CALLS.store(0, Ordering::Relaxed);
        OPERATION.store(-1, Ordering::Relaxed);
        VALUE.store(-1, Ordering::Relaxed);
        HOOK_STATUS.store(if scenario == 2 { -7 } else { 0 }, Ordering::Relaxed);

        let mut term = Box::new(Term::default());
        assert_eq!(
            term_init(&GameState::default(), Some(&mut term), 7, 4, 4),
            0
        );
        term.key_head = 3;
        term.key_tail = 1;
        term.key_xtra = 2;
        for (index, slot) in term.key_queue.iter_mut().enumerate() {
            *slot = UiEvent::Key(Keypress {
                r#type: UiEventType::EVT_KBRD,
                code: u32::from(b'A') + index as u32,
                mods: index as u8,
            });
        }
        let expected_queue = term.key_queue.clone();
        if scenario != 3 {
            term.xtra_hook = Some(hook);
        }
        let mut terminals = Terminals {
            active: (scenario != 0).then_some(TerminalId(3)),
            ..Terminals::default()
        };
        terminals.windows[3] = Some(term);

        let status = term_flush(&mut terminals);
        let term = terminals.windows[3].as_ref().unwrap();
        assert_eq!(term.key_queue, expected_queue);
        write!(
            actual,
            "{scenario}\t{status}\t{}\t{}\t{}\t{}\t{}\t{}\t",
            CALLS.load(Ordering::Relaxed),
            OPERATION.load(Ordering::Relaxed),
            VALUE.load(Ordering::Relaxed),
            term.key_head,
            term.key_tail,
            term.key_xtra,
        )
        .unwrap();
        for entry in &term.key_queue {
            let UiEvent::Key(key) = entry else {
                panic!("flushing changed a queue slot");
            };
            actual.push(char::from_u32(key.code).unwrap());
        }
        actual.push('\n');
    }
    assert_eq!(
        actual,
        include_str!("../../../parity/tests/fixtures/terminal-flush.tsv")
    );
}

#[test]
fn terminal_cursor_and_screen_queries_match_pinned_c() {
    use std::fmt::Write as _;

    use crate::ui::types::TermWin;

    let mut output = String::new();
    let (mut width, mut height) = (0, 0);
    let size = term_get_size(None, &mut width, &mut height);
    writeln!(output, "size\t{size}\t{width}\t{height}").unwrap();
    for (width, height) in [(3, 2), (1, 1), (81, 25)] {
        let mut screen = TermWin {
            a: vec![vec![0; width]; height],
            c: vec![vec![0; width]; height],
            ..TermWin::default()
        };
        screen.a[0][0] = 9;
        screen.c[0][0] = i32::from(b'z');
        screen.a[height - 1][width - 1] = 287;
        screen.c[height - 1][width - 1] = 0x03a9;
        let mut term = Term {
            wid: width as i32,
            hgt: height as i32,
            scr: Some(Box::new(screen)),
            ..Term::default()
        };
        let (mut width, mut height) = (0, 0);
        let size = term_get_size(Some(&term), &mut width, &mut height);
        writeln!(output, "size\t{size}\t{width}\t{height}").unwrap();

        for requested in [false, true, true, false] {
            let mut visible = !requested;
            let change = term_set_cursor(&mut term, requested);
            let query = term_get_cursor(&term, &mut visible);
            writeln!(
                output,
                "visibility\t{change}\t{query}\t{}",
                u8::from(visible)
            )
            .unwrap();
        }

        let screen = term.scr.as_mut().unwrap();
        screen.cu = true;
        (screen.cx, screen.cy) = (width - 1, height - 1);
        for (x, y) in [
            (-1, 0),
            (0, 0),
            (width - 1, height - 1),
            (0, -1),
            (width, 0),
            (0, height),
        ] {
            let (mut cx, mut cy) = (0, 0);
            let moved = term_gotoxy(&mut term, x, y);
            let located = term_locate(&term, &mut cx, &mut cy);
            writeln!(output, "position\t{x}\t{y}\t{moved}\t{located}\t{cx}\t{cy}").unwrap();

            let (mut attr, mut ch) = (-7, i32::from(b'?'));
            let read = term_what(&term, x, y, &mut attr, &mut ch);
            writeln!(output, "cell\t{x}\t{y}\t{read}\t{attr}\t{ch}").unwrap();
        }
    }

    let expected = include_str!("../../../parity/tests/fixtures/terminal-queries.tsv");
    assert_eq!(output, expected);
}

/// Forward an operation to the active terminal's frontend hook.
/// Port of `src/ui-term.c:Term_xtra:531-538`.
pub fn term_xtra(
    terminals: &mut crate::types::state::Terminals,
    operation: i32,
    value: i32,
) -> Errr {
    let hook = terminals
        .active
        .and_then(|id| terminals.windows.get(id.0))
        .and_then(Option::as_deref)
        .and_then(|terminal| terminal.xtra_hook);
    hook.map_or(-1, |handler| handler(operation, value))
}

/// Switch the active window and notify its frontend.
/// Port of `src/ui-term.c:Term_activate:3126-3154`.
pub fn term_activate(
    terminals: &mut crate::types::state::Terminals,
    selected: Option<crate::ui::terminals::TerminalId>,
) -> Errr {
    const TERM_XTRA_LEVEL: i32 = 12;

    if terminals.active == selected {
        return 1;
    }
    if selected.is_some_and(|id| terminals.windows.get(id.0).is_none_or(Option::is_none)) {
        return -1;
    }

    term_xtra(terminals, TERM_XTRA_LEVEL, 0);
    if let Some(window) = selected.and_then(|id| terminals.windows[id.0].as_deref_mut()) {
        if !window.active_flag {
            if let Some(hook) = window.init_hook {
                hook(Some(window));
            }
            window.active_flag = true;
            window.mapped_flag = true;
        }
    }

    terminals.active = selected;
    term_xtra(terminals, TERM_XTRA_LEVEL, 1);
    0
}

#[cfg(test)]
#[test]
fn terminal_activation_matches_pinned_c() {
    use crate::types::state::Terminals;
    use crate::ui::terminals::TerminalId;
    use std::fmt::Write as _;
    use std::sync::Mutex;

    static CALLS: Mutex<String> = Mutex::new(String::new());

    fn record(window: char, operation: i32, value: i32) {
        write!(CALLS.lock().unwrap(), "{window}{operation},{value};").unwrap();
    }

    fn init_a(window: Option<&mut Term>) {
        let window = window.unwrap();
        record('A', -1, i32::from(window.active_flag));
        window.user_flag = true;
    }

    fn init_b(window: Option<&mut Term>) {
        let window = window.unwrap();
        record('B', -1, i32::from(window.active_flag));
        window.user_flag = true;
    }

    fn hook_a(operation: i32, value: i32) -> Errr {
        record('A', operation, value);
        0
    }

    fn hook_b(operation: i32, value: i32) -> Errr {
        record('B', operation, value);
        -7
    }

    let game = GameState::default();
    let mut a = Box::new(Term::default());
    let mut b = Box::new(Term::default());
    assert_eq!(term_init(&game, Some(&mut a), 8, 4, 3), 0);
    assert_eq!(term_init(&game, Some(&mut b), 8, 4, 3), 0);
    a.init_hook = Some(init_a);
    a.xtra_hook = Some(hook_a);
    b.init_hook = Some(init_b);
    b.xtra_hook = Some(hook_b);
    let mut terminals = Terminals::default();
    terminals.windows[1] = Some(a);
    terminals.windows[2] = Some(b);
    let a_slot = Some(TerminalId(1));
    let b_slot = Some(TerminalId(2));
    let steps = [None, a_slot, a_slot, b_slot, a_slot, None, None, b_slot];

    let mut actual = String::from("step\tstatus\tactive\ta_flags\tb_flags\tcalls\n");
    for (step, selected) in steps.into_iter().enumerate() {
        CALLS.lock().unwrap().clear();
        let status = term_activate(&mut terminals, selected);
        let selected = terminals.active.map_or(0, |id| id.0);
        let a = terminals.windows[1].as_ref().unwrap();
        let b = terminals.windows[2].as_ref().unwrap();
        let calls = CALLS.lock().unwrap();
        let calls = if calls.is_empty() {
            "-"
        } else {
            calls.as_str()
        };
        writeln!(
            actual,
            "{step}\t{status}\t{selected}\t{}{}{}\t{}{}{}\t{calls}",
            u8::from(a.active_flag),
            u8::from(a.mapped_flag),
            u8::from(a.user_flag),
            u8::from(b.active_flag),
            u8::from(b.mapped_flag),
            u8::from(b.user_flag),
        )
        .unwrap();
    }
    assert_eq!(
        actual,
        include_str!("../../../parity/tests/fixtures/terminal-activation.tsv")
    );

    CALLS.lock().unwrap().clear();
    assert_eq!(term_activate(&mut terminals, Some(TerminalId(5))), -1);
    assert_eq!(terminals.active, b_slot);
    assert!(CALLS.lock().unwrap().is_empty());
}

#[test]
fn extra_terminal_operations_match_pinned_c() {
    use crate::types::state::Terminals;
    use crate::ui::terminals::TerminalId;

    fn hook_a(operation: i32, value: i32) -> Errr {
        operation - 2 * value
    }
    fn hook_b(operation: i32, value: i32) -> Errr {
        3 * operation + value
    }

    let mut terminals = Terminals::default();
    let hooks = [Some(hook_a as fn(i32, i32) -> Errr), None, Some(hook_b)];
    for (window, hook) in terminals.windows.iter_mut().zip(hooks) {
        *window = Some(Box::new(Term {
            xtra_hook: hook,
            ..Term::default()
        }));
    }
    let fixture = include_str!("../../../parity/tests/fixtures/terminal-extra-actions.tsv");
    let mut seen = 0;
    for row in fixture.lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let [window, operation, value, expected] = fields.as_slice() else {
            panic!("invalid fixture row {row}");
        };
        terminals.active = Some(TerminalId(window.parse().unwrap()));
        let result = term_xtra(
            &mut terminals,
            operation.parse().unwrap(),
            value.parse().unwrap(),
        );
        assert_eq!(result, expected.parse().unwrap(), "{row}");
        seen += 1;
    }
    assert_eq!(seen, 15);
    for slot in [
        None,
        Some(TerminalId(3)),
        Some(TerminalId(terminals.windows.len())),
    ] {
        terminals.active = slot;
        assert_eq!(term_xtra(&mut terminals, 1, 0), -1);
    }
}

/// Flush changed text cells, merging adjacent cells of the same attribute.
/// Port of `src/ui-term.c:Term_fresh_row_text:1531-1622`.
fn term_fresh_row_text(terminal: &mut Term, row: usize, first: usize, last: usize) {
    let Some(screen) = terminal.scr.as_deref() else {
        return;
    };
    let current_attributes = &screen.a[row];
    let current_characters = &screen.c[row];
    let draw = text_run_output(terminal, row, current_characters);
    let Some(old) = terminal.old.as_deref_mut() else {
        return;
    };
    let old_attributes = &mut old.a[row];
    let old_characters = &mut old.c[row];

    let mut pending = None;
    for column in first..=last {
        let attribute = current_attributes[column];
        let character = current_characters[column];
        let changed = attribute != old_attributes[column] || character != old_characters[column];
        if changed {
            old_attributes[column] = attribute;
            old_characters[column] = character;
        }
        if let Some((start, run_attribute)) =
            pending.filter(|&(_, run_attribute)| !changed || run_attribute != attribute)
        {
            draw(start, column, run_attribute);
            pending = None;
        }
        if changed && pending.is_none() {
            pending = Some((column, attribute));
        }
    }
    if let Some((start, attribute)) = pending {
        draw(start, last + 1, attribute);
    }
}

#[test]
fn terminal_text_rows_match_pinned_c_hook_runs() {
    use std::cell::RefCell;
    use std::fmt::Write;

    thread_local! {
        static HOOKS: RefCell<String> = const { RefCell::new(String::new()) };
    }

    fn text(x: i32, y: i32, count: i32, attribute: i32, characters: Option<&[Wchar]>) -> Errr {
        HOOKS.with_borrow_mut(|hooks| {
            let characters = characters.unwrap();
            assert_eq!(characters.len(), count as usize);
            write!(hooks, "T\t{x}\t{y}\t{count}\t{attribute}").unwrap();
            for character in characters {
                write!(hooks, "\t{character}").unwrap();
            }
            hooks.push('\n');
        });
        -1
    }

    fn wipe(x: i32, y: i32, count: i32) -> Errr {
        HOOKS.with_borrow_mut(|hooks| writeln!(hooks, "W\t{x}\t{y}\t{count}").unwrap());
        -1
    }

    let mut actual = String::new();
    let attributes = [0, 0, 1, 1, 2, 2, 2, 3];
    let characters = ['u', 'v', 'x', 'k', 'w', '★', 'r', 'z'].map(|character| character as Wchar);
    for (id, (always_text, start, end)) in [
        (false, 0, 7),
        (true, 0, 7),
        (false, 1, 5),
        (false, 0, 7),
        (false, 0, 7),
        (false, 6, 5),
    ]
    .into_iter()
    .enumerate()
    {
        let mut old_attributes = [1; 8];
        let mut old_characters = [b'x' as Wchar; 8];
        if id == 3 {
            old_attributes[5] = attributes[5];
            old_characters[5] = characters[5];
        }
        if id == 4 {
            old_attributes = attributes;
            old_characters = characters;
        }
        let mut terminal = Term {
            old: Some(Box::new(TermWin {
                a: vec![Vec::new(), old_attributes.into()],
                c: vec![Vec::new(), old_characters.into()],
                ta: vec![Vec::new(), vec![7; 8]],
                tc: vec![Vec::new(), vec![b't' as Wchar; 8]],
                ..TermWin::default()
            })),
            scr: Some(Box::new(TermWin {
                a: vec![Vec::new(), attributes.into()],
                c: vec![Vec::new(), characters.into()],
                ..TermWin::default()
            })),
            always_text,
            text_hook: Some(text),
            wipe_hook: Some(wipe),
            ..Term::default()
        };
        writeln!(actual, "C\t{id}").unwrap();
        term_fresh_row_text(&mut terminal, 1, start, end);
        HOOKS.with_borrow_mut(|hooks| actual.push_str(&std::mem::take(hooks)));
        let old = terminal.old.as_deref().unwrap();
        for column in 0..attributes.len() {
            writeln!(
                actual,
                "O\t{column}\t{}\t{}\t{}\t{}",
                old.a[1][column], old.c[1][column], old.ta[1][column], old.tc[1][column],
            )
            .unwrap();
        }
    }
    let expected = include_str!("../../../parity/tests/fixtures/terminal-text-row.tsv");
    assert_eq!(actual, expected);
}

/// Draw the active virtual terminal and synchronize its displayed cursor.
/// Port of `src/ui-term.c:Term_fresh:1770-2046`.
pub fn term_fresh(terminals: &mut crate::types::state::Terminals) -> Errr {
    const TERM_XTRA_CLEAR: i32 = 3;
    const TERM_XTRA_SHAPE: i32 = 4;
    const TERM_XTRA_FRESH: i32 = 6;

    let layout = terminals.layout;
    let Some(terminal) = active_terminal_mut(terminals) else {
        return 1;
    };
    if !terminal.mapped_flag {
        return 1;
    }
    let (Some(old), Some(screen)) = (terminal.old.as_deref_mut(), terminal.scr.as_deref()) else {
        return 1;
    };
    let (mut first_row, mut last_row) = (terminal.y1, terminal.y2);
    if first_row > last_row && cursor_state(old) == cursor_state(screen) && !terminal.total_erase {
        return 1;
    }

    let cursor = *terminal
        .curs_hook
        .get_or_insert(|x, y| if x == 0 && y == 0 { -1 } else { -2 });
    let big_cursor = *terminal.bigcurs_hook.get_or_insert(cursor);
    terminal
        .wipe_hook
        .get_or_insert(|x, y, n| if x == 0 && y == 0 && n == 0 { -1 } else { -2 });
    terminal.text_hook.get_or_insert(|x, y, n, a, chars| {
        if x == 0 && y == 0 && n == 0 && a == 0 && chars.is_none() {
            -1
        } else {
            -2
        }
    });
    terminal.pict_hook.get_or_insert(|x, y, n, a, c, ta, tc| {
        if x == 0 && y == 0 && n == 0 && a.is_none() && c.is_none() && ta.is_none() && tc.is_none()
        {
            -1
        } else {
            -2
        }
    });

    let extra_hook = terminal.xtra_hook;
    let extra = |operation, value| extra_hook.map_or(-1, |hook| hook(operation, value));
    if terminal.xtra_clear {
        extra(TERM_XTRA_CLEAR, 0);
        terminal.xtra_clear = false;
    }
    if terminal.total_erase {
        (old.cu, old.cv, old.cx, old.cy, old.cnx, old.cny) = (false, false, 0, 0, 1, 1);
        for row in 0..terminal.hgt as usize {
            old.a[row].fill(BLANK_ATTRIBUTE);
            old.c[row].fill(BLANK_CHARACTER);
            old.ta[row].fill(BLANK_ATTRIBUTE);
            old.tc[row].fill(BLANK_CHARACTER);
        }
        (first_row, last_row) = (0, terminal.hgt - 1);
        (terminal.y1, terminal.y2) = (first_row, last_row);
        terminal.x1.fill(0);
        terminal.x2.fill(terminal.wid - 1);
        terminal.total_erase = false;
    }

    if terminal.soft_cursor {
        if !old.cu && old.cv {
            let bottom = old.cy.max((old.cy + old.cny - 1).min(terminal.hgt - 1));
            let right = old.cx.max((old.cx + old.cnx - 1).min(terminal.wid - 1));
            let columns = old.cx as usize..=right as usize;
            for row in old.cy as usize..=bottom as usize {
                for column in columns.clone() {
                    old.c[row][column] = !screen.c[row][column];
                }
                terminal.x1[row] = terminal.x1[row].min(old.cx);
                terminal.x2[row] = terminal.x2[row].max(right);
            }
            first_row = first_row.min(old.cy);
            last_row = last_row.max(bottom);
        }
    } else if screen.cu || !screen.cv {
        extra(TERM_XTRA_SHAPE, 0);
    }

    if first_row <= last_row {
        refresh_dirty_rows(terminal, layout, first_row, last_row);
    }

    let screen = terminal
        .scr
        .as_deref_mut()
        .expect("validated terminal screen");
    (screen.cnx, screen.cny) = (1, 1);
    if terminal.soft_cursor {
        if !screen.cu && screen.cv {
            let tiled = layout.tile_width > 1 || layout.tile_height > 1;
            let large = layout.force_large_cursor
                || (tiled && !layout.small_cursor && terminal.saved == 0 && screen.cy > 0);
            if large {
                big_cursor(screen.cx, screen.cy);
                (screen.cnx, screen.cny) =
                    (i32::from(layout.tile_width), i32::from(layout.tile_height));
            } else {
                cursor(screen.cx, screen.cy);
            }
        }
    } else {
        let x = if screen.cu {
            terminal.wid - 1
        } else {
            screen.cx
        };
        cursor(x, screen.cy);
        if !screen.cu && screen.cv {
            extra(TERM_XTRA_SHAPE, 1);
        }
    }
    let old = terminal
        .old
        .as_deref_mut()
        .expect("validated displayed screen");
    (old.cu, old.cv, old.cx, old.cy, old.cnx, old.cny) = cursor_state(screen);
    extra(TERM_XTRA_FRESH, 0);
    0
}

fn cursor_state(screen: &TermWin) -> (bool, bool, i32, i32, i32, i32) {
    (
        screen.cu, screen.cv, screen.cx, screen.cy, screen.cnx, screen.cny,
    )
}

fn refresh_dirty_rows(terminal: &mut Term, layout: TerminalLayout, first_row: i32, last_row: i32) {
    const TERM_XTRA_FROSH: i32 = 5;

    let width = terminal.wid;
    let height = terminal.hgt;
    let double_height =
        terminal.dblh_hook.is_some() && (terminal.always_pict || terminal.higher_pict);
    let mut previous_rows = if double_height {
        vec![vec![false; width as usize]; usize::from(layout.tile_height)]
    } else {
        Vec::new()
    };
    if terminal.icky_corner && last_row >= height - 1 {
        let bottom = (height - 1) as usize;
        terminal.x2[bottom] = terminal.x2[bottom].min(width - 2);
    }
    (terminal.y1, terminal.y2) = (height, 0);
    for (offset, row) in (first_row as usize..=last_row as usize).enumerate() {
        let (first, last) = (terminal.x1[row], terminal.x2[row]);
        let previous =
            double_height.then(|| &mut previous_rows[offset % usize::from(layout.tile_height)]);
        if first > last {
            if let Some(previous) = previous {
                previous.fill(false);
            }
            continue;
        }
        (terminal.x1[row], terminal.x2[row]) = (width, 0);
        let (first, last) = (first as usize, last as usize);
        match (terminal.always_pict, terminal.higher_pict, previous) {
            (true, _, Some(previous)) => {
                term_fresh_row_pict_dblh(terminal, row, first, last, layout.tile_height, previous);
            }
            (true, _, None) => term_fresh_row_pict(terminal, row, first, last),
            (false, true, Some(previous)) => {
                term_fresh_row_both_dblh(terminal, row, first, last, layout, previous);
            }
            (false, true, None) => term_fresh_row_both(terminal, row, first, last, layout),
            (false, false, _) => term_fresh_row_text(terminal, row, first, last),
        }
        if !terminal.never_frosh {
            if let Some(hook) = terminal.xtra_hook {
                hook(TERM_XTRA_FROSH, row as i32);
            }
        }
    }
}

#[test]
fn terminal_refresh_matches_pinned_c_hook_runs() {
    use crate::types::state::Terminals;
    use crate::ui::terminals::TerminalId;
    use std::cell::RefCell;
    use std::fmt::Write as _;

    thread_local! {
        static HOOKS: RefCell<String> = const { RefCell::new(String::new()) };
    }

    fn extra(operation: i32, value: i32) -> Errr {
        HOOKS.with_borrow_mut(|hooks| writeln!(hooks, "X\t{operation}\t{value}").unwrap());
        -1
    }

    fn cursor(x: i32, y: i32) -> Errr {
        HOOKS.with_borrow_mut(|hooks| writeln!(hooks, "C\t{x}\t{y}").unwrap());
        -1
    }

    fn large_cursor(x: i32, y: i32) -> Errr {
        HOOKS.with_borrow_mut(|hooks| writeln!(hooks, "B\t{x}\t{y}").unwrap());
        -1
    }

    fn wipe(x: i32, y: i32, count: i32) -> Errr {
        HOOKS.with_borrow_mut(|hooks| writeln!(hooks, "W\t{x}\t{y}\t{count}").unwrap());
        -1
    }

    fn text(x: i32, y: i32, count: i32, attribute: i32, characters: Option<&[Wchar]>) -> Errr {
        HOOKS.with_borrow_mut(|hooks| {
            write!(hooks, "T\t{x}\t{y}\t{count}\t{attribute}").unwrap();
            for character in characters.unwrap() {
                write!(hooks, "\t{character}").unwrap();
            }
            hooks.push('\n');
        });
        -1
    }

    fn picture(
        x: i32,
        y: i32,
        count: i32,
        attrs: Option<&[i32]>,
        characters: Option<&[Wchar]>,
        terrain_attrs: Option<&[i32]>,
        terrain_characters: Option<&[Wchar]>,
    ) -> Errr {
        let attrs = attrs.unwrap();
        let characters = characters.unwrap();
        let terrain_attrs = terrain_attrs.unwrap();
        let terrain_characters = terrain_characters.unwrap();
        HOOKS.with_borrow_mut(|hooks| {
            write!(hooks, "P\t{x}\t{y}\t{count}").unwrap();
            for i in 0..count as usize {
                write!(
                    hooks,
                    "\t{},{},{},{}",
                    attrs[i], characters[i], terrain_attrs[i], terrain_characters[i]
                )
                .unwrap();
            }
            hooks.push('\n');
        });
        -1
    }

    fn double_height(attribute: i32, character: Wchar) -> i32 {
        HOOKS.with_borrow_mut(|hooks| writeln!(hooks, "H\t{attribute}\t{character}").unwrap());
        if attribute >= 140 {
            1 - 2 * (attribute & 1)
        } else {
            0
        }
    }

    const WIDTH: usize = 5;
    const HEIGHT: usize = 5;
    let state = GameState::default();
    let mut actual = String::new();
    for scenario in 0..15 {
        let mut terminals = Terminals {
            active: Some(TerminalId(3)),
            layout: TerminalLayout {
                tile_width: 2,
                tile_height: 2,
                small_cursor: scenario == 9,
                force_large_cursor: scenario == 9,
            },
            ..Terminals::default()
        };
        let mut terminal = Box::<Term>::default();
        assert_eq!(
            term_init(&state, Some(&mut terminal), WIDTH as i32, HEIGHT as i32, 3),
            0
        );
        terminal.mapped_flag = scenario != 0;
        terminal.total_erase = scenario == 0 || scenario == 2;
        terminal.xtra_clear = scenario <= 2 || scenario == 11;
        terminal.xtra_hook = Some(extra);
        if scenario < 13 {
            terminal.curs_hook = Some(cursor);
            terminal.bigcurs_hook = if scenario == 9 {
                None
            } else {
                Some(large_cursor)
            };
            terminal.wipe_hook = Some(wipe);
            terminal.text_hook = Some(text);
            terminal.pict_hook = Some(picture);
        }
        (terminal.y1, terminal.y2) = (HEIGHT as i32, 0);
        terminal.x1.fill(WIDTH as i32);
        terminal.x2.fill(0);
        let old = terminal.old.as_deref_mut().unwrap();
        let screen = terminal.scr.as_deref_mut().unwrap();
        for image in [&mut *old, &mut *screen] {
            (image.cnx, image.cny) = (1, 1);
            for row in 0..HEIGHT {
                image.a[row].fill(1);
                image.c[row].fill(32);
                image.ta[row].fill(1);
                image.tc[row].fill(32);
            }
        }
        match scenario {
            2 => {
                terminal.icky_corner = true;
                (old.a[0][0], old.ta[0][0]) = (145, 145);
                (old.c[1][2], old.tc[1][2]) = (111, 111);
                old.cv = true;
                (screen.a[0][0], screen.a[0][1], screen.c[0][1]) = (0, 2, 0x2605);
                (screen.c[4][3], screen.c[4][4]) = (89, 90);
                (screen.cv, screen.cx) = (true, 1);
            }
            3..=7 => {
                terminal.always_pict = scenario == 3 || scenario == 6;
                terminal.higher_pict = scenario != 7;
                terminal.always_text = scenario == 7;
                terminal.never_frosh = scenario == 4;
                if scenario >= 5 {
                    terminal.dblh_hook = Some(double_height);
                }
                (terminal.y1, terminal.y2) = (0, 4);
                for row in 0..HEIGHT {
                    if row != 1 {
                        (terminal.x1[row], terminal.x2[row]) = (0, WIDTH as i32 - 1);
                    }
                    (old.a[row][1], screen.a[row][1]) = (140, 140);
                    (old.ta[row][2], screen.ta[row][2]) = (141, 141);
                }
                (
                    screen.a[0][0],
                    screen.c[0][0],
                    screen.c[0][1],
                    screen.ta[0][2],
                ) = (0, 97, 98, 144);
                (screen.c[2][4], screen.c[3][0], screen.c[4][0]) = (99, 100, 101);
                (screen.cv, screen.cx, screen.cy) = (true, 3, 2);
            }
            8..=12 => {
                terminal.soft_cursor = scenario != 11;
                terminal.saved = u8::from(scenario == 9 || scenario == 10);
                (old.cv, old.cx, old.cy, old.cnx, old.cny) = (true, 3, 4, 3, 3);
                (screen.cv, screen.cu, screen.cx, screen.cy) =
                    (scenario != 12, scenario == 11, 1, 2);
            }
            13.. => {
                terminal.soft_cursor = scenario == 13;
                terminal.higher_pict = scenario == 13;
                (terminal.x1[0], terminal.x2[0], terminal.y1, terminal.y2) = (0, 1, 0, 0);
                (screen.a[0][0], screen.a[0][1]) = (0, 145);
                (screen.c[0][0], screen.c[0][1]) = (110, 0x2605);
                screen.cv = scenario == 13;
            }
            _ => {}
        }

        writeln!(actual, "case\t{scenario}").unwrap();
        terminals.windows[3] = Some(terminal);
        let result = term_fresh(&mut terminals);
        actual.push_str(&HOOKS.with_borrow_mut(std::mem::take));
        let terminal = terminals.windows[3].as_ref().unwrap();
        writeln!(
            actual,
            "R\t{result}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            u8::from(terminal.total_erase),
            u8::from(terminal.xtra_clear),
            terminal.y1,
            terminal.y2,
            u8::from(terminal.curs_hook.is_some()),
            u8::from(terminal.bigcurs_hook.is_some()),
            u8::from(terminal.wipe_hook.is_some()),
            u8::from(terminal.text_hook.is_some()),
            u8::from(terminal.pict_hook.is_some()),
        )
        .unwrap();
        actual.push('D');
        for row in 0..HEIGHT {
            write!(actual, "\t{},{}", terminal.x1[row], terminal.x2[row]).unwrap();
        }
        actual.push('\n');
        let old = terminal.old.as_deref().unwrap();
        writeln!(
            actual,
            "S\t{}\t{}\t{}\t{}\t{}\t{}",
            u8::from(old.cu),
            u8::from(old.cv),
            old.cx,
            old.cy,
            old.cnx,
            old.cny
        )
        .unwrap();
        for row in 0..HEIGHT {
            write!(actual, "A\t{row}").unwrap();
            for column in 0..WIDTH {
                write!(
                    actual,
                    "\t{},{},{},{}",
                    old.a[row][column],
                    old.c[row][column],
                    old.ta[row][column],
                    old.tc[row][column]
                )
                .unwrap();
            }
            actual.push('\n');
        }
        if scenario >= 13 {
            writeln!(
                actual,
                "F\t{}\t{}\t{}\t{}\t{}",
                terminal.curs_hook.unwrap()(0, 0),
                terminal.bigcurs_hook.unwrap()(1, 0),
                terminal.wipe_hook.unwrap()(0, 0, 0),
                terminal.text_hook.unwrap()(0, 0, 0, 0, None),
                terminal.pict_hook.unwrap()(0, 0, 0, None, None, None, None),
            )
            .unwrap();
        }
    }
    let expected = include_str!("../../../parity/tests/fixtures/terminal-refresh.tsv");
    for (index, (got, want)) in actual.lines().zip(expected.lines()).enumerate() {
        assert_eq!(got, want, "trace line {}", index + 1);
    }
    assert_eq!(actual, expected);
}

// BEGIN GENERATED SIGNATURE STUBS

/// Clear all the terminals.
/// Port of `src/ui-term.c:Term_clear_all:444-463`.
pub fn term_clear_all(terminals: &mut crate::types::state::Terminals) -> crate::types::misc::Errr {
    todo!()
}
/// Make requested changes on all terminals.
/// Port of `src/ui-term.c:Term_fresh_all:468-487`.
pub fn term_fresh_all(
    game_state: &crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
) -> crate::types::misc::Errr {
    todo!()
}
/// Redraw all the terminals.
///
/// Checks term_global_clear to avoid extra clearing operations for the front
/// ends where it is true.
/// Port of `src/ui-term.c:Term_redraw_all:495-520`.
pub fn term_redraw_all(
    game_state: &crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
) -> crate::types::misc::Errr {
    todo!()
}
/// Mentally draw an attr/char at a given location
///
/// Assumes given location and values are valid.
/// Port of `src/ui-term.c:Term_queue_char:609-684`.
pub fn term_queue_char(
    game_state: &crate::types::state::GameState,
    t: Option<&mut crate::ui::types::Term>,
    x: i32,
    y: i32,
    a: i32,
    c: crate::types::misc::Wchar,
    ta: i32,
    tc: crate::types::misc::Wchar,
) {
    todo!()
}
/// Queue a large-sized tile.
/// \param t Is the terminal to modify.
/// \param x Is the column for the upper left corner of the tile.
/// \param y Is the row for the upper left corner of the tile.
/// \param clipy Is the lower bound for rows that should not be modified when
/// writing the large-sized tile.
/// \param a Is the foreground attribute.
/// \param c Is the foreground character.
/// \param a1 Is the background attribute.
/// \param c1 Is the background character.
/// Port of `src/ui-term.c:Term_big_queue_char:698-741`.
pub fn term_big_queue_char(
    game_state: &crate::types::state::GameState,
    t: Option<&mut crate::ui::types::Term>,
    x: i32,
    y: i32,
    clipy: i32,
    a: i32,
    c: crate::types::misc::Wchar,
    a1: i32,
    c1: crate::types::misc::Wchar,
) {
    todo!()
}
/// Mark a spot as needing refresh (see "Term_fresh")
/// Port of `src/ui-term.c:Term_mark:1627-1652`.
pub fn term_mark(
    terminals: &mut crate::types::state::Terminals,
    x: i32,
    y: i32,
) -> crate::types::misc::Errr {
    todo!()
}
/// At a given location, place an attr/char
/// Do not change the cursor position
/// No visual changes until "Term_fresh()".
/// Port of `src/ui-term.c:Term_draw:2103-2120`.
pub fn term_draw(
    game_state: &crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    x: i32,
    y: i32,
    a: i32,
    c: crate::types::misc::Wchar,
) -> crate::types::misc::Errr {
    todo!()
}
/// Using the given attr, add the given char at the cursor.
///
/// We return "-2" if the character is "illegal". XXX XXX
///
/// We return "-1" if the cursor is currently unusable.
///
/// We queue the given attr/char for display at the current
/// cursor location, and advance the cursor to the right,
/// marking it as unusable and returning "1" if it leaves
/// the screen, and otherwise returning "0".
///
/// So when this function, or the following one, return a
/// positive value, future calls to either function will
/// return negative ones.
/// Port of `src/ui-term.c:Term_addch:2139-2163`.
pub fn term_addch(
    game_state: &crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    a: i32,
    c: crate::types::misc::Wchar,
) -> crate::types::misc::Errr {
    todo!()
}
/// Move to a location and, using an attr, add a char
/// Port of `src/ui-term.c:Term_putch:2236-2248`.
pub fn term_putch(
    game_state: &crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    x: i32,
    y: i32,
    a: i32,
    c: crate::types::misc::Wchar,
) -> crate::types::misc::Errr {
    todo!()
}
/// Move to a location and, using an attr, add a big tile
/// Port of `src/ui-term.c:Term_big_putch:2254-2292`.
pub fn term_big_putch(
    game_state: &crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    x: i32,
    y: i32,
    a: i32,
    c: crate::types::misc::Wchar,
) {
    todo!()
}
/// Move to a location and, using an attr, add a string
/// Port of `src/ui-term.c:Term_putstr:2298-2313`.
pub fn term_putstr(
    terminals: &mut crate::types::state::Terminals,
    x: i32,
    y: i32,
    n: i32,
    a: i32,
    s: Option<&std::ffi::CStr>,
) -> crate::types::misc::Errr {
    todo!()
}
/// Redraw (and refresh) the whole window.
/// Port of `src/ui-term.c:Term_redraw:2439-2447`.
pub fn term_redraw(
    game_state: &crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
) -> crate::types::misc::Errr {
    todo!()
}
/// Redraw part of a window.
/// Port of `src/ui-term.c:Term_redraw_section:2453-2492`.
pub fn term_redraw_section(
    game_state: &crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
) -> crate::types::misc::Errr {
    todo!()
}
/// Save the "requested" screen into the "memorized" screen
///
/// Every "Term_save()" should match exactly one "Term_load()" or
/// "Term_load_all()"
/// Port of `src/ui-term.c:Term_save:2802-2827`.
pub fn term_save(
    game_state: &crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
) -> crate::types::misc::Errr {
    todo!()
}
/// Restore the "requested" contents (see above).
///
/// Every "Term_save()" should match exactly one "Term_load()" or
/// "Term_load_all()"
/// Port of `src/ui-term.c:Term_load:2836-2879`.
pub fn term_load(
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
) -> crate::types::misc::Errr {
    todo!()
}
/// Restore the "requested" contents (see above).  Differs from Term_load() in
/// that all the previous saves are replayed from earliest to latest with a
/// redraw for each.  That is useful for accurately restoring the display if
/// the saves include partially overwritten big tiles.
///
/// Every "Term_save()" should match exactly one "Term_load()" or
/// "Term_load_all()"
/// Port of `src/ui-term.c:Term_load_all:2891-2940`.
pub fn term_load_all(
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
) -> crate::types::misc::Errr {
    todo!()
}
/// React to a new physical window size.
/// Port of `src/ui-term.c:Term_resize:2946-3113`.
pub fn term_resize(
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    w: i32,
    h: i32,
) -> crate::types::misc::Errr {
    todo!()
}
/// Emit a 'graphical' symbol and a padding character if appropriate
/// Port of `src/ui-term.c:big_pad:3288-3296`.
pub fn big_pad(
    game_state: &crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    col: i32,
    row: i32,
    a: u8,
    c: crate::types::misc::Wchar,
) -> i32 {
    todo!()
}
/// For the given terminal, return the first row where tiles may be rendered.
/// \param t Is the terminal to be queried.
/// Port of `src/ui-term.c:Term_get_first_tile_row:3302-3347`.
pub fn term_get_first_tile_row(
    terminals: &mut crate::types::state::Terminals,
    t: Option<&mut crate::ui::types::Term>,
) -> i32 {
    todo!()
}
// END GENERATED SIGNATURE STUBS
