//! The synchronous event bus (`src/game-event.c`, `src/game-event.h`).
//!
//! T1.20 reviews the generated signatures; T2.12 ports the implementation.
//! This empty T1.28 module adds no handlers, events or behaviour.
#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

/// The event bus: the handler table of `game-event.c`, which T2.12 adds. Defined here
/// so that `crate::types::state::EventBus` is this struct (STATE_HOMES, T2.37).
use crate::types::event::{
    EventBirthpoints, EventBolt, EventExplosion, EventHackMap, EventMessage, EventMissile,
    EventSize, EventTunnel, GameEventData, GameEventType, N_GAME_EVENTS,
};
use crate::types::misc::{HostDataId, Loc, ObjectRef, Wchar};

/// `game_event_handler` (`game-event.h:game_event_handler:220`): a handler is passed the
/// event, the data the signal built (the C's NULL for a bare `event_signal` is `None`) and
/// the `user` it was registered with. The C's `void *user` is an opaque value the bus only
/// stores, compares (`event_remove_handler`) and passes back, so it is a [`HostDataId`] the
/// registrant can look its state up by; a handler does not reach the bus.
pub type EventHandler = fn(GameEventType, Option<&mut GameEventData>, Option<HostDataId>);

/// `struct event_handler_entry` (`src/game-event.c:event_handler_entry:24-29`): the C's
/// `next` link is the entry's place in its type's list.
#[derive(Clone, Copy, Debug)]
struct EventHandlerEntry {
    function: EventHandler,
    user: Option<HostDataId>,
}

impl EventHandlerEntry {
    /// `this->fn == fn && this->user == user`; function pointers are compared by address.
    fn is(&self, function: EventHandler, user: Option<HostDataId>) -> bool {
        self.function as usize == function as usize && self.user == user
    }
}

/// The handler lists of `game-event.c` (`event_handlers[N_GAME_EVENTS]`): one list per event
/// type, **newest first**, as `event_add_handler` links a new entry at the head. The one bus
/// a game owns is `crate::types::state::EventBus` (STATE_HOMES, T2.37).
#[derive(Debug)]
pub struct EventBus {
    handlers: Vec<Vec<EventHandlerEntry>>,
}

impl Default for EventBus {
    /// Every list empty, as the C's static array starts.
    fn default() -> Self {
        Self {
            handlers: vec![Vec::new(); N_GAME_EVENTS as usize],
        }
    }
}

// Send the word out to all interested event handlers
// (`src/game-event.c:game_event_dispatch:33-45`, static): newest handler first, each passed
// the type, the data and its own `user`. A handler cannot change the bus (it is not given
// it), so the list the loop walks is the list the C walks.
fn game_event_dispatch(
    event_bus: &EventBus,
    r#type: GameEventType,
    mut data: Option<&mut GameEventData>,
) {
    for entry in &event_bus.handlers[r#type as usize] {
        // Call the handler with the relevant data
        (entry.function)(r#type, data.as_deref_mut(), entry.user);
    }
}

/// Add a handler for an event type: it goes to the head of the type's list.
/// Port of `src/game-event.c:event_add_handler:48-62`.
pub fn event_add_handler(
    event_bus: &mut EventBus,
    r#type: GameEventType,
    r#fn: EventHandler,
    user: Option<HostDataId>,
) {
    // assert(fn != NULL) holds by the type: a function pointer is never null
    // Add it to the head of the appropriate list
    event_bus.handlers[r#type as usize].insert(
        0,
        EventHandlerEntry {
            function: r#fn,
            user,
        },
    );
}

/// Remove the first (newest) handler registered with this function and user, if any.
/// Port of `src/game-event.c:event_remove_handler:64-91`.
pub fn event_remove_handler(
    event_bus: &mut EventBus,
    r#type: GameEventType,
    r#fn: EventHandler,
    user: Option<HostDataId>,
) {
    // Look for the entry in the list
    let list = &mut event_bus.handlers[r#type as usize];
    if let Some(position) = list.iter().position(|entry| entry.is(r#fn, user)) {
        list.remove(position);
    }
}

/// Remove every handler of one event type.
/// Port of `src/game-event.c:event_remove_handler_type:93-103`.
pub fn event_remove_handler_type(event_bus: &mut EventBus, r#type: GameEventType) {
    event_bus.handlers[r#type as usize].clear();
}

/// Remove every handler of every event type.
/// Port of `src/game-event.c:event_remove_all_handlers:105-119`.
pub fn event_remove_all_handlers(event_bus: &mut EventBus) {
    for list in &mut event_bus.handlers {
        list.clear();
    }
}

/// Add the same handler for each of the first `n_types` event types of `type`, in order.
/// Port of `src/game-event.c:event_add_handler_set:121-127`.
pub fn event_add_handler_set(
    event_bus: &mut EventBus,
    r#type: &[GameEventType],
    n_types: usize,
    r#fn: EventHandler,
    user: Option<HostDataId>,
) {
    for event in &r#type[..n_types] {
        event_add_handler(event_bus, *event, r#fn, user);
    }
}

/// Remove the same handler from each of the first `n_types` event types of `type`, in order.
/// Port of `src/game-event.c:event_remove_handler_set:129-135`.
pub fn event_remove_handler_set(
    event_bus: &mut EventBus,
    r#type: &[GameEventType],
    n_types: usize,
    r#fn: EventHandler,
    user: Option<HostDataId>,
) {
    for event in &r#type[..n_types] {
        event_remove_handler(event_bus, *event, r#fn, user);
    }
}

/// Signal an event with no data.
/// Port of `src/game-event.c:event_signal:140-143`.
pub fn event_signal(event_bus: &mut EventBus, r#type: GameEventType) {
    game_event_dispatch(event_bus, r#type, None);
}

/// Signal an event with a flag.
/// Port of `src/game-event.c:event_signal_flag:145-151`.
pub fn event_signal_flag(event_bus: &mut EventBus, r#type: GameEventType, flag: bool) {
    let mut data = GameEventData::Flag(flag);
    game_event_dispatch(event_bus, r#type, Some(&mut data));
}

/// Signal an event with a point.
/// Port of `src/game-event.c:event_signal_point:154-161`.
pub fn event_signal_point(event_bus: &mut EventBus, r#type: GameEventType, x: i32, y: i32) {
    let mut data = GameEventData::Point(Loc { x, y });
    game_event_dispatch(event_bus, r#type, Some(&mut data));
}

/// Signal an event with a string (`None` is the C's NULL).
/// Port of `src/game-event.c:event_signal_string:164-170`.
pub fn event_signal_string(event_bus: &mut EventBus, r#type: GameEventType, s: Option<&str>) {
    let mut data = GameEventData::String(s.map(str::to_owned));
    game_event_dispatch(event_bus, r#type, Some(&mut data));
}

/// Signal an event with a message type and text.
/// Port of `src/game-event.c:event_signal_message:172-181`.
pub fn event_signal_message(
    event_bus: &mut EventBus,
    r#type: GameEventType,
    t: i32,
    s: Option<&str>,
) {
    let mut data = GameEventData::Message(EventMessage {
        msg: s.map(str::to_owned),
        r#type: t,
    });
    game_event_dispatch(event_bus, r#type, Some(&mut data));
}

/// Signal a change or refresh in the point buy for birth stats: `points[i]` is the number of
/// points already spent to increase the ith stat, `inc_points[i]` the number of additional
/// points it would take to increase it by one, `remaining` the number left to spend.
/// Port of `src/game-event.c:event_signal_birthpoints:192-202`.
pub fn event_signal_birthpoints(
    event_bus: &mut EventBus,
    points: &[i32],
    inc_points: &[i32],
    remaining: i32,
) {
    let mut data = GameEventData::Birthpoints(EventBirthpoints {
        points: points.to_vec(),
        inc_points: inc_points.to_vec(),
        remaining,
    });
    game_event_dispatch(event_bus, GameEventType::EVENT_BIRTHPOINTS, Some(&mut data));
}

/// Signal an explosion (a projection blast): the arrays are the C's, `num_grids` long.
/// Port of `src/game-event.c:event_signal_blast:204-223`.
pub fn event_signal_blast(
    event_bus: &mut EventBus,
    r#type: GameEventType,
    proj_type: i32,
    num_grids: i32,
    distance_to_grid: &[i32],
    drawing: bool,
    player_sees_grid: &[bool],
    blast_grid: &[Loc],
    centre: Loc,
) {
    let mut data = GameEventData::Explosion(EventExplosion {
        proj_type,
        num_grids,
        distance_to_grid: distance_to_grid.to_vec(),
        drawing,
        player_sees_grid: player_sees_grid.to_vec(),
        blast_grid: blast_grid.to_vec(),
        centre,
    });
    game_event_dispatch(event_bus, r#type, Some(&mut data));
}

/// Signal a bolt or beam.
/// Port of `src/game-event.c:event_signal_bolt:225-246`.
pub fn event_signal_bolt(
    event_bus: &mut EventBus,
    r#type: GameEventType,
    proj_type: i32,
    drawing: bool,
    seen: bool,
    beam: bool,
    oy: i32,
    ox: i32,
    y: i32,
    x: i32,
) {
    let mut data = GameEventData::Bolt(EventBolt {
        proj_type,
        drawing,
        seen,
        beam,
        oy,
        ox,
        y,
        x,
    });
    game_event_dispatch(event_bus, r#type, Some(&mut data));
}

/// Signal a missile in flight (`obj` is the C's object pointer, `None` its NULL).
/// Port of `src/game-event.c:event_signal_missile:248-261`.
pub fn event_signal_missile(
    event_bus: &mut EventBus,
    r#type: GameEventType,
    obj: Option<ObjectRef>,
    seen: bool,
    y: i32,
    x: i32,
) {
    let mut data = GameEventData::Missile(EventMissile { obj, seen, y, x });
    game_event_dispatch(event_bus, r#type, Some(&mut data));
}

/// Signal a size (a height and a width).
/// Port of `src/game-event.c:event_signal_size:263-270`.
pub fn event_signal_size(event_bus: &mut EventBus, r#type: GameEventType, h: i32, w: i32) {
    let mut data = GameEventData::Size(EventSize { h, w });
    game_event_dispatch(event_bus, r#type, Some(&mut data));
}

/// Signal the progress of a tunnel being dug.
/// Port of `src/game-event.c:event_signal_tunnel:272-284`.
pub fn event_signal_tunnel(
    event_bus: &mut EventBus,
    r#type: GameEventType,
    nstep: i32,
    npierce: i32,
    ndug: i32,
    dstart: i32,
    dend: i32,
    early: bool,
) {
    let mut data = GameEventData::Tunnel(EventTunnel {
        nstep,
        npierce,
        ndug,
        dstart,
        dend,
        early,
    });
    game_event_dispatch(event_bus, r#type, Some(&mut data));
}

/// Signal a map cell to draw: its grid, character and attribute.
/// Port of `src/game-event.c:event_signal_hack_map:286-296`.
pub fn event_signal_hack_map(
    event_bus: &mut EventBus,
    r#type: GameEventType,
    x: i32,
    y: i32,
    c: Wchar,
    a: u8,
) {
    let mut data = GameEventData::HackMap(EventHackMap { y, x, c, a });
    game_event_dispatch(event_bus, r#type, Some(&mut data));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::event::GameEventType::*;
    use std::sync::Mutex;

    /// Every event of `game-event.h:game_event_type`, in the C's order.
    const ALL_EVENTS: [GameEventType; 66] = [
        EVENT_MAP,
        EVENT_STATS,
        EVENT_HP,
        EVENT_MANA,
        EVENT_AC,
        EVENT_EXPERIENCE,
        EVENT_PLAYERLEVEL,
        EVENT_PLAYERTITLE,
        EVENT_GOLD,
        EVENT_MONSTERHEALTH,
        EVENT_DUNGEONLEVEL,
        EVENT_PLAYERSPEED,
        EVENT_RACE_CLASS,
        EVENT_STUDYSTATUS,
        EVENT_STATUS,
        EVENT_DETECTIONSTATUS,
        EVENT_FEELING,
        EVENT_LIGHT,
        EVENT_STATE,
        EVENT_PLAYERMOVED,
        EVENT_SEEFLOOR,
        EVENT_EXPLOSION,
        EVENT_BOLT,
        EVENT_MISSILE,
        EVENT_INVENTORY,
        EVENT_EQUIPMENT,
        EVENT_ITEMLIST,
        EVENT_MONSTERLIST,
        EVENT_MONSTERTARGET,
        EVENT_OBJECTTARGET,
        EVENT_MESSAGE,
        EVENT_SOUND,
        EVENT_BELL,
        EVENT_USE_STORE,
        EVENT_STORECHANGED,
        EVENT_INPUT_FLUSH,
        EVENT_MESSAGE_FLUSH,
        EVENT_CHECK_INTERRUPT,
        EVENT_REFRESH,
        EVENT_NEW_LEVEL_DISPLAY,
        EVENT_COMMAND_REPEAT,
        EVENT_ANIMATE,
        EVENT_CHEAT_DEATH,
        EVENT_INITSTATUS,
        EVENT_BIRTHPOINTS,
        EVENT_ENTER_INIT,
        EVENT_LEAVE_INIT,
        EVENT_ENTER_BIRTH,
        EVENT_LEAVE_BIRTH,
        EVENT_ENTER_GAME,
        EVENT_LEAVE_GAME,
        EVENT_ENTER_WORLD,
        EVENT_LEAVE_WORLD,
        EVENT_ENTER_STORE,
        EVENT_LEAVE_STORE,
        EVENT_ENTER_DEATH,
        EVENT_LEAVE_DEATH,
        EVENT_GEN_LEVEL_START,
        EVENT_GEN_LEVEL_END,
        EVENT_GEN_ROOM_START,
        EVENT_GEN_ROOM_CHOOSE_SIZE,
        EVENT_GEN_ROOM_CHOOSE_SUBTYPE,
        EVENT_GEN_ROOM_END,
        EVENT_GEN_TUNNEL_FINISHED,
        EVENT_HACK_MAP,
        EVENT_END,
    ];

    /// One record per handler call: which handler, the event, its `user`, a rendering of the data.
    type Call = (&'static str, GameEventType, Option<HostDataId>, String);
    static CALLS: Mutex<Vec<Call>> = Mutex::new(Vec::new());
    /// The handlers record into one shared log, so the tests that use it run one at a time.
    static SERIAL: Mutex<()> = Mutex::new(());

    fn record(
        name: &'static str,
        r#type: GameEventType,
        data: Option<&mut GameEventData>,
        user: Option<HostDataId>,
    ) {
        let shown = data.map_or("NULL".to_owned(), |data| format!("{data:?}"));
        CALLS.lock().unwrap().push((name, r#type, user, shown));
    }

    fn first(t: GameEventType, d: Option<&mut GameEventData>, u: Option<HostDataId>) {
        record("first", t, d, u);
    }

    fn second(t: GameEventType, d: Option<&mut GameEventData>, u: Option<HostDataId>) {
        record("second", t, d, u);
    }

    fn take() -> Vec<Call> {
        std::mem::take(&mut *CALLS.lock().unwrap())
    }

    fn serial() -> std::sync::MutexGuard<'static, ()> {
        let guard = SERIAL
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        take();
        guard
    }

    #[test]
    fn the_event_list_is_complete_and_in_the_c_order() {
        assert_eq!(ALL_EVENTS.len(), N_GAME_EVENTS as usize);
        for (index, event) in ALL_EVENTS.iter().enumerate() {
            assert_eq!(*event as usize, index);
        }
        assert_eq!(*ALL_EVENTS.last().unwrap(), EVENT_END);
    }

    #[test]
    fn a_signal_reaches_the_handlers_of_its_type_newest_first_with_their_users() {
        let _serial = serial();
        let mut bus = EventBus::default();
        for event in ALL_EVENTS {
            event_add_handler(&mut bus, event, first, Some(HostDataId(1)));
            event_add_handler(&mut bus, event, second, Some(HostDataId(2)));
        }
        for event in ALL_EVENTS {
            event_signal(&mut bus, event);
            // the head of the list is the handler added last
            assert_eq!(
                take(),
                vec![
                    ("second", event, Some(HostDataId(2)), "NULL".to_owned()),
                    ("first", event, Some(HostDataId(1)), "NULL".to_owned()),
                ]
            );
        }
        // an event nobody listens to does nothing
        event_remove_all_handlers(&mut bus);
        event_signal(&mut bus, EVENT_MAP);
        assert!(take().is_empty());
    }

    #[test]
    fn each_typed_signal_builds_the_data_the_c_builds() {
        let _serial = serial();
        let mut bus = EventBus::default();
        let types = [
            EVENT_MAP,
            EVENT_MESSAGE,
            EVENT_BIRTHPOINTS,
            EVENT_EXPLOSION,
            EVENT_BOLT,
            EVENT_MISSILE,
            EVENT_NEW_LEVEL_DISPLAY,
            EVENT_HP,
        ];
        event_add_handler_set(&mut bus, &types, types.len(), first, None);
        let data = |call: &Call| call.3.clone();
        event_signal_flag(&mut bus, EVENT_HP, true);
        event_signal_point(&mut bus, EVENT_MAP, 7, 9);
        event_signal_string(&mut bus, EVENT_MESSAGE, Some("hello"));
        event_signal_string(&mut bus, EVENT_MESSAGE, None);
        event_signal_message(&mut bus, EVENT_MESSAGE, 4, Some("a message"));
        event_signal_birthpoints(&mut bus, &[1, 2, 3], &[4, 5, 6], 9);
        event_signal_blast(
            &mut bus,
            EVENT_EXPLOSION,
            3,
            2,
            &[0, 1],
            true,
            &[true, false],
            &[Loc { x: 1, y: 2 }, Loc { x: 3, y: 4 }],
            Loc { x: 5, y: 6 },
        );
        event_signal_bolt(&mut bus, EVENT_BOLT, 1, true, false, true, 10, 20, 30, 40);
        event_signal_missile(
            &mut bus,
            EVENT_MISSILE,
            Some(ObjectRef::default()),
            true,
            11,
            12,
        );
        event_signal_size(&mut bus, EVENT_NEW_LEVEL_DISPLAY, 24, 80);
        event_signal_tunnel(&mut bus, EVENT_NEW_LEVEL_DISPLAY, 1, 2, 3, 4, 5, true);
        event_signal_hack_map(&mut bus, EVENT_MAP, 13, 14, 65, 7);
        let calls = take();
        let shown: Vec<String> = calls.iter().map(data).collect();
        assert_eq!(
            shown,
            vec![
                "Flag(true)".to_owned(),
                "Point(Loc { x: 7, y: 9 })".to_owned(),
                "String(Some(\"hello\"))".to_owned(),
                "String(None)".to_owned(),
                "Message(EventMessage { msg: Some(\"a message\"), type: 4 })".to_owned(),
                "Birthpoints(EventBirthpoints { points: [1, 2, 3], inc_points: [4, 5, 6], remaining: 9 })".to_owned(),
                "Explosion(EventExplosion { proj_type: 3, num_grids: 2, distance_to_grid: [0, 1], drawing: true, player_sees_grid: [true, false], blast_grid: [Loc { x: 1, y: 2 }, Loc { x: 3, y: 4 }], centre: Loc { x: 5, y: 6 } })".to_owned(),
                "Bolt(EventBolt { proj_type: 1, drawing: true, seen: false, beam: true, oy: 10, ox: 20, y: 30, x: 40 })".to_owned(),
                "Missile(EventMissile { obj: Some(ObjectRef { container: Chunk, id: ObjectId(0) }), seen: true, y: 11, x: 12 })".to_owned(),
                "Size(EventSize { h: 24, w: 80 })".to_owned(),
                "Tunnel(EventTunnel { nstep: 1, npierce: 2, ndug: 3, dstart: 4, dend: 5, early: true })".to_owned(),
                "HackMap(EventHackMap { y: 14, x: 13, c: 65, a: 7 })".to_owned(),
            ]
        );
        // the birthpoints signal is always EVENT_BIRTHPOINTS
        assert_eq!(calls[5].1, EVENT_BIRTHPOINTS);
    }

    #[test]
    fn removal_takes_the_newest_match_and_only_a_full_match() {
        let _serial = serial();
        let mut bus = EventBus::default();
        event_add_handler(&mut bus, EVENT_MAP, first, Some(HostDataId(1)));
        event_add_handler(&mut bus, EVENT_MAP, second, Some(HostDataId(1)));
        event_add_handler(&mut bus, EVENT_MAP, first, Some(HostDataId(1)));
        // a different user, or a different function, matches nothing
        event_remove_handler(&mut bus, EVENT_MAP, first, Some(HostDataId(2)));
        event_remove_handler(&mut bus, EVENT_HP, first, Some(HostDataId(1)));
        event_signal(&mut bus, EVENT_MAP);
        assert_eq!(take().len(), 3);
        // one removal removes one entry, the newest `first`
        event_remove_handler(&mut bus, EVENT_MAP, first, Some(HostDataId(1)));
        event_signal(&mut bus, EVENT_MAP);
        let names: Vec<&str> = take().iter().map(|call| call.0).collect();
        assert_eq!(names, ["second", "first"]);
        event_remove_handler_type(&mut bus, EVENT_MAP);
        event_signal(&mut bus, EVENT_MAP);
        assert!(take().is_empty());
    }

    #[test]
    fn handler_sets_add_and_remove_in_the_given_order() {
        let _serial = serial();
        let mut bus = EventBus::default();
        let set = [EVENT_MAP, EVENT_HP, EVENT_MAP];
        // n_types limits the set: the third entry is not added
        event_add_handler_set(&mut bus, &set, 2, first, None);
        event_signal(&mut bus, EVENT_MAP);
        event_signal(&mut bus, EVENT_HP);
        assert_eq!(take().len(), 2);
        event_remove_handler_set(&mut bus, &set, 2, first, None);
        event_signal(&mut bus, EVENT_MAP);
        event_signal(&mut bus, EVENT_HP);
        assert!(take().is_empty());
    }
}
