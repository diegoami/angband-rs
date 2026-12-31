#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::color::{color_char_to_attr, Colors};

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
/// Look up a renderer by name.
///
/// \return zero if the name is not one of those configured in
/// ui_entry_renderers.txt.  Otherwise, return the index for the renderer.
/// Rust ownership signature.
/// Port of `src/ui-entry-renderers.c:ui_entry_renderer_lookup:224-235`.
pub fn ui_entry_renderer_lookup(
    renderers: &[crate::ui::types::RendererAppearance],
    name: Option<&std::ffi::CStr>,
) -> i32 {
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
/// Change the colors, label colors, or symbols used by a renderer.
///
/// \return zero if successful.  Return a nonzero value if the renderer index
/// is invalid or it was not possible to convert one or more of the values to
/// change.
///
/// Any of colors, label_colors, or symbols may be a null pointer which leaves
/// the renderer's current setting for that category unchanged.
/// Rust ownership signature.
/// Port of `src/ui-entry-renderers.c:ui_entry_renderer_customize:331-369`.
pub fn ui_entry_renderer_customize(
    renderers: &mut [crate::ui::types::RendererAppearance],
    palette: &crate::base::color::Colors,
    text: &crate::base::util::TextHooks,
    ind: i32,
    colors: Option<&std::ffi::CStr>,
    label_colors: Option<&std::ffi::CStr>,
    symbols: Option<&std::ffi::CStr>,
) -> i32 {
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
