#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::datafile::code_index_in_array;
use super::p_race::OBJECT_FLAG_NAMES;
use crate::mon::types::{BlowEffect, BlowEffectId};
use std::ffi::CStr;

/// Look up a name in the finished blow effect table
/// (`src/mon-init.c:findeff:279-287`).
pub(super) fn findeff(effects: &[BlowEffect], eff_name: &CStr) -> Option<BlowEffectId> {
    effects
        .iter()
        .position(|effect| {
            effect
                .name
                .as_ref()
                .is_some_and(|name| name.as_bytes() == eff_name.to_bytes())
        })
        .map(|index| BlowEffectId(index as u16))
}

// src/mon-init.c:flag_index_by_name:75-85. Its flag table ends in the
// empty string rather than the NULL terminator of OBJECT_FLAG_NAMES.
fn flag_index_by_name(name: &CStr) -> i32 {
    if name.is_empty() {
        (OBJECT_FLAG_NAMES.len() - 1) as i32
    } else {
        code_index_in_array(&OBJECT_FLAG_NAMES, name)
    }
}

// BEGIN GENERATED SIGNATURE STUBS

/// Port of `src/mon-init.c:parse_eff_name:289-299`.
pub fn parse_eff_name(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::data::parser::ParserError {
    todo!()
}
/// Port of `src/mon-init.c:parse_eff_power:301-306`.
pub fn parse_eff_power(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::data::parser::ParserError {
    todo!()
}
/// Port of `src/mon-init.c:parse_eff_eval:308-313`.
pub fn parse_eff_eval(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::data::parser::ParserError {
    todo!()
}
/// Port of `src/mon-init.c:parse_eff_desc:315-321`.
pub fn parse_eff_desc(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::data::parser::ParserError {
    todo!()
}
/// Port of `src/mon-init.c:parse_eff_lore_color:323-340`.
pub fn parse_eff_lore_color(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::data::parser::ParserError {
    todo!()
}
/// Port of `src/mon-init.c:parse_eff_lore_color_resist:342-359`.
pub fn parse_eff_lore_color_resist(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::data::parser::ParserError {
    todo!()
}
/// Port of `src/mon-init.c:parse_eff_lore_color_immune:361-378`.
pub fn parse_eff_lore_color_immune(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::data::parser::ParserError {
    todo!()
}
/// Port of `src/mon-init.c:parse_eff_effect_type:380-386`.
pub fn parse_eff_effect_type(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::data::parser::ParserError {
    todo!()
}
/// Port of `src/mon-init.c:parse_eff_resist:388-401`.
pub fn parse_eff_resist(
    game_data: &crate::types::state::GameData,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::data::parser::ParserError {
    todo!()
}
/// Port of `src/mon-init.c:parse_eff_lash_type:403-411`.
pub fn parse_eff_lash_type(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::data::parser::ParserError {
    todo!()
}
/// Port of `src/mon-init.c:init_parse_eff:413-427`.
pub fn init_parse_eff<'a>() -> Option<&'a mut crate::data::parser::Parser> {
    todo!()
}
/// Port of `src/mon-init.c:run_parse_eff:429-431`.
pub fn run_parse_eff(
    paths: &crate::types::state::Paths,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::types::misc::Errr {
    todo!()
}
/// Port of `src/mon-init.c:finish_parse_eff:433-462`.
pub fn finish_parse_eff(
    game_data: &mut crate::types::state::GameData,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::types::misc::Errr {
    todo!()
}
/// Port of `src/mon-init.c:cleanup_eff:464-477`.
pub fn cleanup_eff(game_data: &mut crate::types::state::GameData) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
