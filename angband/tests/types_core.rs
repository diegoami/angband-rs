//! Layout and list pins for T1.10. `scripts/check-types.py` performs the full
//! source-to-source comparison; these tests make the Rust values executable.

use std::mem::size_of;

use angband::list::effects::{EF_MAX, EF_NONE};
use angband::list::mon_message::{MON_MSG_95, MON_MSG_MAX};
use angband::list::mon_race_flags::RF_MAX;
use angband::list::mon_spells::RSF_MAX;
use angband::list::object_flags::{OF_MAX, OF_SUST_STR};
use angband::list::object_modifiers::{OBJ_MOD_MAX, OBJ_MOD_STEALTH, OBJ_MOD_STR};
use angband::list::options::OPT_MAX as C_OPT_MAX;
use angband::list::projections::{PROJ_ACID, PROJ_LIGHT_WEAK, PROJ_MAX};
use angband::list::room_flags::{ROOMF_FEW_ENTRANCES, ROOMF_MAX, ROOMF_NONE};
use angband::types::cave::{DIR_NONE, DIR_TARGET, SQUARE_SIZE, TF_SIZE};
use angband::types::event::{GameEventData, EVENT_END, EVENT_HACK_MAP, N_GAME_EVENTS};
use angband::types::misc::{Loc, MyRational, RandomValue, RF_SIZE, ROOMF_SIZE, RSF_SIZE};
use angband::types::option::{PlayerOptions, OPT_MAX};
use angband::types::projection::{Projection, ProjectionId};
use angband::types::score::HighScore;
use angband::types::trap::OF_SIZE;
use angband::types::trap::TRF_SIZE;

#[test]
fn fixed_capacities_and_scalar_widths_match_the_c() {
    assert_eq!(size_of::<Loc>(), 8);
    assert_eq!(size_of::<RandomValue>(), 16);
    assert_eq!(size_of::<MyRational>(), 8);
    // score.c uses sizeof(high_score), whose declared arrays total 126 bytes.
    assert_eq!(size_of::<HighScore>(), 126);
    assert_eq!(HighScore::default().how.0.len(), 32);
    assert_eq!(PlayerOptions::default().opt.len(), 46);
}

#[test]
fn flag_sets_use_eight_bit_cells_and_the_c_sizes() {
    assert_eq!(SQUARE_SIZE, 3);
    assert_eq!(TF_SIZE, 4);
    assert_eq!(TRF_SIZE, 2);
    assert_eq!(OF_SIZE, 5);
    assert_eq!(RF_SIZE, 11);
    assert_eq!(RSF_SIZE, 12);
    assert_eq!(ROOMF_SIZE, 1);
}

#[test]
fn list_prefixes_offsets_and_sentinels_are_not_renumbered() {
    assert_eq!(EF_NONE, 0);
    assert_eq!(EF_MAX, 113);
    assert_eq!(OF_SUST_STR, 1);
    assert_eq!(OF_MAX, 39);
    assert_eq!(OBJ_MOD_STR, 0);
    assert_eq!(OBJ_MOD_STEALTH, 5);
    assert_eq!(OBJ_MOD_MAX, 16);
    assert_eq!(PROJ_ACID, 0);
    assert_eq!(PROJ_LIGHT_WEAK, 25);
    assert_eq!(PROJ_MAX, 56);
    assert_eq!(ROOMF_NONE, 0);
    assert_eq!(ROOMF_FEW_ENTRANCES, 1);
    assert_eq!(ROOMF_MAX, 2);
    assert_eq!(MON_MSG_95, 55);
    assert_eq!(MON_MSG_MAX, 62);
    assert_eq!(RF_MAX, 85);
    assert_eq!(RSF_MAX, 92);
    assert_eq!(OPT_MAX, 46);
    assert_eq!(C_OPT_MAX, 46);
}

#[test]
fn event_identity_and_empty_payload_are_explicit() {
    assert_eq!(EVENT_HACK_MAP as i32, 64);
    assert_eq!(EVENT_END as i32, 65);
    assert_eq!(N_GAME_EVENTS, 66);
    assert_eq!(GameEventData::default(), GameEventData::None);
    assert_eq!(DIR_TARGET, DIR_NONE);
}

#[test]
fn projection_record_retains_every_c_field_kind() {
    let default = Projection::default();
    assert_eq!(default.index, 0);
    assert_eq!(default.name, None);
    assert_eq!(default.denominator, RandomValue::default());
    assert!(!default.obvious && !default.wake);
    assert_eq!(default.next, None);

    let record = Projection {
        index: 3,
        name: Some("cold".to_owned()),
        r#type: Some("element".to_owned()),
        desc: Some("cold".to_owned()),
        player_desc: Some("cold".to_owned()),
        blind_desc: Some("cold".to_owned()),
        lash_desc: Some("cold".to_owned()),
        numerator: 1,
        denominator: RandomValue {
            base: 3,
            dice: 0,
            sides: 0,
            m_bonus: 0,
        },
        divisor: 3,
        damage_cap: 1600,
        msgt: 0,
        obvious: true,
        wake: false,
        color: 1,
        next: Some(ProjectionId(2)),
    };
    assert_eq!(record.index, 3);
    assert_eq!(record.denominator.base, 3);
    assert_eq!(record.damage_cap, 1600);
    assert_eq!(record.next.unwrap(), ProjectionId(2));
}

macro_rules! consume {
    ($($tokens:tt)*) => {{}};
}

#[test]
fn every_xmacro_expands_with_every_original_argument_list() {
    angband::list_dun_profiles_entries!(consume);
    angband::list_effects_entries!(consume);
    angband::list_elements_entries!(consume);
    angband::list_equip_slots_entries!(consume);
    angband::list_history_types_entries!(consume);
    angband::list_ignore_types_entries!(consume);
    angband::list_kind_flags_entries!(consume);
    angband::list_message_entries!(consume);
    angband::list_mon_message_entries!(consume);
    angband::list_mon_race_flags_entries!(consume);
    angband::list_mon_spells_entries!(consume);
    angband::list_mon_temp_flags_entries!(consume);
    angband::list_mon_timed_entries!(consume);
    angband::list_object_flags_entries!(consume);
    angband::list_object_modifiers_entries!(consume);
    angband::list_options_entries!(consume);
    angband::list_origins_entries!(consume);
    angband::list_parser_errors_entries!(consume);
    angband::list_player_flags_entries!(consume);
    angband::list_player_timed_entries!(consume);
    angband::list_projections_entries!(consume);
    angband::list_randart_properties_entries!(consume);
    angband::list_room_flags_entries!(consume);
    angband::list_rooms_entries!(consume);
    angband::list_square_flags_entries!(consume);
    angband::list_stats_entries!(consume);
    angband::list_terrain_flags_entries!(consume);
    angband::list_terrain_entries!(consume);
    angband::list_trap_flags_entries!(consume);
    angband::list_tvals_entries!(consume);
    angband::list_ui_entry_renderers_entries!(consume);
}
