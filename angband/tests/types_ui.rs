//! Source-level and safe-representation checks for the generated UI frame.
#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use angband::ui::types::{
    GameModeType, Keycode, Keypress, PrefsData, Region, UiEvent, UiEventType, ANGBAND_TERM_MAX,
    KEYMAP_ACTION_MAX,
};

#[test]
fn ui_event_identity_and_null_values_match_the_c() {
    assert_eq!(UiEventType::EVT_NONE as i32, 0);
    assert_eq!(UiEventType::EVT_KBRD as i32, 1);
    assert_eq!(UiEventType::EVT_MOUSE as i32, 2);
    assert_eq!(UiEventType::EVT_DISCONNECT as i32, 0x100);
    assert_eq!(UiEvent::default(), UiEvent::Other(UiEventType::EVT_NONE));
    let null = Keypress::default();
    assert_eq!(null.r#type, UiEventType::EVT_NONE);
    assert_eq!(null.code, 0);
    assert_eq!(null.mods, 0);
    let _: Keycode = u32::MAX;
}

#[test]
fn fixed_c_capacities_and_region_order_are_explicit() {
    let prefs = PrefsData::default();
    assert_eq!(prefs.keymap_buffer.len(), KEYMAP_ACTION_MAX);
    assert_eq!(prefs.loaded_window_flag.len(), ANGBAND_TERM_MAX);
    assert_eq!(prefs.window_flags.len(), ANGBAND_TERM_MAX);
    let region = Region {
        col: 1,
        row: 2,
        width: 3,
        page_rows: 4,
    };
    assert_eq!(
        (region.col, region.row, region.width, region.page_rows),
        (1, 2, 3, 4)
    );
    assert_eq!(GameModeType::GAME_LOAD as i32, 0);
    assert_eq!(GameModeType::GAME_NEW as i32, 1);
    assert_eq!(GameModeType::GAME_SELECT as i32, 2);
}

#[test]
fn enums_with_no_zero_enumerator_default_to_their_first() {
    use angband::ui::types::{MenuIterId, SkinId};
    // ui-menu.h:80-92 and 148-153 start at 1, so the C has no zero value to match;
    // scripts/check-types.py names these two as its DEFAULT_EXCEPTIONS.
    assert_eq!(MenuIterId::default() as i32, 1);
    assert_eq!(SkinId::default() as i32, 1);
    assert_eq!(GameModeType::default() as i32, 0);
    assert_eq!(ANGBAND_TERM_MAX, 8);
}
