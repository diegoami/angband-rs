use std::fmt::Write;

use angband::ui::keymap::{keymap_add, keymap_find, keymap_remove, Keymaps};
use angband::ui::types::{Keypress, UiEventType};

const ORIGINAL: i32 = 0;
const ROGUE: i32 = 1;

fn key(code: u8, mods: u8) -> Keypress {
    Keypress {
        r#type: UiEventType::EVT_KBRD,
        code: u32::from(code),
        mods,
    }
}

fn lookup(rows: &mut String, scenario: &str, keymaps: &Keymaps, mode: i32, trigger: Keypress) {
    let result = keymap_find(keymaps, mode, trigger).map_or_else(
        || "absent".to_owned(),
        |actions| {
            actions
                .iter()
                .map(|action| format!("{}:{}:{}", action.r#type as i32, action.code, action.mods))
                .collect::<Vec<_>>()
                .join(",")
        },
    );
    writeln!(rows, "{scenario}\t{result}").unwrap();
}

#[test]
fn keymap_registry_matches_pinned_c_add_lookup_and_remove() {
    let mut keymaps = Keymaps::default();
    let trigger = key(b'x', 0);
    let alternate_type = Keypress {
        r#type: UiEventType::EVT_MOUSE,
        ..trigger
    };
    let modified = key(b'x', 2);
    let another = key(b'y', 0);
    let sentinel = Keypress {
        code: 31,
        mods: 4,
        ..Keypress::default()
    };
    let replacement = [key(b'd', 0), Keypress::default()];
    let mut rows = String::from("scenario\tresult\n");

    lookup(&mut rows, "missing", &keymaps, ORIGINAL, trigger);
    {
        let first = [
            key(b'a', 1),
            key(b'b', 0),
            sentinel,
            key(b'c', 0),
            Keypress::default(),
        ];
        keymap_add(&mut keymaps, ORIGINAL, trigger, &first, false);
    }
    keymap_add(&mut keymaps, ORIGINAL, modified, &replacement, true);
    keymap_add(&mut keymaps, ROGUE, trigger, &[], true);
    lookup(&mut rows, "copied", &keymaps, ORIGINAL, trigger);
    lookup(&mut rows, "other_type", &keymaps, ORIGINAL, alternate_type);
    lookup(&mut rows, "modified", &keymaps, ORIGINAL, modified);
    lookup(&mut rows, "empty", &keymaps, ROGUE, trigger);
    lookup(&mut rows, "mode_isolated", &keymaps, ROGUE, modified);
    keymap_add(&mut keymaps, ORIGINAL, alternate_type, &replacement, true);
    lookup(&mut rows, "replaced", &keymaps, ORIGINAL, trigger);
    keymap_add(&mut keymaps, ORIGINAL, another, &replacement[..1], false);
    lookup(&mut rows, "other_key", &keymaps, ORIGINAL, another);
    writeln!(
        rows,
        "removed\t{}",
        u8::from(keymap_remove(&mut keymaps, ORIGINAL, trigger))
    )
    .unwrap();
    lookup(&mut rows, "removed_lookup", &keymaps, ORIGINAL, trigger);
    writeln!(
        rows,
        "removed_again\t{}",
        u8::from(keymap_remove(&mut keymaps, ORIGINAL, trigger))
    )
    .unwrap();
    lookup(
        &mut rows,
        "modified_remaining",
        &keymaps,
        ORIGINAL,
        modified,
    );
    lookup(&mut rows, "other_mode_remaining", &keymaps, ROGUE, trigger);

    let expected = include_str!("fixtures/keymap-registry.tsv");
    assert_eq!(expected.lines().count(), 14);
    assert_eq!(rows, expected);
}
