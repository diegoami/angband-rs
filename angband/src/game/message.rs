#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

//! The message buffer of `message.c`: the messages with their types and repeat counts, the
//! colour of each message type, the names the data files and `sound.prf` use for the types,
//! and `msg`, `msgt`, `sound` and `bell`, which format a message, store it and tell the
//! interface by the event bus.
//!
//! The C's `msgqueue_t` (`message.c:50-56`) is [`Messages`]: a doubly linked list newest
//! first (a `VecDeque` here), the list of type colours in the order they were defined, and
//! the 2,048-message limit. The C's static `messages` is a pointer that is NULL until
//! `messages_init`: `Messages::default()` is that NULL (the game state owns one, T2.37), and
//! `msg`/`msgt` do nothing before `messages_init`, as the C's "fail if messages not loaded".
//! Every other function of the package dereferences the NULL in the C (a crash) and panics
//! here, except `message_type_color`, which the C guards.
//!
//! `msg` and `msgt` format with `vstrnfmt` into the C's 1,024-byte buffer (`base::form`).
//! The event data carries a Rust `String`: bytes that are not UTF-8 are replaced in the
//! event's copy (the stored message keeps the bytes).
//!
//! `sound` reads the `use_sound` option of the player; the C reads the global `player`, here
//! the caller passes the player.

use crate::base::color::{COLOUR_DARK, COLOUR_WHITE};
use crate::base::form::strnfmt;
use crate::base::util::{contains_only_spaces, my_stricmp};
use crate::game::event::event_signal_message;
use crate::list::message::{MSG_BELL, MSG_GENERIC, MSG_MAX};
use crate::list::options::OPT_USE_SOUND;
use crate::player::types::Player;
use crate::types::event::GameEventType::{EVENT_BELL, EVENT_MESSAGE, EVENT_SOUND};
use crate::types::state::{EventBus, VariadicArg};
use std::collections::VecDeque;
use std::ffi::{CStr, CString};
use std::sync::LazyLock;

/// `message_t` (`message.c:34-40`): the newer and older links are the order of the deque.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Message {
    str: CString,
    r#type: u16,
    count: u16,
}

/// `msgcolor_t` (`message.c:42-47`): the `next` link is the order of the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct MsgColor {
    r#type: u16,
    color: u8,
}

/// `msgqueue_t` (`message.c:49-56`) without its pointers.
#[derive(Clone, Debug, PartialEq, Eq)]
struct MsgQueue {
    /// Newest first: `head` is the front.
    messages: VecDeque<Message>,
    colors: Vec<MsgColor>,
    /// `max`
    max: u32,
}

/// The message buffer: the C's `messages`, NULL until `messages_init`. Defined here so that
/// `crate::types::state::Messages` is this struct (STATE_HOMES, T2.37).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Messages {
    queue: Option<MsgQueue>,
}

impl Messages {
    fn queue(&self) -> &MsgQueue {
        self.queue
            .as_ref()
            .expect("the message package is not initialised")
    }

    fn queue_mut(&mut self) -> &mut MsgQueue {
        self.queue
            .as_mut()
            .expect("the message package is not initialised")
    }
}

/// Initialise the messages package.  Should be called before using any other
/// functions in the package.
/// Port of `src/message.c:messages_init:72-76`.
pub fn messages_init(messages: &mut Messages) {
    messages.queue = Some(MsgQueue {
        messages: VecDeque::new(),
        colors: Vec::new(),
        max: 2048,
    });
}

/// Free the message package.
/// Port of `src/message.c:messages_free:81-102`.
pub fn messages_free(messages: &mut Messages) {
    // the messages, the colours and the queue are dropped with it; the C's pointer dangles
    messages.queue = None;
}

/// Return the current number of messages stored.
/// Port of `src/message.c:messages_num:107-110`.
pub fn messages_num(messages: &Messages) -> u16 {
    messages.queue().messages.len() as u16
}

/// Save a new message into the memory buffer, with text `str` and type `type`.
/// The type should be one of the MSG_ constants defined in message.h.
///
/// The new message may not be saved if it is identical to the one saved before
/// it, in which case the "count" of the message will be increased instead.
/// This count can be fetched using the message_count() function.
/// Port of `src/message.c:message_add:124-160`.
pub fn message_add(messages: &mut Messages, str: &CStr, r#type: u16) {
    let queue = messages.queue_mut();

    if let Some(head) = queue.messages.front_mut() {
        if head.r#type == r#type && head.str.as_c_str() == str && head.count != u16::MAX {
            head.count += 1;
            return;
        }
    }

    queue.messages.push_front(Message {
        str: str.to_owned(),
        r#type,
        count: 1,
    });

    if queue.messages.len() as u32 > queue.max {
        queue.messages.pop_back();
    }
}

/// Returns the message of age `age`.
/// (`src/message.c:message_get:165-175`, static.)
fn message_get(messages: &Messages, age: u16) -> Option<&Message> {
    messages.queue().messages.get(usize::from(age))
}

/// Returns the text of the message of age `age`.  The age of the most recently
/// saved message is 0, the one before that is of age 1, etc.
///
/// Returns the empty string if the no messages of the age specified are
/// available.
/// Port of `src/message.c:message_str:185-189`.
pub fn message_str(messages: &Messages, age: u16) -> &CStr {
    match message_get(messages, age) {
        Some(m) => m.str.as_c_str(),
        None => c"",
    }
}

/// Returns the number of times the message of age `age` was saved. The age of
/// the most recently saved message is 0, the one before that is of age 1, etc.
///
/// In other words, if message_add() was called five times, one after the other,
/// with the message "The orc sets your hair on fire.", then the text will only
/// have one age (age = 0), but will have a count of 5.
/// Port of `src/message.c:message_count:199-203`.
pub fn message_count(messages: &Messages, age: u16) -> u16 {
    message_get(messages, age).map_or(0, |m| m.count)
}

/// Returns the type of the message of age `age`.  The age of the most recently
/// saved message is 0, the one before that is of age 1, etc.
///
/// The type is one of the MSG_ constants, defined in message.h.
/// Port of `src/message.c:message_type:211-215`.
pub fn message_type(messages: &Messages, age: u16) -> u16 {
    message_get(messages, age).map_or(0, |m| m.r#type)
}

/// Returns the display colour of the message memorised `age` messages ago.
/// (i.e. age = 0 represents the last memorised message, age = 1 is the one
/// before that, etc).
/// Port of `src/message.c:message_color:222-226`.
pub fn message_color(messages: &Messages, age: u16) -> u8 {
    match message_get(messages, age) {
        Some(m) => message_type_color(messages, m.r#type),
        None => COLOUR_WHITE,
    }
}

/// Defines the color `color` for the message type `type`.
/// Port of `src/message.c:message_color_define:236-264`.
pub fn message_color_define(messages: &mut Messages, r#type: u16, color: u8) {
    let queue = messages.queue_mut();
    // a type already defined is changed in place; a new one goes to the end of the list
    match queue.colors.iter_mut().find(|mc| mc.r#type == r#type) {
        Some(mc) => mc.color = color,
        None => queue.colors.push(MsgColor { r#type, color }),
    }
}

/// Returns the colour for the message type `type`.
/// Port of `src/message.c:message_type_color:269-286`.
pub fn message_type_color(messages: &Messages, r#type: u16) -> u8 {
    let mut color = COLOUR_WHITE;

    if let Some(queue) = &messages.queue {
        let found = queue.colors.iter().find(|mc| mc.r#type == r#type);
        if let Some(mc) = found {
            if mc.color != COLOUR_DARK {
                color = mc.color;
            }
        }
    }

    color
}

/// `list-message.h`'s `MSG(x, s)` entries as the two static tables of the C: the flag names
/// (`message_names`) and the `sound.prf` names (`sound_names`, NULL for `MAX`).
static MESSAGE_TABLES: LazyLock<(Vec<CString>, Vec<Option<CString>>)> = LazyLock::new(|| {
    let mut names: Vec<CString> = Vec::new();
    let mut sounds: Vec<Option<CString>> = Vec::new();
    macro_rules! sound_entry {
        (NULL) => {
            None
        };
        ($s:literal) => {
            Some(CString::new($s).unwrap())
        };
    }
    macro_rules! entry {
        ($x:ident, $s:tt) => {
            names.push(CString::new(stringify!($x)).unwrap());
            sounds.push(sound_entry!($s));
        };
    }
    crate::list_message_entries!(entry);
    (names, sounds)
});

/// `strtoul(text, &end, 10)` on the bytes of a C string: the value and the offset of the
/// first byte not used (0 when there is no number).
fn strtoul_base10(text: &[u8]) -> (u64, usize) {
    let mut at = 0;
    while at < text.len() && matches!(text[at], b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r') {
        at += 1;
    }
    let mut negative = false;
    if at < text.len() && (text[at] == b'+' || text[at] == b'-') {
        negative = text[at] == b'-';
        at += 1;
    }
    let first = at;
    let mut value: u64 = 0;
    let mut overflow = false;
    while at < text.len() && text[at].is_ascii_digit() {
        match value
            .checked_mul(10)
            .and_then(|v| v.checked_add(u64::from(text[at] - b'0')))
        {
            Some(v) => value = v,
            None => overflow = true,
        }
        at += 1;
    }
    if at == first {
        return (0, 0);
    }
    if overflow {
        return (u64::MAX, at);
    }
    (
        if negative {
            value.wrapping_neg()
        } else {
            value
        },
        at,
    )
}

/// Return the MSG_ flag that matches the given string. This does not handle
/// SOUND_MAX.
///
/// \param name is a string that contains the name of a flag or a number.
/// \return The MSG_ flag that matches the given name.
/// Port of `src/message.c:message_lookup_by_name:295-317`.
pub fn message_lookup_by_name(name: &CStr) -> i32 {
    let message_names = &MESSAGE_TABLES.0;
    let (number, end) = strtoul_base10(name.to_bytes());

    if end != 0 {
        let rest = CStr::from_bytes_with_nul(&name.to_bytes_with_nul()[end..]).unwrap();
        return if contains_only_spaces(rest) && number < MSG_MAX as u64 {
            number as i32
        } else {
            -1
        };
    }

    for (i, message_name) in message_names.iter().enumerate() {
        if my_stricmp(name, message_name) == 0 {
            return i as i32;
        }
    }

    -1
}

/// Return the MSG_ flag that matches the given sound event name.
///
/// \param name is the sound name from sound.prf.
/// \return The MSG_ flag for the corresponding sound.
/// Port of `src/message.c:message_lookup_by_sound_name:325-341`.
pub fn message_lookup_by_sound_name(name: &CStr) -> i32 {
    let sound_names = &MESSAGE_TABLES.1;

    // Exclude MSG_MAX since it has NULL for the sound's name.
    for (i, sound_name) in sound_names[..sound_names.len() - 1].iter().enumerate() {
        if my_stricmp(name, sound_name.as_ref().unwrap()) == 0 {
            return i as i32;
        }
    }

    MSG_GENERIC
}

/// Return the sound name for the given message.
///
/// \param message is the MSG_ flag to find.
/// \return The sound.prf sound name.
/// Port of `src/message.c:message_sound_name:349-361`.
pub fn message_sound_name<'a>(message: i32) -> Option<&'a CStr> {
    if !(MSG_GENERIC..MSG_MAX).contains(&message) {
        return None;
    }

    MESSAGE_TABLES.1[message as usize].as_deref()
}

/// Make a noise, without a message.  Sound modules hook into this event.
///
/// \param type MSG_* constant for the sound type
/// Port of `src/message.c:sound:368-375`.
pub fn sound(player: &Player, event_bus: &mut EventBus, r#type: i32) {
    // No sound
    if !player.opts.opt[OPT_USE_SOUND as usize] {
        return;
    }

    // Dispatch
    event_signal_message(event_bus, EVENT_SOUND, r#type, None);
}

/// Ring the system bell.
/// Port of `src/message.c:bell:380-384`.
pub fn bell(event_bus: &mut EventBus) {
    // Send bell event
    event_signal_message(event_bus, EVENT_BELL, MSG_BELL, None);
}

/// The formatted text of `msg` and `msgt`: `char buf[1024]` and its length.
fn format_message(fmt: Option<&CStr>, args: &[VariadicArg]) -> CString {
    let mut buf = [0u8; 1024];
    // Format the args, save the length
    let max = buf.len();
    let length = strnfmt(&mut buf, max, fmt, args);
    CString::new(&buf[..length]).expect("the formatter writes no NUL before its end")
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
    messages: &mut Messages,
    event_bus: &mut EventBus,
    fmt: Option<&CStr>,
    args: &[VariadicArg],
) {
    let buf = format_message(fmt, args);

    // Fail if messages not loaded
    if messages.queue.is_none() {
        return;
    }

    // Add to message log
    message_add(messages, &buf, MSG_GENERIC as u16);

    // Send refresh event
    event_signal_message(
        event_bus,
        EVENT_MESSAGE,
        MSG_GENERIC,
        Some(&buf.to_string_lossy()),
    );
}

/// Display a formatted message with a given type, making a sound
/// relevant to the message tyoe.
///
/// \param type MSG_ constant
/// \param fmt Format string
/// Port of `src/message.c:msgt:428-445`.
pub fn msgt(
    player: &Player,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    r#type: u32,
    fmt: Option<&CStr>,
    args: &[VariadicArg],
) {
    let buf = format_message(fmt, args);

    // Fail if messages not loaded
    if messages.queue.is_none() {
        return;
    }

    // Add to message log
    message_add(messages, &buf, r#type as u16);

    // Send refresh event
    sound(player, event_bus, r#type as i32);
    event_signal_message(
        event_bus,
        EVENT_MESSAGE,
        r#type as i32,
        Some(&buf.to_string_lossy()),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn msg_before_messages_init_does_nothing_and_the_colour_is_white() {
        let mut messages = Messages::default();
        let mut bus = EventBus::default();
        msg(&mut messages, &mut bus, Some(c"lost"), &[]);
        assert_eq!(messages, Messages::default());
        assert_eq!(message_type_color(&messages, 2), COLOUR_WHITE);
    }

    #[test]
    #[should_panic(expected = "not initialised")]
    fn the_other_functions_need_messages_init() {
        messages_num(&Messages::default());
    }

    #[test]
    fn a_dark_colour_reads_as_white() {
        let mut messages = Messages::default();
        messages_init(&mut messages);
        message_color_define(&mut messages, 3, COLOUR_DARK);
        assert_eq!(message_type_color(&messages, 3), COLOUR_WHITE);
    }

    #[test]
    fn strtoul_follows_the_c_library() {
        assert_eq!(strtoul_base10(b"12 "), (12, 2));
        assert_eq!(strtoul_base10(b"  +7x"), (7, 4));
        assert_eq!(strtoul_base10(b"-3"), (3u64.wrapping_neg(), 2));
        assert_eq!(strtoul_base10(b"x1"), (0, 0));
        assert_eq!(strtoul_base10(b"-"), (0, 0));
        assert_eq!(strtoul_base10(b"99999999999999999999"), (u64::MAX, 20));
    }

    #[test]
    fn names_are_case_insensitive_and_numbers_may_trail_spaces() {
        assert_eq!(
            message_lookup_by_name(c"hit"),
            crate::list::message::MSG_HIT
        );
        assert_eq!(message_lookup_by_name(c"7  "), 7);
        assert_eq!(message_lookup_by_name(c"7 x"), -1);
        assert_eq!(message_lookup_by_name(c"153"), -1);
        assert_eq!(
            message_sound_name(MSG_MAX - 1).map(|s| s.to_bytes()),
            Some(&b"scramble"[..])
        );
    }
}
