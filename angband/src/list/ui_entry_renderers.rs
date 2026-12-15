//!
//! \file list-ui-entry-renderers.h
//! \brief List of ways to render combinations of object or player properties.
//!
//! Additions here will have to have corresponding changes to
//! ui-entry-renderers.c.  Changes only impact how the second character screen
//! and equippable comparison is drawn.  There's fuller descriptions of these
//! renderers in ui_entry_renderer.txt.
//!
//!
//! The `UI_ENTRY_RENDERER` entries and their argument order match the C at the pin.
//! The index constants use the C consumer's prefix and any fixed offset.

/// Number of `UI_ENTRY_RENDERER` entries in `list-ui-entry-renderers.h`.
pub const UI_ENTRY_RENDERER_COUNT: usize = 6;

/// Invoke a macro on every C entry, in file order and with the same arguments.
#[macro_export]
macro_rules! list_ui_entry_renderers_entries {
    ($m:ident) => {
        $m!(
            COMPACT_RESIST_RENDERER_WITH_COMBINED_AUX,
            "RESIST_0",
            "wwwwwwGGGrrGGGwGrGwwrwWWWWWWGGGrrGGGWGrGWWrW",
            "swBrgwBrwBwBr",
            "?..+-*!^.=.%%%~!=%~+=~",
            0,
            NO_SIGN
        );
        $m!(
            COMPACT_FLAG_RENDERER_WITH_COMBINED_AUX,
            "LOGICAL_OR",
            "wwwwGWWWWG",
            "swBw",
            "?..+!",
            0,
            NO_SIGN
        );
        $m!(
            COMPACT_FLAG_WITH_CANCEL_RENDERER_WITH_COMBINED_AUX,
            "LOGICAL_OR_WITH_CANCEL",
            "wwwwwGwwGGwWWWWWGWWGGW",
            "swwwwBw",
            "?..+-!+-=.-",
            0,
            NO_SIGN
        );
        $m!(
            NUMERIC_AS_SIGN_RENDERER_WITH_COMBINED_AUX,
            "ADD",
            "wwwGowGowGoWWWGoWGoWGo",
            "swwwBBBrrr",
            "?....+!+--=",
            0,
            NO_SIGN
        );
        $m!(
            NUMERIC_RENDERER_WITH_COMBINED_AUX,
            "ADD",
            "wwwboBbPrRowwwboBbPrRo",
            "swwwBBBrrr",
            "?0000+-",
            1,
            NO_SIGN
        );
        $m!(
            NUMERIC_RENDERER_WITH_BOOL_AUX,
            "ADD",
            "wdsgGgrRwdsgGgrR",
            "wwwwwww",
            "? .s*=",
            1,
            NO_SIGN
        );
    };
}

/// C `UI_ENTRY_RENDERER` value 0 from `list-ui-entry-renderers.h` (including any enum prefix).
pub const UI_ENTRY_RENDERER_COMPACT_RESIST_RENDERER_WITH_COMBINED_AUX: i32 = 0;
/// C `UI_ENTRY_RENDERER` value 1 from `list-ui-entry-renderers.h` (including any enum prefix).
pub const UI_ENTRY_RENDERER_COMPACT_FLAG_RENDERER_WITH_COMBINED_AUX: i32 = 1;
/// C `UI_ENTRY_RENDERER` value 2 from `list-ui-entry-renderers.h` (including any enum prefix).
pub const UI_ENTRY_RENDERER_COMPACT_FLAG_WITH_CANCEL_RENDERER_WITH_COMBINED_AUX: i32 = 2;
/// C `UI_ENTRY_RENDERER` value 3 from `list-ui-entry-renderers.h` (including any enum prefix).
pub const UI_ENTRY_RENDERER_NUMERIC_AS_SIGN_RENDERER_WITH_COMBINED_AUX: i32 = 3;
/// C `UI_ENTRY_RENDERER` value 4 from `list-ui-entry-renderers.h` (including any enum prefix).
pub const UI_ENTRY_RENDERER_NUMERIC_RENDERER_WITH_COMBINED_AUX: i32 = 4;
/// C `UI_ENTRY_RENDERER` value 5 from `list-ui-entry-renderers.h` (including any enum prefix).
pub const UI_ENTRY_RENDERER_NUMERIC_RENDERER_WITH_BOOL_AUX: i32 = 5;
