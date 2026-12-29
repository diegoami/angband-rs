#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::ui::types::Keypress;

// The two modes in `src/ui-keymap.h:32-37`.
const KEYMAP_MODE_COUNT: usize = 2;

struct KeymapEntry {
    trigger: Keypress,
    actions: Vec<Keypress>,
    user: bool,
}

/// Frontend-owned keymaps, in lookup order within each command mode.
#[derive(Default)]
pub struct Keymaps {
    entries: [Vec<KeymapEntry>; KEYMAP_MODE_COUNT],
}

// BEGIN GENERATED SIGNATURE STUBS

/// Find a keymap, given a keypress.
/// Rust ownership signature.
/// Port of `src/ui-keymap.c:keymap_find:60-70`.
pub fn keymap_find(keymaps: &Keymaps, keymap: i32, kc: Keypress) -> Option<&[Keypress]> {
    todo!()
}
/// Add a keymap to the mappings table.
/// Rust ownership signature.
/// Port of `src/ui-keymap.c:keymap_add:99-114`.
pub fn keymap_add(
    keymaps: &mut Keymaps,
    keymap: i32,
    trigger: Keypress,
    actions: &[Keypress],
    user: bool,
) {
    todo!()
}
/// Remove a keymap.  Return true if one was removed.
/// Rust ownership signature.
/// Port of `src/ui-keymap.c:keymap_remove:120-141`.
pub fn keymap_remove(keymaps: &mut Keymaps, keymap: i32, trigger: Keypress) -> bool {
    todo!()
}
/// Forget and free all keymaps.
/// Rust ownership signature.
/// Port of `src/ui-keymap.c:keymap_free:147-160`.
pub fn keymap_free(keymaps: &mut Keymaps) {
    todo!()
}
/// Append active keymaps to a given file.
/// Rust ownership signature.
/// Port of `src/ui-keymap.c:keymap_dump:166-193`.
pub fn keymap_dump(
    player: &crate::player::types::Player,
    keymaps: &Keymaps,
    fff: Option<&mut crate::base::file::AngFile>,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
