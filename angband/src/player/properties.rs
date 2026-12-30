#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::bitflag::flag_has;
use crate::list::object_flags::OF_MAX;
use crate::list::player_flags::PF_MAX;
use crate::player::types::{PlayerAbility, PlayerClass, PlayerRace};
use crate::types::misc::{OF_SIZE, PF_SIZE};

/// ------------------------------------------------------------------------
/// Ability utilities
/// ------------------------------------------------------------------------
/// Port of `src/player-properties.c:class_has_ability:28-39`.
pub fn class_has_ability(class: Option<&PlayerClass>, ability: Option<&mut PlayerAbility>) -> bool {
    let (Some(class), Some(ability)) = (class, ability) else {
        return false;
    };
    let index = i32::from(ability.index);
    match ability.r#type.as_deref() {
        Some(kind) if kind == c"player" && index < PF_MAX => {
            flag_has(&class.pflags, PF_SIZE, index)
        }
        Some(kind) if kind == c"object" && index < OF_MAX => flag_has(&class.flags, OF_SIZE, index),
        _ => false,
    }
}
/// Port of `src/player-properties.c:race_has_ability:41-56`.
pub fn race_has_ability(race: Option<&PlayerRace>, ability: Option<&mut PlayerAbility>) -> bool {
    let (Some(race), Some(ability)) = (race, ability) else {
        return false;
    };
    let index = i32::from(ability.index);
    match ability.r#type.as_deref() {
        Some(kind) if kind == c"player" && index < PF_MAX => flag_has(&race.pflags, PF_SIZE, index),
        Some(kind) if kind == c"object" && index < OF_MAX => flag_has(&race.flags, OF_SIZE, index),
        Some(kind) if kind == c"element" => race
            .el_info
            .get(usize::from(ability.index))
            .is_some_and(|element| i32::from(element.res_level) == ability.value),
        _ => false,
    }
}

// BEGIN GENERATED SIGNATURE STUBS

/// Interact with abilities -BR-
/// Rust ownership signature.
/// Port of `src/player-properties.c:do_cmd_abilities:96-102`.
pub fn do_cmd_abilities(
    player: &crate::player::types::Player,
    game_data: &crate::types::state::GameData,
    ui: &mut dyn crate::types::state::Ui,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
