#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

/// The message buffer: the C's `messages`, `message_head` and the rest of
/// `message.c`'s state, which T2.11 adds. Defined here so that
/// `crate::types::state::Messages` is this struct (STATE_HOMES, T2.37).
#[derive(Debug, Default)]
pub struct Messages {}

// BEGIN GENERATED SIGNATURE STUBS

/// Initialise the messages package.  Should be called before using any other
/// functions in the package.
/// Port of `src/message.c:messages_init:72-76`.
pub fn messages_init(messages: &mut crate::types::state::Messages) {
    todo!()
}
/// Free the message package.
/// Port of `src/message.c:messages_free:81-102`.
pub fn messages_free(messages: &mut crate::types::state::Messages) {
    todo!()
}
/// Return the current number of messages stored.
/// Port of `src/message.c:messages_num:107-110`.
pub fn messages_num(messages: &mut crate::types::state::Messages) -> u16 {
    todo!()
}
/// Save a new message into the memory buffer, with text `str` and type `type`.
/// The type should be one of the MSG_ constants defined in message.h.
///
/// The new message may not be saved if it is identical to the one saved before
/// it, in which case the "count" of the message will be increased instead.
/// This count can be fetched using the message_count() function.
/// Port of `src/message.c:message_add:124-160`.
pub fn message_add(
    messages: &mut crate::types::state::Messages,
    str: Option<&std::ffi::CStr>,
    r#type: u16,
) {
    todo!()
}
/// Returns the text of the message of age `age`.  The age of the most recently
/// saved message is 0, the one before that is of age 1, etc.
///
/// Returns the empty string if the no messages of the age specified are
/// available.
/// Port of `src/message.c:message_str:185-189`.
pub fn message_str(
    messages: &mut crate::types::state::Messages,
    age: u16,
) -> Option<&std::ffi::CStr> {
    todo!()
}
/// Returns the number of times the message of age `age` was saved. The age of
/// the most recently saved message is 0, the one before that is of age 1, etc.
///
/// In other words, if message_add() was called five times, one after the other,
/// with the message "The orc sets your hair on fire.", then the text will only
/// have one age (age = 0), but will have a count of 5.
/// Port of `src/message.c:message_count:199-203`.
pub fn message_count(messages: &mut crate::types::state::Messages, age: u16) -> u16 {
    todo!()
}
/// Returns the type of the message of age `age`.  The age of the most recently
/// saved message is 0, the one before that is of age 1, etc.
///
/// The type is one of the MSG_ constants, defined in message.h.
/// Port of `src/message.c:message_type:211-215`.
pub fn message_type(messages: &mut crate::types::state::Messages, age: u16) -> u16 {
    todo!()
}
/// Returns the display colour of the message memorised `age` messages ago.
/// (i.e. age = 0 represents the last memorised message, age = 1 is the one
/// before that, etc).
/// Port of `src/message.c:message_color:222-226`.
pub fn message_color(messages: &mut crate::types::state::Messages, age: u16) -> u8 {
    todo!()
}
/// Defines the color `color` for the message type `type`.
/// Port of `src/message.c:message_color_define:236-264`.
pub fn message_color_define(messages: &mut crate::types::state::Messages, r#type: u16, color: u8) {
    todo!()
}
/// Returns the colour for the message type `type`.
/// Port of `src/message.c:message_type_color:269-286`.
pub fn message_type_color(messages: &mut crate::types::state::Messages, r#type: u16) -> u8 {
    todo!()
}
/// Return the MSG_ flag that matches the given string. This does not handle
/// SOUND_MAX.
///
/// \param name is a string that contains the name of a flag or a number.
/// \return The MSG_ flag that matches the given name.
/// Port of `src/message.c:message_lookup_by_name:295-317`.
pub fn message_lookup_by_name(name: Option<&std::ffi::CStr>) -> i32 {
    todo!()
}
/// Return the MSG_ flag that matches the given sound event name.
///
/// \param name is the sound name from sound.prf.
/// \return The MSG_ flag for the corresponding sound.
/// Port of `src/message.c:message_lookup_by_sound_name:325-341`.
pub fn message_lookup_by_sound_name(name: Option<&std::ffi::CStr>) -> i32 {
    todo!()
}
/// Return the sound name for the given message.
///
/// \param message is the MSG_ flag to find.
/// \return The sound.prf sound name.
/// Port of `src/message.c:message_sound_name:349-361`.
pub fn message_sound_name<'a>(message: i32) -> Option<&'a std::ffi::CStr> {
    todo!()
}
/// Make a noise, without a message.  Sound modules hook into this event.
///
/// \param type MSG_* constant for the sound type
/// Port of `src/message.c:sound:368-375`.
pub fn sound(
    player: &crate::player::types::Player,
    event_bus: &mut crate::types::state::EventBus,
    r#type: i32,
) {
    todo!()
}
/// Ring the system bell.
/// Port of `src/message.c:bell:380-384`.
pub fn bell(event_bus: &mut crate::types::state::EventBus) {
    todo!()
}
/// Display a formatted message.
///
/// NB: Never call this function directly with a string read in from a
/// file, because it may contain format characters and crash the game.
/// Always use msg("%s", string) in those situations.
///
/// \param fmt Format string
/// Port of `src/message.c:msg:395-419`.
pub fn msg(
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    fmt: Option<&std::ffi::CStr>,
    args: &[crate::types::state::VariadicArg],
) {
    todo!()
}
/// Display a formatted message with a given type, making a sound
/// relevant to the message tyoe.
///
/// \param type MSG_ constant
/// \param fmt Format string
/// Port of `src/message.c:msgt:428-445`.
pub fn msgt(
    player: &crate::player::types::Player,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    r#type: u32,
    fmt: Option<&std::ffi::CStr>,
    args: &[crate::types::state::VariadicArg],
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
