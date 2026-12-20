#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::list::mon_spells::RSF_COUNT;
use std::ffi::CStr;

// src/mon-init.c:r_info_spell_flags:55-61.
pub(super) const SPELL_FLAGS: [Option<&CStr>; RSF_COUNT + 1] = {
    let mut flags = [None; RSF_COUNT + 1];
    let mut index = 0;
    macro_rules! add_spell {
        ($name:ident, $kind:expr) => {
            flags[index] =
                match CStr::from_bytes_with_nul(concat!(stringify!($name), "\0").as_bytes()) {
                    Ok(name) => Some(name),
                    Err(_) => panic!("spell name contains a NUL"),
                };
            index += 1;
        };
    }
    crate::list_mon_spells_entries!(add_spell);
    assert!(index == RSF_COUNT);
    flags
};

// BEGIN GENERATED SIGNATURE STUBS

/// ------------------------------------------------------------------------
/// Initialize monster spells
/// ------------------------------------------------------------------------
/// Port of `src/mon-init.c:parse_mon_spell_name:583-599`.
pub fn parse_mon_spell_name(
    game_data: &crate::types::state::GameData,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::data::parser::ParserError {
    todo!()
}
/// Port of `src/mon-init.c:parse_mon_spell_message_type:602-616`.
pub fn parse_mon_spell_message_type(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::data::parser::ParserError {
    todo!()
}
/// Port of `src/mon-init.c:parse_mon_spell_hit:618-626`.
pub fn parse_mon_spell_hit(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::data::parser::ParserError {
    todo!()
}
/// Port of `src/mon-init.c:parse_mon_spell_effect:628-649`.
pub fn parse_mon_spell_effect(
    game_data: &crate::types::state::GameData,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::data::parser::ParserError {
    todo!()
}
/// Port of `src/mon-init.c:parse_mon_spell_effect_yx:651-669`.
pub fn parse_mon_spell_effect_yx(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::data::parser::ParserError {
    todo!()
}
/// Port of `src/mon-init.c:parse_mon_spell_dice:671-701`.
pub fn parse_mon_spell_dice(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::data::parser::ParserError {
    todo!()
}
/// Port of `src/mon-init.c:parse_mon_spell_expr:703-749`.
pub fn parse_mon_spell_expr(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::data::parser::ParserError {
    todo!()
}
/// Port of `src/mon-init.c:parse_mon_spell_power_cutoff:751-767`.
pub fn parse_mon_spell_power_cutoff(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::data::parser::ParserError {
    todo!()
}
/// Port of `src/mon-init.c:parse_mon_spell_lore_desc:769-783`.
pub fn parse_mon_spell_lore_desc(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::data::parser::ParserError {
    todo!()
}
/// Port of `src/mon-init.c:parse_mon_spell_lore_color:785-810`.
pub fn parse_mon_spell_lore_color(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::data::parser::ParserError {
    todo!()
}
/// Port of `src/mon-init.c:parse_mon_spell_lore_color_resist:812-837`.
pub fn parse_mon_spell_lore_color_resist(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::data::parser::ParserError {
    todo!()
}
/// Port of `src/mon-init.c:parse_mon_spell_lore_color_immune:839-864`.
pub fn parse_mon_spell_lore_color_immune(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::data::parser::ParserError {
    todo!()
}
/// Port of `src/mon-init.c:parse_mon_spell_message:866-880`.
pub fn parse_mon_spell_message(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::data::parser::ParserError {
    todo!()
}
/// Port of `src/mon-init.c:parse_mon_spell_blind_message:882-896`.
pub fn parse_mon_spell_blind_message(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::data::parser::ParserError {
    todo!()
}
/// Port of `src/mon-init.c:parse_mon_spell_miss_message:898-912`.
pub fn parse_mon_spell_miss_message(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::data::parser::ParserError {
    todo!()
}
/// Port of `src/mon-init.c:parse_mon_spell_save_message:914-928`.
pub fn parse_mon_spell_save_message(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::data::parser::ParserError {
    todo!()
}
/// Port of `src/mon-init.c:init_parse_mon_spell:930-950`.
pub fn init_parse_mon_spell<'a>() -> Option<&'a mut crate::data::parser::Parser> {
    todo!()
}
/// Port of `src/mon-init.c:run_parse_mon_spell:952-954`.
pub fn run_parse_mon_spell(
    paths: &crate::types::state::Paths,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::types::misc::Errr {
    todo!()
}
/// Port of `src/mon-init.c:finish_parse_mon_spell:956-960`.
pub fn finish_parse_mon_spell(
    game_data: &mut crate::types::state::GameData,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::types::misc::Errr {
    todo!()
}
/// Port of `src/mon-init.c:cleanup_mon_spell:962-985`.
pub fn cleanup_mon_spell(game_data: &crate::types::state::GameData) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
