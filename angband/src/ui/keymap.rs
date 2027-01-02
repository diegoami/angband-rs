#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::ui::types::{Keypress, UiEventType};

// The two modes in `src/ui-keymap.h:32-37`.
pub(crate) const KEYMAP_MODE_COUNT: usize = 2;

struct KeymapEntry {
    trigger: Keypress,
    actions: Vec<Keypress>,
    user: bool,
}

impl KeymapEntry {
    fn matches(&self, trigger: Keypress) -> bool {
        self.trigger.code == trigger.code && self.trigger.mods == trigger.mods
    }
}

/// Frontend-owned keymaps, in lookup order within each command mode.
#[derive(Default)]
pub struct Keymaps {
    entries: [Vec<KeymapEntry>; KEYMAP_MODE_COUNT],
}

/// Find the action sequence for a code and modifier pair in one mode.
/// Port of `src/ui-keymap.c:keymap_find:60-70`.
pub fn keymap_find(keymaps: &Keymaps, keymap: i32, kc: Keypress) -> Option<&[Keypress]> {
    keymaps.entries[keymap as usize]
        .iter()
        .find(|entry| entry.matches(kc))
        .map(|entry| entry.actions.as_slice())
}

/// Own the action sequence through its first terminator. A Rust slice may end
/// at the last action, in which case the stored sequence gains a terminator.
/// Port of `src/ui-keymap.c:keymap_make:76-91`.
fn keymap_make(actions: &[Keypress]) -> Vec<Keypress> {
    if let Some(end) = actions
        .iter()
        .position(|action| action.r#type == UiEventType::EVT_NONE)
    {
        return actions[..=end].to_vec();
    }
    let mut terminated = actions.to_vec();
    terminated.push(Keypress::default());
    terminated
}

/// Replace or add a mapping and retain its user marker.
/// Port of `src/ui-keymap.c:keymap_add:99-114`.
pub fn keymap_add(
    keymaps: &mut Keymaps,
    keymap: i32,
    trigger: Keypress,
    actions: &[Keypress],
    user: bool,
) {
    keymap_remove(keymaps, keymap, trigger);
    keymaps.entries[keymap as usize].insert(
        0,
        KeymapEntry {
            trigger,
            actions: keymap_make(actions),
            user,
        },
    );
}

/// Remove a matching keymap and return whether it was present.
/// Port of `src/ui-keymap.c:keymap_remove:120-141`.
pub fn keymap_remove(keymaps: &mut Keymaps, keymap: i32, trigger: Keypress) -> bool {
    let entries = &mut keymaps.entries[keymap as usize];
    let Some(index) = entries.iter().position(|entry| entry.matches(trigger)) else {
        return false;
    };
    entries.remove(index);
    true
}

// BEGIN GENERATED SIGNATURE STUBS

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
