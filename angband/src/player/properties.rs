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

const PLAYER_FLAG_RACE: i32 = 2; // src/player-properties.h:26
const PLAYER_FLAG_CLASS: i32 = 3; // src/player-properties.h:27

/// Browse known abilities -BR-
/// Port of `src/player-properties.c:view_abilities:62-90`.
fn view_abilities(
    game_data: &crate::types::state::GameData,
    player: &crate::player::types::Player,
    ui: &mut dyn crate::types::state::Ui,
) {
    use crate::game::input::view_ability_menu;

    let class = player
        .class
        .and_then(|id| game_data.classes.records.get(id.0 as usize));
    let race = player
        .race
        .and_then(|id| game_data.player_races.get(id.0 as usize));

    let mut ability_list = Vec::with_capacity(32);

    /* Collect class powers in catalogue order */
    for ability in &game_data.player_properties.records {
        let mut candidate = ability.clone();
        if class_has_ability(class, Some(&mut candidate)) {
            candidate.group = PLAYER_FLAG_CLASS;
            ability_list.push(candidate);
        }
    }

    /* Collect race powers in catalogue order */
    for ability in &game_data.player_properties.records {
        let mut candidate = ability.clone();
        if race_has_ability(race, Some(&mut candidate)) {
            candidate.group = PLAYER_FLAG_RACE;
            ability_list.push(candidate);
        }
    }

    /* View choices until user exits */
    let count = ability_list.len() as i32;
    view_ability_menu(ui, &mut ability_list, count);
}

/// Interact with abilities -BR-
/// Port of `src/player-properties.c:do_cmd_abilities:96-102`.
pub fn do_cmd_abilities(
    game_data: &crate::types::state::GameData,
    player: &crate::player::types::Player,
    ui: &mut dyn crate::types::state::Ui,
) {
    /* View existing abilities */
    view_abilities(game_data, player, ui);
}
