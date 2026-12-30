#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::types::state::Terminals;
use crate::ui::term::{term_inkey, term_xtra};
use crate::ui::types::UiEvent;

const SCAN_OFF: i32 = 0;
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

// BEGIN GENERATED SIGNATURE STUBS

/// Get a keypress from the user.
///
/// This function recognizes a few "global parameters".  These are variables
/// which, if set to true before calling this function, will have an effect
/// on this function, and which are always reset to false by this function
/// before this function returns.  Thus they function just like normal
/// parameters, except that most calls to this function can ignore them.
///
/// If "inkey_xtra" is true, then all pending keypresses will be flushed.
/// This is set by flush(), which doesn't actually flush anything itself
/// but uses that flag to trigger delayed flushing.
///
/// If "inkey_scan" is true, then we will immediately return "zero" if no
/// keypress is available, instead of waiting for a keypress.
///
/// If "inkey_flag" is true, then we are waiting for a command in the main
/// map interface, and we shouldn't show a cursor.
///
/// If we are waiting for a keypress, and no keypress is ready, then we will
/// refresh (once) the window which was active when this function was called.
///
/// Note that "back-quote" is automatically converted into "escape" for
/// convenience on machines with no "escape" key.
///
/// If "angband_term[0]" is not active, we will make it active during this
/// function, so that the various "main-xxx.c" files can assume that input
/// is only requested (via "Term_inkey()") when "angband_term[0]" is active.
///
/// Mega-Hack -- Note the use of "inkey_hack" to allow the "Borg" to steal
/// control of the keyboard from the user.
/// Rust ownership signature.
/// Port of `src/ui-input.c:inkey_ex:166-305`.
pub fn inkey_ex(
    game_data: &crate::types::state::GameData,
    player: &crate::player::types::Player,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
) -> crate::ui::types::UiEvent {
    todo!()
}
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
/// Get a "keypress" from the user.
/// Rust ownership signature.
/// Port of `src/ui-input.c:inkey:325-351`.
pub fn inkey(
    game_data: &crate::types::state::GameData,
    player: &crate::player::types::Player,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
) -> crate::ui::types::Keypress {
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
/// Ask the user to respond with a character. Options is a constant string,
/// e.g. "yns"; len is the length of the constant string, and fallback should
/// be the default answer if the user hits escape or an invalid key.
///
/// Example: get_char("Study? ", "yns", 3, 'n')
/// This prompts "Study? [yns]" and defaults to 'n'.
/// Port of `src/ui-input.c:get_char:1300-1329`.
pub fn get_char(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    prompt: Option<&std::ffi::CStr>,
    options: Option<&std::ffi::CStr>,
    len: usize,
    fallback: i8,
) -> i8 {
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
