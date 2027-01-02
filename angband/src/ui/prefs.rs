#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::color::{Colors, MAX_COLORS};
use crate::base::file::Host;
use crate::base::file::{
    file_close, file_exists, file_getl, file_open, path_build, FileMode, FileType,
};
use crate::cave::trap::lookup_trap;
use crate::cave::{lookup_feat, lookup_feat_code};
use crate::data::grafmode::get_graphics_mode;
use crate::data::parser::{
    parser_destroy, parser_error_message, parser_getint, parser_getstate, parser_getstr,
    parser_getsym, parser_getuint, parser_hasval, parser_new, parser_parse, parser_priv,
    parser_reg, parser_setpriv, Parser, ParserState,
};
use crate::game::event::event_signal;
use crate::game::event::EventHandler;
use crate::game::message::msg;
use crate::list::terrain::FEAT_COUNT;
use crate::mon::util::{lookup_monster, lookup_monster_base};
use crate::obj::ignore::set_kind_autoinscription;
use crate::obj::tval::tval_find_idx;
use crate::obj::util::{lookup_kind, lookup_sval};
use crate::rules::project::proj_name_to_idx;
use crate::types::cave::{LIGHTING_DARK, LIGHTING_LIT, LIGHTING_LOS, LIGHTING_TORCH};
use crate::types::event::GameEventType::EVENT_MESSAGE_FLUSH;
use crate::types::misc::HostDataId;
use crate::types::state::Terminals;
use crate::types::state::VariadicArg;
use crate::ui::display::subwindows_set_flags;
use crate::ui::display::SubwindowRenderer;
use crate::ui::entry::renderers::{ui_entry_renderer_customize, ui_entry_renderer_lookup};
use crate::ui::event::keypress_from_text;
use crate::ui::keymap::{keymap_add, Keymaps, KEYMAP_MODE_COUNT};
use crate::ui::terminals::TerminalId;
use crate::ui::types::{Keypress, PrefsData, UiEventType, ANGBAND_TERM_MAX};
use std::ffi::CString;

use crate::base::quark::Quarks;
use crate::base::util::{Log, Quit, TextHooks};
use crate::data::parser::ParserError;
use crate::list::projections::PROJ_MAX;
use crate::types::cave::LIGHTING_MAX;
use crate::types::misc::Wchar;
use crate::types::state::{EventBus, GameData, Messages, Paths};
use std::ffi::CStr;

const LIGHTING_COUNT: usize = LIGHTING_MAX as usize;
// The five directions in src/project.h:53-60.
const BOLT_DIRECTIONS: usize = 5;
// `KEYMAP_ACTION_MAX` in src/ui-keymap.h.
const KEYMAP_ACTION_MAX: usize = 20;

/// The paired attribute and wide character of a configured glyph.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VisualGlyph {
    pub attr: u8,
    pub ch: Wchar,
}

/// Persistent visual and input settings configured by the preference reader.
pub struct VisualPreferences {
    pub colors: Colors,
    pub keymaps: Keymaps,
    pub renderers: Vec<crate::ui::types::RendererAppearance>,
    pub monsters: Vec<VisualGlyph>,
    pub objects: Vec<VisualGlyph>,
    pub features: [Vec<VisualGlyph>; LIGHTING_COUNT],
    pub traps: [Vec<VisualGlyph>; LIGHTING_COUNT],
    pub flavors: Vec<VisualGlyph>,
    pub projections: [[VisualGlyph; BOLT_DIRECTIONS]; PROJ_MAX as usize],
}

impl Default for VisualPreferences {
    fn default() -> Self {
        Self {
            colors: Colors::default(),
            keymaps: Keymaps::default(),
            renderers: Vec::new(),
            monsters: Vec::new(),
            objects: Vec::new(),
            features: Default::default(),
            traps: Default::default(),
            flavors: Vec::new(),
            projections: [[VisualGlyph::default(); BOLT_DIRECTIONS]; PROJ_MAX as usize],
        }
    }
}

/// Values available to preference conditionals.
#[derive(Clone, Copy)]
pub struct PreferenceVariables<'a> {
    pub system: &'a CStr,
    pub race: Option<&'a CStr>,
    pub class: Option<&'a CStr>,
}

/// The live subwindows a preference file's window directives apply to.
pub struct SubwindowHost<'a> {
    pub terminals: &'a mut Terminals,
    pub resolve_binding:
        &'a mut dyn FnMut(TerminalId, SubwindowRenderer) -> (EventHandler, Option<HostDataId>),
}

/// Inputs and mutable state used to read visual preferences.
pub struct VisualPreferenceContext<'a> {
    pub paths: &'a Paths,
    pub data: &'a mut GameData,
    pub quarks: &'a mut Quarks,
    pub visuals: &'a mut VisualPreferences,
    pub messages: &'a mut Messages,
    pub events: &'a mut EventBus,
    pub host: &'a mut dyn Host,
    pub text: &'a TextHooks,
    pub variables: PreferenceVariables<'a>,
    pub error_limit: i32,
    /// `None` for a frontend without subwindows.
    pub windows: Option<SubwindowHost<'a>>,
}

struct PrefParse<'p, 'ctx> {
    context: &'p mut VisualPreferenceContext<'ctx>,
    settings: PrefsData,
}

fn state<'a, 'p, 'ctx>(parser: &'a mut Parser<PrefParse<'p, 'ctx>>) -> &'a mut PrefParse<'p, 'ctx> {
    parser_priv(parser).expect("preference parser state")
}

// src/ui-prefs.c:parse_prefs_load:429-441.
fn parse_prefs_load(
    parser: &mut Parser<PrefParse<'_, '_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if !state(parser).settings.bypass {
        let file = parser_getstr(parser, log, c"file")?.to_owned();
        let state = state(parser);
        process_pref_file(state.context, &file, true, state.settings.user, log)?;
    }
    Ok(ParserError::None)
}

// src/ui-prefs.c:process_pref_file_expr:453-572.
fn process_pref_file_expr<'a>(
    input: &mut &'a [u8],
    variables: PreferenceVariables<'a>,
) -> (&'a [u8], u8) {
    fn take_delimiter(input: &mut &[u8]) -> u8 {
        if let Some((delimiter, rest)) = input.split_first() {
            *input = rest;
            *delimiter
        } else {
            0
        }
    }

    let first = input
        .iter()
        .position(|ch| !matches!(ch, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c))
        .unwrap_or(input.len());
    *input = &input[first..];
    if let Some(rest) = input.strip_prefix(b"[") {
        *input = rest;
        let (operator, mut delimiter) = process_pref_file_expr(input, variables);
        let mut value: &[u8] = b"?o?o?";
        match operator {
            b"" => {}
            b"IOR" | b"AND" | b"NOT" => {
                let mut truth = operator != b"IOR";
                while !input.is_empty() && delimiter != b']' {
                    let term;
                    (term, delimiter) = process_pref_file_expr(input, variables);
                    if !term.is_empty() {
                        match operator {
                            b"IOR" => truth |= term != b"0",
                            b"AND" => truth &= term != b"0",
                            _ => truth &= term == b"0",
                        }
                    }
                }
                value = if truth { b"1" } else { b"0" };
            }
            b"EQU" | b"LEQ" | b"GEQ" => {
                let mut truth = true;
                let mut term = operator;
                if !input.is_empty() && delimiter != b']' {
                    (term, delimiter) = process_pref_file_expr(input, variables);
                }
                while !input.is_empty() && delimiter != b']' {
                    let previous = term;
                    (term, delimiter) = process_pref_file_expr(input, variables);
                    if !term.is_empty() {
                        truth &= match operator {
                            b"EQU" => previous == term,
                            b"LEQ" => previous < term,
                            _ => previous > term,
                        };
                    }
                }
                value = if truth { b"1" } else { b"0" };
            }
            _ => {
                while !input.is_empty() && delimiter != b']' {
                    (_, delimiter) = process_pref_file_expr(input, variables);
                }
            }
        }
        if delimiter != b']' {
            value = b"?x?x?";
        }
        (value, take_delimiter(input))
    } else {
        let length = input
            .iter()
            .take_while(|&&ch| ch.is_ascii_graphic() && ch != b'[' && ch != b']')
            .count();
        let (token, rest) = input.split_at(length);
        *input = rest;
        let value = match token {
            b"$SYS" => variables.system.to_bytes(),
            b"$RACE" => variables.race.map_or(b"?o?o?".as_slice(), CStr::to_bytes),
            b"$CLASS" => variables.class.map_or(b"?o?o?".as_slice(), CStr::to_bytes),
            [b'$', ..] => b"?o?o?",
            _ => token,
        };
        (value, take_delimiter(input))
    }
}

// src/ui-prefs.c:parse_prefs_expr:577-600.
fn parse_prefs_expr(
    parser: &mut Parser<PrefParse<'_, '_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let expression = parser_getstr(parser, log, c"expr")?.to_owned();
    let state = state(parser);
    state.settings.bypass =
        process_pref_file_expr(&mut expression.to_bytes(), state.context.variables).0 == b"0";
    Ok(ParserError::None)
}

fn glyph(parser: &mut Parser<PrefParse<'_, '_>>, log: &mut dyn Log) -> Result<VisualGlyph, Quit> {
    Ok(VisualGlyph {
        attr: parser_getint(parser, log, c"attr")? as u8,
        ch: parser_getint(parser, log, c"char")?,
    })
}

// src/ui-prefs.c:parse_prefs_object:602-680.
fn parse_prefs_object(
    parser: &mut Parser<PrefParse<'_, '_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(parser).settings.bypass {
        return Ok(ParserError::None);
    }
    let tval = parser_getsym(parser, log, c"tval")?.to_owned();
    let sval = parser_getsym(parser, log, c"sval")?.to_owned();
    let value = glyph(parser, log)?;
    let context = &mut state(parser).context;
    let kinds = &context.data.object_kinds.records;
    let object_count = usize::from(context.data.constants.k_max);
    let tval = if tval.as_c_str() == c"*" {
        if sval.as_c_str() != c"*" {
            return Ok(ParserError::UnrecognisedSval);
        }
        None
    } else {
        let index = tval_find_idx(Some(&tval));
        if index < 0 {
            return Ok(ParserError::UnrecognisedTval);
        }
        Some(index)
    };
    if sval.as_c_str() == c"*" {
        for kind in &kinds[..object_count] {
            if tval.is_none_or(|tval| tval == kind.tval) {
                context.visuals.objects[kind.kidx as usize] = value;
            }
        }
        for flavor in &context.data.flavors.records {
            if tval.is_none_or(|tval| tval == i32::from(flavor.tval)) {
                context.visuals.flavors[flavor.fidx as usize] = value;
            }
        }
    } else {
        let tval = tval.expect("wildcard object type requires a wildcard subtype");
        let index = lookup_sval(kinds, tval, Some(&sval));
        if index >= 0 {
            if let Some(kind) = lookup_kind(kinds, context.messages, context.events, tval, index) {
                context.visuals.objects[kind.kidx as usize] = value;
            }
        }
    }
    Ok(ParserError::None)
}

// src/ui-prefs.c:parse_prefs_monster:682-700.
fn parse_prefs_monster(
    parser: &mut Parser<PrefParse<'_, '_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(parser).settings.bypass {
        return Ok(ParserError::None);
    }
    let name = parser_getsym(parser, log, c"name")?.to_owned();
    let value = glyph(parser, log)?;
    let context = &mut state(parser).context;
    let Some(monster) = lookup_monster(&context.data.monsters.records, Some(&name)) else {
        return Ok(ParserError::NoKindFound);
    };
    context.visuals.monsters[monster.ridx as usize] = value;
    Ok(ParserError::None)
}

// src/ui-prefs.c:parse_prefs_monster_base:702-732.
fn parse_prefs_monster_base(
    parser: &mut Parser<PrefParse<'_, '_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(parser).settings.bypass {
        return Ok(ParserError::None);
    }
    let name = parser_getsym(parser, log, c"name")?.to_owned();
    let value = glyph(parser, log)?;
    let context = &mut state(parser).context;
    let Some(base) = lookup_monster_base(&context.data.monster_bases, Some(&name)) else {
        return Ok(ParserError::NoKindFound);
    };
    let count = usize::from(context.data.constants.r_max);
    for monster in &context.data.monsters.records[..count] {
        if monster.base == Some(base) {
            context.visuals.monsters[monster.ridx as usize] = value;
        }
    }
    Ok(ParserError::None)
}

fn lighting_levels(lighting: &CStr) -> Option<std::ops::Range<usize>> {
    let level = match lighting.to_bytes() {
        b"torch" => LIGHTING_TORCH,
        b"los" => LIGHTING_LOS,
        b"lit" => LIGHTING_LIT,
        b"dark" => LIGHTING_DARK,
        b"*" => return Some(0..LIGHTING_COUNT),
        _ => return None,
    } as usize;
    Some(level..level + 1)
}

// src/ui-prefs.c:parse_prefs_trap:745-796 and set_trap_graphic:734-743.
fn parse_prefs_trap(
    parser: &mut Parser<PrefParse<'_, '_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(parser).settings.bypass {
        return Ok(ParserError::None);
    }
    let name = parser_getsym(parser, log, c"idx")?.to_owned();
    let traps = if name.as_c_str() == c"*" {
        0..usize::from(state(parser).context.data.constants.trap_max)
    } else {
        let Some(trap) = lookup_trap(state(parser).context.data, Some(&name)) else {
            return Ok(ParserError::UnrecognisedTrap);
        };
        let index = trap.tidx as usize;
        index..index + 1
    };
    let Some(lighting) = lighting_levels(parser_getsym(parser, log, c"lighting")?) else {
        return Ok(ParserError::InvalidLighting);
    };
    let value = glyph(parser, log)?;
    for index in traps {
        for level in lighting.clone() {
            state(parser).context.visuals.traps[level][index] = value;
        }
    }
    Ok(ParserError::None)
}

// src/ui-prefs.c:parse_prefs_feat:798-849.
fn parse_prefs_feat(
    parser: &mut Parser<PrefParse<'_, '_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let name = parser_getsym(parser, log, c"idx")?.to_owned();
    if state(parser).settings.bypass {
        return Ok(ParserError::None);
    }
    let mut index = lookup_feat_code(Some(&name));
    if index < 0 {
        index = lookup_feat(&state(parser).context.data.features, log, Some(&name))?;
    }
    if index < 0 || index as usize >= FEAT_COUNT {
        return Ok(ParserError::OutOfBounds);
    }
    let Some(lighting) = lighting_levels(parser_getsym(parser, log, c"lighting")?) else {
        return Ok(ParserError::InvalidLighting);
    };
    let value = glyph(parser, log)?;
    for level in lighting {
        state(parser).context.visuals.features[level][index as usize] = value;
    }
    Ok(ParserError::None)
}

// src/ui-prefs.c:parse_prefs_gf:851-906.
fn parse_prefs_gf(
    parser: &mut Parser<PrefParse<'_, '_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(parser).settings.bypass {
        return Ok(ParserError::None);
    }
    let names = parser_getsym(parser, log, c"type")?;
    let mut types = [false; PROJ_MAX as usize];
    for name in names
        .to_bytes()
        .split(|byte| matches!(byte, b'|' | b' '))
        .filter(|name| !name.is_empty())
    {
        if name == b"*" {
            types.fill(true);
        } else {
            let name = CString::new(name).expect("projection name");
            let index = proj_name_to_idx(Some(&name));
            if !(0..PROJ_MAX).contains(&index) {
                return Ok(ParserError::InvalidValue);
            }
            types[index as usize] = true;
        }
    }
    let motion = match parser_getsym(parser, log, c"direction")?.to_bytes() {
        b"static" => 0,
        b"0" => 1,
        b"45" => 2,
        b"90" => 3,
        b"135" => 4,
        _ => return Ok(ParserError::InvalidValue),
    };
    let glyph = VisualGlyph {
        attr: parser_getuint(parser, log, c"attr")? as u8,
        ch: parser_getuint(parser, log, c"char")? as Wchar,
    };
    let visuals = &mut state(parser).context.visuals.projections;
    for (enabled, directions) in types.into_iter().zip(visuals) {
        if enabled {
            directions[motion] = glyph;
        }
    }
    Ok(ParserError::None)
}

// src/ui-prefs.c:parse_prefs_flavor:908-929.
fn parse_prefs_flavor(
    parser: &mut Parser<PrefParse<'_, '_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(parser).settings.bypass {
        return Ok(ParserError::None);
    }
    let index = parser_getuint(parser, log, c"idx")?;
    let value = glyph(parser, log)?;
    let context = &mut state(parser).context;
    if context
        .data
        .flavors
        .records
        .iter()
        .any(|flavor| flavor.fidx == index)
    {
        context.visuals.flavors[index as usize] = value;
    }
    Ok(ParserError::None)
}

/// Parse a message-type colour override.
/// Port of `src/ui-prefs.c:parse_prefs_message:994-1023`.
fn parse_prefs_message(
    parser: &mut Parser<PrefParse<'_, '_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    use crate::base::color::{color_char_to_attr, color_text_to_attr};
    use crate::game::message::{message_color_define, message_lookup_by_name};

    if state(parser).settings.bypass {
        return Ok(ParserError::None);
    }
    let kind = message_lookup_by_name(parser_getsym(parser, log, c"type")?);
    if kind < 0 {
        return Ok(ParserError::InvalidMessage);
    }
    let attr = parser_getsym(parser, log, c"attr")?.to_owned();
    let colors = &state(parser).context.visuals.colors;
    let color = match attr.to_bytes() {
        [_, _, ..] => color_text_to_attr(colors, &attr),
        bytes => color_char_to_attr(colors, bytes.first().copied().unwrap_or(0) as i8),
    };
    if color < 0 {
        return Ok(ParserError::InvalidColor);
    }
    message_color_define(state(parser).context.messages, kind as u16, color as u8);
    Ok(ParserError::None)
}

/// Apply a color directive to the frontend's palette.
/// Port of `src/ui-prefs.c:parse_prefs_color:1025-1052`.
fn parse_prefs_color(
    parser: &mut Parser<PrefParse<'_, '_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(parser).settings.bypass {
        return Ok(ParserError::None);
    }
    let index = parser_getuint(parser, log, c"idx")? as usize;
    if index >= MAX_COLORS {
        // Earlier preference files addressed a 256-entry palette.
        return Ok(if index < 256 {
            ParserError::None
        } else {
            ParserError::OutOfBounds
        });
    }
    let color = [
        parser_getint(parser, log, c"k")? as u8,
        parser_getint(parser, log, c"r")? as u8,
        parser_getint(parser, log, c"g")? as u8,
        parser_getint(parser, log, c"b")? as u8,
    ];
    state(parser).context.visuals.colors.angband_color_table[index] = color;
    Ok(ParserError::None)
}

/// Stage an action sequence for the next keymap input directive.
/// Port of `src/ui-prefs.c:parse_prefs_keymap_action:956-970`.
fn parse_prefs_keymap_action(
    parser: &mut Parser<PrefParse<'_, '_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(parser).settings.bypass {
        return Ok(ParserError::None);
    }
    let action = if parser_hasval(parser, c"act") {
        Some(parser_getstr(parser, log, c"act")?)
    } else {
        None
    };
    let mut keys = [Keypress::default(); KEYMAP_ACTION_MAX];
    keypress_from_text(&mut keys, KEYMAP_ACTION_MAX, action);
    state(parser).settings.keymap_buffer = keys;
    Ok(ParserError::None)
}

/// Install the staged action for the parsed trigger and mode.
/// Port of `src/ui-prefs.c:parse_prefs_keymap_input:972-992`.
fn parse_prefs_keymap_input(
    parser: &mut Parser<PrefParse<'_, '_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(parser).settings.bypass {
        return Ok(ParserError::None);
    }
    let mode = parser_getint(parser, log, c"mode")?;
    if !(0..KEYMAP_MODE_COUNT as i32).contains(&mode) {
        return Ok(ParserError::OutOfBounds);
    }
    let key = parser_getstr(parser, log, c"key")?;
    let mut trigger = [Keypress::default(); 2];
    keypress_from_text(&mut trigger, 2, Some(key));
    if trigger[0].r#type != UiEventType::EVT_KBRD || trigger[1].r#type != UiEventType::EVT_NONE {
        return Ok(ParserError::FieldTooLong);
    }
    let state = state(parser);
    keymap_add(
        &mut state.context.visuals.keymaps,
        mode,
        trigger[0],
        &state.settings.keymap_buffer,
        state.settings.user,
    );
    Ok(ParserError::None)
}

#[test]
fn message_preference_commands_match_pinned_c_colors() {
    use crate::base::file::StdHost;
    use crate::game::message::{message_type_color, messages_init};
    use crate::list::message::{MSG_HIT, MSG_MISS};

    struct TestLog;
    impl Log for TestLog {}

    let mut messages = Messages::default();
    messages_init(&mut messages);
    let mut context = VisualPreferenceContext {
        paths: &Paths::default(),
        data: &mut GameData::default(),
        quarks: &mut Quarks::default(),
        visuals: &mut VisualPreferences::default(),
        messages: &mut messages,
        events: &mut EventBus::default(),
        host: &mut StdHost,
        text: &TextHooks::default(),
        variables: PreferenceVariables {
            system: c"test",
            race: None,
            class: None,
        },
        error_limit: 10,
        windows: None,
    };
    let fixture = include_str!("../../../parity/tests/fixtures/message-color-prefs.tsv");
    let mut count = 0;
    for line in fixture.lines().skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        let data = fields[0];
        let bytes: Vec<_> = (0..data.len() / 2)
            .map(|index| u8::from_str_radix(&data[2 * index..2 * index + 2], 16).unwrap())
            .collect();
        let command = CString::new(bytes).unwrap();
        let result = process_pref_file_command(&mut context, &command, &mut TestLog).unwrap();
        assert_eq!(
            result as i32,
            fields[1].parse::<i32>().unwrap(),
            "{command:?}"
        );
        for (kind, column) in [MSG_HIT, MSG_MISS, 0, 7].into_iter().zip(&fields[2..]) {
            assert_eq!(
                message_type_color(context.messages, kind as u16),
                column.parse::<u8>().unwrap(),
                "{command:?}, message kind {kind}",
            );
        }
        count += 1;
    }
    assert_eq!(count, 23);
}

#[test]
fn headless_sound_preference_syntax_matches_pinned_c() {
    use crate::base::file::StdHost;

    struct TestLog;
    impl Log for TestLog {}

    let mut context = VisualPreferenceContext {
        paths: &Paths::default(),
        data: &mut GameData::default(),
        quarks: &mut Quarks::default(),
        visuals: &mut VisualPreferences::default(),
        messages: &mut Messages::default(),
        events: &mut EventBus::default(),
        host: &mut StdHost,
        text: &TextHooks::default(),
        variables: PreferenceVariables {
            system: c"test",
            race: None,
            class: None,
        },
        error_limit: 10,
        windows: None,
    };
    let mut rows = include_str!("../../../parity/tests/fixtures/headless-sound-prefs.tsv").lines();
    assert_eq!(rows.next(), Some("command\tstatus"));
    let mut count = 0;
    for row in rows {
        let (command, expected) = row.split_once('\t').unwrap();
        let command = CString::new(command).unwrap();
        let result = process_pref_file_command(&mut context, &command, &mut TestLog).unwrap();
        assert_eq!(
            result as i32,
            expected.parse::<i32>().unwrap(),
            "{command:?}"
        );
        count += 1;
    }
    assert_eq!(count, 11);
}

#[test]
fn rgb_preferences_match_pinned_c_palette() {
    use crate::base::file::StdHost;

    struct TestLog;
    impl Log for TestLog {}

    let mut context = VisualPreferenceContext {
        paths: &Paths::default(),
        data: &mut GameData::default(),
        quarks: &mut Quarks::default(),
        visuals: &mut VisualPreferences::default(),
        messages: &mut Messages::default(),
        events: &mut EventBus::default(),
        host: &mut StdHost,
        text: &TextHooks::default(),
        variables: PreferenceVariables {
            system: c"test",
            race: None,
            class: None,
        },
        error_limit: 10,
        windows: None,
    };
    let rows = include_str!("../../../parity/tests/fixtures/rgb-preference.tsv")
        .lines()
        .skip(1);
    assert_eq!(rows.clone().count(), 13);
    for row in rows {
        let fields: Vec<_> = row.split('\t').collect();
        let [command, result, palette] = fields.as_slice() else {
            panic!("invalid RGB preference vector row");
        };
        let command = CString::new(*command).unwrap();
        assert_eq!(
            process_pref_file_command(&mut context, &command, &mut TestLog).unwrap() as i32,
            result.parse::<i32>().unwrap(),
            "{command:?}"
        );
        let (pairs, rest) = palette.as_bytes().as_chunks::<2>();
        assert!(rest.is_empty());
        let expected = pairs
            .iter()
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap());
        assert!(
            context
                .visuals
                .colors
                .angband_color_table
                .iter()
                .flatten()
                .copied()
                .eq(expected),
            "{command:?}"
        );
    }

    let before = context.visuals.colors.angband_color_table;
    assert_eq!(
        process_pref_file_command(&mut context, c"color:4294967295:1:2:3:4", &mut TestLog).unwrap(),
        ParserError::OutOfBounds
    );
    let text = context.text;
    let mut parser = init_parse_prefs(&mut context, true);
    assert_eq!(
        parser_parse(&mut parser, c"?:0", text, &mut TestLog).unwrap(),
        ParserError::None
    );
    assert_eq!(
        parser_parse(&mut parser, c"color:1:7:8:9:10", text, &mut TestLog).unwrap(),
        ParserError::None
    );
    parser_destroy(parser);
    assert_eq!(context.visuals.colors.angband_color_table, before);
}

#[test]
fn keymap_preference_files_match_pinned_c_mappings() {
    use std::{fmt::Write, fs, path::PathBuf};

    use crate::base::file::StdHost;
    use crate::ui::keymap::keymap_find;

    struct TestLog;
    impl Log for TestLog {}

    struct Scratch(PathBuf);
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    let directory =
        Scratch(std::env::temp_dir().join(format!("angband-keymap-prefs-{}", std::process::id())));
    fs::create_dir(&directory.0).unwrap();
    let path_text = |path: PathBuf| CString::new(path.as_os_str().as_encoded_bytes()).unwrap();
    let paths = Paths {
        customize: path_text(directory.0.join("missing")),
        user: path_text(directory.0.clone()),
        ..Paths::default()
    };
    let filename = c"m6-keymap-directives-fixture.prf";
    let target = directory.0.join(filename.to_str().unwrap());
    let mut context = VisualPreferenceContext {
        paths: &paths,
        data: &mut GameData::default(),
        quarks: &mut Quarks::default(),
        visuals: &mut VisualPreferences::default(),
        messages: &mut Messages::default(),
        events: &mut EventBus::default(),
        host: &mut StdHost,
        text: &TextHooks::default(),
        variables: PreferenceVariables {
            system: c"test",
            race: None,
            class: None,
        },
        error_limit: 10,
        windows: None,
    };
    let rows = include_str!("../../../parity/tests/fixtures/keymap-directives.tsv")
        .lines()
        .skip(1);
    assert_eq!(rows.clone().count(), 3);
    for (index, row) in rows.enumerate() {
        let fields: Vec<_> = row.split('\t').collect();
        let [result, input, expected @ ..] = fields.as_slice() else {
            panic!("invalid keymap preference row");
        };
        let (pairs, remainder) = input.as_bytes().as_chunks::<2>();
        assert!(remainder.is_empty());
        let input: Vec<_> = pairs
            .iter()
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
            .collect();
        fs::write(&target, input).unwrap();
        assert_eq!(
            process_pref_file(&mut context, filename, true, true, &mut TestLog).unwrap(),
            *result == "1",
            "file {index}"
        );
        let lookups = [
            (0, c"x"),
            (1, c"{S}x"),
            (0, c"a"),
            (0, c"y"),
            (0, c"[Tab]"),
            (1, c"w"),
            (1, c"x"),
        ];
        assert_eq!(expected.len(), lookups.len());
        for ((mode, trigger), expected) in lookups.into_iter().zip(expected) {
            let mut keys = [Keypress::default(); 2];
            keypress_from_text(&mut keys, 2, Some(trigger));
            let Some(actions) = keymap_find(&context.visuals.keymaps, mode, keys[0]) else {
                assert_eq!(*expected, "-", "file {index}, trigger {trigger:?}");
                continue;
            };
            let mut observed = String::new();
            for (position, action) in actions.iter().enumerate() {
                if position != 0 {
                    observed.push(',');
                }
                write!(
                    observed,
                    "{}:{}:{}",
                    action.r#type as i32, action.code, action.mods
                )
                .unwrap();
            }
            assert_eq!(observed, *expected, "file {index}, trigger {trigger:?}");
        }
    }
}

/// Record a kind's autoinscription from a preference line.
/// Port of `src/ui-prefs.c:parse_prefs_inscribe:930-952`.
fn parse_prefs_inscribe(
    parser: &mut Parser<PrefParse<'_, '_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(parser).settings.bypass {
        return Ok(ParserError::None);
    }
    let tval = tval_find_idx(Some(parser_getsym(parser, log, c"tval")?));
    if tval < 0 {
        return Ok(ParserError::UnrecognisedTval);
    }
    let sval_name = parser_getsym(parser, log, c"sval")?.to_owned();
    let sval = lookup_sval(
        &state(parser).context.data.object_kinds.records,
        tval,
        Some(&sval_name),
    );
    if sval < 0 {
        return Ok(ParserError::UnrecognisedSval);
    }
    let text = parser_getstr(parser, log, c"text")?.to_owned();
    let context = &mut state(parser).context;
    let Some(kidx) = lookup_kind(
        &context.data.object_kinds.records,
        context.messages,
        context.events,
        tval,
        sval,
    )
    .map(|kind| kind.kidx) else {
        return Ok(ParserError::UnrecognisedSval);
    };
    set_kind_autoinscription(context.data, context.quarks, kidx as i16, Some(&text), true);
    Ok(ParserError::None)
}

/// Apply a renderer appearance from a preference line.
/// Port of `src/ui-prefs.c:parse_prefs_entry_renderer:1094-1136`.
fn parse_prefs_entry_renderer(
    parser: &mut Parser<PrefParse<'_, '_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let name = parser_getsym(parser, log, c"name")?.to_owned();
    let index = ui_entry_renderer_lookup(&state(parser).context.visuals.renderers, Some(&name));
    if index == 0 {
        return Ok(ParserError::InvalidValue);
    }
    // A missing field, or `*` for a palette, leaves the setting as it is.
    let mut field = |name: &CStr, keep_star: bool| -> Result<Option<CString>, Quit> {
        if !parser_hasval(parser, name) {
            return Ok(None);
        }
        let value = parser_getsym(parser, log, name)?.to_owned();
        Ok((keep_star || value.as_c_str() != c"*").then_some(value))
    };
    let colors = field(c"colors", false)?;
    let label_colors = field(c"labelcolors", false)?;
    let symbols = field(c"symbols", true)?;
    let context = &mut state(parser).context;
    let visuals = &mut *context.visuals;
    if ui_entry_renderer_customize(
        &mut visuals.renderers,
        &visuals.colors,
        context.text,
        index,
        colors.as_deref(),
        label_colors.as_deref(),
        symbols.as_deref(),
    ) != 0
    {
        return Ok(ParserError::InvalidValue);
    }
    Ok(ParserError::None)
}

#[cfg(test)]
#[test]
fn renderer_preferences_change_only_the_named_fields() {
    use crate::base::file::StdHost;
    use crate::data::parser::parser_parse;
    use crate::ui::types::RendererAppearance;

    struct TestLog;
    impl Log for TestLog {}

    let mut visuals = VisualPreferences {
        renderers: vec![RendererAppearance {
            name: c"FIRST".to_owned(),
            colors: vec![90, 91],
            label_colors: vec![80, 81],
            symbols: "ab".chars().map(|c| c as _).collect(),
        }],
        ..VisualPreferences::default()
    };
    let text = TextHooks::default();
    let mut context = VisualPreferenceContext {
        paths: &Paths::default(),
        data: &mut GameData::default(),
        quarks: &mut Quarks::default(),
        visuals: &mut visuals,
        messages: &mut Messages::default(),
        events: &mut EventBus::default(),
        host: &mut StdHost,
        text: &text,
        variables: PreferenceVariables {
            system: c"test",
            race: None,
            class: None,
        },
        error_limit: 1,
        windows: None,
    };
    let mut parser = init_parse_prefs(&mut context, false);
    let mut read = |line: &CStr| parser_parse(&mut parser, line, &text, &mut TestLog).unwrap();
    assert_eq!(read(c"entry-renderer:NOBODY:rr"), ParserError::InvalidValue);
    assert_eq!(read(c"entry-renderer:FIRST"), ParserError::None);
    assert_eq!(read(c"entry-renderer:FIRST:*:rg"), ParserError::None);
    assert_eq!(read(c"entry-renderer:FIRST:r:*:*"), ParserError::None);
    parser_destroy(parser);
    let renderer = &visuals.renderers[0];
    assert_eq!(renderer.colors, [4, 91]);
    assert_eq!(renderer.label_colors, [4, 5]);
    // A `*` in the symbols field is a symbol.
    assert_eq!(renderer.symbols, ['*' as _, 'b' as _]);
}

/// Read one subwindow flag, retaining the window's participation in the file.
/// Port of `src/ui-prefs.c:parse_prefs_window:1054-1083`.
fn parse_prefs_window(
    parser: &mut Parser<PrefParse<'_, '_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(parser).settings.bypass {
        return Ok(ParserError::None);
    }
    let window = parser_getint(parser, log, c"window")?;
    if !(1..ANGBAND_TERM_MAX as i32).contains(&window) {
        return Ok(ParserError::OutOfBounds);
    }

    let flag = parser_getuint(parser, log, c"flag")?;
    if flag >= u32::BITS {
        return Ok(ParserError::OutOfBounds);
    }
    let window = window as usize;
    // The pinned frontend's described flags end at the player top bar.
    const DESCRIBED_WINDOW_FLAGS: u32 = 14;
    if flag < DESCRIBED_WINDOW_FLAGS {
        let enabled = parser_getuint(parser, log, c"value")? != 0;
        let mask = 1u32 << flag;
        let flags = &mut state(parser).settings.window_flags[window];
        if enabled {
            *flags |= mask;
        } else {
            *flags &= !mask;
        }
    }
    state(parser).settings.loaded_window_flag[window] = true;
    Ok(ParserError::None)
}

#[test]
fn window_preference_directives_match_pinned_c() {
    use crate::base::file::StdHost;
    use std::fmt::Write;

    struct TestLog;
    impl Log for TestLog {}

    let text = TextHooks::default();
    let mut context = VisualPreferenceContext {
        paths: &Paths::default(),
        data: &mut GameData::default(),
        quarks: &mut Default::default(),
        visuals: &mut VisualPreferences::default(),
        messages: &mut Messages::default(),
        events: &mut EventBus::default(),
        host: &mut StdHost,
        text: &text,
        variables: PreferenceVariables {
            system: c"test",
            race: None,
            class: None,
        },
        error_limit: 10,
        windows: None,
    };
    let expected = include_str!("../../../parity/tests/fixtures/window-preference-directive.tsv");
    let mut actual =
        String::from("bypass\tdirective\tresult\ttouched\twindow1\twindow4\twindow7\n");
    let mut parser = init_parse_prefs(&mut context, true);
    for row in expected.lines().skip(1) {
        let mut fields = row.split('\t');
        let bypass = fields.next().unwrap();
        let directive = fields.next().unwrap();
        state(&mut parser).settings.bypass = bypass == "1";
        let line = CString::new(directive).unwrap();
        let result = parser_parse(&mut parser, &line, &text, &mut TestLog).unwrap();
        let settings = &state(&mut parser).settings;
        let touched = settings
            .loaded_window_flag
            .iter()
            .enumerate()
            .fold(0u32, |mask, (index, loaded)| {
                mask | (u32::from(*loaded) << index)
            });
        writeln!(
            &mut actual,
            "{bypass}\t{directive}\t{}\t{touched}\t{}\t{}\t{}",
            result as i32,
            settings.window_flags[1],
            settings.window_flags[4],
            settings.window_flags[7],
        )
        .unwrap();
    }
    parser_destroy(parser);
    assert_eq!(actual, expected);
    assert_eq!(
        process_pref_file_command(&mut context, c"window:7:1:0", &mut TestLog).unwrap(),
        ParserError::None
    );
}

/// Accept a validated preference whose frontend has no handler.
/// Port of `src/ui-prefs.c:parse_prefs_dummy:1124-1127`.
pub fn parse_prefs_dummy(_parser: Option<&mut Parser>) -> ParserError {
    ParserError::None
}

// The visual directives of src/ui-prefs.c:init_parse_prefs:1129-1160.
fn init_parse_prefs<'p, 'ctx>(
    context: &'p mut VisualPreferenceContext<'ctx>,
    user: bool,
) -> Parser<PrefParse<'p, 'ctx>> {
    let mut parser = parser_new();
    parser_setpriv(
        &mut parser,
        Some(PrefParse {
            context,
            settings: PrefsData {
                user,
                ..PrefsData::default()
            },
        }),
    );
    parser_reg(&mut parser, c"% str file", parse_prefs_load);
    parser_reg(&mut parser, c"? str expr", parse_prefs_expr);
    parser_reg(
        &mut parser,
        c"object sym tval sym sval int attr int char",
        parse_prefs_object,
    );
    parser_reg(
        &mut parser,
        c"monster sym name int attr int char",
        parse_prefs_monster,
    );
    parser_reg(
        &mut parser,
        c"monster-base sym name int attr int char",
        parse_prefs_monster_base,
    );
    parser_reg(
        &mut parser,
        c"feat sym idx sym lighting int attr int char",
        parse_prefs_feat,
    );
    parser_reg(
        &mut parser,
        c"trap sym idx sym lighting int attr int char",
        parse_prefs_trap,
    );
    parser_reg(
        &mut parser,
        c"GF sym type sym direction uint attr uint char",
        parse_prefs_gf,
    );
    parser_reg(
        &mut parser,
        c"flavor uint idx int attr int char",
        parse_prefs_flavor,
    );
    parser_reg(
        &mut parser,
        c"message sym type sym attr",
        parse_prefs_message,
    );
    parser_reg(
        &mut parser,
        c"color uint idx int k int r int g int b",
        parse_prefs_color,
    );
    parser_reg(
        &mut parser,
        c"keymap-act ?str act",
        parse_prefs_keymap_action,
    );
    parser_reg(
        &mut parser,
        c"keymap-input int mode str key",
        parse_prefs_keymap_input,
    );
    parser_reg(
        &mut parser,
        c"inscribe sym tval sym sval str text",
        parse_prefs_inscribe,
    );
    parser_reg(
        &mut parser,
        c"window int window uint flag uint value",
        parse_prefs_window,
    );
    parser_reg(
        &mut parser,
        c"entry-renderer sym name ?sym colors ?sym labelcolors ?sym symbols",
        parse_prefs_entry_renderer,
    );
    crate::sound::register_sound_pref_parser(&mut parser);
    parser
}

/// Port of `src/ui-prefs.c:process_pref_file_command:1185-1192`.
pub fn process_pref_file_command(
    context: &mut VisualPreferenceContext<'_>,
    s: &CStr,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let text = context.text;
    let mut parser = init_parse_prefs(context, true);
    let result = parser_parse(&mut parser, s, text, log);
    parser_destroy(parser);
    result
}

// src/ui-prefs.c:print_error:1195-1201.
fn print_pref_error(path: &CStr, parser: &mut Parser<PrefParse<'_, '_>>, error: ParserError) {
    let mut details = ParserState::default();
    parser_getstate(parser, &mut details);
    let context = &mut state(parser).context;
    let error = parser_error_message(error as i32).expect("registered parser error");
    msg(
        context.messages,
        context.events,
        Some(c"Parse error in %s line %d column %d: %s: %s"),
        &[
            VariadicArg::Text(path.to_owned()),
            VariadicArg::Signed(i64::from(details.line)),
            VariadicArg::Signed(i64::from(details.column)),
            VariadicArg::Text(details.message),
            VariadicArg::Text(error.to_owned()),
        ],
    );
    event_signal(context.events, EVENT_MESSAGE_FLUSH);
}

/// Apply the window settings a preference file named to the live subwindows.
/// Windows the file does not mention keep their flags.
/// Port of `src/ui-prefs.c:finish_parse_prefs:1162-1183`.
fn finish_parse_prefs(parser: &mut Parser<PrefParse<'_, '_>>) {
    let PrefParse {
        context, settings, ..
    } = state(parser);
    let Some(host) = context.windows.as_mut() else {
        return;
    };
    for (window, flags) in settings.window_flags.iter_mut().enumerate() {
        if !settings.loaded_window_flag[window] {
            *flags = host.terminals.window_flags[window];
        }
    }
    subwindows_set_flags(
        context.events,
        host.terminals,
        &settings.window_flags,
        host.resolve_binding,
    );
}

#[cfg(test)]
#[test]
fn a_preference_file_changes_only_the_windows_it_names() {
    use crate::base::file::StdHost;
    use crate::game::event::EventHandler;
    use crate::types::event::GameEventData;
    use crate::ui::term::term_init;
    use crate::ui::types::Term;

    struct TestLog;
    impl Log for TestLog {}

    fn ignore(
        _: crate::types::event::GameEventType,
        _: Option<&mut GameEventData>,
        _: Option<HostDataId>,
    ) {
    }

    let file = std::env::temp_dir().join(format!("angband-window-prefs-{}", std::process::id()));
    std::fs::write(&file, "window:1:0:1\n").unwrap();
    let path = CString::new(file.as_os_str().as_encoded_bytes()).unwrap();

    let game = crate::types::state::GameState::default();
    let mut terminals = Terminals::default();
    for window in [1, 2] {
        let mut terminal = Box::<Term>::default();
        assert_eq!(term_init(&game, Some(&mut terminal), 8, 2, 8), 0);
        terminals.windows[window] = Some(terminal);
    }
    terminals.active = Some(TerminalId(1));
    terminals.window_flags[2] = 2;
    let mut resolve = |_: TerminalId, _: SubwindowRenderer| (ignore as EventHandler, None);

    let text = TextHooks::default();
    let mut context = VisualPreferenceContext {
        paths: &Paths::default(),
        data: &mut GameData::default(),
        quarks: &mut Quarks::default(),
        visuals: &mut VisualPreferences::default(),
        messages: &mut Messages::default(),
        events: &mut EventBus::default(),
        host: &mut StdHost,
        text: &text,
        variables: PreferenceVariables {
            system: c"test",
            race: None,
            class: None,
        },
        error_limit: 1,
        windows: Some(SubwindowHost {
            terminals: &mut terminals,
            resolve_binding: &mut resolve,
        }),
    };
    assert!(process_pref_file_named(&mut context, &path, true, false, &mut TestLog).unwrap());
    assert_eq!(terminals.window_flags[..3], [0, 1, 2]);
    std::fs::remove_file(file).unwrap();
}

// src/ui-prefs.c:process_pref_file_named:1212-1248.
fn process_pref_file_named(
    context: &mut VisualPreferenceContext<'_>,
    path: &CStr,
    quiet: bool,
    user: bool,
    log: &mut dyn Log,
) -> Result<bool, Quit> {
    let Some(mut file) = file_open(context.host, path, FileMode::Read, FileType::Text) else {
        if !quiet {
            msg(
                context.messages,
                context.events,
                Some(c"Cannot open '%s'."),
                &[VariadicArg::Text(path.to_owned())],
            );
        }
        return Ok(false);
    };
    let text = context.text;
    let limit = context.error_limit;
    let mut parser = init_parse_prefs(context, user);
    let mut line = [0; 1024];
    let mut success = true;
    let mut errors = 0;
    while file_getl(&mut file, &mut line, 1024) {
        let content = CStr::from_bytes_until_nul(&line).expect("preference file line");
        let error = parser_parse(&mut parser, content, text, log)?;
        if error != ParserError::None {
            success = false;
            print_pref_error(path, &mut parser, error);
            if limit != 0 {
                errors += 1;
                if errors >= limit {
                    break;
                }
            }
        }
    }
    finish_parse_prefs(&mut parser);
    file_close(file);
    parser_destroy(parser);
    Ok(success)
}

fn pref_path<const LENGTH: usize>(host: &dyn Host, directory: &CStr, name: &CStr) -> CString {
    let mut path = [0; LENGTH];
    path_build(host, &mut path, LENGTH, Some(directory), Some(name));
    CStr::from_bytes_until_nul(&path)
        .expect("preference file path")
        .to_owned()
}

// Search order from src/ui-prefs.c:process_pref_file_layered:1264-1287.
/// Port of `src/ui-prefs.c:process_pref_file:1308-1341`.
pub fn process_pref_file(
    context: &mut VisualPreferenceContext<'_>,
    name: &CStr,
    quiet: bool,
    user: bool,
    log: &mut dyn Log,
) -> Result<bool, Quit> {
    let base = pref_path::<1024>(context.host, &context.paths.customize, name);
    let user_path = pref_path::<1024>(context.host, &context.paths.user, name);
    let used_fallback = !file_exists(&base);
    let path = if used_fallback { &user_path } else { &base };
    let mut root_success = process_pref_file_named(context, path, quiet, user, log)?;
    let modes = &context.data.graphics_modes;
    if !root_success {
        if let Some(mode) = modes.current.and_then(|index| modes.modes.get(index)) {
            let directory = CStr::from_bytes_until_nul(&mode.path.0).expect("graphics directory");
            let path = pref_path::<1024>(context.host, directory, name);
            root_success = process_pref_file_named(context, &path, quiet, user, log)?;
        }
    }
    let user_success =
        !used_fallback && process_pref_file_named(context, &user_path, true, true, log)?;
    Ok(root_success || user_success)
}

/// Port of `src/ui-prefs.c:reset_visuals:1352-1422`.
pub fn reset_visuals(
    context: &mut VisualPreferenceContext<'_>,
    use_graphics: u8,
    load_prefs: bool,
    log: &mut dyn Log,
) -> Result<(), Quit> {
    let visuals = &mut context.visuals;
    let data = &mut context.data;
    for (index, feature) in data.features[..FEAT_COUNT].iter().enumerate() {
        for plane in &mut visuals.features {
            plane[index] = VisualGlyph {
                attr: feature.d_attr,
                ch: feature.d_char,
            };
        }
    }
    for (index, kind) in data.object_kinds.records[..usize::from(data.constants.k_max)]
        .iter()
        .enumerate()
    {
        visuals.objects[index] = VisualGlyph {
            attr: kind.d_attr,
            ch: kind.d_char,
        };
    }
    for (index, race) in data.monsters.records[..usize::from(data.constants.r_max)]
        .iter()
        .enumerate()
    {
        visuals.monsters[index] = VisualGlyph {
            attr: race.d_attr,
            ch: race.d_char,
        };
    }
    for (index, trap) in data.traps.records[..usize::from(data.constants.trap_max)]
        .iter()
        .enumerate()
    {
        for plane in &mut visuals.traps {
            plane[index] = VisualGlyph {
                attr: trap.d_attr,
                ch: trap.d_char,
            };
        }
    }
    for flavor in &data.flavors.records {
        visuals.flavors[flavor.fidx as usize] = VisualGlyph {
            attr: flavor.d_attr,
            ch: flavor.d_char,
        };
    }
    if load_prefs {
        if use_graphics != 0 {
            let mode = get_graphics_mode(&mut data.graphics_modes, use_graphics)
                .expect("selected graphics mode");
            let directory = CStr::from_bytes_until_nul(&mode.path.0).expect("graphics directory");
            let filename =
                CStr::from_bytes_until_nul(&mode.pref.0).expect("graphics preference filename");
            let path = pref_path::<2014>(context.host, directory, filename);
            process_pref_file_named(context, &path, false, false, log)?;
        } else {
            process_pref_file(context, c"font.prf", false, false, log)?;
        }
    }
    Ok(())
}

/// Port of `src/ui-prefs.c:textui_prefs_init:1427-1451`.
pub fn textui_prefs_init(
    context: &mut VisualPreferenceContext<'_>,
    log: &mut dyn Log,
) -> Result<(), Quit> {
    let constants = &context.data.constants;
    let visuals = &mut context.visuals;
    let blank = VisualGlyph::default();
    visuals.monsters = vec![blank; usize::from(constants.r_max)];
    visuals.objects = vec![blank; usize::from(constants.k_max)];
    visuals.features = std::array::from_fn(|_| vec![blank; FEAT_COUNT]);
    visuals.traps = std::array::from_fn(|_| vec![blank; usize::from(constants.trap_max)]);
    let max_flavor = context
        .data
        .flavors
        .records
        .iter()
        .map(|flavor| flavor.fidx)
        .max()
        .unwrap_or(0);
    visuals.flavors = vec![blank; max_flavor as usize + 1];
    reset_visuals(context, 0, false, log)
}

/// Port of `src/ui-prefs.c:textui_prefs_free:1456-1474`.
pub fn textui_prefs_free(visuals: &mut VisualPreferences) {
    visuals.monsters = Vec::new();
    visuals.objects = Vec::new();
    visuals.features = Default::default();
    visuals.traps = Default::default();
    visuals.flavors = Vec::new();
}

/// Write the current glyphs for terrain features.
/// Port of `src/ui-prefs.c:dump_features:239-274`.
pub fn dump_features(
    game_data: &GameData,
    visuals: &VisualPreferences,
    fff: Option<&mut crate::base::file::AngFile>,
) {
    use crate::base::file::file_putf;
    use crate::cave::get_feat_code_name;
    use VariadicArg::{Signed, Text};

    let Some(file) = fff else {
        return;
    };
    // Lighting planes are indexed in the order of src/cave.h:137-144.
    let lighting_names = [c"los", c"torch", c"lit", c"dark"];
    for (index, feature) in game_data.features.iter().take(FEAT_COUNT).enumerate() {
        let Some(name) = feature.name.as_deref() else {
            continue;
        };
        if feature.mimic.is_some() {
            continue;
        }
        file_putf(Some(file), c"# Terrain: %s\n", &[Text(name.to_owned())]);
        let code = get_feat_code_name(index as i32).expect("terrain feature code");
        for (lighting, glyphs) in lighting_names.into_iter().zip(&visuals.features) {
            let glyph = glyphs[index];
            file_putf(
                Some(file),
                c"feat:%s:%s:%d:%d\n",
                &[
                    Text(code.to_owned()),
                    Text(lighting.to_owned()),
                    Signed(i64::from(glyph.attr)),
                    Signed(i64::from(glyph.ch)),
                ],
            );
        }
    }
}

/// Write the current glyphs in the loaded flavor list's order.
/// Port of `src/ui-prefs.c:dump_flavors:279-290`.
pub fn dump_flavors(
    game_data: &GameData,
    visuals: &VisualPreferences,
    fff: Option<&mut crate::base::file::AngFile>,
) {
    use crate::base::file::file_putf;
    use VariadicArg::{Pointer, Signed, Text};

    let Some(file) = fff else {
        return;
    };
    let mut next = game_data.flavors.head;
    while let Some(id) = next {
        let flavor = &game_data.flavors.records[id.0 as usize];
        let glyph = visuals.flavors[flavor.fidx as usize];
        let description = flavor.text.clone().map_or(Pointer(0), Text);
        file_putf(Some(file), c"# Item flavor: %s\n", &[description]);
        file_putf(
            Some(file),
            c"flavor:%d:%d:%d\n\n",
            &[
                Signed(i64::from(flavor.fidx)),
                Signed(i64::from(glyph.attr)),
                Signed(i64::from(glyph.ch)),
            ],
        );
        next = flavor.next;
    }
}

#[test]
fn glyph_cleanup_preserves_configured_keymaps() {
    use crate::ui::keymap::{keymap_add, keymap_find};
    use crate::ui::types::{Keypress, UiEventType};

    let mut visuals = VisualPreferences::default();
    visuals.monsters.push(VisualGlyph::default());
    let trigger = Keypress {
        r#type: UiEventType::EVT_KBRD,
        code: u32::from(b'x'),
        mods: 0,
    };
    let action = Keypress {
        code: u32::from(b'y'),
        ..trigger
    };
    let mapping = [action, Keypress::default()];
    keymap_add(&mut visuals.keymaps, 0, trigger, &mapping, true);

    textui_prefs_free(&mut visuals);

    assert!(visuals.monsters.is_empty());
    assert_eq!(
        keymap_find(&visuals.keymaps, 0, trigger),
        Some(mapping.as_slice())
    );
}

// BEGIN GENERATED SIGNATURE STUBS

/// Dump monsters
/// Port of `src/ui-prefs.c:dump_monsters:178-192`.
pub fn dump_monsters(
    game_data: &mut crate::types::state::GameData,
    game_state: &crate::types::state::GameState,
    fff: Option<&mut crate::base::file::AngFile>,
) {
    todo!()
}
/// Dump objects
/// Port of `src/ui-prefs.c:dump_objects:197-213`.
pub fn dump_objects(
    game_data: &mut crate::types::state::GameData,
    game_state: &crate::types::state::GameState,
    fff: Option<&mut crate::base::file::AngFile>,
) {
    todo!()
}
/// Dump autoinscriptions
/// Port of `src/ui-prefs.c:dump_autoinscriptions:218-234`.
pub fn dump_autoinscriptions(
    game_data: &mut crate::types::state::GameData,
    game_state: &crate::types::state::GameState,
    f: Option<&mut crate::base::file::AngFile>,
) {
    todo!()
}
/// Dump colors
/// Port of `src/ui-prefs.c:dump_colors:295-316`.
pub fn dump_colors(
    game_state: &crate::types::state::GameState,
    fff: Option<&mut crate::base::file::AngFile>,
) {
    todo!()
}
/// Dump the customizable attributes for renderers used in the character
/// screen.
/// Port of `src/ui-prefs.c:dump_ui_entry_renderers:323-346`.
pub fn dump_ui_entry_renderers(
    game_state: &crate::types::state::GameState,
    fff: Option<&mut crate::base::file::AngFile>,
) {
    todo!()
}
/// Write all current options to a user preference file.
/// Port of `src/ui-prefs.c:option_dump:352-379`.
pub fn option_dump(
    game_state: &crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    fff: Option<&mut crate::base::file::AngFile>,
) {
    todo!()
}
/// Save a set of preferences to file, overwriting any old preferences with the
/// same title.
///
/// \param path is the filename to dump to
/// \param dump is a pointer to the function that does the writing to file
/// \param title is the name of this set of preferences
///
/// \returns true on success, false otherwise.
/// Port of `src/ui-prefs.c:prefs_save:391-414`.
pub fn prefs_save(
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    path: Option<&std::ffi::CStr>,
    dump: Option<&dyn Fn(Option<&mut crate::base::file::AngFile>)>,
    title: Option<&std::ffi::CStr>,
) -> bool {
    todo!()
}
/// Ask for a "user pref line" and process it
/// Port of `src/ui-prefs.c:do_cmd_pref:1479-1491`.
pub fn do_cmd_pref() {
    todo!()
}
/// Return the first active subwindow with the given flag enabled or NULL if
/// there isn't an active subwindow with that flag enabled.
///
/// \param flag is the flag to test.
/// Port of `src/ui-prefs.c:find_first_subwindow:1504-1517`.
pub fn find_first_subwindow(
    terminals: &mut crate::types::state::Terminals,
    flag: u32,
) -> Option<&mut crate::ui::types::Term> {
    todo!()
}
// END GENERATED SIGNATURE STUBS
