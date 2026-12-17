#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

//! The colour tables and conversions of `z-color.c`: `angband_color_table` (the RGB of
//! each colour), `color_table` (index character, name and the translations of each colour),
//! `gamma_table`, and `color_char_to_attr`, `color_text_to_attr`, `attr_to_text`,
//! `get_color` and `build_gamma_table`.
//!
//! The C keeps the three tables as globals the preference files rewrite; they are the
//! fields of [`Colors`], which the game state composes (the UI tasks decide where it
//! lives). The gamma table is built with the C's integer Taylor series, never with floating
//! point (RULES 26).

use super::util::my_stricmp;
use std::ffi::CString;

/// `MAX_COLORS` (`z-color.h:MAX_COLORS:77`): the number of colour table slots.
pub const MAX_COLORS: usize = 32;
/// `BASIC_COLORS` (`z-color.h:BASIC_COLORS:78`): the number of "basic" Angband colours.
pub const BASIC_COLORS: usize = 29;
/// `MAX_ATTR` (`z-color.h:MAX_ATTR:69`): the number of colour translations.
pub const MAX_ATTR: usize = 9;

// The colour translations (`z-color.h:ATTR_*:59-67`).
pub const ATTR_FULL: i32 = 0;
pub const ATTR_MONO: i32 = 1;
pub const ATTR_VGA: i32 = 2;
pub const ATTR_BLIND: i32 = 3;
pub const ATTR_LIGHT: i32 = 4;
pub const ATTR_DARK: i32 = 5;
pub const ATTR_HIGH: i32 = 6;
pub const ATTR_METAL: i32 = 7;
pub const ATTR_MISC: i32 = 8;

// The colours (`z-color.h:COLOUR_*:23-52`).
pub const COLOUR_DARK: u8 = 0;
pub const COLOUR_WHITE: u8 = 1;
pub const COLOUR_SLATE: u8 = 2;
pub const COLOUR_ORANGE: u8 = 3;
pub const COLOUR_RED: u8 = 4;
pub const COLOUR_GREEN: u8 = 5;
pub const COLOUR_BLUE: u8 = 6;
pub const COLOUR_UMBER: u8 = 7;
pub const COLOUR_L_DARK: u8 = 8;
pub const COLOUR_L_WHITE: u8 = 9;
pub const COLOUR_L_PURPLE: u8 = 10;
pub const COLOUR_YELLOW: u8 = 11;
pub const COLOUR_L_RED: u8 = 12;
pub const COLOUR_L_GREEN: u8 = 13;
pub const COLOUR_L_BLUE: u8 = 14;
pub const COLOUR_L_UMBER: u8 = 15;
pub const COLOUR_PURPLE: u8 = 16;
pub const COLOUR_VIOLET: u8 = 17;
pub const COLOUR_TEAL: u8 = 18;
pub const COLOUR_MUD: u8 = 19;
pub const COLOUR_L_YELLOW: u8 = 20;
pub const COLOUR_MAGENTA: u8 = 21;
pub const COLOUR_L_TEAL: u8 = 22;
pub const COLOUR_L_VIOLET: u8 = 23;
pub const COLOUR_L_PINK: u8 = 24;
pub const COLOUR_MUSTARD: u8 = 25;
pub const COLOUR_BLUE_SLATE: u8 = 26;
pub const COLOUR_DEEP_L_BLUE: u8 = 27;
pub const COLOUR_SHADE: u8 = 28;

/// `color_type` (`z-color.h:color_type:95-101`): a game colour.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ColorType {
    /// Character index: 'r' = red, etc. (a C `char`).
    pub index_char: i8,
    /// Color name (`char name[32]`).
    pub name: String,
    /// Index for various in-game translations.
    pub color_translate: [u8; MAX_ATTR],
}

/// The globals of `z-color.c`: `angband_color_table`, `color_table` and `gamma_table`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Colors {
    /// Global table of color definitions (mostly zeros): per colour `{0, R, G, B}`.
    pub angband_color_table: [[u8; 4]; MAX_COLORS],
    /// Global array of color names and translations (`MAX_COLORS` entries).
    pub color_table: Vec<ColorType>,
    /// Table of gamma values.
    pub gamma_table: [u8; 256],
}

fn color(index_char: i8, name: &str, color_translate: [u8; MAX_ATTR]) -> ColorType {
    ColorType {
        index_char,
        name: name.to_owned(),
        color_translate,
    }
}

impl Default for Colors {
    /// The C's initial values (`z-color.c:angband_color_table:30-61`, `color_table:66-155`):
    /// colours past the basic ones are zero, "to be filled in when the game loads"; the
    /// gamma table is zero until `build_gamma_table`.
    fn default() -> Self {
        let mut angband_color_table = [[0u8; 4]; MAX_COLORS];
        let initial: [[u8; 4]; 29] = [
            [0x00, 0x00, 0x00, 0x00], // 0 COLOUR_DARK
            [0x00, 0xff, 0xff, 0xff], // 1 COLOUR_WHITE
            [0x00, 0x80, 0x80, 0x80], // 2 COLOUR_SLATE
            [0x00, 0xff, 0x80, 0x00], // 3 COLOUR_ORANGE
            [0x00, 0xc0, 0x00, 0x00], // 4 COLOUR_RED
            [0x00, 0x00, 0x80, 0x40], // 5 COLOUR_GREEN
            [0x00, 0x00, 0x40, 0xff], // 6 COLOUR_BLUE
            [0x00, 0x80, 0x40, 0x00], // 7 COLOUR_UMBER
            [0x00, 0x60, 0x60, 0x60], // 8 COLOUR_L_DARK
            [0x00, 0xc0, 0xc0, 0xc0], // 9 COLOUR_L_WHITE
            [0x00, 0xff, 0x00, 0xff], // 10 COLOUR_L_PURPLE
            [0x00, 0xff, 0xff, 0x00], // 11 COLOUR_YELLOW
            [0x00, 0xff, 0x40, 0x40], // 12 COLOUR_L_RED
            [0x00, 0x00, 0xff, 0x00], // 13 COLOUR_L_GREEN
            [0x00, 0x00, 0xff, 0xff], // 14 COLOUR_L_BLUE
            [0x00, 0xc0, 0x80, 0x40], // 15 COLOUR_L_UMBER
            [0x00, 0x90, 0x00, 0x90], // 16 COLOUR_PURPLE
            [0x00, 0x90, 0x20, 0xff], // 17 COLOUR_VIOLET
            [0x00, 0x00, 0xa0, 0xa0], // 18 COLOUR_TEAL
            [0x00, 0x6c, 0x6c, 0x30], // 19 COLOUR_MUD
            [0x00, 0xff, 0xff, 0x90], // 20 COLOUR_L_YELLOW
            [0x00, 0xff, 0x00, 0xa0], // 21 COLOUR_MAGENTA
            [0x00, 0x20, 0xff, 0xdc], // 22 COLOUR_L_TEAL
            [0x00, 0xb8, 0xa8, 0xff], // 23 COLOUR_L_VIOLET
            [0x00, 0xff, 0x80, 0x80], // 24 COLOUR_L_PINK
            [0x00, 0xb4, 0xb4, 0x00], // 25 COLOUR_MUSTARD
            [0x00, 0xa0, 0xc0, 0xd0], // 26 COLOUR_BLUE_SLATE
            [0x00, 0x00, 0xb0, 0xff], // 27 COLOUR_DEEP_L_BLUE
            [0x00, 0x28, 0x28, 0x28], // 28 COLOUR_SHADE
        ];
        angband_color_table[..initial.len()].copy_from_slice(&initial);
        let mut color_table = vec![
            color(
                b'd' as i8,
                "Dark",
                [
                    0,
                    0,
                    0,
                    COLOUR_DARK,
                    COLOUR_L_DARK,
                    COLOUR_DARK,
                    COLOUR_L_DARK,
                    COLOUR_L_DARK,
                    COLOUR_DARK,
                ],
            ),
            color(
                b'w' as i8,
                "White",
                [
                    1,
                    1,
                    1,
                    COLOUR_WHITE,
                    COLOUR_YELLOW,
                    COLOUR_L_WHITE,
                    COLOUR_L_BLUE,
                    COLOUR_YELLOW,
                    COLOUR_WHITE,
                ],
            ),
            color(
                b's' as i8,
                "Slate",
                [
                    2,
                    1,
                    2,
                    COLOUR_SLATE,
                    COLOUR_L_WHITE,
                    COLOUR_L_DARK,
                    COLOUR_L_WHITE,
                    COLOUR_L_WHITE,
                    COLOUR_SLATE,
                ],
            ),
            color(
                b'o' as i8,
                "Orange",
                [
                    3,
                    1,
                    3,
                    COLOUR_L_WHITE,
                    COLOUR_YELLOW,
                    COLOUR_SLATE,
                    COLOUR_YELLOW,
                    COLOUR_YELLOW,
                    COLOUR_ORANGE,
                ],
            ),
            color(
                b'r' as i8,
                "Red",
                [
                    4,
                    1,
                    4,
                    COLOUR_SLATE,
                    COLOUR_L_RED,
                    COLOUR_SLATE,
                    COLOUR_L_RED,
                    COLOUR_L_RED,
                    COLOUR_RED,
                ],
            ),
            color(
                b'g' as i8,
                "Green",
                [
                    5,
                    1,
                    5,
                    COLOUR_SLATE,
                    COLOUR_L_GREEN,
                    COLOUR_SLATE,
                    COLOUR_L_GREEN,
                    COLOUR_L_GREEN,
                    COLOUR_GREEN,
                ],
            ),
            color(
                b'b' as i8,
                "Blue",
                [
                    6,
                    1,
                    6,
                    COLOUR_SLATE,
                    COLOUR_L_BLUE,
                    COLOUR_SLATE,
                    COLOUR_L_BLUE,
                    COLOUR_L_BLUE,
                    COLOUR_BLUE,
                ],
            ),
            color(
                b'u' as i8,
                "Umber",
                [
                    7,
                    1,
                    7,
                    COLOUR_L_DARK,
                    COLOUR_L_UMBER,
                    COLOUR_L_DARK,
                    COLOUR_L_UMBER,
                    COLOUR_L_UMBER,
                    COLOUR_UMBER,
                ],
            ),
            color(
                b'D' as i8,
                "Light Dark",
                [
                    8,
                    1,
                    8,
                    COLOUR_L_DARK,
                    COLOUR_SLATE,
                    COLOUR_L_DARK,
                    COLOUR_SLATE,
                    COLOUR_SLATE,
                    COLOUR_L_DARK,
                ],
            ),
            color(
                b'W' as i8,
                "Light Slate",
                [
                    9,
                    1,
                    9,
                    COLOUR_L_WHITE,
                    COLOUR_WHITE,
                    COLOUR_SLATE,
                    COLOUR_WHITE,
                    COLOUR_WHITE,
                    COLOUR_SLATE,
                ],
            ),
            color(
                b'P' as i8,
                "Light Purple",
                [
                    10,
                    1,
                    10,
                    COLOUR_SLATE,
                    COLOUR_YELLOW,
                    COLOUR_SLATE,
                    COLOUR_YELLOW,
                    COLOUR_YELLOW,
                    COLOUR_L_PURPLE,
                ],
            ),
            color(
                b'y' as i8,
                "Yellow",
                [
                    11,
                    1,
                    11,
                    COLOUR_L_WHITE,
                    COLOUR_L_YELLOW,
                    COLOUR_L_WHITE,
                    COLOUR_WHITE,
                    COLOUR_WHITE,
                    COLOUR_YELLOW,
                ],
            ),
            color(
                b'R' as i8,
                "Light Red",
                [
                    12,
                    1,
                    12,
                    COLOUR_L_WHITE,
                    COLOUR_YELLOW,
                    COLOUR_RED,
                    COLOUR_YELLOW,
                    COLOUR_YELLOW,
                    COLOUR_L_RED,
                ],
            ),
            color(
                b'G' as i8,
                "Light Green",
                [
                    13,
                    1,
                    13,
                    COLOUR_L_WHITE,
                    COLOUR_YELLOW,
                    COLOUR_GREEN,
                    COLOUR_YELLOW,
                    COLOUR_YELLOW,
                    COLOUR_L_GREEN,
                ],
            ),
            color(
                b'B' as i8,
                "Light Blue",
                [
                    14,
                    1,
                    14,
                    COLOUR_L_WHITE,
                    COLOUR_YELLOW,
                    COLOUR_BLUE,
                    COLOUR_YELLOW,
                    COLOUR_YELLOW,
                    COLOUR_L_BLUE,
                ],
            ),
            color(
                b'U' as i8,
                "Light Umber",
                [
                    15,
                    1,
                    15,
                    COLOUR_L_WHITE,
                    COLOUR_YELLOW,
                    COLOUR_UMBER,
                    COLOUR_YELLOW,
                    COLOUR_YELLOW,
                    COLOUR_L_UMBER,
                ],
            ),
            color(
                b'p' as i8,
                "Purple",
                [
                    16,
                    1,
                    10,
                    COLOUR_SLATE,
                    COLOUR_L_PURPLE,
                    COLOUR_SLATE,
                    COLOUR_L_PURPLE,
                    COLOUR_L_PURPLE,
                    COLOUR_L_PURPLE,
                ],
            ),
            color(
                b'v' as i8,
                "Violet",
                [
                    17,
                    1,
                    10,
                    COLOUR_SLATE,
                    COLOUR_L_PURPLE,
                    COLOUR_SLATE,
                    COLOUR_L_PURPLE,
                    COLOUR_L_PURPLE,
                    COLOUR_L_PURPLE,
                ],
            ),
            color(
                b't' as i8,
                "Teal",
                [
                    18,
                    1,
                    6,
                    COLOUR_SLATE,
                    COLOUR_L_TEAL,
                    COLOUR_SLATE,
                    COLOUR_L_TEAL,
                    COLOUR_L_TEAL,
                    COLOUR_L_BLUE,
                ],
            ),
            color(
                b'm' as i8,
                "Mud",
                [
                    19,
                    1,
                    5,
                    COLOUR_SLATE,
                    COLOUR_MUSTARD,
                    COLOUR_SLATE,
                    COLOUR_MUSTARD,
                    COLOUR_MUSTARD,
                    COLOUR_UMBER,
                ],
            ),
            color(
                b'Y' as i8,
                "Light Yellow",
                [
                    20,
                    1,
                    11,
                    COLOUR_WHITE,
                    COLOUR_WHITE,
                    COLOUR_YELLOW,
                    COLOUR_WHITE,
                    COLOUR_WHITE,
                    COLOUR_L_YELLOW,
                ],
            ),
            color(
                b'i' as i8,
                "Magenta-Pink",
                [
                    21,
                    1,
                    12,
                    COLOUR_SLATE,
                    COLOUR_L_PINK,
                    COLOUR_RED,
                    COLOUR_L_PINK,
                    COLOUR_L_PINK,
                    COLOUR_L_PURPLE,
                ],
            ),
            color(
                b'T' as i8,
                "Light Teal",
                [
                    22,
                    1,
                    14,
                    COLOUR_L_WHITE,
                    COLOUR_YELLOW,
                    COLOUR_TEAL,
                    COLOUR_YELLOW,
                    COLOUR_YELLOW,
                    COLOUR_L_BLUE,
                ],
            ),
            color(
                b'V' as i8,
                "Light Violet",
                [
                    23,
                    1,
                    10,
                    COLOUR_L_WHITE,
                    COLOUR_YELLOW,
                    COLOUR_VIOLET,
                    COLOUR_YELLOW,
                    COLOUR_YELLOW,
                    COLOUR_L_PURPLE,
                ],
            ),
            color(
                b'I' as i8,
                "Light Pink",
                [
                    24,
                    1,
                    12,
                    COLOUR_L_WHITE,
                    COLOUR_YELLOW,
                    COLOUR_MAGENTA,
                    COLOUR_YELLOW,
                    COLOUR_YELLOW,
                    COLOUR_L_PURPLE,
                ],
            ),
            color(
                b'M' as i8,
                "Mustard",
                [
                    25,
                    1,
                    11,
                    COLOUR_SLATE,
                    COLOUR_YELLOW,
                    COLOUR_SLATE,
                    COLOUR_YELLOW,
                    COLOUR_YELLOW,
                    COLOUR_YELLOW,
                ],
            ),
            color(
                b'z' as i8,
                "Blue Slate",
                [
                    26,
                    1,
                    9,
                    COLOUR_SLATE,
                    COLOUR_DEEP_L_BLUE,
                    COLOUR_SLATE,
                    COLOUR_DEEP_L_BLUE,
                    COLOUR_DEEP_L_BLUE,
                    COLOUR_L_WHITE,
                ],
            ),
            color(
                b'Z' as i8,
                "Deep Light Blue",
                [
                    27,
                    1,
                    14,
                    COLOUR_L_WHITE,
                    COLOUR_L_BLUE,
                    COLOUR_BLUE_SLATE,
                    COLOUR_L_BLUE,
                    COLOUR_L_BLUE,
                    COLOUR_L_BLUE,
                ],
            ),
        ];
        color_table.resize(MAX_COLORS, ColorType::default());
        Self {
            angband_color_table,
            color_table,
            gamma_table: [0; 256],
        }
    }
}

/// Table of ln(x / 256) * 256 for x going from 0 -> 255
/// (`z-color.c:gamma_helper:288-312`, static).
const GAMMA_HELPER: [i16; 256] = [
    0, -1420, -1242, -1138, -1065, -1007, -961, -921, -887, -857, -830, -806, -783, -762, -744,
    -726, -710, -694, -679, -666, -652, -640, -628, -617, -606, -596, -586, -576, -567, -577, -549,
    -541, -532, -525, -517, -509, -502, -495, -488, -482, -475, -469, -463, -457, -451, -455, -439,
    -434, -429, -423, -418, -413, -408, -403, -398, -394, -389, -385, -380, -376, -371, -367, -363,
    -359, -355, -351, -347, -343, -339, -336, -332, -328, -325, -321, -318, -314, -311, -308, -304,
    -301, -298, -295, -291, -288, -285, -282, -279, -276, -273, -271, -268, -265, -262, -259, -257,
    -254, -251, -248, -246, -243, -241, -238, -236, -233, -231, -228, -226, -223, -221, -219, -216,
    -214, -212, -209, -207, -205, -203, -200, -198, -196, -194, -192, -190, -188, -186, -184, -182,
    -180, -178, -176, -174, -172, -170, -168, -166, -164, -162, -160, -158, -156, -155, -153, -151,
    -149, -147, -146, -144, -142, -140, -139, -137, -135, -134, -132, -130, -128, -127, -125, -124,
    -122, -120, -119, -117, -116, -114, -112, -111, -109, -108, -106, -105, -103, -102, -100, -99,
    -97, -96, -95, -93, -92, -90, -89, -87, -86, -85, -83, -82, -80, -79, -78, -76, -75, -74, -72,
    -71, -70, -68, -67, -66, -65, -63, -62, -61, -59, -58, -57, -56, -54, -53, -52, -51, -50, -48,
    -47, -46, -45, -44, -42, -41, -40, -39, -38, -37, -35, -34, -33, -32, -31, -30, -29, -27, -26,
    -25, -24, -23, -22, -21, -20, -19, -18, -17, -16, -14, -13, -12, -11, -10, -9, -8, -7, -6, -5,
    -4, -3, -2, -1,
];

/// Accept a color index character; if legal, return the color. -LM-
///
/// Unlike Sangband, we don't translate these colours here.
/// Port of `src/z-color.c:color_char_to_attr:165-185`.
pub fn color_char_to_attr(colors: &Colors, c: i8) -> i32 {
    // Is negative -- spit it right back out
    if c < 0 {
        return i32::from(c);
    }
    // Is a space or '\0' -- return black
    if c == 0 || c == b' ' as i8 {
        return i32::from(COLOUR_DARK);
    }
    // Search the color table
    for (a, entry) in colors.color_table.iter().enumerate().take(BASIC_COLORS) {
        if entry.index_char == c {
            return a as i32;
        }
    }
    // If we don't find the color, we assume white
    i32::from(COLOUR_WHITE)
}

/// Converts a string to a terminal color byte.
/// Port of `src/z-color.c:color_text_to_attr:191-202`.
pub fn color_text_to_attr(colors: &Colors, name: &std::ffi::CStr) -> i32 {
    for (a, entry) in colors.color_table.iter().enumerate().take(MAX_COLORS) {
        let table_name = CString::new(entry.name.as_str()).expect("a colour name holds no NUL");
        if my_stricmp(name, &table_name) == 0 {
            return a as i32;
        }
    }
    // Default to white
    i32::from(COLOUR_WHITE)
}

/// Extract a textual representation of an attribute
/// Port of `src/z-color.c:attr_to_text:208-214`.
pub fn attr_to_text(colors: &Colors, a: u8) -> &str {
    if usize::from(a) < BASIC_COLORS {
        &colors.color_table[usize::from(a)].name
    } else {
        "Icky"
    }
}

/// Translate text colours.
///
/// This translates a color based on the attribute. We use this to set terrain to be
/// lighter or darker, make metallic monsters shimmer, highlight text under the mouse,
/// and reduce the colours on mono colour or 16 colour terms to the correct colour space.
/// A colour of 32 or more (a graphical attr has the high bit set) that the loop reads is
/// out of the table, as in the C (undefined there, a panic here).
/// Port of `src/z-color.c:get_color:228-246`.
pub fn get_color(colors: &Colors, a: u8, attr: i32, n: i32) -> u8 {
    let mut a = a;
    // Accept any graphical attr (high bit set)
    if a & 0x80 != 0 {
        return a;
    }
    // TODO: Honour the attribute for the term (full color, mono, 16 color)
    if attr == 0 {
        return a;
    }
    // Translate the color N times
    let mut n = n;
    while n > 0 {
        a = colors.color_table[usize::from(a)].color_translate[attr as usize];
        n -= 1;
    }
    // Return the modified color
    a
}

/// Build the gamma table so that floating point isn't needed.
///
/// Note gamma goes from 0->256. The old value of 100 is now 128.
/// Port of `src/z-color.c:build_gamma_table:320-378`.
pub fn build_gamma_table(colors: &mut Colors, gamma: i32) {
    // Hack - convergence is bad in these cases.
    colors.gamma_table[0] = 0;
    colors.gamma_table[255] = 255;

    for i in 1..255usize {
        // Initialise the Taylor series: value and diff have been scaled by 256
        let mut n: i64 = 1;
        let mut value: i64 = 256 * 256;
        let mut diff: i64 = i64::from(GAMMA_HELPER[i]) * i64::from(gamma - 256);

        while diff != 0 {
            value += diff;
            n += 1;

            // Use the identity exp(x) = 1 + x + x^2/2 + x^3/(2*3) + ...; the gamma_helper
            // array holds ln(x/256) * 256, since a^b = exp(b*ln(a)), with a = i / 256 and
            // b = gamma. Everything is scaled by 256 for accuracy, plus another factor of 256
            // so the final result is from 0-255.
            diff =
                (((diff / 256) * i64::from(GAMMA_HELPER[i])) * i64::from(gamma - 256)) / (256 * n);
        }

        // Store the value in the table so that the floating point pow function isn't needed.
        colors.gamma_table[i] = (((value / 256) * i as i64) / 256) as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;

    #[test]
    fn the_tables_start_as_the_cs_static_data() {
        let colors = Colors::default();
        assert_eq!(colors.color_table.len(), MAX_COLORS);
        assert_eq!(colors.angband_color_table[1], [0x00, 0xff, 0xff, 0xff]);
        assert_eq!(colors.angband_color_table[28], [0x00, 0x28, 0x28, 0x28]);
        // "the rest to be filled in when the game loads": zero
        assert_eq!(colors.angband_color_table[29], [0; 4]);
        assert_eq!(colors.color_table[27].name, "Deep Light Blue");
        assert_eq!(colors.color_table[28], ColorType::default());
        assert_eq!(colors.gamma_table, [0; 256]);
    }

    #[test]
    fn the_character_and_text_conversions_follow_the_c() {
        let colors = Colors::default();
        // negative: spit it right back out; space or NUL: black; unknown: white
        assert_eq!(color_char_to_attr(&colors, -5), -5);
        assert_eq!(color_char_to_attr(&colors, b' ' as i8), 0);
        assert_eq!(color_char_to_attr(&colors, 0), 0);
        assert_eq!(color_char_to_attr(&colors, b'Z' as i8), 27);
        assert_eq!(
            color_char_to_attr(&colors, b'#' as i8),
            i32::from(COLOUR_WHITE)
        );
        let name = |text: &str| CString::new(text).unwrap();
        assert_eq!(color_text_to_attr(&colors, &name("light red")), 12);
        assert_eq!(color_text_to_attr(&colors, &name("no such colour")), 1);
        // the empty name is the first unnamed slot (28), not white
        assert_eq!(color_text_to_attr(&colors, &name("")), 28);
        assert_eq!(attr_to_text(&colors, 4), "Red");
        assert_eq!(attr_to_text(&colors, 28), "");
        assert_eq!(attr_to_text(&colors, 29), "Icky");
        assert_eq!(attr_to_text(&colors, 200), "Icky");
    }

    #[test]
    fn get_color_keeps_graphical_attrs_and_the_untranslated_attr() {
        let colors = Colors::default();
        assert_eq!(get_color(&colors, 0x85, ATTR_LIGHT, 3), 0x85);
        assert_eq!(get_color(&colors, COLOUR_RED, ATTR_FULL, 5), COLOUR_RED);
        assert_eq!(get_color(&colors, COLOUR_RED, ATTR_LIGHT, 0), COLOUR_RED);
        assert_eq!(get_color(&colors, COLOUR_RED, ATTR_LIGHT, 1), COLOUR_L_RED);
        assert_eq!(
            get_color(&colors, COLOUR_WHITE, ATTR_LIGHT, 2),
            COLOUR_L_YELLOW
        );
    }

    #[test]
    fn a_gamma_of_256_is_the_identity_and_the_ends_are_fixed() {
        let mut colors = Colors::default();
        build_gamma_table(&mut colors, 256);
        for (i, value) in colors.gamma_table.iter().enumerate() {
            assert_eq!(usize::from(*value), i);
        }
        build_gamma_table(&mut colors, 128);
        assert_eq!((colors.gamma_table[0], colors.gamma_table[255]), (0, 255));
        // (the C's table has a typo at index 29, so the result is not monotonic: it is kept)
    }
}
