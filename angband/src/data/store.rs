#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::datafile::{
    lookup_flag, parse_file_quit_not_found, run_parser_with_contextual_finish, FileParseError,
    FileParserContext,
};
use super::parser::{
    parser_destroy, parser_getstr, parser_getsym, parser_getuint, parser_hasval, parser_new,
    parser_priv, parser_reg, parser_setpriv, Parser, ParserError,
};
use crate::base::bitflag::{flag_has, FLAG_END};
use crate::base::util::{Log, Quit};
use crate::cave::lookup_feat_code;
use crate::list::object_flags::OF_COUNT;
use crate::list::terrain_flags::TF_SHOP;
use crate::obj::tval::tval_find_idx;
use crate::obj::types::{ObjectBase, ObjectKind};
use crate::obj::util::{lookup_kind, lookup_sval};
use crate::player::spell::object_kind_to_book;
use crate::player::types::PlayerClass;
use crate::types::cave::{Feature, TF_SIZE};
use crate::types::misc::Errr;
use crate::types::misc::{AngbandConstants, ObjectKindId};
use crate::types::state::{EventBus, Messages};
use crate::types::store::{ObjectBuy, Owner, Store};
use std::ffi::CStr;

/// The earlier data tables the store parser uses for shop identities and stock.
pub struct StoreLookups<'a> {
    pub features: &'a [Feature],
    pub bases: &'a [ObjectBase],
    pub kinds: &'a [ObjectKind],
    pub classes: &'a [PlayerClass],
    pub messages: &'a mut Messages,
    pub event_bus: &'a mut EventBus,
}

/// Store records under construction and the selected shop.
pub struct StoreParse<'a> {
    pub records: Vec<Store>,
    pub shop: Option<usize>,
    pub stock_size: u16,
    pub lookups: StoreLookups<'a>,
}

// src/player-timed.c:obj_flags:61-67.
const OBJECT_FLAGS: [Option<&CStr>; OF_COUNT + 2] = {
    let mut names = [None; OF_COUNT + 2];
    let mut index = 1;
    names[0] = Some(c"NONE");
    macro_rules! flag {
        ($name:ident, $label:literal) => {
            names[index] =
                match CStr::from_bytes_with_nul(concat!(stringify!($name), "\0").as_bytes()) {
                    Ok(name) => Some(name),
                    Err(_) => panic!("flag name contains a null byte"),
                };
            index += 1;
        };
    }
    crate::list_object_flags_entries!(flag);
    assert!(index == OF_COUNT + 1);
    names
};

fn state<'p, 'a>(p: &'p mut Parser<StoreParse<'a>>) -> &'p mut StoreParse<'a> {
    parser_priv(p).expect("store parser state")
}

fn current_store<'p>(p: &'p mut Parser<StoreParse<'_>>) -> Option<&'p mut Store> {
    let state = state(p);
    state.records.get_mut(state.shop?)
}

fn find_stock_kind(lookups: &mut StoreLookups<'_>, tval: i32, sval: i32) -> Option<ObjectKindId> {
    lookup_kind(
        lookups.kinds,
        lookups.messages,
        lookups.event_bus,
        tval,
        sval,
    )
    .map(|kind| ObjectKindId(kind.kidx))
}

// src/store.c:171-180 and 198-227.
fn push_stock(
    table: &mut Vec<ObjectKindId>,
    count: &mut usize,
    size: &mut usize,
    initial_size: usize,
    kind: ObjectKindId,
) {
    if *count == 0 {
        *size = initial_size;
        table.reserve(initial_size);
    } else if *count >= *size {
        *size += 8;
        table.reserve(8);
    }
    table.push(kind);
    *count += 1;
}

/// store.txt *
/// Port of `src/store.c:parse_store:132-147`.
pub fn parse_store(p: &mut Parser<StoreParse<'_>>, log: &mut dyn Log) -> Result<ParserError, Quit> {
    let feat = lookup_feat_code(Some(parser_getstr(p, log, c"feat")?));
    let state = state(p);
    if feat < 0 {
        return Ok(ParserError::InvalidValue);
    }
    let feature = &state.lookups.features[feat as usize];
    if !flag_has(&feature.flags, TF_SIZE, TF_SHOP) {
        return Ok(ParserError::InvalidValue);
    }
    let shop = usize::from(feature.shopnum)
        .checked_sub(1)
        .expect("shop number starts at one");
    let store = &mut state.records[shop];
    store.feat = feat;
    store.stock_size = state.stock_size as i16;
    state.shop = Some(shop);
    Ok(ParserError::None)
}
/// Port of `src/store.c:parse_slots:149-154`.
pub fn parse_slots(p: &mut Parser<StoreParse<'_>>, log: &mut dyn Log) -> Result<ParserError, Quit> {
    let min = parser_getuint(p, log, c"min")? as i32;
    let max = parser_getuint(p, log, c"max")? as i32;
    let store = current_store(p).expect("store header");
    store.normal_stock_min = min;
    store.normal_stock_max = max;
    Ok(ParserError::None)
}
/// Port of `src/store.c:parse_turnover:156-160`.
pub fn parse_turnover(
    p: &mut Parser<StoreParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let turnover = parser_getuint(p, log, c"turnover")? as i32;
    current_store(p).expect("store header").turnover = turnover;
    Ok(ParserError::None)
}
/// Port of `src/store.c:parse_normal:162-183`.
pub fn parse_normal(
    p: &mut Parser<StoreParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let tval = tval_find_idx(Some(parser_getsym(p, log, c"tval")?));
    let sval_name = parser_getsym(p, log, c"sval")?.to_owned();
    let state = state(p);
    let sval = lookup_sval(state.lookups.kinds, tval, Some(&sval_name));
    let Some(kind) = find_stock_kind(&mut state.lookups, tval, sval) else {
        return Ok(ParserError::UnrecognisedSval);
    };
    let store = &mut state.records[state.shop.expect("store header")];
    push_stock(
        &mut store.normal_table,
        &mut store.normal_num,
        &mut store.normal_size,
        16,
        kind,
    );
    Ok(ParserError::None)
}
/// Port of `src/store.c:parse_always:185-234`.
pub fn parse_always(
    p: &mut Parser<StoreParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let tval = tval_find_idx(Some(parser_getsym(p, log, c"tval")?));
    let sval = if parser_hasval(p, c"sval") {
        Some(parser_getsym(p, log, c"sval")?.to_owned())
    } else {
        None
    };
    let state = state(p);
    let store = &mut state.records[state.shop.expect("store header")];
    let lookups = &mut state.lookups;
    if let Some(sval) = sval {
        let sval = lookup_sval(lookups.kinds, tval, Some(&sval));
        let Some(kind) = find_stock_kind(lookups, tval, sval) else {
            return Ok(ParserError::UnrecognisedSval);
        };
        push_stock(
            &mut store.always_table,
            &mut store.always_num,
            &mut store.always_size,
            8,
            kind,
        );
    } else {
        let base = &lookups.bases[tval as usize];
        for sval in 1..=base.num_svals {
            let kind = lookup_kind(
                lookups.kinds,
                lookups.messages,
                lookups.event_bus,
                tval,
                sval,
            )
            .expect("book object kind");
            let book = object_kind_to_book(lookups.classes, Some(kind)).expect("class book record");
            if !book.dungeon {
                push_stock(
                    &mut store.always_table,
                    &mut store.always_num,
                    &mut store.always_size,
                    8,
                    ObjectKindId(kind.kidx),
                );
            }
        }
    }
    Ok(ParserError::None)
}
/// Port of `src/store.c:parse_owner:236-252`.
pub fn parse_owner(p: &mut Parser<StoreParse<'_>>, log: &mut dyn Log) -> Result<ParserError, Quit> {
    let max_cost = parser_getuint(p, log, c"purse")? as i32;
    let name = parser_getstr(p, log, c"name")?.to_owned();
    let Some(store) = current_store(p) else {
        return Ok(ParserError::MissingRecordHeader);
    };
    let oidx = store
        .owners
        .as_ref()
        .map_or(0, |owner| owner.oidx.wrapping_add(1));
    store.owners = Some(Box::new(Owner {
        oidx,
        next: store.owners.take(),
        name: Some(name),
        max_cost,
    }));
    Ok(ParserError::None)
}
/// Port of `src/store.c:parse_buy:254-266`.
pub fn parse_buy(p: &mut Parser<StoreParse<'_>>, log: &mut dyn Log) -> Result<ParserError, Quit> {
    if current_store(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let tval = tval_find_idx(Some(parser_getstr(p, log, c"base")?)) as usize;
    let store = current_store(p).unwrap();
    store.buy = Some(Box::new(ObjectBuy {
        tval,
        flag: 0,
        next: store.buy.take(),
    }));
    Ok(ParserError::None)
}
/// Port of `src/store.c:parse_buy_flag:268-289`.
pub fn parse_buy_flag(
    p: &mut Parser<StoreParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current_store(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let flag = lookup_flag(&OBJECT_FLAGS, parser_getsym(p, log, c"flag")?);
    if flag == FLAG_END {
        return Ok(ParserError::InvalidFlag);
    }
    let tval = tval_find_idx(Some(parser_getstr(p, log, c"base")?)) as usize;
    let store = current_store(p).unwrap();
    store.buy = Some(Box::new(ObjectBuy {
        tval,
        flag: flag as usize,
        next: store.buy.take(),
    }));
    Ok(ParserError::None)
}
/// Port of `src/store.c:init_parse_stores:291-308`.
pub fn init_parse_stores<'a>(
    constants: &AngbandConstants,
    lookups: StoreLookups<'a>,
) -> Option<Parser<StoreParse<'a>>> {
    let mut p = parser_new();
    parser_reg(&mut p, c"store str feat", parse_store);
    parser_reg(&mut p, c"owner uint purse str name", parse_owner);
    parser_reg(&mut p, c"slots uint min uint max", parse_slots);
    parser_reg(&mut p, c"turnover uint turnover", parse_turnover);
    parser_reg(&mut p, c"normal sym tval sym sval", parse_normal);
    parser_reg(&mut p, c"always sym tval ?sym sval", parse_always);
    parser_reg(&mut p, c"buy str base", parse_buy);
    parser_reg(&mut p, c"buy-flag sym flag str base", parse_buy_flag);
    parser_setpriv(
        &mut p,
        Some(StoreParse {
            records: std::iter::repeat_with(Store::default)
                .take(usize::from(constants.store_max))
                .collect(),
            shop: None,
            stock_size: constants.store_inven_max,
            lookups,
        }),
    );
    Some(p)
}
/// Port of `src/store.c:run_parse_stores:310-312`.
pub fn run_parse_stores(
    p: &mut Parser<StoreParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    parse_file_quit_not_found(p, context, c"store")
}
/// Port of `src/store.c:finish_parse_stores:314-317`.
pub fn finish_parse_stores(p: Parser<StoreParse<'_>>) -> Result<Vec<Store>, Errr> {
    let mut p = p;
    let records = std::mem::take(&mut state(&mut p).records);
    parser_destroy(p);
    Ok(records)
}

/// Read store records using the loaded feature and stock lookup tables.
pub fn load_stores(
    constants: &AngbandConstants,
    lookups: StoreLookups<'_>,
    context: &mut FileParserContext<'_>,
) -> Result<Vec<Store>, FileParseError> {
    run_parser_with_contextual_finish(
        c"store",
        || init_parse_stores(constants, lookups),
        run_parse_stores,
        context,
        |p, _| finish_parse_stores(p),
    )
}

// BEGIN GENERATED SIGNATURE STUBS

/// Port of `src/store.h:store_parser_new:109-109`.
pub fn store_parser_new<'a>() -> Option<&'a mut crate::data::parser::Parser> {
    todo!()
}
/// Port of `src/store.h:store_owner_parser_new:110-110`.
pub fn store_owner_parser_new(
    stores: Option<&mut crate::types::store::Store>,
) -> Option<&mut crate::data::parser::Parser> {
    todo!()
}
// END GENERATED SIGNATURE STUBS
