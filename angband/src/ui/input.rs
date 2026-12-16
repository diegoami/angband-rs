#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Flush all pending input.
///
/// Actually, remember the flush, using the "inkey_xtra" flag, and in the
/// next call to "inkey()", perform the actual flushing, for efficiency,
/// and correctness of the "inkey()" function.
/// Port of `src/ui-input.c:flush:65-69`.
pub fn flush(
    game_state: &mut crate::types::state::GameState,
    unused: crate::types::event::GameEventType,
    data: Option<&mut crate::types::event::GameEventData>,
    user: Option<&mut dyn std::any::Any>,
) {
    todo!()
}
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
/// Port of `src/ui-input.c:inkey_ex:166-305`.
pub fn inkey_ex(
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
/// Port of `src/ui-input.c:inkey:325-351`.
pub fn inkey(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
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
    buf: Option<&mut std::ffi::CStr>,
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
    buf: Option<&mut std::ffi::CStr>,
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
    buf: Option<&mut std::ffi::CStr>,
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
    buf: Option<&mut std::ffi::CStr>,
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
    buf: Option<&mut std::ffi::CStr>,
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
