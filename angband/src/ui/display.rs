#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::game::event::event_add_handler;
use crate::types::event::GameEventType;
use crate::types::misc::HostDataId;
use crate::types::state::EventBus;
use crate::ui::birth::ui_init_birthstate_handlers;
use std::ffi::{CStr, CString};

use crate::base::bitflag::flag_has;
use crate::base::util::{my_strcap, my_strcat, my_strcpy};
use crate::cave::square::{square_feat, square_trap};
use crate::game::event::EventHandler;
use crate::list::trap_flags::{TRF_GLYPH, TRF_TRAP, TRF_WEB};
use crate::player::types::Player;
use crate::types::misc::TRF_SIZE;
use crate::types::state::{GameData, GameState};
use crate::ui::birth::BirthStateHandlers;

/// Frontend transitions for the display and character birth.
pub struct DisplayLifecycleHandlers {
    pub enter_init: EventHandler,
    pub leave_init: EventHandler,
    pub enter_game: EventHandler,
    pub leave_game: EventHandler,
    pub enter_world: EventHandler,
    pub leave_world: EventHandler,
    pub birth: BirthStateHandlers,
}

/// Text and colour for the remembered terrain or active trap at the player.
/// Selection and formatting from `src/ui-display.c:prt_terrain:1184-1216`.
pub fn terrain_status(data: &GameData, state: &GameState, player: &Player) -> (CString, u8) {
    let known = state
        .chunk(player.cave.expect("the player's remembered cave"))
        .expect("a live remembered cave");
    let mut next = square_trap(known, player.grid);
    let (name, attr) = loop {
        let Some(trap) = next else {
            let feature = square_feat(data, known, player.grid).expect("remembered feature");
            let feature = feature
                .mimic
                .map_or(feature, |id| &data.features[usize::from(id.0)]);
            break (
                feature.name.as_deref().expect("feature name"),
                feature.d_attr,
            );
        };
        if trap.timeout == 0
            && (flag_has(&trap.flags, TRF_SIZE, TRF_TRAP)
                || flag_has(&trap.flags, TRF_SIZE, TRF_GLYPH)
                || flag_has(&trap.flags, TRF_SIZE, TRF_WEB))
        {
            let kind = &data.traps.records[usize::from(trap.kind.expect("trap kind").0)];
            break (kind.name.as_deref().expect("trap name"), kind.d_attr);
        }
        next = trap.next.as_deref();
    };

    let mut buffer = [0; 31];
    my_strcpy(&mut buffer, name, 30);
    my_strcap(Some(&mut buffer));
    my_strcat(&mut buffer, c" ", 31);
    (
        CStr::from_bytes_until_nul(&buffer)
            .expect("terminated status label")
            .to_owned(),
        attr,
    )
}

/// Register the frontend's display lifecycle transitions, then birth's.
/// Rust ownership signature.
/// Port of `src/ui-display.c:init_display:2910-2922`.
pub fn init_display(
    event_bus: &mut EventBus,
    handlers: &DisplayLifecycleHandlers,
    user: Option<HostDataId>,
) {
    use GameEventType::*;
    for (event, handler) in [
        (EVENT_ENTER_INIT, handlers.enter_init),
        (EVENT_LEAVE_INIT, handlers.leave_init),
        (EVENT_ENTER_GAME, handlers.enter_game),
        (EVENT_LEAVE_GAME, handlers.leave_game),
        (EVENT_ENTER_WORLD, handlers.enter_world),
        (EVENT_LEAVE_WORLD, handlers.leave_world),
    ] {
        event_add_handler(event_bus, event, handler, user);
    }
    ui_init_birthstate_handlers(event_bus, &handlers.birth, user);
}

#[cfg(test)]
#[test]
fn display_lifecycle_registers_every_transition() {
    use crate::game::event::event_signal;
    use crate::types::event::GameEventData;
    use std::sync::Mutex;
    use GameEventType::*;

    static SEEN: Mutex<Vec<(u8, i32, usize)>> = Mutex::new(Vec::new());
    fn record<const HANDLER: u8>(
        event: GameEventType,
        _data: Option<&mut GameEventData>,
        user: Option<HostDataId>,
    ) {
        SEEN.lock()
            .unwrap()
            .push((HANDLER, event as i32, user.expect("the host").0));
    }
    let handlers = DisplayLifecycleHandlers {
        enter_init: record::<0>,
        leave_init: record::<1>,
        enter_game: record::<2>,
        leave_game: record::<3>,
        enter_world: record::<4>,
        leave_world: record::<5>,
        birth: BirthStateHandlers {
            enter: record::<6>,
            leave: record::<7>,
        },
    };
    let events = [
        EVENT_ENTER_INIT,
        EVENT_LEAVE_INIT,
        EVENT_ENTER_GAME,
        EVENT_LEAVE_GAME,
        EVENT_ENTER_WORLD,
        EVENT_LEAVE_WORLD,
        EVENT_ENTER_BIRTH,
        EVENT_LEAVE_BIRTH,
    ];
    let mut bus = EventBus::default();
    init_display(&mut bus, &handlers, Some(HostDataId(3)));
    for event in events.into_iter().chain([EVENT_INVENTORY]) {
        event_signal(&mut bus, event);
    }
    let expected: Vec<_> = events
        .iter()
        .enumerate()
        .map(|(handler, &event)| (handler as u8, event as i32, 3))
        .collect();
    assert_eq!(std::mem::take(&mut *SEEN.lock().unwrap()), expected);

    // Registering again delivers to both registrations.
    init_display(&mut bus, &handlers, Some(HostDataId(4)));
    event_signal(&mut bus, EVENT_ENTER_BIRTH);
    let enter = EVENT_ENTER_BIRTH as i32;
    assert_eq!(
        std::mem::take(&mut *SEEN.lock().unwrap()),
        [(6, enter, 4), (6, enter, 3)]
    );
}

// BEGIN GENERATED SIGNATURE STUBS

/// Converts stat num into a six-char (right justified) string
/// Port of `src/ui-display.c:cnv_stat:115-130`.
pub fn cnv_stat(val: i32, out_val: &mut [u8], out_len: usize) {
    todo!()
}
/// Calculate the monster bar color separately, for ports.
/// Port of `src/ui-display.c:monster_health_attr:365-423`.
pub fn monster_health_attr(player: &crate::player::types::Player) -> u8 {
    todo!()
}
/// Set animations to allowed
/// Port of `src/ui-display.c:allow_animations:1497-1500`.
pub fn allow_animations(game_state: &mut crate::types::state::GameState) {
    todo!()
}
/// Set animations to disallowed
/// Port of `src/ui-display.c:disallow_animations:1505-1508`.
pub fn disallow_animations(game_state: &mut crate::types::state::GameState) {
    todo!()
}
/// This is used when the user is idle to allow for simple animations.
/// Currently the only thing it really does is animate shimmering monsters.
/// Port of `src/ui-display.c:idle_update:1522-1536`.
pub fn idle_update(
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &mut crate::types::state::Rng,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
) {
    todo!()
}
/// Flip "inven" and "equip" in any sub-windows
/// Port of `src/ui-display.c:toggle_inven_equip:1786-1819`.
pub fn toggle_inven_equip(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
) {
    todo!()
}
/// Called with an array of the new flags for all the subwindows, in order
/// to set them to the new values, with a chance to perform housekeeping.
/// Port of `src/ui-display.c:subwindows_set_flags:2382-2394`.
pub fn subwindows_set_flags(
    game_state: &crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    new_flags: &mut [u32],
    n_subwindows: usize,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
