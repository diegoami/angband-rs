#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::color::{color_char_to_attr, Colors};
use crate::base::util::{text_mbstowcs, TextHooks};
use crate::ui::types::RendererAppearance;
use std::ffi::CStr;

/// Update the supplied palette attributes from character bytes.
/// Port of `src/ui-entry-renderers.c:convert_chars_to_attrs:1354-1361`.
fn convert_chars_to_attrs(palette: &Colors, colors: &[u8], attr: &mut [i32]) {
    for (attribute, &code) in attr.iter_mut().zip(colors) {
        *attribute = color_char_to_attr(palette, code as i8);
    }
}

#[test]
fn renderer_color_conversion_matches_pinned_c() {
    use std::fmt::Write;

    let mut output = String::new();
    let mut palette = Colors::default();
    let codes = [b'd', b'w', b'G', 0, b' ', b'#', 0x80, 0xff];
    for (case, n) in [0, 3, 8, 8].into_iter().enumerate() {
        if case == 3 {
            palette.color_table[12].index_char = b'#' as i8;
        }
        let mut attributes = [91, 92, 93, 94, 95, 96, 97, 98];
        convert_chars_to_attrs(&palette, &codes[..n], &mut attributes);
        write!(output, "{case}").unwrap();
        for attribute in attributes {
            write!(output, "\t{attribute}").unwrap();
        }
        writeln!(output).unwrap();
    }
    let pinned = include_str!("../../../../parity/tests/fixtures/renderer-color-conversion.tsv");
    assert_eq!(output, pinned);
}

/// Look up a renderer by name.
///
/// Returns zero if no renderer has the name, and otherwise its index.
/// Rust ownership signature.
/// Port of `src/ui-entry-renderers.c:ui_entry_renderer_lookup:224-235`.
pub fn ui_entry_renderer_lookup(renderers: &[RendererAppearance], name: Option<&CStr>) -> i32 {
    renderers
        .iter()
        .position(|renderer| Some(renderer.name.as_c_str()) == name)
        .map_or(0, |index| index as i32 + 1)
}

/// Change the colors, label colors, or symbols used by a renderer.
///
/// Returns nonzero if the index is invalid or the symbols cannot be converted.
/// The C bounds the label colors by the number of colors and writes past a
/// shorter label palette (docs/DEFECTS.md 11); this stops at its end.
/// Rust ownership signature.
/// Port of `src/ui-entry-renderers.c:ui_entry_renderer_customize:331-369`.
pub fn ui_entry_renderer_customize(
    renderers: &mut [RendererAppearance],
    palette: &Colors,
    text: &TextHooks,
    ind: i32,
    colors: Option<&CStr>,
    label_colors: Option<&CStr>,
    symbols: Option<&CStr>,
) -> i32 {
    let Some(renderer) = usize::try_from(ind)
        .ok()
        .and_then(|ind| ind.checked_sub(1))
        .and_then(|index| renderers.get_mut(index))
    else {
        return 1;
    };
    let ncolors = renderer.colors.len();
    if let Some(colors) = colors {
        let bytes = colors.to_bytes();
        let n = bytes.len().min(ncolors);
        convert_chars_to_attrs(palette, &bytes[..n], &mut renderer.colors);
    }
    if let Some(label_colors) = label_colors {
        let bytes = label_colors.to_bytes();
        let n = bytes.len().min(ncolors);
        convert_chars_to_attrs(palette, &bytes[..n], &mut renderer.label_colors);
    }
    if let Some(symbols) = symbols {
        let nsym = renderer.symbols.len();
        let mut converted = vec![0; nsym + 1];
        let length = text_mbstowcs(text, Some(&mut converted), symbols, nsym as i32 + 1);
        if length == usize::MAX {
            return 1;
        }
        let n = length.min(nsym);
        renderer.symbols[..n].copy_from_slice(&converted[..n]);
    }
    0
}

#[cfg(test)]
#[test]
fn renderer_customization_matches_pinned_c() {
    use std::fmt::Write;

    let palette = Colors::default();
    let text = TextHooks::default();
    let mut renderers: Vec<RendererAppearance> = [c"FIRST", c"Second"]
        .map(|name| RendererAppearance {
            name: name.to_owned(),
            colors: vec![90, 91, 92, 93],
            label_colors: vec![80, 81, 82, 83],
            symbols: "abcd".chars().map(|c| c as _).collect(),
        })
        .into();
    let mut output = String::new();
    for name in [c"FIRST", c"Second", c"second", c"", c"FIRS"] {
        let found = ui_entry_renderer_lookup(&renderers, Some(name));
        writeln!(output, "lookup\t{}\t{found}", name.to_str().unwrap()).unwrap();
    }

    type Case<'a> = (
        &'a str,
        i32,
        Option<&'a CStr>,
        Option<&'a CStr>,
        Option<&'a CStr>,
    );
    let (r, z) = (Some(c"rr"), Some(c"zz"));
    let cases: [Case; 11] = [
        ("zero", 0, r, r, z),
        ("past", 3, r, r, z),
        ("negative", -1, r, r, z),
        ("none", 1, None, None, None),
        ("colors", 1, Some(c"rg"), None, None),
        ("labels", 1, None, Some(c"bGu"), None),
        ("symbols", 2, None, None, Some(c"xy")),
        (
            "long",
            2,
            Some(c"wwwwwwww"),
            Some(c"ddddddd"),
            Some(c"123456"),
        ),
        ("empty", 1, Some(c""), Some(c""), Some(c"")),
        ("multibyte", 1, None, None, Some(c"\xc3\xa9\xe2\x86\x92")),
        ("invalid", 1, Some(c"sv"), Some(c"Do"), Some(c"q\xff")),
    ];
    for (label, ind, colors, label_colors, symbols) in cases {
        let result = ui_entry_renderer_customize(
            &mut renderers,
            &palette,
            &text,
            ind,
            colors,
            label_colors,
            symbols,
        );
        write!(output, "{label}\t{result}").unwrap();
        for renderer in &renderers {
            output.push('\t');
            for attribute in &renderer.colors {
                write!(output, "{attribute},").unwrap();
            }
            output.push('|');
            for attribute in &renderer.label_colors {
                write!(output, "{attribute},").unwrap();
            }
            output.push('|');
            for symbol in &renderer.symbols {
                write!(output, "{},", *symbol as i64).unwrap();
            }
        }
        output.push('\n');
    }
    let pinned = include_str!("../../../../parity/tests/fixtures/renderer-customize.tsv");
    assert_eq!(output, pinned);
}

// BEGIN GENERATED SIGNATURE STUBS

/// Return the first valid index accepted by ui_entry_renderer_apply()
/// and the other functions expecting a renderer index.
///
/// Any index whose value is greater than or equal to ui_entry_get_min_index()
/// and less than ui_entry_get_index_limit() is valid.
/// Port of `src/ui-entry-renderers.c:ui_entry_renderer_get_min_index:188-191`.
pub fn ui_entry_renderer_get_min_index() -> i32 {
    todo!()
}
/// Return the upper bound for indices accepted by ui_entry_renderer_apply()
/// and the other functions expecting a renderer index.
///
/// Any index whose value is greater than or equal to ui_entry_get_min_index()
/// and less than ui_entry_get_index_limit() is valid.
/// Port of `src/ui-entry-renderers.c:ui_entry_renderer_get_index_limit:201-204`.
pub fn ui_entry_renderer_get_index_limit(game_state: &crate::types::state::GameState) -> i32 {
    todo!()
}
/// Return the name for the renderer as configured in ui_entry_renderers.txt.
///
/// The returned value will be NULL if ind is out of bounds.
/// Port of `src/ui-entry-renderers.c:ui_entry_renderer_get_name:212-216`.
pub fn ui_entry_renderer_get_name(
    game_state: &crate::types::state::GameState,
    ind: i32,
) -> Option<&std::ffi::CStr> {
    todo!()
}
/// Query a renderer for the number of characters used to draw a value.
///
/// \param ind is the index for the renderer; use ui_entry_renderer_lookup to
/// get it.
/// \return -1 if the renderer is not valid or does not have an implemented
/// backend.
/// Port of `src/ui-entry-renderers.c:ui_entry_renderer_query_value_width:246-252`.
pub fn ui_entry_renderer_query_value_width(
    game_state: &crate::types::state::GameState,
    ind: i32,
) -> i32 {
    todo!()
}
/// Query a renderer for the number of characters used to draw the combined
/// value.
///
/// \param ind is the index for the renderer; use ui_entry_renderer_lookup to
/// get it.
/// \return -1 if the renderer is not valid or has not been attached to another
/// renderer to show the combined value.  Otherwise, return the number of
/// characters needed to display the combined value.
/// Port of `src/ui-entry-renderers.c:ui_entry_renderer_query_combined_width:265-278`.
pub fn ui_entry_renderer_query_combined_width(
    game_state: &mut crate::types::state::GameState,
    ind: i32,
) -> i32 {
    todo!()
}
/// Return the combiner index, suitable as the first argument to
/// ui_entry_combiner_get_funcs(), for the given user interface renderer.
///
/// If the renderer is not valid or has an invalid combiner, the returned
/// value will be zero.
/// Port of `src/ui-entry-renderers.c:ui_entry_renderer_query_combiner:288-292`.
pub fn ui_entry_renderer_query_combiner(
    game_state: &crate::types::state::GameState,
    ind: i32,
) -> i32 {
    todo!()
}
/// Use a renderer to draw a set of values and, optionally, their label and
/// combined value.
///
/// \param ind is the index for the renderer; use ui_entry_renderer_lookup to
/// get it.
/// \param label, nlabel specify the label to draw.  If nlabel is 0, no label
/// will be drawn.
/// \param vals, auxvals, n set the values to draw.  vals and auxvals each
/// refer to n values.
/// \param details controls certain aspects of the rendering including
/// positions and the handling of the combined value.  The comments for it in
/// ui-entry-renderers.h describe it in more detail.
/// Port of `src/ui-entry-renderers.c:ui_entry_renderer_apply:309-318`.
pub fn ui_entry_renderer_apply(
    game_state: &crate::types::state::GameState,
    ind: i32,
    label: &[crate::types::misc::Wchar],
    nlabel: i32,
    vals: &[i32],
    auxvals: &[i32],
    n: i32,
    details: Option<&crate::ui::types::UiEntryDetails>,
) {
    todo!()
}
/// Return a dynamically allocated string with a renderer's palette of colors.
///
/// \param ind is the index for the renderer; use ui_entry_renderer_lookup to
/// get it.
/// \return a non-NULL pointer to the palette when ind is valid.  That
/// string should be released with string_free() when it is no longer needed.
/// If ind is invalid, return NULL.
/// Port of `src/ui-entry-renderers.c:ui_entry_renderer_get_colors:381-388`.
pub fn ui_entry_renderer_get_colors(
    game_state: &crate::types::state::GameState,
    ind: i32,
) -> Option<&mut std::ffi::CStr> {
    todo!()
}
/// Return a dynamically allocated string with a renderer's palette of label
/// colors.
///
/// \param ind is the index for the renderer; use ui_entry_renderer_lookup to
/// get it.
/// \return a non-NULL pointer to the palette when ind is valid.  That
/// string should be released with string_free() when it is no longer needed.
/// If ind is invalid, return NULL.
/// Port of `src/ui-entry-renderers.c:ui_entry_renderer_get_label_colors:401-408`.
pub fn ui_entry_renderer_get_label_colors(
    game_state: &crate::types::state::GameState,
    ind: i32,
) -> Option<&mut std::ffi::CStr> {
    todo!()
}
/// Return a dynamically allocated string with a renderer's palette of symbols.
///
/// \param ind is the index for the renderer; use ui_entry_renderer_lookup to
/// get it.
/// \return a non-NULL pointer to the palette when ind is valid.  That
/// string should be released with string_free() when it is no longer needed.
/// If ind is invalid, return NULL.
/// Port of `src/ui-entry-renderers.c:ui_entry_renderer_get_symbols:420-444`.
pub fn ui_entry_renderer_get_symbols(
    game_state: &crate::types::state::GameState,
    ind: i32,
) -> Option<&mut std::ffi::CStr> {
    todo!()
}
// END GENERATED SIGNATURE STUBS
