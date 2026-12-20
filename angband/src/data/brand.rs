#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::datafile::{lookup_flag, parse_file_quit_not_found, FileParserContext};
use super::parser::{
    parser_destroy, parser_getstr, parser_getsym, parser_getuint, parser_new, parser_priv,
    parser_reg, parser_setpriv, Parser, ParserError,
};
use crate::base::bitflag::FLAG_END;
use crate::base::util::{plog, Log, Quit};
use crate::list::mon_race_flags::RF_COUNT;
use crate::obj::types::{Brand, BrandId};
use crate::types::misc::{AngbandConstants, Errr};
use std::ffi::CStr;

// Monster race flag names from src/obj-init.c:48-54.
pub(super) const RACE_FLAGS: [Option<&CStr>; RF_COUNT + 1] = {
    let mut names = [None; RF_COUNT + 1];
    let mut index = 0;
    macro_rules! add_flag {
        ($name:ident, $kind:ident, $desc:literal) => {
            names[index] =
                match CStr::from_bytes_with_nul(concat!(stringify!($name), "\0").as_bytes()) {
                    Ok(name) => Some(name),
                    Err(_) => panic!("a flag name contains a NUL"),
                };
            index += 1;
        };
    }
    crate::list_mon_race_flags_entries!(add_flag);
    assert!(index == RF_COUNT);
    names
};

fn current_brand(p: &mut Parser<Vec<Brand>>) -> Option<&mut Brand> {
    parser_priv(p)?.last_mut()
}

/// Port of `src/obj-init.c:parse_brand_code:873-882`.
pub fn parse_brand_code(
    p: &mut Parser<Vec<Brand>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let code = parser_getstr(p, log, c"code")?.to_owned();
    if parser_priv(p).is_none() {
        parser_setpriv(p, Some(Vec::new()));
    }
    let brands = parser_priv(p).expect("brand parser state");
    let next = brands.len().checked_sub(1).map(BrandId);
    brands.push(Brand {
        code: Some(code),
        next,
        ..Brand::default()
    });
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_brand_name:884-894`.
pub fn parse_brand_name(
    p: &mut Parser<Vec<Brand>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let name = parser_getstr(p, log, c"name")?.to_owned();
    let Some(brand) = current_brand(p) else {
        return Ok(ParserError::MissingRecordHeader);
    };
    brand.name = Some(name);
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_brand_verb:896-906`.
pub fn parse_brand_verb(
    p: &mut Parser<Vec<Brand>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let verb = parser_getstr(p, log, c"verb")?.to_owned();
    let Some(brand) = current_brand(p) else {
        return Ok(ParserError::MissingRecordHeader);
    };
    brand.verb = Some(verb);
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_brand_multiplier:908-916`.
pub fn parse_brand_multiplier(
    p: &mut Parser<Vec<Brand>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current_brand(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let multiplier = parser_getuint(p, log, c"multiplier")? as i32;
    current_brand(p).expect("brand parser header").multiplier = multiplier;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_brand_o_multiplier:918-926`.
pub fn parse_brand_o_multiplier(
    p: &mut Parser<Vec<Brand>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current_brand(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let multiplier = parser_getuint(p, log, c"multiplier")? as i32;
    current_brand(p).expect("brand parser header").o_multiplier = multiplier;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_brand_power:928-936`.
pub fn parse_brand_power(
    p: &mut Parser<Vec<Brand>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current_brand(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let power = parser_getuint(p, log, c"power")? as i32;
    current_brand(p).expect("brand parser header").power = power;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_brand_resist_flag:938-951`.
pub fn parse_brand_resist_flag(
    p: &mut Parser<Vec<Brand>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current_brand(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let flag = lookup_flag(&RACE_FLAGS, parser_getsym(p, log, c"flag")?);
    if flag == FLAG_END {
        return Ok(ParserError::InvalidFlag);
    }
    current_brand(p).expect("brand parser header").resist_flag = flag;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_brand_vuln_flag:953-966`.
pub fn parse_brand_vuln_flag(
    p: &mut Parser<Vec<Brand>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current_brand(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let flag = lookup_flag(&RACE_FLAGS, parser_getsym(p, log, c"flag")?);
    if flag == FLAG_END {
        return Ok(ParserError::InvalidFlag);
    }
    current_brand(p).expect("brand parser header").vuln_flag = flag;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:init_parse_brand:968-980`.
pub fn init_parse_brand() -> Option<Parser<Vec<Brand>>> {
    let mut p = parser_new();
    parser_reg(&mut p, c"code str code", parse_brand_code);
    parser_reg(&mut p, c"name str name", parse_brand_name);
    parser_reg(&mut p, c"verb str verb", parse_brand_verb);
    parser_reg(
        &mut p,
        c"multiplier uint multiplier",
        parse_brand_multiplier,
    );
    parser_reg(
        &mut p,
        c"o-multiplier uint multiplier",
        parse_brand_o_multiplier,
    );
    parser_reg(&mut p, c"power uint power", parse_brand_power);
    parser_reg(&mut p, c"resist-flag sym flag", parse_brand_resist_flag);
    parser_reg(&mut p, c"vuln-flag sym flag", parse_brand_vuln_flag);
    Some(p)
}

/// Port of `src/obj-init.c:run_parse_brand:982-984`.
pub fn run_parse_brand(
    p: &mut Parser<Vec<Brand>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    parse_file_quit_not_found(p, context, c"brand")
}

/// Port of `src/obj-init.c:finish_parse_brand:986-1019`.
pub fn finish_parse_brand(
    p: Parser<Vec<Brand>>,
    constants: &mut AngbandConstants,
    log: &mut dyn Log,
) -> Result<Vec<Brand>, Errr> {
    let mut p = p;
    let brands = parser_priv(&mut p).map(std::mem::take).unwrap_or_default();
    let max_brands = 254;
    constants.brand_max = brands.len().min(max_brands) as u8;
    if brands.len() > max_brands {
        plog(log, c"Cannot handle more than 254 brands in brand.txt.");
        constants.brand_max += 1;
        parser_destroy(p);
        return Err(ParserError::TooManyEntries as Errr);
    }
    let mut table = Vec::with_capacity(brands.len() + 1);
    table.push(Brand::default());
    table.extend(brands.into_iter().rev().map(|mut brand| {
        brand.next = None;
        brand
    }));
    constants.brand_max += 1;
    parser_destroy(p);
    Ok(table)
}

/// Port of `src/obj-init.c:cleanup_brand:1021-1030`.
pub fn cleanup_brand(table: &mut Vec<Brand>) {
    *table = Vec::new();
}
