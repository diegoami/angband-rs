#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::datafile::FileParserContext;
use super::parser::{
    parser_destroy, parser_error_message, parser_getstate, parser_getstr, parser_getsym,
    parser_getuint, parser_new, parser_parse, parser_priv, parser_reg, parser_setpriv, Parser,
    ParserError, ParserState,
};
use crate::base::file::{file_close, file_getl, file_open, path_build, FileMode, FileType, Host};
use crate::base::form::{format, FormatBuffer};
use crate::base::util::{my_strcpy, plog, Log, Quit};
use crate::game::event::event_signal;
use crate::types::event::EVENT_MESSAGE_FLUSH;
use crate::types::misc::{GraphicsMode, Wchar, GRAPHICS_NONE};
use crate::types::state::{EventBus, VariadicArg};
use std::ffi::CStr;

/// Graphics modes in file order, with the selected mode and highest numeric
/// ID from `src/grafmode.c:24-26,105-151`.
#[derive(Default)]
pub struct GraphicsModes {
    pub modes: Vec<GraphicsMode>,
    pub current: Option<usize>,
    pub high_id: i32,
}

struct GraphicsParse<'a> {
    modes: Vec<GraphicsMode>,
    tiles_dir: &'a CStr,
    host: &'a dyn Host,
}

/// Port of `src/grafmode.c:parse_graf_name:28-46`.
fn parse_graf_name(
    p: &mut Parser<GraphicsParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let mut mode = GraphicsMode {
        graf_id: parser_getuint(p, log, c"index")? as u8,
        ..GraphicsMode::default()
    };
    my_strcpy(
        &mut mode.menuname.0,
        parser_getstr(p, log, c"menuname")?,
        32,
    );
    my_strcpy(&mut mode.pref.0, c"none", 32);
    parser_priv(p)
        .expect("graphics parser state")
        .modes
        .push(mode);
    Ok(ParserError::None)
}

/// Port of `src/grafmode.c:parse_graf_directory:48-59`.
fn parse_graf_directory(
    p: &mut Parser<GraphicsParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let directory = parser_getsym(p, log, c"dirname")?.to_owned();
    let state = parser_priv(p).expect("graphics parser state");
    let Some(mode) = state.modes.last_mut() else {
        return Ok(ParserError::InvalidValue);
    };
    path_build(
        state.host,
        &mut mode.path.0,
        256,
        Some(state.tiles_dir),
        Some(&directory),
    );
    Ok(ParserError::None)
}

/// Port of `src/grafmode.c:parse_graf_size:61-70`.
fn parse_graf_size(
    p: &mut Parser<GraphicsParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if parser_priv(p)
        .expect("graphics parser state")
        .modes
        .is_empty()
    {
        return Ok(ParserError::InvalidValue);
    }
    let width = parser_getuint(p, log, c"wid")? as u16;
    let height = parser_getuint(p, log, c"hgt")? as u16;
    let file = parser_getstr(p, log, c"filename")?.to_owned();
    let mode = parser_priv(p)
        .expect("graphics parser state")
        .modes
        .last_mut()
        .unwrap();
    mode.cell_width = width;
    mode.cell_height = height;
    my_strcpy(&mut mode.file.0, &file, 32);
    Ok(ParserError::None)
}

/// Port of `src/grafmode.c:parse_graf_pref:72-79`.
fn parse_graf_pref(
    p: &mut Parser<GraphicsParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if parser_priv(p)
        .expect("graphics parser state")
        .modes
        .is_empty()
    {
        return Ok(ParserError::InvalidValue);
    }
    let pref = parser_getstr(p, log, c"prefname")?.to_owned();
    let mode = parser_priv(p)
        .expect("graphics parser state")
        .modes
        .last_mut()
        .unwrap();
    my_strcpy(&mut mode.pref.0, &pref, 32);
    Ok(ParserError::None)
}

/// Port of `src/grafmode.c:parse_graf_extra:81-90`.
fn parse_graf_extra(
    p: &mut Parser<GraphicsParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if parser_priv(p)
        .expect("graphics parser state")
        .modes
        .is_empty()
    {
        return Ok(ParserError::InvalidValue);
    }
    let alpha = parser_getuint(p, log, c"alpha")? as u8;
    let row = parser_getuint(p, log, c"row")? as u8;
    let max = parser_getuint(p, log, c"max")? as u8;
    let mode = parser_priv(p)
        .expect("graphics parser state")
        .modes
        .last_mut()
        .unwrap();
    mode.alphablend = alpha;
    mode.overdraw_row = row;
    mode.overdraw_max = max;
    Ok(ParserError::None)
}

/// Port of `src/grafmode.c:init_parse_grafmode:92-103`.
fn init_parse_grafmode<'a>(tiles_dir: &'a CStr, host: &'a dyn Host) -> Parser<GraphicsParse<'a>> {
    let mut parser = parser_new();
    parser_setpriv(
        &mut parser,
        Some(GraphicsParse {
            modes: Vec::new(),
            tiles_dir,
            host,
        }),
    );
    parser_reg(
        &mut parser,
        c"name uint index str menuname",
        parse_graf_name,
    );
    parser_reg(&mut parser, c"directory sym dirname", parse_graf_directory);
    parser_reg(
        &mut parser,
        c"size uint wid uint hgt str filename",
        parse_graf_size,
    );
    parser_reg(&mut parser, c"pref str prefname", parse_graf_pref);
    parser_reg(
        &mut parser,
        c"extra uint alpha uint row uint max",
        parse_graf_extra,
    );
    parser
}

/// Port of `src/grafmode.c:finish_parse_grafmode:105-165`.
fn finish_parse_grafmode(parser: Option<Parser<GraphicsParse<'_>>>, graphics: &mut GraphicsModes) {
    let mut modes = parser.map_or_else(Vec::new, |mut parser| {
        let modes = std::mem::take(
            &mut parser_priv(&mut parser)
                .expect("graphics parser state")
                .modes,
        );
        parser_destroy(parser);
        modes
    });
    let high_id = modes
        .iter()
        .map(|mode| i32::from(mode.graf_id))
        .max()
        .unwrap_or(0);
    let current = Some(modes.len());
    let mut no_graphics = GraphicsMode {
        graf_id: GRAPHICS_NONE as u8,
        ..GraphicsMode::default()
    };
    my_strcpy(&mut no_graphics.pref.0, c"none", 8);
    my_strcpy(&mut no_graphics.menuname.0, c"None", 32);
    modes.push(no_graphics);
    *graphics = GraphicsModes {
        modes,
        current,
        high_id,
    };
}

/// Port of `src/grafmode.c:print_error:167-173`.
fn print_error(
    path: &CStr,
    parser: &Parser<GraphicsParse<'_>>,
    log: &mut dyn Log,
    event_bus: &mut EventBus,
) {
    let mut state = ParserState::default();
    parser_getstate(parser, &mut state);
    let args = [
        VariadicArg::Text(path.to_owned()),
        VariadicArg::Signed(i64::from(state.line as i32)),
        VariadicArg::Signed(i64::from(state.column as i32)),
        VariadicArg::Text(state.message),
        VariadicArg::Text(parser_error_message(state.error as i32).unwrap().to_owned()),
    ];
    let mut buffer = FormatBuffer::default();
    plog(
        log,
        format(
            &mut buffer,
            Some(c"Parse error in %s line %d column %d: %s: %s"),
            &args,
        ),
    );
    event_signal(event_bus, EVENT_MESSAGE_FLUSH);
}

/// Port of `src/grafmode.c:init_graphics_modes:175-214`.
pub fn init_graphics_modes(
    tiles_dir: &CStr,
    context: &mut FileParserContext<'_>,
    event_bus: &mut EventBus,
    modes: &mut GraphicsModes,
) -> Result<bool, Quit> {
    let mut path = [0; 1024];
    path_build(
        context.host,
        &mut path,
        1024,
        Some(tiles_dir),
        Some(c"list.txt"),
    );
    let path = CStr::from_bytes_until_nul(&path).unwrap();
    let Some(mut file) = file_open(context.host, path, FileMode::Read, FileType::Text) else {
        let mut buffer = FormatBuffer::default();
        let args = [VariadicArg::Text(path.to_owned())];
        plog(
            context.log,
            format(&mut buffer, Some(c"Cannot open '%s'."), &args),
        );
        finish_parse_grafmode(None, modes);
        return Ok(true);
    };

    let mut parser = init_parse_grafmode(tiles_dir, context.host);
    let mut line = [0; 1024];
    let mut result = true;
    let mut errors = 0;
    while file_getl(&mut file, &mut line, 1024) {
        let line = CStr::from_bytes_until_nul(&line).unwrap();
        if parser_parse(&mut parser, line, context.text, context.log)? != ParserError::None {
            result = false;
            print_error(path, &parser, context.log, event_bus);
            if context.error_limit != 0 {
                errors += 1;
                if errors >= context.error_limit {
                    break;
                }
            }
        }
    }
    finish_parse_grafmode(Some(parser), modes);
    file_close(file);
    Ok(result)
}

/// Port of `src/grafmode.c:close_graphics_modes:216-221`.
pub fn close_graphics_modes(modes: &mut GraphicsModes) {
    modes.modes = Vec::new();
    modes.current = None;
}

/// Port of `src/grafmode.c:get_graphics_mode:223-232`.
pub fn get_graphics_mode(modes: &mut GraphicsModes, id: u8) -> Option<&mut GraphicsMode> {
    modes.modes.iter_mut().find(|mode| mode.graf_id == id)
}
/// Test for whether an attribute/character pair corresponds to a double-height
/// tile.
/// \param a Is the attribute.
/// \param c Is the character.
/// Intended for use as struct term's dblh_hook field.
/// Port of `src/grafmode.c:is_dh_tile:241-258`.
pub fn is_dh_tile(modes: &GraphicsModes, a: i32, _c: Wchar) -> i32 {
    let Some(mode) = modes.current.and_then(|index| modes.modes.get(index)) else {
        return 0;
    };
    if a & 0x80 == 0 || mode.overdraw_row == 0 {
        return 0;
    }
    let row = a & 0x7f;
    i32::from((i32::from(mode.overdraw_row)..=i32::from(mode.overdraw_max)).contains(&row))
}
