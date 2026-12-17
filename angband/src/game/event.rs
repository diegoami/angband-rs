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
#[derive(Debug, Default)]
pub struct EventBus {}

// BEGIN GENERATED SIGNATURE STUBS

/// Port of `src/game-event.c:event_add_handler:48-62`.
pub fn event_add_handler(
    event_bus: &mut crate::types::state::EventBus,
    r#type: crate::types::event::GameEventType,
    r#fn: Option<
        &dyn Fn(
            crate::types::event::GameEventType,
            Option<&mut crate::types::event::GameEventData>,
            Option<&mut dyn std::any::Any>,
        ),
    >,
    user: Option<&mut dyn std::any::Any>,
) {
    todo!()
}
/// Port of `src/game-event.c:event_remove_handler:64-91`.
pub fn event_remove_handler(
    event_bus: &mut crate::types::state::EventBus,
    r#type: crate::types::event::GameEventType,
    r#fn: Option<
        &dyn Fn(
            crate::types::event::GameEventType,
            Option<&mut crate::types::event::GameEventData>,
            Option<&mut dyn std::any::Any>,
        ),
    >,
    user: Option<&mut dyn std::any::Any>,
) {
    todo!()
}
/// Port of `src/game-event.c:event_remove_handler_type:93-103`.
pub fn event_remove_handler_type(
    event_bus: &mut crate::types::state::EventBus,
    r#type: crate::types::event::GameEventType,
) {
    todo!()
}
/// Port of `src/game-event.c:event_remove_all_handlers:105-119`.
pub fn event_remove_all_handlers(event_bus: &mut crate::types::state::EventBus) {
    todo!()
}
/// Port of `src/game-event.c:event_add_handler_set:121-127`.
pub fn event_add_handler_set(
    event_bus: &mut crate::types::state::EventBus,
    r#type: &mut [crate::types::event::GameEventType],
    n_types: usize,
    r#fn: Option<
        &dyn Fn(
            crate::types::event::GameEventType,
            Option<&mut crate::types::event::GameEventData>,
            Option<&mut dyn std::any::Any>,
        ),
    >,
    user: Option<&mut dyn std::any::Any>,
) {
    todo!()
}
/// Port of `src/game-event.c:event_remove_handler_set:129-135`.
pub fn event_remove_handler_set(
    event_bus: &mut crate::types::state::EventBus,
    r#type: &mut [crate::types::event::GameEventType],
    n_types: usize,
    r#fn: Option<
        &dyn Fn(
            crate::types::event::GameEventType,
            Option<&mut crate::types::event::GameEventData>,
            Option<&mut dyn std::any::Any>,
        ),
    >,
    user: Option<&mut dyn std::any::Any>,
) {
    todo!()
}
/// Port of `src/game-event.c:event_signal:140-143`.
pub fn event_signal(
    event_bus: &mut crate::types::state::EventBus,
    r#type: crate::types::event::GameEventType,
) {
    todo!()
}
/// Port of `src/game-event.c:event_signal_flag:145-151`.
pub fn event_signal_flag(
    event_bus: &mut crate::types::state::EventBus,
    r#type: crate::types::event::GameEventType,
    flag: bool,
) {
    todo!()
}
/// Port of `src/game-event.c:event_signal_point:154-161`.
pub fn event_signal_point(
    event_bus: &mut crate::types::state::EventBus,
    r#type: crate::types::event::GameEventType,
    x: i32,
    y: i32,
) {
    todo!()
}
/// Port of `src/game-event.c:event_signal_string:164-170`.
pub fn event_signal_string(
    event_bus: &mut crate::types::state::EventBus,
    r#type: crate::types::event::GameEventType,
    s: Option<&std::ffi::CStr>,
) {
    todo!()
}
/// Port of `src/game-event.c:event_signal_message:172-181`.
pub fn event_signal_message(
    event_bus: &mut crate::types::state::EventBus,
    r#type: crate::types::event::GameEventType,
    t: i32,
    s: Option<&std::ffi::CStr>,
) {
    todo!()
}
/// Signal a change or refresh in the point buy for birth stats.
///
/// \param points points[i] is the number of points already spent to increase
/// the ith stat, i >= 0 and i < STAT_MAX.
/// \param inc_points inc_points[i] is the number of additional points it would
/// take to incrase the ith stat by one, i >= 0 and i < STAT_MAX.
/// \param remaining is the number of poitns that remain to be spent.
/// Port of `src/game-event.c:event_signal_birthpoints:192-202`.
pub fn event_signal_birthpoints(
    event_bus: &mut crate::types::state::EventBus,
    points: &[i32],
    inc_points: &[i32],
    remaining: i32,
) {
    todo!()
}
/// Port of `src/game-event.c:event_signal_blast:204-223`.
pub fn event_signal_blast(
    event_bus: &mut crate::types::state::EventBus,
    r#type: crate::types::event::GameEventType,
    proj_type: i32,
    num_grids: i32,
    distance_to_grid: &mut [i32],
    drawing: bool,
    player_sees_grid: &mut [bool],
    blast_grid: &mut [crate::types::misc::Loc],
    centre: crate::types::misc::Loc,
) {
    todo!()
}
/// Port of `src/game-event.c:event_signal_bolt:225-246`.
pub fn event_signal_bolt(
    event_bus: &mut crate::types::state::EventBus,
    r#type: crate::types::event::GameEventType,
    proj_type: i32,
    drawing: bool,
    seen: bool,
    beam: bool,
    oy: i32,
    ox: i32,
    y: i32,
    x: i32,
) {
    todo!()
}
/// Port of `src/game-event.c:event_signal_missile:248-261`.
pub fn event_signal_missile(
    event_bus: &mut crate::types::state::EventBus,
    r#type: crate::types::event::GameEventType,
    obj: Option<&mut crate::obj::types::Object>,
    seen: bool,
    y: i32,
    x: i32,
) {
    todo!()
}
/// Port of `src/game-event.c:event_signal_size:263-270`.
pub fn event_signal_size(
    event_bus: &mut crate::types::state::EventBus,
    r#type: crate::types::event::GameEventType,
    h: i32,
    w: i32,
) {
    todo!()
}
/// Port of `src/game-event.c:event_signal_tunnel:272-284`.
pub fn event_signal_tunnel(
    event_bus: &mut crate::types::state::EventBus,
    r#type: crate::types::event::GameEventType,
    nstep: i32,
    npierce: i32,
    ndug: i32,
    dstart: i32,
    dend: i32,
    early: bool,
) {
    todo!()
}
/// Port of `src/game-event.c:event_signal_hack_map:286-296`.
pub fn event_signal_hack_map(
    event_bus: &mut crate::types::state::EventBus,
    r#type: crate::types::event::GameEventType,
    x: i32,
    y: i32,
    c: crate::types::misc::Wchar,
    a: u8,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
