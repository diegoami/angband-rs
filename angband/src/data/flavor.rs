#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::datafile::{
    parse_file_quit_not_found, run_parser_with_contextual_finish, FileParseError, FileParserContext,
};
use super::parser::{
    parser_destroy, parser_getchar, parser_getstr, parser_getsym, parser_getuint, parser_hasval,
    parser_new, parser_priv, parser_reg, parser_setpriv, Parser, ParserError,
};
use crate::base::color::{color_char_to_attr, color_text_to_attr, Colors};
use crate::base::util::{string_append, Log, Quit};
use crate::obj::tval::tval_find_idx;
use crate::obj::types::{Flavor, FlavorId, ObjectKind};
use crate::obj::util::lookup_sval;
use crate::types::misc::{Errr, Wchar};

// src/obj-tval.h:SV_UNKNOWN:27.
const SV_UNKNOWN: u8 = 0;

/// Loaded flavor records and the head of the parser's list.
#[derive(Default)]
pub struct FlavorTable {
    pub records: Vec<Flavor>,
    pub head: Option<FlavorId>,
}

/// Flavor records under construction and the preceding kind directive.
pub struct FlavorParse<'a> {
    pub table: FlavorTable,
    pub tval: u32,
    pub glyph: Wchar,
    pub object_kinds: &'a [ObjectKind],
    pub colors: &'a Colors,
}

fn state<'p, 'a>(p: &'p mut Parser<FlavorParse<'a>>) -> &'p mut FlavorParse<'a> {
    parser_priv(p).expect("flavor parser state")
}

/// Port of `src/init.c:parse_flavor_flavor:4268-4302`.
pub fn parse_flavor_flavor(
    p: &mut Parser<FlavorParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let parse = state(p);
    let tval = parse.tval as u8;
    let glyph = parse.glyph;
    let kinds = parse.object_kinds;
    let colors = parse.colors;
    let fidx = parser_getuint(p, log, c"index")?;
    let sval = if parser_hasval(p, c"sval") {
        lookup_sval(
            kinds,
            i32::from(tval),
            Some(parser_getsym(p, log, c"sval")?),
        ) as u8
    } else {
        SV_UNKNOWN
    };
    let color = parser_getsym(p, log, c"attr")?;
    let attr = if color.to_bytes().len() == 1 {
        color_char_to_attr(colors, color.to_bytes()[0] as i8)
    } else {
        color_text_to_attr(colors, color)
    };
    if attr < 0 {
        return Ok(ParserError::InvalidColor);
    }
    let desc = if parser_hasval(p, c"desc") {
        string_append(None, Some(parser_getstr(p, log, c"desc")?))
    } else {
        None
    };
    let table = &mut state(p).table;
    let id = FlavorId(table.records.len() as u32);
    table.records.push(Flavor {
        text: desc,
        next: table.head,
        fidx,
        tval,
        sval,
        d_attr: attr as u8,
        d_char: glyph,
    });
    table.head = Some(id);
    Ok(ParserError::None)
}

/// Port of `src/init.c:parse_flavor_kind:4304-4313`.
pub fn parse_flavor_kind(
    p: &mut Parser<FlavorParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let tval = tval_find_idx(Some(parser_getsym(p, log, c"tval")?));
    if tval <= 0 {
        return Ok(ParserError::UnrecognisedTval);
    }
    let glyph = parser_getchar(p, log, c"glyph")?;
    let parse = state(p);
    parse.tval = tval as u32;
    parse.glyph = glyph;
    Ok(ParserError::None)
}

/// Port of `src/init.c:init_parse_flavor:4315-4324`.
pub fn init_parse_flavor<'a>(
    object_kinds: &'a [ObjectKind],
    colors: &'a Colors,
) -> Option<Parser<FlavorParse<'a>>> {
    let mut p = parser_new();
    parser_setpriv(
        &mut p,
        Some(FlavorParse {
            table: FlavorTable::default(),
            tval: 0,
            glyph: 0,
            object_kinds,
            colors,
        }),
    );
    parser_reg(&mut p, c"kind sym tval char glyph", parse_flavor_kind);
    parser_reg(
        &mut p,
        c"flavor uint index sym attr ?str desc",
        parse_flavor_flavor,
    );
    parser_reg(
        &mut p,
        c"fixed uint index sym sval sym attr ?str desc",
        parse_flavor_flavor,
    );
    Some(p)
}

/// Port of `src/init.c:run_parse_flavor:4326-4328`.
pub fn run_parse_flavor(
    p: &mut Parser<FlavorParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    parse_file_quit_not_found(p, context, c"flavor")
}

/// Port of `src/init.c:finish_parse_flavor:4330-4334`.
pub fn finish_parse_flavor(p: Parser<FlavorParse<'_>>) -> Result<FlavorTable, Errr> {
    let mut p = p;
    let data = std::mem::take(&mut state(&mut p).table);
    parser_destroy(p);
    Ok(data)
}

/// Port of `src/init.c:cleanup_flavor:4336-4349`.
pub fn cleanup_flavor(data: &mut FlavorTable) {
    *data = FlavorTable::default();
}

/// Read flavor descriptors, including their fixed subtype mappings.
pub fn load_flavors(
    object_kinds: &[ObjectKind],
    colors: &Colors,
    context: &mut FileParserContext<'_>,
) -> Result<FlavorTable, FileParseError> {
    run_parser_with_contextual_finish(
        c"flavours",
        || init_parse_flavor(object_kinds, colors),
        run_parse_flavor,
        context,
        |p, _| finish_parse_flavor(p),
    )
}
