//! Interface records from `ui-*.h` at the pinned C tree.
//!
//! Fields retain C declaration order and integer widths. C arrays become fixed
//! arrays, `Vec`, or `Box` according to their ownership; C function pointers are
//! nullable plain `fn` values. No C ABI/layout claim is made. Forward-declared
//! implementation-private records remain in the generator's opaque frame.
//!
//! The C `ui_event` union becomes a safe enum: `Key` and `Mouse` carry their C
//! records (including their type), while `Other` carries every non-payload event.

#![allow(non_camel_case_types)]

use std::ffi::CStr;

use crate::types::cmd::CmdCode;
use crate::types::misc::{Bitflag, Errr, HostDataId, Loc, MonsterBaseId, Wchar, RF_SIZE};

pub const KEYMAP_ACTION_MAX: usize = 20;
pub const ANGBAND_TERM_MAX: usize = 8;

/// `keycode_t` is C `uint32_t` (`ui-event.h:189`).
pub type Keycode = u32;

/// `ui_event_type` (`ui-event.h:24-42`). Numeric values are C bit values.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum UiEventType {
    #[default]
    EVT_NONE = 0x0000,
    EVT_KBRD = 0x0001,
    EVT_MOUSE = 0x0002,
    EVT_RESIZE = 0x0004,
    EVT_BUTTON = 0x0008,
    EVT_ESCAPE = 0x0010,
    EVT_MOVE = 0x0020,
    EVT_SELECT = 0x0040,
    EVT_SWITCH = 0x0080,
    EVT_DISCONNECT = 0x0100,
}

/// `struct keypress` (`ui-event.h:195-199`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Keypress {
    pub r#type: UiEventType,
    pub code: Keycode,
    pub mods: u8,
}

/// `struct mouseclick` (`ui-event.h:213-219`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mouseclick {
    pub r#type: UiEventType,
    pub x: u8,
    pub y: u8,
    pub button: u8,
    pub mods: u8,
}

/// Safe representation of the C `ui_event` union (`ui-event.h:224-228`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiEvent {
    Key(Keypress),
    Mouse(Mouseclick),
    Other(UiEventType),
}

impl Default for UiEvent {
    fn default() -> Self {
        Self::Other(UiEventType::EVT_NONE)
    }
}

/// `enum game_mode_type` (`ui-game.h:27-41`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum GameModeType {
    #[default]
    GAME_LOAD,
    GAME_NEW,
    GAME_SELECT,
}

/// `struct savefile_details` (`ui-game.h:50-55`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SavefileDetails {
    pub fnam: Option<String>,
    pub desc: Option<String>,
    pub foff: usize,
}

/// `struct cmd_info` (`ui-input.h:44-56`). `None` for `cmd` is C `CMD_NULL`.
#[derive(Clone, Debug, Default)]
pub struct CmdInfo {
    pub desc: Option<String>,
    pub key: [Keycode; 2],
    pub cmd: Option<CmdCode>,
    pub hook: Option<fn()>,
    pub prereq: Option<fn() -> bool>,
    pub nested_keymap: i32,
    pub nested_prompt: Option<String>,
    pub nested_error: Option<String>,
    pub nested_name: Option<String>,
    pub nested_cached_idx: i32,
}

/// `struct command_list` (`ui-input.h:61-68`).
#[derive(Clone, Debug, Default)]
pub struct CommandList {
    pub name: Option<String>,
    pub list: Vec<CmdInfo>,
    pub len: usize,
    pub menu_level: i32,
    pub keymap: i32,
}

/// `struct region` (`ui-output.h:35-41`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Region {
    pub col: i32,
    pub row: i32,
    pub width: i32,
    pub page_rows: i32,
}

/// `menu_row_style_t` (`ui-menu.h:37-40`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum MenuRowStyleT {
    #[default]
    MN_ROW_STYLE_DISABLED = 0,
    MN_ROW_STYLE_ENABLED = 1,
}

/// `menu_row_validity_t` (`ui-menu.h:45-49`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum MenuRowValidityT {
    #[default]
    MN_ROW_INVALID = 0,
    MN_ROW_VALID = 1,
    MN_ROW_HIDDEN = 2,
}

/// `menu_iter_id` (`ui-menu.h:80-93`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum MenuIterId {
    #[default]
    MN_ITER_ACTIONS = 1,
    MN_ITER_STRINGS = 2,
}

/// `skin_id` (`ui-menu.h:148-153`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum SkinId {
    #[default]
    MN_SKIN_SCROLL = 1,
    MN_SKIN_OBJECT = 2,
    MN_SKIN_COLUMNS = 3,
}

/// `menu_action` (`ui-menu.h:99-105`).
#[derive(Clone, Debug, Default)]
pub struct MenuAction {
    pub flags: i32,
    pub tag: i8,
    pub name: Option<String>,
    pub action: Option<fn(Option<&CStr>, i32)>,
}

/// `menu_iter` (`ui-menu.h:118-139`).
#[derive(Clone, Debug, Default)]
pub struct MenuIter {
    pub get_tag: Option<fn(Option<&mut Menu>, i32) -> i8>,
    pub valid_row: Option<fn(Option<&mut Menu>, i32) -> i32>,
    pub display_row: Option<fn(Option<&mut Menu>, i32, bool, i32, i32, i32)>,
    pub row_handler: Option<fn(Option<&mut Menu>, Option<&UiEvent>, i32) -> bool>,
    pub resize: Option<fn(Option<&mut Menu>)>,
}

/// `menu_skin` (`ui-menu.h:157-170`).
#[derive(Clone, Debug, Default)]
pub struct MenuSkin {
    pub get_cursor: Option<fn(i32, i32, i32, i32, Option<&mut Region>) -> i32>,
    pub display_list: Option<fn(Option<&mut Menu>, i32, Option<&mut i32>, Option<&mut Region>)>,
    pub get_tag: Option<fn(Option<&mut Menu>, i32) -> i8>,
    pub process_dir: Option<fn(Option<&mut Menu>, i32) -> UiEvent>,
}

/// `struct menu` (`ui-menu.h:212-277`).
#[derive(Clone, Debug, Default)]
pub struct Menu {
    pub header: Option<String>,
    pub title: Option<String>,
    pub prompt: Option<String>,
    pub selections: Option<String>,
    pub inscriptions: Option<String>,
    pub cmd_keys: Option<String>,
    pub switch_keys: Option<String>,
    pub browse_hook: Option<fn(i32, Option<HostDataId>, Option<&Region>)>,
    pub keys_hook: Option<fn(Option<&mut Menu>, Option<&UiEvent>, i32) -> bool>,
    pub context_hook: Option<fn(Option<&mut Menu>, Option<&UiEvent>, Option<&mut UiEvent>) -> bool>,
    pub flags: i32,
    pub boundary: Region,
    pub filter_count: i32,
    pub filter_list: Option<Vec<i32>>,
    pub count: i32,
    pub menu_data: Option<HostDataId>,
    pub skin: Option<&'static MenuSkin>,
    pub row_funcs: Option<&'static MenuIter>,
    pub cursor: i32,
    pub top: i32,
    pub active: Region,
    pub cursor_x_offset: i32,
}

/// `struct ui_entry_combiner_state` (`ui-entry-combiner.h:30-34`).
#[derive(Clone, Debug, Default)]
pub struct UiEntryCombinerState {
    pub work: Option<HostDataId>,
    pub accum: i32,
    pub accum_aux: i32,
}

/// `struct ui_entry_combiner_funcs` (`ui-entry-combiner.h:61-66`).
#[derive(Clone, Debug, Default)]
pub struct UiEntryCombinerFuncs {
    pub init_func: Option<fn(i32, i32, Option<&mut UiEntryCombinerState>)>,
    pub accum_func: Option<fn(i32, i32, Option<&mut UiEntryCombinerState>)>,
    pub finish_func: Option<fn(Option<&mut UiEntryCombinerState>)>,
    pub vec_func:
        Option<fn(i32, Option<&[i32]>, Option<&[i32]>, Option<&mut i32>, Option<&mut i32>)>,
}

/// `struct ui_entry_details` (`ui-entry-renderers.h:11-34`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UiEntryDetails {
    pub label_position: Loc,
    pub value_position: Loc,
    pub position_step: Loc,
    pub combined_position: Loc,
    pub vertical_label: bool,
    pub alternate_color_first: bool,
    pub known_rune: bool,
    pub show_combined: bool,
}

/// `struct term_win` (`ui-term.h:39-58`). Row/cell storage follows the C's
/// row-major arrays; `next` is an owned saved-screen link.
#[derive(Clone, Debug, Default)]
pub struct TermWin {
    pub cu: bool,
    pub cv: bool,
    pub cx: i32,
    pub cy: i32,
    pub cnx: i32,
    pub cny: i32,
    pub a: Vec<Vec<i32>>,
    pub c: Vec<Vec<Wchar>>,
    pub va: Vec<i32>,
    pub vc: Vec<Wchar>,
    pub ta: Vec<Vec<i32>>,
    pub tc: Vec<Vec<Wchar>>,
    pub vta: Vec<i32>,
    pub vtc: Vec<Wchar>,
    pub next: Option<Box<TermWin>>,
}

/// A slot in the interface's virtual terminal storage.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TerminalId(pub usize);

/// Per-frontend ownership of `angband_term[]` and the active `Term`.
#[derive(Debug, Default)]
pub struct Terminals {
    pub windows: [Option<Box<Term>>; ANGBAND_TERM_MAX],
    pub active: Option<TerminalId>,
}

/// `struct term` (`ui-term.h:161-235`). Hook order is the C's.
#[derive(Clone, Debug, Default)]
pub struct Term {
    pub user: Option<HostDataId>,
    pub data: Option<HostDataId>,
    pub user_flag: bool,
    pub data_flag: bool,
    pub active_flag: bool,
    pub mapped_flag: bool,
    pub total_erase: bool,
    pub fixed_shape: bool,
    pub icky_corner: bool,
    pub soft_cursor: bool,
    pub always_pict: bool,
    pub higher_pict: bool,
    pub always_text: bool,
    pub xtra_clear: bool,
    pub never_bored: bool,
    pub never_frosh: bool,
    pub sidebar_mode: i32,
    pub complex_input: bool,
    pub key_queue: Vec<UiEvent>,
    pub key_head: u16,
    pub key_tail: u16,
    pub key_xtra: u16,
    pub key_size: u16,
    pub wid: i32,
    pub hgt: i32,
    pub y1: i32,
    pub y2: i32,
    pub x1: Vec<i32>,
    pub x2: Vec<i32>,
    pub offset_x: i32,
    pub offset_y: i32,
    pub old: Option<Box<TermWin>>,
    pub scr: Option<Box<TermWin>>,
    pub tmp: Option<Box<TermWin>>,
    pub mem: Option<Box<TermWin>>,
    pub saved: u8,
    pub init_hook: Option<fn(Option<&mut Term>)>,
    pub nuke_hook: Option<fn(Option<&mut Term>)>,
    pub xtra_hook: Option<fn(i32, i32) -> Errr>,
    pub curs_hook: Option<fn(i32, i32) -> Errr>,
    pub bigcurs_hook: Option<fn(i32, i32) -> Errr>,
    pub wipe_hook: Option<fn(i32, i32, i32) -> Errr>,
    pub text_hook: Option<fn(i32, i32, i32, i32, Option<&[Wchar]>) -> Errr>,
    pub pict_hook: Option<
        fn(
            i32,
            i32,
            i32,
            Option<&[i32]>,
            Option<&[Wchar]>,
            Option<&[i32]>,
            Option<&[Wchar]>,
        ) -> Errr,
    >,
    pub view_map_hook: Option<fn(Option<&mut Term>)>,
    pub dblh_hook: Option<fn(i32, Wchar) -> i32>,
}

/// `struct prefs_data` (`ui-prefs.h:50-57`).
#[derive(Clone, Debug, Default)]
pub struct PrefsData {
    pub bypass: bool,
    pub keymap_buffer: [Keypress; KEYMAP_ACTION_MAX],
    pub user: bool,
    pub loaded_window_flag: [bool; ANGBAND_TERM_MAX],
    pub window_flags: [u32; ANGBAND_TERM_MAX],
}

/// `struct ui_monster_category` (`ui-knowledge.h:43-50`).
#[derive(Clone, Debug, Default)]
pub struct UiMonsterCategory {
    pub next: Option<Box<UiMonsterCategory>>,
    pub name: Option<String>,
    pub inc_bases: Vec<MonsterBaseId>,
    pub inc_flags: [Bitflag; RF_SIZE],
    pub n_inc_bases: i32,
    pub max_inc_bases: i32,
    pub include_fully_known: bool,
    pub include_not_fully_known: bool,
}

/// `struct ui_knowledge_parse_state` (`ui-knowledge.h:51-53`).
#[derive(Clone, Debug, Default)]
pub struct UiKnowledgeParseState {
    pub categories: Option<Box<UiMonsterCategory>>,
}
