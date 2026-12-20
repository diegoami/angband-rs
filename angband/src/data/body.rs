#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::datafile::{lookup_flag, parse_file_quit_not_found, FileParserContext};
use super::parser::{
    parser_destroy, parser_getstr, parser_getsym, parser_new, parser_priv, parser_reg,
    parser_setpriv, Parser, ParserError,
};
use crate::base::util::{Log, Quit};
use crate::list::equip_slots::EQUIP_COUNT;
use crate::player::types::{EquipSlot, EquipSlotId, PlayerBody, PlayerBodyId};
use crate::types::misc::AngbandConstants;
use crate::types::misc::Errr;
use std::ffi::CStr;

/// The body chain and its equipment slots from `src/player.h:147-167`.
#[derive(Default)]
pub struct BodyTable {
    pub head: Option<PlayerBodyId>,
    pub bodies: Vec<PlayerBody>,
    pub slots: Vec<EquipSlot>,
}

// src/init.c:103-108.
const SLOT_NAMES: [Option<&CStr>; EQUIP_COUNT + 1] = {
    let mut names = [None; EQUIP_COUNT + 1];
    let mut index = 0;
    macro_rules! add_slot_name {
        ($name:ident, $mention:literal, $plural:literal, $first:literal, $second:literal, $third:literal) => {
            names[index] =
                match CStr::from_bytes_with_nul(concat!(stringify!($name), "\0").as_bytes()) {
                    Ok(name) => Some(name),
                    Err(_) => panic!("a slot name contains a NUL"),
                };
            index += 1;
        };
    }
    crate::list_equip_slots_entries!(add_slot_name);
    assert!(index == EQUIP_COUNT);
    names
};

fn state(p: &mut Parser<BodyTable>) -> &mut BodyTable {
    parser_priv(p).expect("player body parser state")
}

/// ------------------------------------------------------------------------
/// Initialize player bodies
/// ------------------------------------------------------------------------
/// Port of `src/init.c:parse_body_body:2346-2354`.
pub fn parse_body_body(p: &mut Parser<BodyTable>, log: &mut dyn Log) -> Result<ParserError, Quit> {
    let name = parser_getstr(p, log, c"name")?.to_owned();
    let table = state(p);
    let id = PlayerBodyId(table.bodies.len());
    table.bodies.push(PlayerBody {
        name: Some(name),
        next: table.head,
        ..PlayerBody::default()
    });
    table.head = Some(id);
    Ok(ParserError::None)
}
/// Port of `src/init.c:parse_body_slot:2356-2383`.
pub fn parse_body_slot(p: &mut Parser<BodyTable>, log: &mut dyn Log) -> Result<ParserError, Quit> {
    let table = state(p);
    let Some(body_id) = table.head else {
        return Ok(ParserError::MissingRecordHeader);
    };
    let id = EquipSlotId(table.slots.len());
    if let Some(mut tail) = table.bodies[body_id.0].slots {
        while let Some(next) = table.slots[tail.0].next {
            tail = next;
        }
        table.slots[tail.0].next = Some(id);
    } else {
        table.bodies[body_id.0].slots = Some(id);
    }
    table.slots.push(EquipSlot::default());

    let kind = lookup_flag(&SLOT_NAMES, parser_getsym(p, log, c"slot")?);
    if kind == 0 {
        return Ok(ParserError::InvalidFlag);
    }
    let name = parser_getsym(p, log, c"name")?.to_owned();
    let table = state(p);
    table.slots[id.0].r#type = kind as u16;
    table.slots[id.0].name = Some(name);
    let body = &mut table.bodies[body_id.0];
    body.count = body.count.wrapping_add(1);
    Ok(ParserError::None)
}
/// Port of `src/init.c:init_parse_body:2385-2391`.
pub fn init_parse_body() -> Option<Parser<BodyTable>> {
    let mut p = parser_new();
    parser_setpriv(&mut p, Some(BodyTable::default()));
    parser_reg(&mut p, c"body str name", parse_body_body);
    parser_reg(&mut p, c"slot sym slot sym name", parse_body_slot);
    Some(p)
}
/// Port of `src/init.c:run_parse_body:2393-2395`.
pub fn run_parse_body(
    p: &mut Parser<BodyTable>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    parse_file_quit_not_found(p, context, c"body")
}
/// Port of `src/init.c:finish_parse_body:2397-2442`.
pub fn finish_parse_body(
    p: Parser<BodyTable>,
    constants: &mut AngbandConstants,
) -> Result<BodyTable, Errr> {
    let mut p = p;
    let mut table = std::mem::take(state(&mut p));
    constants.equip_slots_max = table
        .bodies
        .iter()
        .map(|body| body.count)
        .max()
        .unwrap_or(0);
    let max = usize::from(constants.equip_slots_max);
    let mut slots = Vec::new();
    for body in table.bodies.iter_mut().rev() {
        let mut next = body.slots;
        body.slots = (max != 0).then_some(EquipSlotId(slots.len()));
        for _ in 0..max {
            let mut slot = next.map_or_else(EquipSlot::default, |id| {
                std::mem::take(&mut table.slots[id.0])
            });
            next = slot.next;
            slot.next = next.map(|_| EquipSlotId(slots.len() + 1));
            slots.push(slot);
        }
    }
    table.slots = slots;
    parser_destroy(p);
    Ok(table)
}
/// Port of `src/init.c:cleanup_body:2444-2459`.
pub fn cleanup_body(data: &mut BodyTable) {
    *data = BodyTable::default();
}
