#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use std::ffi::CStr;

use crate::base::form::strnfmt;
use crate::base::util::TextHooks;
use crate::game::event::event_signal;
use crate::list::options::OPT_SHOW_TARGET;
use crate::player::types::Player;
use crate::rules::target::target_sighted;
use crate::types::event::GameEventType::EVENT_MESSAGE_FLUSH;
use crate::types::state::{EventBus, GameData, GameState, Terminals, Ui, VariadicArg};
use crate::types::target::Target;
use crate::ui::output::prt;
use crate::ui::term::{
    term_activate, term_flush, term_fresh, term_get_cursor, term_inkey, term_set_cursor, term_xtra,
};
use crate::ui::terminals::TerminalId;
use crate::ui::types::{Keypress, UiEvent, UiEventType};

const SCAN_OFF: i32 = 0;
const ESCAPE: u32 = 0xe000;
const TERM_XTRA_DELAY: i32 = 13;

/// Wait for terminal input or stop after the requested number of polls.
/// Port of `src/ui-input.c:inkey_aux:75-104`.
fn inkey_aux(terminals: &mut Terminals, scan_cutoff: i32) -> UiEvent {
    let mut event = UiEvent::default();
    if scan_cutoff == SCAN_OFF {
        term_inkey(terminals, &mut event, true, true);
        return event;
    }

    let mut attempts = 0;
    while term_inkey(terminals, &mut event, false, true) != 0 {
        attempts += 1;
        if attempts >= scan_cutoff {
            return UiEvent::default();
        }
        term_xtra(terminals, TERM_XTRA_DELAY, 10);
    }
    event
}

#[test]
fn terminal_scan_cutoff_matches_pinned_c() {
    use crate::types::misc::Errr;
    use crate::types::state::GameState;
    use crate::ui::term::{term_init, term_keypress};
    use crate::ui::terminals::TerminalId;
    use crate::ui::types::Term;
    use std::sync::Mutex;

    struct Frontend {
        key_poll: usize,
        polls: usize,
        on_bored: bool,
        disconnect: bool,
        calls: Vec<(i32, i32)>,
    }

    static FRONTEND: Mutex<Frontend> = Mutex::new(Frontend {
        key_poll: 0,
        polls: 0,
        on_bored: false,
        disconnect: false,
        calls: Vec::new(),
    });

    fn poll(terminals: &mut Terminals, operation: i32, value: i32) -> Errr {
        const TERM_XTRA_EVENT: i32 = 1;
        const TERM_XTRA_BORED: i32 = 9;
        let mut frontend = FRONTEND.lock().unwrap();
        frontend.calls.push((operation, value));
        if operation == TERM_XTRA_BORED && frontend.on_bored {
            term_keypress(terminals, u32::from(b'b'), 0);
        }
        if operation == TERM_XTRA_EVENT {
            frontend.polls += 1;
            if frontend.polls == frontend.key_poll {
                term_keypress(terminals, u32::from(b'e'), 0);
            }
            if frontend.disconnect {
                terminals.disconnecting = true;
            }
        }
        0
    }

    fn delay(operation: i32, value: i32) -> Errr {
        FRONTEND.lock().unwrap().calls.push((operation, value));
        0
    }

    let cases = include_str!("../../../parity/tests/fixtures/terminal-scan-cutoff.tsv");
    let mut cases = cases.lines();
    assert_eq!(
        cases.next(),
        Some("cutoff\tarrival\tbuffered\tbored\tdisconnect_on_poll\tdisconnected\ttype\tkey\thead\ttail\tfinal_disconnect\thooks")
    );
    for row in cases {
        let fields: Vec<&str> = row.split('\t').collect();
        let [cutoff, arrival, buffered, bored, disconnect_on_poll, disconnected, kind, key, head, tail, final_disconnect, hooks] =
            fields.as_slice()
        else {
            panic!("invalid terminal scan row {row}");
        };
        *FRONTEND.lock().unwrap() = Frontend {
            key_poll: arrival.parse().unwrap(),
            polls: 0,
            on_bored: *bored == "1",
            disconnect: *disconnect_on_poll == "1",
            calls: Vec::new(),
        };
        let mut terminal = Term::default();
        term_init(&GameState::default(), Some(&mut terminal), 8, 2, 16);
        terminal.xtra_hook = Some(delay);
        let mut terminals = Terminals {
            active: Some(TerminalId(0)),
            input_hook: Some(poll),
            disconnecting: *disconnected == "1",
            ..Terminals::default()
        };
        terminals.windows[0] = Some(Box::new(terminal));
        if *buffered == "1" {
            term_keypress(&mut terminals, u32::from(b'q'), 0);
        }

        let event = inkey_aux(&mut terminals, cutoff.parse().unwrap());
        let (actual_kind, code) = match event {
            UiEvent::Key(key) => (key.r#type, key.code),
            UiEvent::Mouse(mouse) => (mouse.r#type, 0),
            UiEvent::Other(kind) => (kind, 0),
        };
        let terminal = terminals.windows[0].as_ref().unwrap();
        let calls = std::mem::take(&mut FRONTEND.lock().unwrap().calls);
        let recorded_hooks = if calls.is_empty() {
            "-".to_owned()
        } else {
            calls
                .iter()
                .map(|(op, value)| format!("{op}:{value}"))
                .collect::<Vec<_>>()
                .join(",")
        };
        assert_eq!(
            (
                actual_kind as i32,
                code,
                terminal.key_head,
                terminal.key_tail,
                terminals.disconnecting,
                recorded_hooks.as_str()
            ),
            (
                kind.parse().unwrap(),
                key.parse().unwrap(),
                head.parse().unwrap(),
                tail.parse().unwrap(),
                *final_disconnect == "1",
                *hooks
            ),
            "{row}",
        );
    }
}

/// Request a flush at the next command input read.
/// Port of `src/ui-input.c:flush:65-69`.
pub fn flush(
    terminals: &mut Terminals,
    _event: crate::types::event::GameEventType,
    _data: Option<&mut crate::types::event::GameEventData>,
    _user: Option<&mut dyn std::any::Any>,
) {
    terminals.input.flush_pending = true;
}

#[test]
fn terminal_flush_request_matches_pinned_c() {
    use crate::types::event::GameEventType::EVENT_INPUT_FLUSH;
    use crate::types::state::GameState;
    use crate::ui::term::{term_init, term_keypress};
    use crate::ui::terminals::TerminalId;
    use crate::ui::types::{Keypress, Term, UiEventType};
    use std::fmt::Write;

    fn record(trace: &mut String, scenario: &str, terminals: &Terminals) {
        let terminal = terminals.windows[0].as_ref().unwrap();
        let key = if terminal.key_head != terminal.key_tail {
            match terminal.key_queue[usize::from(terminal.key_tail)] {
                UiEvent::Key(key) => key.code,
                _ => panic!("the queued event is a keypress"),
            }
        } else {
            0
        };
        let input = &terminals.input;
        writeln!(
            trace,
            "{scenario} {} {} {} {} {} {} {}",
            u8::from(input.flush_pending),
            input.scan_cutoff,
            u8::from(input.waiting_for_command),
            input.pending_keys.front().map_or(0, |key| key.code),
            terminal.key_head,
            terminal.key_tail,
            key,
        )
        .unwrap();
    }

    let mut terminal = Term::default();
    term_init(&GameState::default(), Some(&mut terminal), 8, 2, 16);
    let mut terminals = Terminals {
        active: Some(TerminalId(0)),
        ..Terminals::default()
    };
    terminals.windows[0] = Some(Box::new(terminal));
    terminals.input.scan_cutoff = 19;
    terminals.input.waiting_for_command = true;
    terminals.input.pending_keys.push_back(Keypress {
        r#type: UiEventType::EVT_KBRD,
        code: u32::from(b'm'),
        mods: 0,
    });
    assert_eq!(term_keypress(&mut terminals, u32::from(b'q'), 0), 0);

    let mut trace = String::new();
    record(&mut trace, "before", &terminals);
    flush(&mut terminals, EVENT_INPUT_FLUSH, None, None);
    record(&mut trace, "requested", &terminals);
    flush(&mut terminals, EVENT_INPUT_FLUSH, None, None);
    record(&mut trace, "repeated", &terminals);

    terminals.input.pending_keys.clear();
    terminals.input.flush_pending = false;
    terminals.input.scan_cutoff = 0;
    terminals.input.waiting_for_command = false;
    let terminal = terminals.windows[0].as_mut().unwrap();
    terminal.key_tail = terminal.key_head;
    flush(&mut terminals, EVENT_INPUT_FLUSH, None, None);
    record(&mut trace, "empty", &terminals);
    assert_eq!(
        trace,
        include_str!("../../../parity/tests/fixtures/terminal-delayed-flush.txt")
    );
}

/// Read an event from the game's terminal, preserving the previous window and cursor.
/// Port of `src/ui-input.c:inkey_ex:166-305`.
pub fn inkey_ex(
    game_data: &GameData,
    player: &Player,
    target: &mut Target,
    game_state: &mut GameState,
    terminals: &mut Terminals,
    ui: &mut dyn Ui,
) -> UiEvent {
    let former_terminal = terminals.active;
    if terminals.input.flush_pending {
        term_flush(terminals);
        terminals.input.pending_keys.clear();
        terminals.input.flush_pending = false;
    }

    while let Some(key) = terminals
        .input
        .pending_keys
        .pop_front()
        .filter(|key| key.code != 0)
    {
        terminals.input.waiting_for_command = false;
        terminals.input.scan_cutoff = 0;
        match key.code {
            code if code == u32::from(b'(') => terminals.input.keymap_auto_more = true,
            code if code == u32::from(b')') => terminals.input.keymap_auto_more = false,
            _ => return UiEvent::Key(key),
        }
    }
    terminals.input.keymap_auto_more = false;
    terminals.input.pending_keys.clear();

    const MAIN_SCREEN: TerminalId = TerminalId(0);
    let cutoff = terminals.input.scan_cutoff;
    let mut cursor_visible = false;
    if terminals.windows[MAIN_SCREEN.0].is_none() {
        terminals.input.waiting_for_command = false;
        terminals.input.scan_cutoff = 0;
        return UiEvent::Other(UiEventType::EVT_DISCONNECT);
    }
    if let Some(window) = former_terminal
        .and_then(|id| terminals.windows.get_mut(id.0))
        .and_then(Option::as_deref_mut)
    {
        term_get_cursor(window, &mut cursor_visible);
        if cutoff == 0
            && (!terminals.input.waiting_for_command
                || terminals.input.screen_save_depth != 0
                || (player.opts.opt[OPT_SHOW_TARGET as usize]
                    && game_state.cave.is_some_and(|chunk| {
                        target_sighted(game_data, player, game_state, chunk, target, ui)
                    })))
        {
            term_set_cursor(window, true);
        }
    }
    term_activate(terminals, Some(MAIN_SCREEN));

    let mut event = UiEvent::default();
    let mut refreshed = false;
    while input_event_type(event) == UiEventType::EVT_NONE {
        let mut peek = UiEvent::default();
        if cutoff == u32::MAX && term_inkey(terminals, &mut peek, false, false) != 0 {
            break;
        }
        if !refreshed && term_inkey(terminals, &mut peek, false, false) != 0 {
            term_activate(terminals, former_terminal);
            term_fresh(terminals);
            term_activate(terminals, Some(MAIN_SCREEN));
            game_state.character_saved = false;
            refreshed = true;
        }
        event = inkey_aux(terminals, cutoff as i32);
        if input_event_type(event) == UiEventType::EVT_NONE {
            if cutoff != 0 {
                break;
            }
            let can_poll = terminals
                .active
                .and_then(|id| terminals.windows.get(id.0))
                .and_then(Option::as_deref)
                .is_some_and(|window| {
                    terminals.input_hook.is_some()
                        || window.xtra_hook.is_some()
                        || window.key_head != window.key_tail
                });
            if !can_poll {
                event = UiEvent::Other(UiEventType::EVT_DISCONNECT);
                break;
            }
        }
        if let UiEvent::Key(key) = &mut event {
            if key.code == u32::from(b'`') {
                key.code = ESCAPE;
            }
        }
    }

    term_activate(terminals, former_terminal);
    if let Some(window) = former_terminal
        .and_then(|id| terminals.windows.get_mut(id.0))
        .and_then(Option::as_deref_mut)
    {
        term_set_cursor(window, cursor_visible);
    }
    terminals.input.waiting_for_command = false;
    terminals.input.scan_cutoff = 0;
    event
}

/// Read a keypress, translating the accepted mouse and frontend events.
/// Port of `src/ui-input.c:inkey:325-351`.
pub fn inkey(
    game_data: &GameData,
    player: &Player,
    target: &mut Target,
    game_state: &mut GameState,
    terminals: &mut Terminals,
    ui: &mut dyn Ui,
) -> Keypress {
    let keyboard = |code| Keypress {
        r#type: UiEventType::EVT_KBRD,
        code,
        mods: 0,
    };
    loop {
        let event = inkey_ex(game_data, player, target, game_state, terminals, ui);
        match input_event_type(event) {
            UiEventType::EVT_ESCAPE | UiEventType::EVT_DISCONNECT => return keyboard(ESCAPE),
            UiEventType::EVT_MOUSE => {
                let left = matches!(event, UiEvent::Mouse(mouse) if mouse.button == 1);
                return keyboard(if left { u32::from(b'\n') } else { ESCAPE });
            }
            UiEventType::EVT_KBRD | UiEventType::EVT_BUTTON => {
                return match event {
                    UiEvent::Key(key) => Keypress {
                        r#type: UiEventType::EVT_KBRD,
                        ..key
                    },
                    _ => keyboard(0),
                };
            }
            _ => {}
        }
    }
}

fn input_event_type(event: UiEvent) -> UiEventType {
    match event {
        UiEvent::Key(key) => key.r#type,
        UiEvent::Mouse(mouse) => mouse.r#type,
        UiEvent::Other(kind) => kind,
    }
}

#[test]
fn terminal_command_input_matches_pinned_c() {
    use crate::types::event::GameEventType::EVENT_INPUT_FLUSH;
    use crate::types::misc::Errr;
    use crate::ui::term::{term_event_push, term_init, term_keypress};
    use crate::ui::types::{Mouseclick, Term};
    use std::cell::RefCell;
    use std::fmt::Write as _;

    #[derive(Default)]
    struct Frontend {
        hooks: String,
        polls: u32,
        arrival: u32,
    }

    thread_local! {
        static FRONTEND: RefCell<Frontend> = RefCell::new(Frontend::default());
    }

    fn record(window: usize, operation: i32, value: i32) {
        FRONTEND.with_borrow_mut(|frontend| {
            writeln!(frontend.hooks, "X\t{window}\t{operation}\t{value}").unwrap();
        });
    }

    fn main_hook(operation: i32, value: i32) -> Errr {
        record(0, operation, value);
        0
    }

    fn other_hook(operation: i32, value: i32) -> Errr {
        record(1, operation, value);
        0
    }

    fn poll(terminals: &mut Terminals, operation: i32, value: i32) -> Errr {
        record(terminals.active.unwrap().0, operation, value);
        let arrived = FRONTEND.with_borrow_mut(|frontend| {
            frontend.polls += 1;
            frontend.polls == frontend.arrival
        });
        if arrived {
            term_keypress(terminals, u32::from(b'e'), 0);
        }
        0
    }

    fn append_result(
        actual: &mut String,
        former: TerminalId,
        terminals: &Terminals,
        state: &GameState,
        event: UiEvent,
    ) {
        actual.push_str(&FRONTEND.with_borrow_mut(|frontend| std::mem::take(&mut frontend.hooks)));
        let (code, mods, x, y, button) = match event {
            UiEvent::Key(key) => (key.code, key.mods, 0, 0, 0),
            UiEvent::Mouse(mouse) => (0, mouse.mods, mouse.x, mouse.y, mouse.button),
            UiEvent::Other(_) => (0, 0, 0, 0, 0),
        };
        let window = terminals.windows[former.0].as_ref().unwrap();
        let main = terminals.windows[0].as_ref().unwrap();
        writeln!(actual, "R\t{}\t{code}\t{mods}\t{x}\t{y}\t{button}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            input_event_type(event) as i32, terminals.active.unwrap().0,
            u8::from(window.scr.as_ref().unwrap().cv), u8::from(window.old.as_ref().unwrap().cv),
            u8::from(main.scr.as_ref().unwrap().cv), u8::from(main.old.as_ref().unwrap().cv),
            u8::from(state.character_saved), terminals.input.scan_cutoff,
            u8::from(terminals.input.waiting_for_command),
            u8::from(terminals.input.pending_keys.front().is_some_and(|key| key.code != 0)),
            window.key_head, window.key_tail, main.key_head, main.key_tail,
        ).unwrap();
    }

    let data = GameData::default();
    let mut ui = InputTestUi;
    let mut actual = String::new();
    let key = |code: u8, mods| Keypress {
        r#type: UiEventType::EVT_KBRD,
        code: u32::from(code),
        mods,
    };
    let macro_keys = [key(b'(', 0), key(b'A', 1), key(b')', 0), key(b'B', 2)];
    for scenario in 0..20 {
        FRONTEND.with_borrow_mut(|frontend| *frontend = Frontend::default());
        let mut state = GameState {
            character_saved: true,
            ..GameState::default()
        };
        let mut target = Target::default();
        let mut player = Player::default();
        let mut terminals = Terminals {
            active: Some(TerminalId(0)),
            input_hook: Some(poll),
            ..Terminals::default()
        };
        for (index, handler) in [main_hook as fn(i32, i32) -> Errr, other_hook]
            .into_iter()
            .enumerate()
        {
            let mut window = Box::<Term>::default();
            assert_eq!(term_init(&state, Some(&mut window), 8, 2, 8), 0);
            window.mapped_flag = true;
            window.active_flag = true;
            window.total_erase = false;
            window.xtra_clear = false;
            window.never_bored = true;
            (window.y1, window.y2) = (2, 0);
            window.xtra_hook = Some(handler);
            terminals.windows[index] = Some(window);
        }
        match scenario {
            0 => {
                terminals.input.pending_keys.extend(macro_keys);
                terminals.input.scan_cutoff = 3;
                terminals.input.waiting_for_command = true;
            }
            1 => terminals.input.pending_keys.push_back(key(b'`', 0)),
            2 => {
                term_keypress(&mut terminals, u32::from(b'`'), 4);
            }
            3 => terminals.input.scan_cutoff = u32::MAX,
            4 => {
                terminals.input.scan_cutoff = 3;
                let other = terminals.windows[1].as_mut().unwrap();
                (other.total_erase, other.xtra_clear) = (true, true);
            }
            5..=8 => {
                FRONTEND.with_borrow_mut(|frontend| frontend.arrival = 2);
                terminals.input.waiting_for_command = scenario >= 7;
                terminals.input.screen_save_depth = i16::from(scenario == 8);
                if scenario == 6 {
                    terminals.input.pending_keys.extend(macro_keys);
                    flush(&mut terminals, EVENT_INPUT_FLUSH, None, None);
                    terminals.active = Some(TerminalId(1));
                    term_keypress(&mut terminals, u32::from(b's'), 0);
                }
            }
            9..=10 => {
                let mouse = UiEvent::Mouse(Mouseclick {
                    r#type: UiEventType::EVT_MOUSE,
                    x: 4,
                    y: 1,
                    button: if scenario == 9 { 1 } else { 2 },
                    mods: 0,
                });
                term_event_push(&mut terminals, Some(&mouse));
            }
            11 => {
                let button = UiEvent::Key(Keypress {
                    r#type: UiEventType::EVT_BUTTON,
                    ..key(b'W', 2)
                });
                term_event_push(&mut terminals, Some(&button));
            }
            12..=13 => {
                let other = UiEvent::Other(if scenario == 12 {
                    UiEventType::EVT_DISCONNECT
                } else {
                    UiEventType::EVT_ESCAPE
                });
                term_event_push(&mut terminals, Some(&other));
            }
            14 => {
                term_keypress(&mut terminals, u32::from(b'k'), 0);
                term_event_push(
                    &mut terminals,
                    Some(&UiEvent::Other(UiEventType::EVT_RESIZE)),
                );
            }
            15 => {
                term_keypress(&mut terminals, u32::from(b'i'), 0);
                terminals.input.scan_cutoff = u32::MAX;
                terminals.windows[1]
                    .as_mut()
                    .unwrap()
                    .scr
                    .as_mut()
                    .unwrap()
                    .cv = true;
            }
            16 => {
                terminals.input.pending_keys.push_back(key(b'(', 0));
                term_keypress(&mut terminals, u32::from(b'm'), 0);
            }
            17 => {
                terminals.input.scan_cutoff = 5;
                FRONTEND.with_borrow_mut(|frontend| frontend.arrival = 4);
            }
            18 => {
                term_keypress(&mut terminals, u32::from(b'a'), 0);
            }
            19 => {
                term_keypress(&mut terminals, u32::from(b'v'), 0);
                player.opts.opt[OPT_SHOW_TARGET as usize] = true;
                terminals.input.waiting_for_command = true;
            }
            _ => unreachable!(),
        }
        let former = TerminalId(usize::from(scenario != 18));
        terminals.active = Some(former);
        writeln!(actual, "C\t{scenario}").unwrap();
        let event = if (9..=14).contains(&scenario) {
            UiEvent::Key(inkey(
                &data,
                &player,
                &mut target,
                &mut state,
                &mut terminals,
                &mut ui,
            ))
        } else {
            inkey_ex(
                &data,
                &player,
                &mut target,
                &mut state,
                &mut terminals,
                &mut ui,
            )
        };
        append_result(&mut actual, former, &terminals, &state, event);
        if scenario == 0 {
            assert!(terminals.input.keymap_auto_more);
            let event = inkey_ex(
                &data,
                &player,
                &mut target,
                &mut state,
                &mut terminals,
                &mut ui,
            );
            append_result(&mut actual, former, &terminals, &state, event);
            assert!(!terminals.input.keymap_auto_more);
        }
    }
    let expected = include_str!("../../../parity/tests/fixtures/terminal-command-input.tsv");
    for (index, (got, want)) in actual.lines().zip(expected.lines()).enumerate() {
        assert_eq!(got, want, "trace line {}", index + 1);
    }
    assert_eq!(actual, expected);

    let mut state = GameState::default();
    let mut target = Target::default();
    let player = Player::default();
    let mut terminals = Terminals::default();
    assert_eq!(
        inkey_ex(
            &data,
            &player,
            &mut target,
            &mut state,
            &mut terminals,
            &mut ui
        ),
        UiEvent::Other(UiEventType::EVT_DISCONNECT)
    );
    let mut window = Box::<Term>::default();
    assert_eq!(term_init(&state, Some(&mut window), 8, 2, 8), 0);
    terminals.windows[0] = Some(window);
    terminals.active = Some(TerminalId(0));
    assert_eq!(
        inkey_ex(
            &data,
            &player,
            &mut target,
            &mut state,
            &mut terminals,
            &mut ui
        ),
        UiEvent::Other(UiEventType::EVT_DISCONNECT)
    );
}

#[cfg(test)]
struct InputTestUi;

#[cfg(test)]
impl Ui for InputTestUi {}

/// Prompt for a character, apply the option list, and erase the prompt.
/// Port of `src/ui-input.c:get_char:1300-1329`.
pub fn get_char(
    game_data: &GameData,
    player: &Player,
    event_bus: &mut EventBus,
    target: &mut Target,
    game_state: &mut GameState,
    terminals: &mut Terminals,
    ui: &mut dyn Ui,
    text_hooks: &TextHooks,
    prompt: &CStr,
    options: &CStr,
    _len: usize,
    fallback: i8,
) -> i8 {
    event_signal(event_bus, EVENT_MESSAGE_FLUSH);

    let mut buffer = [0; 80];
    let length = strnfmt(
        &mut buffer,
        78,
        Some(c"%.70s[%s] "),
        &[
            VariadicArg::Text(prompt.to_owned()),
            VariadicArg::Text(options.to_owned()),
        ],
    );
    let message = CStr::from_bytes_with_nul(&buffer[..=length]).expect("formatted prompt string");
    prt(terminals, text_hooks, Some(message), 0, 0);

    let key = inkey(game_data, player, target, game_state, terminals, ui);
    let code = u8::try_from(key.code).map_or(key.code as u8, |byte| byte.to_ascii_lowercase());
    let answer = if options.to_bytes_with_nul().contains(&code) {
        code as i8
    } else {
        fallback
    };
    prt(terminals, text_hooks, Some(c""), 0, 0);
    answer
}

#[test]
fn terminal_character_prompt_matches_pinned_c() {
    use crate::game::event::event_add_handler;
    use crate::types::event::{GameEventData, GameEventType};
    use crate::types::misc::{Errr, HostDataId};
    use crate::ui::term::{term_event_push, term_init};
    use crate::ui::types::Term;
    use std::cell::RefCell;
    use std::ffi::CString;
    use std::fmt::Write as _;

    #[derive(Default)]
    struct Frontend {
        trace: String,
        reply: u32,
        sent: bool,
    }

    thread_local! {
        static FRONTEND: RefCell<Frontend> = RefCell::new(Frontend::default());
    }

    fn show_row(trace: &mut String, label: &str, terminal: &Term) {
        let screen = terminal.scr.as_deref().unwrap();
        write!(
            trace,
            "{label}\t{}\t{}\t{}",
            screen.cx,
            screen.cy,
            u8::from(screen.cu)
        )
        .unwrap();
        for (attr, character) in screen.a[0].iter().zip(&screen.c[0]) {
            write!(trace, "\t{attr},{character}").unwrap();
        }
        trace.push('\n');
    }

    fn poll(terminals: &mut Terminals, operation: i32, _value: i32) -> Errr {
        const TERM_XTRA_EVENT: i32 = 1;
        let key = FRONTEND.with_borrow_mut(|frontend| {
            if operation != TERM_XTRA_EVENT || frontend.sent {
                return None;
            }
            let terminal = terminals.windows[0].as_deref().unwrap();
            show_row(&mut frontend.trace, "P", terminal);
            frontend.sent = true;
            Some(UiEvent::Key(Keypress {
                r#type: UiEventType::EVT_KBRD,
                code: frontend.reply,
                mods: 0,
            }))
        });
        if let Some(key) = key {
            term_event_push(terminals, Some(&key));
        }
        0
    }

    fn record_message_flush(
        _event: GameEventType,
        _data: Option<&mut GameEventData>,
        _user: Option<HostDataId>,
    ) {
        FRONTEND.with_borrow_mut(|frontend| frontend.trace.push_str("M\n"));
    }

    let ascii = CString::new("x".repeat(89)).unwrap();
    let utf8 = CString::new(format!("x{}", "é".repeat(40))).unwrap();
    let cases: [(i32, &CStr, &CStr, usize, i8, u32); 11] = [
        (22, c"Study? ", c"yns", 3, b'n' as i8, u32::from(b'Y')),
        (22, c"Study? ", c"yns", 3, b'n' as i8, u32::from(b'q')),
        (22, c"Study? ", c"yns", 3, b'n' as i8, ESCAPE),
        (18, c"Choose ", c"A", 1, b'?' as i8, u32::from(b'A')),
        (18, c"Empty ", c"", 0, 0xe9u8 as i8, u32::from(b'x')),
        (17, c"Pick ", c"ab", 0, b'a' as i8, u32::from(b'b')),
        (
            82,
            &ascii,
            c"abcdefghijklmnop",
            16,
            b'a' as i8,
            u32::from(b'p'),
        ),
        (18, c"Réessayer? ", c"ab", 2, b'b' as i8, 0x161),
        (82, &utf8, c"ab", 2, b'b' as i8, u32::from(b'a')),
        (17, c"Unicode ", c"B", 1, b'a' as i8, 0x142),
        (11, c"Full sentence ", c" ", 1, b'?' as i8, u32::from(b' ')),
    ];
    let data = GameData::default();
    let player = Player::default();
    let mut ui = InputTestUi;
    let text_hooks = TextHooks::default();
    let mut actual = String::new();
    for (scenario, (width, prompt, options, length, fallback, reply)) in
        cases.into_iter().enumerate()
    {
        FRONTEND.with_borrow_mut(|frontend| {
            *frontend = Frontend {
                reply,
                ..Frontend::default()
            }
        });
        let mut state = GameState::default();
        let mut events = EventBus::default();
        event_add_handler(&mut events, EVENT_MESSAGE_FLUSH, record_message_flush, None);
        let mut target = Target::default();
        let mut terminals = Terminals {
            active: Some(TerminalId(0)),
            input_hook: Some(poll),
            ..Terminals::default()
        };
        let mut terminal = Box::<Term>::default();
        assert_eq!(term_init(&state, Some(&mut terminal), width, 2, 8), 0);
        terminal.active_flag = true;
        terminal.mapped_flag = true;
        terminal.never_bored = true;
        terminal.total_erase = false;
        terminal.xtra_clear = false;
        (terminal.y1, terminal.y2) = (2, 0);
        let screen = terminal.scr.as_deref_mut().unwrap();
        screen.a[0].fill(3);
        screen.c[0].fill(i32::from(b'*'));
        terminals.windows[0] = Some(terminal);

        writeln!(actual, "C\t{scenario}").unwrap();
        let reply = get_char(
            &data,
            &player,
            &mut events,
            &mut target,
            &mut state,
            &mut terminals,
            &mut ui,
            &text_hooks,
            prompt,
            options,
            length,
            fallback,
        );
        actual.push_str(&FRONTEND.with_borrow_mut(|frontend| std::mem::take(&mut frontend.trace)));
        writeln!(actual, "R\t{reply}").unwrap();
        show_row(&mut actual, "E", terminals.windows[0].as_deref().unwrap());
    }
    let expected = include_str!("../../../parity/tests/fixtures/terminal-character-prompt.tsv");
    for (index, (got, want)) in actual.lines().zip(expected.lines()).enumerate() {
        assert_eq!(got, want, "trace line {}", index + 1);
    }
    assert_eq!(actual, expected);
}

// BEGIN GENERATED SIGNATURE STUBS

/// Get a keypress or mouse click from the user and ignore it.
/// Port of `src/ui-input.c:anykey:311-320`.
pub fn anykey(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
) {
    todo!()
}
/// Get a "keypress" or a "mousepress" from the user.
/// on return the event must be either a key press or a mouse press
/// Port of `src/ui-input.c:inkey_m:357-381`.
pub fn inkey_m(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
) -> crate::ui::types::UiEvent {
    todo!()
}
/// Output a message to the top line of the screen.
///
/// Break long messages into multiple pieces (40-72 chars).
///
/// Allow multiple short messages to "share" the top line.
///
/// Prompt the user to make sure he has a chance to read them.
///
/// These messages are memorized for later reference (see above).
///
/// We could do a "Term_fresh()" to provide "flicker" if needed.
///
/// The global "msg_flag" variable can be cleared to tell us to "erase" any
/// "pending" messages still on the screen, instead of using "msg_flush()".
/// This should only be done when the user is known to have read the message.
///
/// We must be very careful about using the "msg("%s", )" functions without
/// explicitly calling the special "msg("%s", NULL)" function, since this may
/// result in the loss of information if the screen is cleared, or if anything
/// is displayed on the top line.
///
/// Note that "msg("%s", NULL)" will clear the top line even if no
/// messages are pending.
/// Port of `src/ui-input.c:display_message:487-595`.
pub fn display_message(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    messages: &mut crate::types::state::Messages,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    unused: crate::types::event::GameEventType,
    data: Option<&mut crate::types::event::GameEventData>,
    user: Option<&mut dyn std::any::Any>,
) {
    todo!()
}
/// Flush the output before displaying for emphasis
/// Port of `src/ui-input.c:bell_message:600-607`.
pub fn bell_message(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    messages: &mut crate::types::state::Messages,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    unused: crate::types::event::GameEventType,
    data: Option<&mut crate::types::event::GameEventData>,
    user: Option<&mut dyn std::any::Any>,
) {
    todo!()
}
/// Print the queued messages.
/// Port of `src/ui-input.c:message_flush:612-638`.
pub fn message_flush(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    unused: crate::types::event::GameEventType,
    data: Option<&mut crate::types::event::GameEventData>,
    user: Option<&mut dyn std::any::Any>,
) {
    todo!()
}
/// Clear the bottom part of the screen
/// Port of `src/ui-input.c:clear_from:644-651`.
pub fn clear_from(terminals: &mut crate::types::state::Terminals, row: i32) {
    todo!()
}
/// The default "keypress handling function" for askfor_aux()/askfor_aux_ext(),
/// this takes the given keypress, input buffer, length, etc, and does the
/// appropriate action for that keypress, such as moving the cursor left or
/// inserting a character.
///
/// It should return true when editing of the buffer is "complete" (e.g. on
/// the press of RETURN).
/// Port of `src/ui-input.c:askfor_aux_keypress:662-807`.
pub fn askfor_aux_keypress(
    event_bus: &mut crate::types::state::EventBus,
    buf: &mut [u8],
    buflen: usize,
    curs: Option<&mut usize>,
    len: Option<&mut usize>,
    keypress: crate::ui::types::Keypress,
    firsttime: bool,
) -> bool {
    todo!()
}
/// Handle a mouse event during editing of a string.  This is the default mouse
/// event handler for askfor_aux_ext().
///
/// \param buf is the buffer with the string to be edited.
/// \param buflen is the maximum number of characters that may be stored in buf.
/// \param curs is the pointer to the position of the cursor in the buffer.
/// \param len is the pointer to position of the first null character in the
/// buffer.
/// \param mouse is a description of the mouse event to handle.
/// \param firsttime is whether or not this is the first call to the keypress or
/// mouse handler in this editing session.
/// \return zero if the editing session should continue, one if the editing
/// session should end and the current contents of the buffer be accepted, or
/// two if the editing session should end and the current contents of the buffer
/// be rejected.
///
/// askfor_aux_mouse() is very simple.  Any mouse click terminates the editing
/// session, and if that click is with the second button, the result of the
/// editing is rejected.
/// Port of `src/ui-input.c:askfor_aux_mouse:831-835`.
pub fn askfor_aux_mouse(
    buf: &mut [u8],
    buflen: usize,
    curs: Option<&mut usize>,
    len: Option<&mut usize>,
    mouse: crate::ui::types::Mouseclick,
    firsttime: bool,
) -> i32 {
    todo!()
}
/// Get some input at the cursor location.
///
/// The buffer is assumed to have been initialized to a default string.
/// Note that this string is often "empty" (see below).
///
/// The default buffer is displayed in yellow until cleared, which happens
/// on the first keypress, unless that keypress is Return.
///
/// Normal chars clear the default and append the char.
/// Backspace clears the default or deletes the final char.
/// Return accepts the current buffer contents and returns true.
/// Escape clears the buffer and the window and returns false.
///
/// Note that 'len' refers to the size of the buffer.  The maximum length
/// of the input is 'len-1'.
///
/// 'keypress_h' is a pointer to a function to handle keypresses, altering
/// the input buffer, cursor position and suchlike as required.  See
/// 'askfor_aux_keypress' (the default handler if you supply NULL for
/// 'keypress_h') for an example.
/// Port of `src/ui-input.c:askfor_aux:860-915`.
pub fn askfor_aux(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    buf: &mut [u8],
    len: usize,
    keypress_h: Option<
        &dyn Fn(
            Option<&mut std::ffi::CStr>,
            usize,
            Option<&mut usize>,
            Option<&mut usize>,
            crate::ui::types::Keypress,
            bool,
        ) -> bool,
    >,
) -> bool {
    todo!()
}
/// Act like askfor_aux() but allow customization of what happens with mouse
/// input.
///
/// \param buf is the buffer with the string to edit.
/// \param len is the maximum number of characters buf can hold.
/// \param keypress_h is the function to call to handle a keypress.  It may be
/// NULL.  In that case, askfor_aux_keypress() is used.  The function takes
/// six arguments and should return whether or not to end this editing
/// session.  The first argument is the buffer with the string to be edited.  The
/// second argument is the maximum number of characters that can be stored in
/// that buffer.  The third argument is a pointer to the position of the cursor
/// in the buffer.  The fourth argument is a pointer to the position of the
/// first null character in the buffer.  The fifth argument is a description of
/// the keypress to be handled.  The sixth argument is whether or not this is
/// the first call to the keypress handler or mouse handler in this editing
/// session.
/// \param mouse_h is the function to call to handle a mouse click.  It may be
/// NULL.  In that case, askfor_aux_mouse() is used.  The function takes six
/// arguments and should either return zero (this editing should session should
/// continue), one (this editing session should end and the result in the buffer
/// be accepted), or a non-zero value other than one (this editing session should
/// end and the result in the buffer should not be accepted).  The first argument
/// is the buffer with the string to be edited.  The second argument is the
/// maximum number of characters that can be stored in that buffer.  The third
/// argument is a pointer to the position of the cursor in the buffer.  The
/// fourth argument is a pointer to the position of the first null character in
/// the buffer.  The fifth argument is a description of the keypress to be
/// handled.  The sixth argument is whether or not this is the first call to the
/// keypress handler or mouse handler in this editing session.
/// Port of `src/ui-input.c:askfor_aux_ext:949-1020`.
pub fn askfor_aux_ext(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    buf: &mut [u8],
    len: usize,
    keypress_h: Option<
        &dyn Fn(
            Option<&mut std::ffi::CStr>,
            usize,
            Option<&mut usize>,
            Option<&mut usize>,
            crate::ui::types::Keypress,
            bool,
        ) -> bool,
    >,
    mouse_h: Option<
        &dyn Fn(
            Option<&mut std::ffi::CStr>,
            usize,
            Option<&mut usize>,
            Option<&mut usize>,
            crate::ui::types::Mouseclick,
            bool,
        ) -> i32,
    >,
) -> bool {
    todo!()
}
/// Gets a name for the character, reacting to name changes.
///
/// If sf is true, we change the savefile name depending on the character name.
/// Port of `src/ui-input.c:get_character_name:1145-1169`.
pub fn get_character_name(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    buf: &mut [u8],
    buflen: usize,
) -> bool {
    todo!()
}
/// Port of `src/ui-input.c:get_com_ex:1419-1444`.
pub fn get_com_ex(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    prompt: Option<&std::ffi::CStr>,
    command: Option<&mut crate::ui::types::UiEvent>,
) -> bool {
    todo!()
}
/// Pause for user response
///
/// This function is stupid.  XXX XXX XXX
/// Port of `src/ui-input.c:pause_line:1452-1458`.
pub fn pause_line(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    tm: Option<&mut crate::ui::types::Term>,
) {
    todo!()
}
/// Initialise the UI hooks to give input asked for by the game
/// Port of `src/ui-input.c:textui_input_init:1789-1808`.
pub fn textui_input_init(ui: &mut dyn crate::types::state::Ui) {
    todo!()
}
/// Request a command from the user.
///
/// Note that "caret" ("^") is treated specially, and is used to
/// allow manual input of control characters.  This can be used
/// on many machines to request repeated tunneling (Ctrl-H) and
/// on the Macintosh to request "Control-Caret".
///
/// Note that "backslash" is treated specially, and is used to bypass any
/// keymap entry for the following character.  This is useful for macros.
/// Port of `src/ui-input.c:textui_get_command:1874-1990`.
pub fn textui_get_command(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    count: Option<&mut i32>,
) -> crate::ui::types::UiEvent {
    todo!()
}
/// Check no currently worn items are stopping the action 'c'
/// Port of `src/ui-input.c:key_confirm_command:1995-2020`.
pub fn key_confirm_command(
    player: &crate::player::types::Player,
    game_state: &crate::types::state::GameState,
    c: u8,
) -> bool {
    todo!()
}
/// Process a textui keypress.
/// Port of `src/ui-input.c:textui_process_key:2026-2040`.
pub fn textui_process_key(kp: crate::ui::types::Keypress, c: Option<&mut u8>, count: i32) -> bool {
    todo!()
}
// END GENERATED SIGNATURE STUBS
