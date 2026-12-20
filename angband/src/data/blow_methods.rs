#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

/// Look up a name in the finished blow method table
/// (`src/mon-init.c:findmeth:92-100`).
pub(super) fn findmeth(
    methods: &[crate::mon::types::BlowMethod],
    meth_name: &std::ffi::CStr,
) -> Option<crate::mon::types::BlowMethodId> {
    methods
        .iter()
        .enumerate()
        .skip(1)
        .find(|(_, method)| {
            method
                .name
                .as_ref()
                .is_some_and(|name| name.as_bytes() == meth_name.to_bytes())
        })
        .map(|(index, _)| crate::mon::types::BlowMethodId(index as u16))
}

// BEGIN GENERATED SIGNATURE STUBS

/// Port of `src/mon-init.c:parse_meth_name:102-112`.
pub fn parse_meth_name(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::data::parser::ParserError {
    todo!()
}
/// Port of `src/mon-init.c:parse_meth_cut:114-122`.
pub fn parse_meth_cut(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::data::parser::ParserError {
    todo!()
}
/// Port of `src/mon-init.c:parse_meth_stun:124-132`.
pub fn parse_meth_stun(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::data::parser::ParserError {
    todo!()
}
/// Port of `src/mon-init.c:parse_meth_miss:134-142`.
pub fn parse_meth_miss(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::data::parser::ParserError {
    todo!()
}
/// Port of `src/mon-init.c:parse_meth_phys:144-152`.
pub fn parse_meth_phys(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::data::parser::ParserError {
    todo!()
}
/// Port of `src/mon-init.c:parse_meth_message_type:154-172`.
pub fn parse_meth_message_type(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::data::parser::ParserError {
    todo!()
}
/// Port of `src/mon-init.c:parse_meth_act_msg:174-188`.
pub fn parse_meth_act_msg(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::data::parser::ParserError {
    todo!()
}
/// Port of `src/mon-init.c:parse_meth_desc:190-196`.
pub fn parse_meth_desc(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::data::parser::ParserError {
    todo!()
}
/// Port of `src/mon-init.c:init_parse_meth:198-210`.
pub fn init_parse_meth<'a>() -> Option<&'a mut crate::data::parser::Parser> {
    todo!()
}
/// Port of `src/mon-init.c:run_parse_meth:212-214`.
pub fn run_parse_meth(
    paths: &crate::types::state::Paths,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::types::misc::Errr {
    todo!()
}
/// Port of `src/mon-init.c:finish_parse_meth:216-244`.
pub fn finish_parse_meth(
    game_data: &mut crate::types::state::GameData,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::types::misc::Errr {
    todo!()
}
/// Port of `src/mon-init.c:cleanup_meth:246-263`.
pub fn cleanup_meth(game_data: &mut crate::types::state::GameData) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
