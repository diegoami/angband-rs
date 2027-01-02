#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::game::event::event_add_handler;
use crate::types::state::Terminals;
use crate::ui::birth::ui_init_birthstate_handlers;
use crate::ui::term::{term_activate, term_clear, term_fresh};
use std::ffi::{CStr, CString};

use crate::base::bitflag::flag_has;
use crate::base::util::{my_strcap, my_strcat, my_strcpy};
use crate::cave::square::{square_feat, square_trap};
use crate::game::event::{event_add_handler_set, event_remove_handler_set, EventHandler};
use crate::list::trap_flags::{TRF_GLYPH, TRF_TRAP, TRF_WEB};
use crate::player::types::Player;
use crate::types::event::GameEventType;
use crate::types::misc::{HostDataId, TRF_SIZE};
use crate::types::state::{EventBus, GameData, GameState};
use crate::ui::birth::BirthStateHandlers;
use crate::ui::terminals::TerminalId;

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

/// Frontend callback selected by a subwindow's display flags.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SubwindowRenderer {
    Inventory,
    Equipment,
    BasicPlayer,
    ExtraPlayer,
    CompactPlayer,
    Map,
    Messages,
    Overhead,
    Flush,
    MonsterRecall,
    ObjectRecall,
    MonsterList,
    ItemList,
    TopBar,
}

const PLAYER_EVENTS: &[GameEventType] = {
    use GameEventType::*;
    &[
        EVENT_RACE_CLASS,
        EVENT_PLAYERTITLE,
        EVENT_EXPERIENCE,
        EVENT_PLAYERLEVEL,
        EVENT_GOLD,
        EVENT_EQUIPMENT,
        EVENT_STATS,
        EVENT_HP,
        EVENT_MANA,
        EVENT_AC,
        EVENT_MONSTERHEALTH,
        EVENT_PLAYERSPEED,
        EVENT_DUNGEONLEVEL,
    ]
};

const STATUS_LINE_EVENTS: &[GameEventType] = {
    use GameEventType::*;
    &[
        EVENT_STUDYSTATUS,
        EVENT_STATUS,
        EVENT_DETECTIONSTATUS,
        EVENT_STATE,
        EVENT_FEELING,
        EVENT_LIGHT,
    ]
};

/// Register or remove one subwindow flag's frontend event bindings.
/// Port of `src/ui-display.c:subwindow_flag_changed:2189-2336`.
fn subwindow_flag_changed(
    event_bus: &mut EventBus,
    window: TerminalId,
    flag: u32,
    enabled: bool,
    mut resolve_binding: impl FnMut(TerminalId, SubwindowRenderer) -> (EventHandler, Option<HostDataId>),
) {
    use GameEventType::*;
    use SubwindowRenderer::*;

    let update = if enabled {
        event_add_handler_set
    } else {
        event_remove_handler_set
    };
    let mut subscribe = |renderer, events: &[GameEventType]| {
        let (handler, user) = resolve_binding(window, renderer);
        update(event_bus, events, events.len(), handler, user);
    };
    match flag {
        0x0001 => subscribe(Inventory, &[EVENT_INVENTORY]),
        0x0002 => subscribe(Equipment, &[EVENT_EQUIPMENT]),
        0x0004 => subscribe(BasicPlayer, PLAYER_EVENTS),
        0x0008 => subscribe(ExtraPlayer, PLAYER_EVENTS),
        0x0010 => subscribe(CompactPlayer, PLAYER_EVENTS),
        0x0020 => subscribe(Map, &[EVENT_MAP, EVENT_DUNGEONLEVEL, EVENT_END]),
        0x0040 => subscribe(Messages, &[EVENT_STATE]),
        0x0080 => {
            subscribe(Overhead, &[EVENT_MAP]);
            subscribe(Flush, &[EVENT_END]);
        }
        0x0100 => subscribe(MonsterRecall, &[EVENT_MONSTERTARGET]),
        0x0200 => subscribe(ObjectRecall, &[EVENT_OBJECTTARGET]),
        0x0400 => subscribe(MonsterList, &[EVENT_MONSTERLIST]),
        0x1000 => subscribe(ItemList, &[EVENT_ITEMLIST]),
        0x2000 => {
            subscribe(TopBar, PLAYER_EVENTS);
            subscribe(TopBar, STATUS_LINE_EVENTS);
        }
        _ => {}
    }
}

#[test]
fn subwindow_subscriptions_match_pinned_c_event_delivery() {
    use crate::game::event::event_signal;
    use crate::types::event::GameEventData;
    use std::fmt::Write;
    use std::sync::Mutex;
    use GameEventType::*;
    use SubwindowRenderer::*;

    static DELIVERIES: Mutex<Vec<(i32, u8, usize)>> = Mutex::new(Vec::new());

    fn record<const OUTPUT: u8>(
        event: GameEventType,
        _data: Option<&mut GameEventData>,
        user: Option<HostDataId>,
    ) {
        DELIVERIES
            .lock()
            .unwrap()
            .push((event as i32, OUTPUT, user.expect("window binding").0));
    }

    fn binding(
        window: TerminalId,
        renderer: SubwindowRenderer,
    ) -> (EventHandler, Option<HostDataId>) {
        let handler: EventHandler = match renderer {
            Inventory => record::<0>,
            Equipment => record::<1>,
            BasicPlayer => record::<2>,
            ExtraPlayer => record::<3>,
            CompactPlayer => record::<4>,
            Map => record::<5>,
            Messages => record::<6>,
            Overhead => record::<7>,
            Flush => record::<8>,
            MonsterRecall => record::<9>,
            ObjectRecall => record::<10>,
            MonsterList => record::<11>,
            ItemList => record::<12>,
            TopBar => record::<13>,
        };
        let user = if renderer == Map {
            window.0 + 100
        } else {
            window.0
        };
        (handler, Some(HostDataId(user)))
    }

    let events = [
        EVENT_INVENTORY,
        EVENT_EQUIPMENT,
        EVENT_RACE_CLASS,
        EVENT_PLAYERTITLE,
        EVENT_EXPERIENCE,
        EVENT_PLAYERLEVEL,
        EVENT_GOLD,
        EVENT_STATS,
        EVENT_HP,
        EVENT_MANA,
        EVENT_AC,
        EVENT_MONSTERHEALTH,
        EVENT_PLAYERSPEED,
        EVENT_DUNGEONLEVEL,
        EVENT_STUDYSTATUS,
        EVENT_STATUS,
        EVENT_DETECTIONSTATUS,
        EVENT_STATE,
        EVENT_FEELING,
        EVENT_LIGHT,
        EVENT_MAP,
        EVENT_END,
        EVENT_MONSTERTARGET,
        EVENT_OBJECTTARGET,
        EVENT_MONSTERLIST,
        EVENT_ITEMLIST,
    ];
    let mut actual = String::from("bit\tphase\tevent\trenderer\twindow\n");
    for bit in 0..=15 {
        let mut bus = EventBus::default();
        let flag = 1u32 << bit;
        subwindow_flag_changed(&mut bus, TerminalId(2), flag, true, binding);
        subwindow_flag_changed(&mut bus, TerminalId(5), flag, true, binding);
        for (phase, remove) in [
            (0, None),
            (1, Some(TerminalId(2))),
            (2, Some(TerminalId(5))),
        ] {
            if let Some(window) = remove {
                subwindow_flag_changed(&mut bus, window, flag, false, binding);
            }
            for event in events {
                event_signal(&mut bus, event);
            }
            for (event, renderer, window) in std::mem::take(&mut *DELIVERIES.lock().unwrap()) {
                writeln!(&mut actual, "{bit}\t{phase}\t{event}\t{renderer}\t{window}").unwrap();
            }
        }
    }
    assert_eq!(
        actual,
        include_str!("../../../parity/tests/fixtures/subwindow-event-subscriptions.tsv")
    );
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

/// The flags `window_flag_desc` names: the C skips the rest
/// (`src/ui-display.c:2148-2187`, without the Borg's two).
const NAMED_WINDOW_FLAGS: u32 = 14;

/// Set every live subwindow to its new flags, in window order.
/// Rust ownership signature.
/// Port of `src/ui-display.c:subwindows_set_flags:2382-2394`.
pub fn subwindows_set_flags(
    event_bus: &mut EventBus,
    terminals: &mut Terminals,
    new_flags: &[u32],
    resolve_binding: &mut dyn FnMut(
        TerminalId,
        SubwindowRenderer,
    ) -> (EventHandler, Option<HostDataId>),
) {
    for (window, &flags) in new_flags.iter().enumerate() {
        // Dead window
        if terminals.windows[window].is_none() {
            continue;
        }
        // Ignore non-changes
        if terminals.window_flags[window] != flags {
            subwindow_set_flags(event_bus, terminals, window, flags, resolve_binding);
        }
    }
}

/// Subscribe and unsubscribe for the changed flags, then redraw the window.
/// Port of `src/ui-display.c:subwindow_set_flags:2344-2376`.
fn subwindow_set_flags(
    event_bus: &mut EventBus,
    terminals: &mut Terminals,
    window: usize,
    new_flags: u32,
    resolve_binding: &mut dyn FnMut(
        TerminalId,
        SubwindowRenderer,
    ) -> (EventHandler, Option<HostDataId>),
) {
    let old = terminals.active;

    // Deal with the changed flags by seeing what's changed
    for i in 0..NAMED_WINDOW_FLAGS {
        let flag = 1 << i;
        if new_flags & flag != terminals.window_flags[window] & flag {
            subwindow_flag_changed(
                event_bus,
                TerminalId(window),
                flag,
                new_flags & flag != 0,
                &mut *resolve_binding,
            );
        }
    }

    // Store the new flags
    terminals.window_flags[window] = new_flags;

    // Activate, erase, refresh and restore
    term_activate(terminals, Some(TerminalId(window)));
    term_clear(terminals);
    term_fresh(terminals);
    term_activate(terminals, old);
}

#[cfg(test)]
#[test]
fn window_flag_changes_follow_subscriptions_and_redraw() {
    use crate::game::event::event_signal;
    use crate::types::event::GameEventData;
    use crate::ui::term::term_init;
    use crate::ui::types::Term;
    use std::sync::Mutex;
    use GameEventType::*;

    static SEEN: Mutex<Vec<(u8, usize)>> = Mutex::new(Vec::new());
    fn record<const OUTPUT: u8>(
        _: GameEventType,
        _: Option<&mut GameEventData>,
        user: Option<HostDataId>,
    ) {
        SEEN.lock()
            .unwrap()
            .push((OUTPUT, user.expect("the window").0));
    }
    let mut bind = |window: TerminalId, renderer: SubwindowRenderer| {
        let handler: EventHandler = match renderer {
            SubwindowRenderer::Inventory => record::<0>,
            SubwindowRenderer::Messages => record::<1>,
            _ => record::<9>,
        };
        (handler, Some(HostDataId(window.0)))
    };

    let state = GameState::default();
    let mut terminals = Terminals::default();
    for window in [0, 2] {
        let mut terminal = Box::<Term>::default();
        assert_eq!(term_init(&state, Some(&mut terminal), 8, 2, 8), 0);
        terminal.mapped_flag = true;
        terminal.scr.as_mut().unwrap().c[0][0] = i32::from(b'x');
        terminals.windows[window] = Some(terminal);
    }
    terminals.active = Some(TerminalId(0));

    let mut bus = EventBus::default();
    let signal = |bus: &mut EventBus| {
        for event in [EVENT_INVENTORY, EVENT_STATE] {
            event_signal(bus, event);
        }
        std::mem::take(&mut *SEEN.lock().unwrap())
    };
    let text = |terminals: &Terminals, window: usize| {
        terminals.windows[window]
            .as_ref()
            .unwrap()
            .scr
            .as_ref()
            .unwrap()
            .c[0][0]
    };

    // Window 1 is dead, and bit 14 has no description.
    let flags = [0, 0x0001, 0x0040 | 0x4000];
    subwindows_set_flags(&mut bus, &mut terminals, &flags, &mut bind);
    assert_eq!(terminals.window_flags[..3], [0, 0, 0x4040]);
    assert_eq!(terminals.active, Some(TerminalId(0)));
    assert_eq!(text(&terminals, 0), i32::from(b'x'), "an unchanged window");
    assert_ne!(text(&terminals, 2), i32::from(b'x'), "a changed window");
    assert_eq!(signal(&mut bus), [(1, 2)]);

    // Only the difference is subscribed or removed.
    subwindows_set_flags(&mut bus, &mut terminals, &[0, 0, 0x0001], &mut bind);
    assert_eq!(signal(&mut bus), [(0, 2)]);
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
// END GENERATED SIGNATURE STUBS
