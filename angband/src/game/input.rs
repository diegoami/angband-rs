#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::game::event::event_signal;
use crate::game::message::msg;
use crate::types::event::GameEventType::EVENT_MESSAGE_FLUSH;

/// Check to see if a map grid is in the panel
/// Port of `src/game-input.c:panel_contains:310-317`.
pub fn panel_contains(ui: &mut dyn crate::types::state::Ui, y: u32, x: u32) -> bool {
    ui.panel_contains(y, x)
}
/// Check to see if the map is currently shown
/// Port of `src/game-input.c:map_is_visible:322-329`.
pub fn map_is_visible(ui: &mut dyn crate::types::state::Ui) -> bool {
    ui.map_is_visible()
}

/// Keep the user interface responsive during extended calculations.
///
/// \param user_event will, if true, allow some input events to signal a break
/// while discarding all other input events.  Which input events signal a break
/// is at the discretion of the UI layer.  When false, pending input events are
/// transferred to the UI layer's event queue.
/// \param messaging will, if one and user_event is true, cause a message to
/// be displayed about how the player can request a break for the calculations.
/// If two, clears the message displayed with check_break(true, 1) and
/// immediately returns false without checking for a break.
/// \return true if a break was requested (either user_event is true and the
/// player generated a necessary event or another mechanism, like an asynchronous
/// signal, window manager, or a front end's interface around the game, requested
/// a break.
///
/// The default implementation does nothing and returns false.  A UI layer's
/// implementation, via check_break_hook, should do the minimum possible to keep
/// the UI responsive to events and asynchronous signals that have deferred
/// processing without waiting for an event or signal.
/// Port of `src/game-input.c:check_break:363-367`.
pub fn check_break(ui: &mut dyn crate::types::state::Ui, user_event: bool, messaging: i32) -> bool {
    ui.check_break(user_event, messaging)
}

/// Request a quantity from the user
///
/// \param prompt is the prompt to the user, and should take the form "Prompt: "
/// \param max is the maximum value to accept
/// \return the quantity
/// Rust ownership signature.
/// Port of `src/game-input.c:get_quantity:75-82`.
pub fn get_quantity(
    ui: &mut dyn crate::types::state::Ui,
    prompt: Option<&std::ffi::CStr>,
    max: i32,
) -> i32 {
    ui.get_quantity(prompt, max)
}

/// Verify something with the user
///
/// \param prompt is the prompt to the user, and should take the form "Query? "
/// \return whether the user answered "y"
///
/// get_check_hook() should be set to a function which asks the user for a
/// "y/n" answer
/// Rust ownership signature.
/// Port of `src/game-input.c:get_check:93-100`.
pub fn get_check(ui: &mut dyn crate::types::state::Ui, prompt: Option<&std::ffi::CStr>) -> bool {
    ui.get_check(prompt)
}

/// Get an "aiming" direction from the user.
///
/// \param dir is a pointer to an integer representing the chosen direction
/// \return true if a direction was chosen, otherwise return false.
/// Port of `src/game-input.c:get_aim_dir:141-148`.
pub fn get_aim_dir(ui: &mut dyn crate::types::state::Ui, dir: Option<&mut i32>) -> bool {
    ui.get_aim_dir(dir)
}

/// Confirm whether to enable the debugging commands.
/// Port of `src/game-input.c:confirm_debug:281-295`.
pub fn confirm_debug(
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    ui: &mut dyn crate::types::state::Ui,
) -> bool {
    if let Some(answer) = ui.confirm_debug() {
        return answer;
    }
    msg(
        messages,
        event_bus,
        Some(c"You are about to use the dangerous, unsupported, debug commands!"),
        &[],
    );
    msg(
        messages,
        event_bus,
        Some(c"Your machine may crash, and your savefile may become corrupted!"),
        &[],
    );
    event_signal(event_bus, EVENT_MESSAGE_FLUSH);
    get_check(
        ui,
        Some(c"Are you sure you want to use the debug commands? "),
    )
}

/// Browse player abilities
/// Port of `src/game-input.c:view_ability_menu:334-340`.
pub fn view_ability_menu(
    ui: &mut dyn crate::types::state::Ui,
    ability_list: &mut [crate::player::types::PlayerAbility],
    num_abilities: i32,
) {
    ui.view_abilities(ability_list, num_abilities);
}

// BEGIN GENERATED SIGNATURE STUBS

/// Prompt for a string from the user.
///
/// \param prompt is the prompt to the user, and should take the form "Prompt: "
/// \param buf is the user string, and the value passed in is the default
/// \param len is the length of buf
/// \return whether the user accepted the entered value or escaped
/// Port of `src/game-input.c:get_string:59-66`.
pub fn get_string(prompt: Option<&std::ffi::CStr>, buf: &mut [u8], len: usize) -> bool {
    todo!()
}
/// Prompts for a keypress
///
/// \param prompt is the prompt to the user, and should take the form "Command: "
/// \param command stores the keypress
/// \return whether the user accepted the entered value or escaped
/// Port of `src/game-input.c:get_com:109-116`.
pub fn get_com(prompt: Option<&std::ffi::CStr>, command: Option<&mut std::ffi::CStr>) -> bool {
    todo!()
}
/// Request a "movement" direction from the user.
///
/// \param dir is a pointer to an integer representing the chosen direction
/// \param allow_none can be set to true to allow the null direction
/// \return true if a direction was chosen, otherwise return false.
/// Port of `src/game-input.c:get_rep_dir:126-133`.
pub fn get_rep_dir(
    ui: &mut dyn crate::types::state::Ui,
    dir: Option<&mut i32>,
    allow_none: bool,
) -> bool {
    todo!()
}
/// Get a location from the user.
///
/// \param grid is dereferenced and set to the location selected.
/// \return true if a location was chosen, otherwise return false.
/// Port of `src/game-input.c:get_point:156-163`.
pub fn get_point(
    ui: &mut dyn crate::types::state::Ui,
    grid: Option<&mut crate::types::misc::Loc>,
) -> bool {
    todo!()
}
/// Get a spell from a specified book.
/// Port of `src/game-input.c:get_spell_from_book:168-178`.
pub fn get_spell_from_book(
    p: Option<&mut crate::player::types::Player>,
    verb: Option<&std::ffi::CStr>,
    book: Option<&mut crate::obj::types::Object>,
    error: Option<&std::ffi::CStr>,
    spell_filter: Option<&dyn Fn(Option<&crate::player::types::Player>, i32) -> bool>,
) -> i32 {
    todo!()
}
/// Get a spell from the player.
///
/// \param p is the player.
/// \param verb is the string describing the action for which the spell is
/// requested.  It is typically "cast" or "study".
/// \param book_filter is the function (if any) to test that an object is
/// appropriate for use as spellbook by the player.
/// \param cmd is the command (if any) the request is called from.
/// \param book_error is the message to display if no valid book is available.
/// If NULL, no message will be displayed.
/// \param spell_filter is the function to call to test if a spell is a valid
/// selection for the request.
/// \param spell_error is the message to display if no valid spell is available.
/// If NULL, no message will be displayed.
/// \param rtn_book if not NULL, is dereferenced and set to the book selected.
/// \return the index of the spell selected or a negative value if the selection
/// failed for any reason.
/// Port of `src/game-input.c:get_spell:199-210`.
pub fn get_spell(
    p: Option<&mut crate::player::types::Player>,
    verb: Option<&std::ffi::CStr>,
    book_filter: Option<&dyn Fn(Option<&crate::obj::types::Object>) -> bool>,
    cmd: crate::types::cmd::CmdCode,
    book_error: Option<&std::ffi::CStr>,
    spell_filter: Option<&dyn Fn(Option<&crate::player::types::Player>, i32) -> bool>,
    spell_error: Option<&std::ffi::CStr>,
    rtn_book: Option<&mut Option<&mut crate::obj::types::Object>>,
) -> i32 {
    todo!()
}
/// Let the user select an object, save its address
///
/// \param choice is the chosen object
/// \param pmt is the prompt to the player
/// \param str is the message if no valid item is available
/// \param cmd is the command (if any) the request is called from
/// \param tester is the function (if any) used to test for valid objects
/// \param mode gives more information on where the object can be chosen from
///
/// If a legal item is selected , we save it in "obj" and return true.
/// If no item is available, we do nothing to "obj", and we display a
/// warning message, using "str" if available, and return false.
/// If no item is selected, we do nothing to "obj", and return false.
/// Port of `src/game-input.c:get_item:227-235`.
pub fn get_item(
    choice: Option<&mut Option<&mut crate::obj::types::Object>>,
    pmt: Option<&std::ffi::CStr>,
    str: Option<&std::ffi::CStr>,
    cmd: crate::types::cmd::CmdCode,
    tester: Option<&dyn Fn(Option<&crate::obj::types::Object>) -> bool>,
    mode: i32,
) -> bool {
    todo!()
}
/// Get a curse from an object
/// Port of `src/game-input.c:get_curse:240-247`.
pub fn get_curse(
    ui: &mut dyn crate::types::state::Ui,
    choice: Option<&mut i32>,
    obj: Option<&mut crate::obj::types::Object>,
    dice_string: &mut [u8],
) -> bool {
    todo!()
}
/// Select an effect from a list.
/// \param prompt is the prompt to present to the user.  May be NULL to use
/// a default prompt.
/// \param effect is the pointer to the first effect in the linked list.
/// \param count is the number of effects in the list.  If count is -1, use
/// all of the effects in the list.
/// \param allow_random if true, present an additional option which will
/// select a random effect from the list.  If false, only present the options
/// corresponding to the effects in the list.
/// \return the index of the selected item in the list, -2 if the user selected
/// the random option enabled by allow_random, or -1 to indicate a canceled or
/// invalid selection
/// Port of `src/game-input.c:get_effect_from_list:263-276`.
pub fn get_effect_from_list(
    prompt: Option<&std::ffi::CStr>,
    effect: Option<&mut crate::obj::types::Effect>,
    count: i32,
    allow_random: bool,
) -> i32 {
    todo!()
}
/// Get the borders of the area the player can see (the "panel")
/// Port of `src/game-input.c:get_panel:300-305`.
pub fn get_panel(
    ui: &mut dyn crate::types::state::Ui,
    min_y: Option<&mut i32>,
    min_x: Option<&mut i32>,
    max_y: Option<&mut i32>,
    max_x: Option<&mut i32>,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS

#[cfg(test)]
mod gameplay_prompts_tests {
    use super::*;
    use crate::game::event::event_add_handler;
    use crate::game::message::{message_str, messages_init, messages_num};
    use crate::player::types::PlayerAbility;
    use crate::types::event::{GameEventData, GameEventType};
    use crate::types::misc::HostDataId;
    use crate::types::state::{EventBus, Messages, Ui};
    use std::cell::RefCell;
    use std::ffi::CStr;
    use std::fmt::Write;

    thread_local! {
        static DEBUG_CALLS: RefCell<String> = const { RefCell::new(String::new()) };
    }

    fn record_call(call: char) {
        DEBUG_CALLS.with_borrow_mut(|calls| calls.push(call));
    }

    fn record_event(event: GameEventType, _: Option<&mut GameEventData>, _: Option<HostDataId>) {
        record_call(if event == EVENT_MESSAGE_FLUSH {
            'f'
        } else {
            'm'
        });
    }

    fn prompt_text(prompt: Option<&CStr>) -> &str {
        prompt.map_or("<null>", |prompt| prompt.to_str().unwrap())
    }

    struct AbsentHooks;
    impl Ui for AbsentHooks {}

    struct PromptHooks {
        mode: i32,
        check: Option<String>,
        quantity: Option<(i32, String)>,
        aim_calls: u8,
        ability_count: Option<i32>,
    }

    impl Ui for PromptHooks {
        fn get_check(&mut self, prompt: Option<&CStr>) -> bool {
            self.check = Some(prompt_text(prompt).to_owned());
            record_call('c');
            self.mode >= 2
        }

        fn get_quantity(&mut self, prompt: Option<&CStr>, max: i32) -> i32 {
            self.quantity = Some((max, prompt_text(prompt).to_owned()));
            max - 1
        }

        fn get_aim_dir(&mut self, dir: Option<&mut i32>) -> bool {
            self.aim_calls += 1;
            if self.mode >= 2 {
                if let Some(dir) = dir {
                    *dir = 6;
                }
                return true;
            }
            false
        }

        fn confirm_debug(&mut self) -> Option<bool> {
            if self.mode == 3 {
                record_call('d');
                return Some(true);
            }
            None
        }

        fn view_abilities(&mut self, list: &mut [PlayerAbility], count: i32) {
            assert_eq!(list.len(), count as usize);
            self.ability_count = Some(count);
        }
    }

    #[test]
    fn frontend_prompts_and_debug_event_order_match_the_pinned_c() {
        let mut output = String::from("#mode\tprompt\tcheck\tquantity\taim\tdebug\tabilities\n");
        for mode in 0..4 {
            let prompts = [
                None,
                Some(c""),
                Some(c"Drop your Lantern? "),
                Some(c"Choose quantity: "),
            ];
            for (index, prompt) in prompts.into_iter().enumerate() {
                let mut absent = AbsentHooks;
                let mut hooks = PromptHooks {
                    mode,
                    check: None,
                    quantity: None,
                    aim_calls: 0,
                    ability_count: None,
                };
                let ui: &mut dyn Ui = if mode == 0 { &mut absent } else { &mut hooks };
                let answer = get_check(ui, prompt);
                let max = index as i32 - 1;
                let quantity = get_quantity(ui, prompt, max);
                let mut dir = 4;
                let aimed = get_aim_dir(ui, (index != 0).then_some(&mut dir));
                let mut abilities: Vec<_> = (0..index).map(|_| PlayerAbility::default()).collect();
                view_ability_menu(ui, &mut abilities, index as i32);

                write!(
                    output,
                    "{mode}\t{index}\t{},{},{}\t",
                    u8::from(answer),
                    u8::from(hooks.check.is_some()),
                    hooks.check.as_deref().unwrap_or("<uncalled>")
                )
                .unwrap();
                let (qty_max, qty_prompt) = hooks
                    .quantity
                    .as_ref()
                    .map_or((-999, "<uncalled>"), |(max, text)| (*max, text.as_str()));
                write!(
                    output,
                    "{quantity},{},{qty_max},{qty_prompt}\t",
                    u8::from(hooks.quantity.is_some())
                )
                .unwrap();
                write!(output, "{},{},{dir}\t", u8::from(aimed), hooks.aim_calls).unwrap();

                hooks.check = None;
                let mut messages = Messages::default();
                messages_init(&mut messages);
                let mut events = EventBus::default();
                event_add_handler(
                    &mut events,
                    GameEventType::EVENT_MESSAGE,
                    record_event,
                    None,
                );
                event_add_handler(&mut events, EVENT_MESSAGE_FLUSH, record_event, None);
                DEBUG_CALLS.with_borrow_mut(String::clear);
                let ui: &mut dyn Ui = if mode == 0 { &mut absent } else { &mut hooks };
                let confirmed = confirm_debug(&mut messages, &mut events, ui);
                let calls = DEBUG_CALLS.with_borrow(Clone::clone);
                let count = messages_num(&messages);
                write!(
                    output,
                    "{},{},{},{},{},{count},{calls}",
                    u8::from(confirmed),
                    calls.matches('d').count(),
                    calls.matches('c').count(),
                    calls.matches('f').count(),
                    hooks.check.as_deref().unwrap_or("<uncalled>")
                )
                .unwrap();
                for message in 0..count {
                    write!(
                        output,
                        "|{}",
                        message_str(&messages, message).to_str().unwrap()
                    )
                    .unwrap();
                }
                writeln!(
                    output,
                    "\t{},{}",
                    u8::from(hooks.ability_count.is_some()),
                    hooks.ability_count.unwrap_or(-999)
                )
                .unwrap();
            }
        }
        assert_eq!(
            output,
            include_str!("../../../parity/tests/fixtures/gameplay-prompts.tsv")
        );
    }
}
