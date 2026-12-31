//! Savefile constants and directional codec state types (`savefile.h` at the pin).

pub const FINISHED_CODE: u8 = 255;
pub const ITEM_VERSION: u8 = 5;
pub const EGO_ART_KNOWN: u32 = 0xffff_ffff;

/// Per-operation state corresponding to `savefile.c:159-164`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SaveCodecState {
    pub buffer: Vec<u8>,
    pub buffer_pos: u32,
    pub buffer_check: u32,
}

/// File-provided widths for later object records (`load.c:74-79`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ObjectMemoryWidths {
    pub flag_bytes: u8,
    pub modifiers: u8,
    pub elements: u8,
    pub brands: u8,
    pub slays: u8,
    pub curses: u8,
}

/// Reader-only compatibility state is kept here rather than in `load.c` statics.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SaveReader {
    pub codec: SaveCodecState,
    pub object_memory: ObjectMemoryWidths,
    pub mflag_size: u8,
}

/// Writer state is directional by construction (ARCHITECTURE §7).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SaveWriter {
    pub codec: SaveCodecState,
}
