#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use std::ffi::CString;

/// Directories resolved by `init_file_paths` (src/init.c:311-400).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Paths {
    pub gamedata: CString,
    pub customize: CString,
    pub help: CString,
    pub screens: CString,
    pub fonts: CString,
    pub tiles: CString,
    pub sounds: CString,
    pub icons: CString,
    pub user: CString,
    pub save: CString,
    pub panic: CString,
    pub scores: CString,
    pub archive: CString,
}
