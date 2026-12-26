//! Synthetic kind registrations shared with the pinned C fixture.

use angband::base::quark::quarks_init;
use angband::obj::ignore::{add_autoinscription, get_autoinscription, remove_autoinscription};
use angband::obj::types::ObjectKind;
use angband::types::state::{GameData, GameState};
use std::ffi::CStr;

fn check_value(case: &str, observed: i32, expected: i32) {
    println!("kind-inscription {case} {observed}");
    assert_eq!(observed, expected, "{case}");
}

fn check_note(
    case: &str,
    state: &GameState,
    kind: Option<&mut ObjectKind>,
    aware: bool,
    expected: Option<&CStr>,
) {
    let observed = get_autoinscription(state, kind, aware);
    let text = observed.map_or("<missing>", |note| note.to_str().unwrap());
    println!("kind-inscription {case} [{text}]");
    assert_eq!(observed, expected, "{case}");
}

#[test]
fn kind_autoinscriptions_have_separate_awareness_slots() {
    let mut data = GameData::default();
    data.object_kinds
        .records
        .resize_with(2, ObjectKind::default);
    let mut state = GameState::default();
    quarks_init(&mut state.quarks);

    check_note("missing-kind", &state, None, true, None);
    let original_quarks = state.quarks.clone();
    check_value(
        "add-negative-kind",
        add_autoinscription(&mut data, &mut state, -1, Some(c"invalid"), true),
        0,
    );
    check_value(
        "add-past-kind-table",
        add_autoinscription(&mut data, &mut state, 2, Some(c"invalid"), false),
        0,
    );
    check_value(
        "remove-missing-kind",
        remove_autoinscription(&mut data, -1),
        0,
    );
    assert_eq!(state.quarks, original_quarks);
    check_value("remove-empty-slot", remove_autoinscription(&mut data, 0), 0);

    check_value(
        "add-unaware-note",
        add_autoinscription(&mut data, &mut state, 0, Some(c"unaware"), false),
        1,
    );
    check_value(
        "add-aware-note-before-awareness",
        add_autoinscription(&mut data, &mut state, 0, Some(c"aware"), true),
        1,
    );
    check_note(
        "read-unaware-note",
        &state,
        data.object_kinds.records.first_mut(),
        false,
        Some(c"unaware"),
    );
    check_note(
        "read-aware-note-before-awareness",
        &state,
        data.object_kinds.records.first_mut(),
        true,
        Some(c"aware"),
    );
    check_value(
        "share-note-with-second-kind",
        add_autoinscription(&mut data, &mut state, 1, Some(c"unaware"), false),
        1,
    );
    check_value(
        "first-note-uses-first-quark",
        i32::from(data.object_kinds.records[0].note_unaware == 1),
        1,
    );
    check_value(
        "shared-note-uses-same-quark",
        i32::from(
            data.object_kinds.records[0].note_unaware == data.object_kinds.records[1].note_unaware,
        ),
        1,
    );

    check_value(
        "null-add-selects-current-awareness",
        add_autoinscription(&mut data, &mut state, 0, None, true),
        1,
    );
    check_note(
        "cleared-unaware-note",
        &state,
        data.object_kinds.records.first_mut(),
        false,
        None,
    );
    check_note(
        "aware-note-survives-unaware-removal",
        &state,
        data.object_kinds.records.first_mut(),
        true,
        Some(c"aware"),
    );
    check_note(
        "other-kind-keeps-shared-note",
        &state,
        data.object_kinds.records.get_mut(1),
        false,
        Some(c"unaware"),
    );

    data.object_kinds.records[0].aware = true;
    check_value(
        "add-empty-unaware-note-after-awareness",
        add_autoinscription(&mut data, &mut state, 0, Some(c""), false),
        1,
    );
    check_value("remove-aware-note", remove_autoinscription(&mut data, 0), 1);
    check_value(
        "repeat-aware-removal",
        remove_autoinscription(&mut data, 0),
        0,
    );
    check_note(
        "cleared-aware-note",
        &state,
        data.object_kinds.records.first_mut(),
        true,
        None,
    );
    check_note(
        "empty-unaware-note-survives-aware-removal",
        &state,
        data.object_kinds.records.first_mut(),
        false,
        Some(c""),
    );
}
