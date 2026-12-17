#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Drop permissions
/// Port of `src/z-file.c:safe_setuid_drop:77-92`.
pub fn safe_setuid_drop() {
    todo!()
}
/// Grab permissions
/// Port of `src/z-file.c:safe_setuid_grab:98-113`.
pub fn safe_setuid_grab() {
    todo!()
}
/// Create a new path string by appending a 'leaf' to 'base'.
///
/// On Unixes, we convert a tidle at the beginning of a basename to mean the
/// directory, complicating things a little, but better now than later.
/// Port of `src/z-file.c:path_build:176-219`.
pub fn path_build(
    buf: &mut [u8],
    len: usize,
    base: Option<&std::ffi::CStr>,
    leaf: Option<&std::ffi::CStr>,
) -> usize {
    todo!()
}
/// Converts path_in to an absolute path without redundant path separators.
///
/// \param buf is the buffer to hold the result. If len is greater than zero,
/// it will always be null terminated. buf may be NULL if len is zero.
/// \param len is the size of the buffer.
/// \param path_in is the null-terminated string with the path to normalize.
/// \param trailing_sep will, if true, cause the normalized path to have a
/// trailing path separator if it does not already have one.
/// \param req_len if not NULL, will be dereferenced and set to the required
/// buffer size needed to compute the normalized result or to zero
/// if it was not possible to compute the normalized result.
/// \param root_len if not NULL, will be dereferenced and set to the length
/// of the root portion (the part that will always remain after repeatedly
/// going up the directory tree) of the path or to zero if it was not possible
/// to compute the normalized result.
/// \return zero if the normalization operation succeeded and the untruncated
/// result was stored in buf.  Returns 1 if the normalized result was
/// truncated.  Returns 2 if the normalized result could not be determined.
///
/// On Unixes, deals with a leading tilde to represent a home directory.
/// Port of `src/z-file.c:path_normalize:221-775`.
pub fn path_normalize(
    buf: &mut [u8],
    len: usize,
    path_in: Option<&std::ffi::CStr>,
    trailing_sep: bool,
    req_len: Option<&mut usize>,
    root_len: Option<&mut usize>,
) -> i32 {
    todo!()
}
/// Return the index of the filename in a path, using PATH_SEPC. If no path
/// separator is found, return 0.
/// Port of `src/z-file.c:path_filename_index:781-794`.
pub fn path_filename_index(path: Option<&std::ffi::CStr>) -> usize {
    todo!()
}
/// Delete file 'fname'.
/// Port of `src/z-file.c:file_delete:837-845`.
pub fn file_delete(fname: Option<&std::ffi::CStr>) -> bool {
    todo!()
}
/// Move file 'fname' to 'newname'.
/// Port of `src/z-file.c:file_move:850-860`.
pub fn file_move(fname: Option<&std::ffi::CStr>, newname: Option<&std::ffi::CStr>) -> bool {
    todo!()
}
/// Returns true if `fname` exists (and is a file), false otherwise.
/// Port of `src/z-file.c:file_exists:869-873`.
pub fn file_exists(fname: Option<&std::ffi::CStr>) -> bool {
    todo!()
}
/// Set filename to a new filename based on an existing filename, using
/// the specified file extension.  Make it shorter than the specified
/// maximum length.  Resulting filename doesn't usually exist yet.
/// Port of `src/z-file.c:file_get_savefile:909-930`.
pub fn file_get_savefile(
    rng: &mut crate::types::state::Rng,
    filename: &mut [u8],
    max: usize,
    base: Option<&std::ffi::CStr>,
    ext: Option<&std::ffi::CStr>,
) {
    todo!()
}
/// Set filename to a new filename based on an existing filename, using
/// the specified file extension.  Make it shorter than the specified
/// maximum length.
/// Port of `src/z-file.c:file_get_tempfile:937-947`.
pub fn file_get_tempfile(
    filename: &mut [u8],
    max: usize,
    base: Option<&std::ffi::CStr>,
    ext: Option<&std::ffi::CStr>,
) {
    todo!()
}
/// Return true if first is newer than second, false otherwise.
/// Port of `src/z-file.c:file_newer:952-968`.
pub fn file_newer(first: Option<&std::ffi::CStr>, second: Option<&std::ffi::CStr>) -> bool {
    todo!()
}
/// Open file 'fname', in mode 'mode', with filetype 'ftype'.
/// Returns file handle or NULL.
/// Port of `src/z-file.c:file_open:981-1030`.
pub fn file_open(
    fname: Option<&std::ffi::CStr>,
    mode: crate::types::state::OpaqueFileMode,
    ftype: crate::types::state::OpaqueFileType,
) -> Option<&mut crate::types::state::OpaqueAngFile> {
    todo!()
}
/// Close file handle 'f'.
/// Port of `src/z-file.c:file_close:1036-1045`.
pub fn file_close(f: Option<&mut crate::types::state::OpaqueAngFile>) -> bool {
    todo!()
}
/// Lock a file using POSIX locks, on platforms where this is supported.
/// Port of `src/z-file.c:file_lock:1054-1065`.
pub fn file_lock(f: Option<&mut crate::types::state::OpaqueAngFile>) {
    todo!()
}
/// Unlock a file locked using file_lock().
/// Port of `src/z-file.c:file_unlock:1070-1081`.
pub fn file_unlock(f: Option<&mut crate::types::state::OpaqueAngFile>) {
    todo!()
}
/// Seek to location 'pos' in file 'f'.
/// Port of `src/z-file.c:file_skip:1089-1092`.
pub fn file_skip(f: Option<&mut crate::types::state::OpaqueAngFile>, bytes: i32) -> bool {
    todo!()
}
/// Read a single, 8-bit character from file 'f'.
/// Port of `src/z-file.c:file_readc:1097-1106`.
pub fn file_readc(f: Option<&mut crate::types::state::OpaqueAngFile>, b: Option<&mut u8>) -> bool {
    todo!()
}
/// Write a single, 8-bit character 'b' to file 'f'.
/// Port of `src/z-file.c:file_writec:1111-1114`.
pub fn file_writec(f: Option<&mut crate::types::state::OpaqueAngFile>, b: u8) -> bool {
    todo!()
}
/// Read 'n' bytes from file 'f' into array 'buf'.
/// Port of `src/z-file.c:file_read:1119-1127`.
pub fn file_read(
    f: Option<&mut crate::types::state::OpaqueAngFile>,
    buf: &mut [u8],
    n: usize,
) -> i32 {
    todo!()
}
/// Append 'n' bytes of array 'buf' to file 'f'.
/// Port of `src/z-file.c:file_write:1132-1135`.
pub fn file_write(
    f: Option<&mut crate::types::state::OpaqueAngFile>,
    buf: &[u8],
    n: usize,
) -> bool {
    todo!()
}
/// Get a line of text from the file represented by `f`, placing it into `buf`
/// to a maximum length of `n`.
///
/// This expands tabs, replaces non-printables with '?', and deals with differing
/// line endings.
///
/// Returns true when data is returned; false otherwise.
/// Port of `src/z-file.c:file_getl:1149-1202`.
pub fn file_getl(
    f: Option<&mut crate::types::state::OpaqueAngFile>,
    buf: &mut [u8],
    len: usize,
) -> bool {
    todo!()
}
/// Append a line of text 'buf' to the end of file 'f', using system-dependent
/// line ending.
/// Port of `src/z-file.c:file_put:1208-1211`.
pub fn file_put(
    f: Option<&mut crate::types::state::OpaqueAngFile>,
    buf: Option<&std::ffi::CStr>,
) -> bool {
    todo!()
}
/// Append a formatted line of text to the end of file 'f'.
///
/// file_putf() is the ellipsis version. Most file output will call this
/// version. It calls file_vputf() to do the real work. It returns true
/// if the write was successful and false otherwise.
/// Port of `src/z-file.c:file_putf:1225-1237`.
pub fn file_putf(
    f: Option<&mut crate::types::state::OpaqueAngFile>,
    fmt: Option<&std::ffi::CStr>,
    args: &[crate::types::state::VariadicArg],
) -> bool {
    todo!()
}
/// Append a formatted line of text to the end of file 'f'.
///
/// file_vputf() is the va_list version. It returns true if the write was
/// successful and false otherwise.
/// Port of `src/z-file.c:file_vputf:1245-1253`.
pub fn file_vputf(
    f: Option<&mut crate::types::state::OpaqueAngFile>,
    fmt: Option<&std::ffi::CStr>,
    vp: Option<&mut crate::types::state::VaList>,
) -> bool {
    todo!()
}
/// Return whether or not a directory exists.
/// Port of `src/z-file.c:dir_exists:1256-1269`.
pub fn dir_exists(path: Option<&std::ffi::CStr>) -> bool {
    todo!()
}
/// Create's the given directory, creating intermediate directories if
/// needed and possible. Returns whether or not the directory was created
/// successfully.
/// Port of `src/z-file.c:dir_create:1272-1312`.
pub fn dir_create(path: Option<&std::ffi::CStr>) -> bool {
    todo!()
}
/// Opens a directory handle.
///
/// `dirname` must be a system-specific pathname to the directory
/// you want scanned.
///
/// Returns a valid directory handle on success, NULL otherwise.
/// Port of `src/z-file.c:my_dopen:1439-1462`.
pub fn my_dopen(
    dirname: Option<&std::ffi::CStr>,
) -> Option<&mut crate::types::state::OpaqueAngDir> {
    todo!()
}
/// Alter whether a directory handle will return directories from my_dread().
///
/// \param dir is the handle to change.
/// \param newval is the new value for whether or not to skip directories
/// in the results from my_dread().
/// \return the old value for whether or not to skip directories in the results
/// from my_dread().
///
/// Calls to my_dread() on a directory handle which has not been modified with
/// this function will not return directories.
/// Port of `src/z-file.c:alter_ang_dir_only_files:1464-1470`.
pub fn alter_ang_dir_only_files(
    dir: Option<&mut crate::types::state::OpaqueAngDir>,
    newval: bool,
) -> bool {
    todo!()
}
/// Reads a directory entry.
///
/// `dir` must point to a directory handle previously returned by my_dopen().
/// `fname` must be a pointer to a writeable chunk of memory `len` long.
///
/// Returns true on successful reading, false otherwise.
/// (false generally indicates that there are no more files to be read.)
/// Port of `src/z-file.c:my_dread:1472-1503`.
pub fn my_dread(
    dir: Option<&mut crate::types::state::OpaqueAngDir>,
    fname: &mut [u8],
    len: usize,
) -> bool {
    todo!()
}
/// Close a directory handle.
/// Port of `src/z-file.c:my_dclose:1505-1514`.
pub fn my_dclose(dir: Option<&mut crate::types::state::OpaqueAngDir>) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
