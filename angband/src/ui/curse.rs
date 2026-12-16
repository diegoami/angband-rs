#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// \file ui-curse.h
/// \brief Curse selection menu
///
/// Copyright (c) 1997 Ben Harrison, James E. Wilson, Robert A. Koeneke
/// Copyright (c) 2016 Nick McConnell
///
/// This work is free software; you can redistribute it and/or modify it
/// under the terms of either:
///
/// a) the GNU General Public License as published by the Free Software
/// Foundation, version 2, or
///
/// b) the "Angband licence":
/// This software may be copied and distributed for educational, research,
/// and not for profit purposes provided that this copyright and statement
/// are included in all such copies.  Other copyrights may also apply.
/// Port of `src/ui-curse.c:textui_get_curse:156-164`.
pub fn textui_get_curse(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    choice: Option<&mut i32>,
    obj: Option<&mut crate::obj::types::Object>,
    dice_string: Option<&mut std::ffi::CStr>,
) -> bool {
    todo!()
}
// END GENERATED SIGNATURE STUBS
