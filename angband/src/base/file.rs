#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]
//! File and directory handling (`z-file.c`, `z-file.h`) for the Unix build the oracle
//! is: the `#ifdef WINDOWS` branches and the non-Unix fallbacks are not ported
//! (GOALS D11).
//!
//! The C library facilities the engine crate cannot reach (`getpwnam`, `getpwuid`,
//! `getuid`, `setegid`, `getgid`; no `unsafe`, no dependencies) are the [`Host`] a
//! frontend supplies; [`StdHost`] answers the user lookups from `/etc/passwd` and
//! `/proc/self` for the tests and the headless driver. `file_open_hook` is the
//! host's `file_opened`. A file is a buffered [`AngFile`]; `fcntl` record locks
//! become `File::lock` and `File::lock_shared` (advisory whole-file locks).

use crate::base::form::{strnfcat, strnfmt, vstrnfmt, FormatArgs};
use crate::base::rand::rand_simple;
use crate::base::util::{prefix, quit, suffix, Log, Quit};
use crate::types::state::{Rng, VariadicArg};
use std::ffi::{CStr, CString, OsStr};
use std::fs::{File, OpenOptions};
use std::io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::path::Path;

/// `PATH_SEP` and `PATH_SEPC` (`z-file.h:PATH_SEP`).
pub const PATH_SEP: &CStr = c"/";
pub const PATH_SEPC: u8 = b'/';

/// `file_mode` (`z-file.h:114-119`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileMode {
    /// `MODE_WRITE`: overwrite the current contents of the file.
    Write,
    /// `MODE_READ`: read-only access.
    Read,
    /// `MODE_APPEND`: write-only access that does not overwrite the contents.
    Append,
}

/// `file_type` (`z-file.h:124-130`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileType {
    Text = 1,
    Save,
    Raw,
    Html,
}

/// What the C library gives `z-file.c` that `std` does not: the user database and the
/// process's group ids (`getpwnam`, `getpwuid(getuid())`, `getgid`, `setegid`,
/// `player_egid`), and the platform's `file_open_hook`. The defaults are the C's
/// NULL hook and an installation without `SETGID`, which is the oracle's default
/// build.
pub trait Host {
    /// `getpwnam(name)->pw_dir`, or with `None` `getpwuid(getuid())->pw_dir`. `None`
    /// is a NULL `passwd` or a NULL `pw_dir`.
    fn home_directory(&self, user: Option<&CStr>) -> Option<CString>;

    /// Whether the game is built `SETGID` (`z-file.c:79,100`).
    fn setgid_installed(&self) -> bool {
        false
    }

    /// `getgid()`.
    fn getgid(&self) -> i32 {
        0
    }

    /// `setegid(gid)` (or `setresgid(-1, gid, -1)`): true if it worked.
    fn setegid(&mut self, gid: i32) -> bool {
        true
    }

    /// The `player_egid` global of `z-file.c:69`.
    fn player_egid(&self) -> i32 {
        0
    }

    /// `file_open_hook(path, ftype)` (`z-file.c:966`), called for a file opened
    /// for writing or appending.
    fn file_opened(&mut self, path: &CStr, ftype: FileType) {}
}

/// A [`Host`] for the process: users come from `/etc/passwd` (not NSS, so no LDAP or
/// network users), the current user from the owner of `/proc/self`'s `Uid:` line.
/// It never changes a group id.
#[derive(Clone, Copy, Debug, Default)]
pub struct StdHost;

/// A line of `/etc/passwd`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Passwd {
    pub name: CString,
    pub uid: u32,
    pub dir: CString,
}

impl StdHost {
    /// The real user id of this process (`getuid()`).
    pub fn getuid() -> Option<u32> {
        let status = std::fs::read_to_string("/proc/self/status").ok()?;
        let line = status.lines().find(|line| line.starts_with("Uid:"))?;
        line.split_whitespace().nth(1)?.parse().ok()
    }

    fn entries() -> Vec<Passwd> {
        let Ok(text) = std::fs::read("/etc/passwd") else {
            return Vec::new();
        };
        text.split(|&b| b == b'\n')
            .filter_map(|line| {
                let fields: Vec<&[u8]> = line.split(|&b| b == b':').collect();
                if fields.len() < 6 {
                    return None;
                }
                Some(Passwd {
                    name: CString::new(fields[0]).ok()?,
                    uid: std::str::from_utf8(fields[2]).ok()?.parse().ok()?,
                    dir: CString::new(fields[5]).ok()?,
                })
            })
            .collect()
    }

    /// `getpwnam(name)`.
    pub fn getpwnam(name: &CStr) -> Option<Passwd> {
        Self::entries()
            .into_iter()
            .find(|entry| entry.name.as_c_str() == name)
    }

    /// `getpwuid(getuid())`.
    pub fn getpwuid_self() -> Option<Passwd> {
        let uid = Self::getuid()?;
        Self::entries().into_iter().find(|entry| entry.uid == uid)
    }
}

impl Host for StdHost {
    fn home_directory(&self, user: Option<&CStr>) -> Option<CString> {
        let entry = match user {
            Some(name) => Self::getpwnam(name),
            None => Self::getpwuid_self(),
        }?;
        // a NULL or empty pw_dir is "not available"
        Some(entry.dir).filter(|dir| !dir.as_bytes().is_empty())
    }
}

/// Drop permissions
///
/// `None` is success; a failure is the `quit` outcome the C exits with.
/// Port of `src/z-file.c:safe_setuid_drop:77-92`.
pub fn safe_setuid_drop(host: &mut dyn Host, log: &mut dyn Log) -> Option<Quit> {
    if host.setgid_installed() {
        let gid = host.getgid();
        if !host.setegid(gid) {
            return Some(quit(
                log,
                Some(c"setegid(): cannot drop permissions correctly!"),
            ));
        }
    }
    None
}

/// Grab permissions
/// Port of `src/z-file.c:safe_setuid_grab:98-113`.
pub fn safe_setuid_grab(host: &mut dyn Host, log: &mut dyn Log) -> Option<Quit> {
    if host.setgid_installed() {
        let gid = host.player_egid();
        if !host.setegid(gid) {
            return Some(quit(
                log,
                Some(c"setegid(): cannot grab permissions correctly!"),
            ));
        }
    }
    None
}

/// `buf[..]` as the C string it holds (to its NUL, or the whole slice).
fn text(buf: &[u8]) -> &[u8] {
    &buf[..buf.iter().position(|&b| b == 0).unwrap_or(buf.len())]
}

/// `my_strcpy(buf, file, 1024)`: the path the system sees, cut to 1023 bytes
/// (`z-file.c:path_parse:121-125`; "apply special system-specific processing before
/// dealing with a filename", which is none on Unix).
fn path_parse(file: &CStr) -> Vec<u8> {
    let bytes = file.to_bytes();
    bytes[..bytes.len().min(1023)].to_vec()
}

fn os_path(bytes: &[u8]) -> &Path {
    Path::new(OsStr::from_bytes(bytes))
}

fn path_process(host: &dyn Host, buf: &mut [u8], len: usize, cur_len: &mut usize, path: &CStr) {
    let path_bytes = path.to_bytes();

    // Home directory on Unixes
    if path_bytes.first() == Some(&b'~') {
        let mut username = &path_bytes[1..];
        let user_buffer;

        // Look for non-user portion of the file
        let s = username.iter().position(|&b| b == PATH_SEPC);
        if let Some(s) = s {
            // Keep username a decent length
            if s >= 128 {
                return;
            }

            user_buffer = username[..s].to_vec();
            username = &user_buffer;
        }

        // Look up a user (or "current" user)
        let user = CString::new(username).expect("a path holds no NUL");
        let home = host.home_directory(if username.is_empty() {
            None
        } else {
            Some(&user)
        });
        let Some(home) = home else {
            return;
        };

        // Copy across
        strnfcat(
            buf,
            len,
            cur_len,
            Some(c"%s%s"),
            &[
                VariadicArg::Text(home),
                VariadicArg::Text(PATH_SEP.to_owned()),
            ],
        );
        if let Some(s) = s {
            let rest = CString::new(&path_bytes[1 + s + PATH_SEP.to_bytes().len()..])
                .expect("a path holds no NUL");
            strnfcat(buf, len, cur_len, Some(c"%s"), &[VariadicArg::Text(rest)]);
        }
    } else {
        strnfcat(
            buf,
            len,
            cur_len,
            Some(c"%s"),
            &[VariadicArg::Text(path.to_owned())],
        );
    }
}

/// Create a new path string by appending a 'leaf' to 'base'.
///
/// On Unixes, we convert a tidle at the beginning of a basename to mean the
/// directory, complicating things a little, but better now than later.
/// Port of `src/z-file.c:path_build:176-219`.
pub fn path_build(
    host: &dyn Host,
    buf: &mut [u8],
    len: usize,
    base: Option<&CStr>,
    leaf: Option<&CStr>,
) -> usize {
    let mut cur_len = 0;

    buf[0] = 0;

    let leaf = match leaf {
        Some(leaf) if !leaf.to_bytes().is_empty() => leaf,
        _ => {
            if let Some(base) = base {
                if !base.to_bytes().is_empty() {
                    path_process(host, buf, len, &mut cur_len, base);
                }
            }

            return cur_len;
        }
    };

    // If the leafname starts with the separator, or with the tilde (on Unix), or
    // there's no base path, we use the leafname only.
    let starts_with_separator = base.is_none_or(|base| base.to_bytes().is_empty())
        || prefix(leaf, PATH_SEP)
        || leaf.to_bytes()[0] == b'~';
    if starts_with_separator {
        path_process(host, buf, len, &mut cur_len, leaf);
        return cur_len;
    }

    // There is both a relative leafname and a base path from which it is relative
    let base = base.expect("a base path was checked above");
    path_process(host, buf, len, &mut cur_len, base);

    if !suffix(base, PATH_SEP) {
        // Append separator if it isn't already in the string.
        strnfcat(
            buf,
            len,
            &mut cur_len,
            Some(c"%s"),
            &[VariadicArg::Text(PATH_SEP.to_owned())],
        );
    }

    path_process(host, buf, len, &mut cur_len, leaf);

    cur_len
}

/// The input path's byte at `i`, the terminator past its end.
fn at(path: &[u8], i: usize) -> u8 {
    path.get(i).copied().unwrap_or(0)
}

/// `ABNORMAL_RETURN` of `path_normalize`.
fn path_normalize_abnormal(
    buf: &mut [u8],
    len: usize,
    req_len: Option<&mut usize>,
    root_len: Option<&mut usize>,
) -> i32 {
    if len > 0 {
        buf[0] = 0;
    }
    if let Some(req_len) = req_len {
        *req_len = 0;
    }
    if let Some(root_len) = root_len {
        *root_len = 0;
    }
    2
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
    host: &dyn Host,
    buf: &mut [u8],
    len: usize,
    path_in: &CStr,
    trailing_sep: bool,
    req_len: Option<&mut usize>,
    root_len: Option<&mut usize>,
) -> i32 {
    let path_in = path_in.to_bytes();
    let mut oidx_high = 0usize;
    let mut oidx;
    let mut iidx;

    // The Unix branch (`#elif defined(UNIX)`).
    if at(path_in, 0) != PATH_SEPC {
        // Input path is relative to the current working directory or in a user's
        // home directory.
        if at(path_in, 0) == b'~' {
            // It's in a user's home directory.
            let home;

            if at(path_in, 1) == 0 || at(path_in, 1) == PATH_SEPC {
                // It's not qualified by a user name, use the current user.
                home = host.home_directory(None);
                iidx = 1;
            } else {
                let s = path_in[1..]
                    .iter()
                    .position(|&b| b == PATH_SEPC)
                    .map(|p| p + 1);

                if let Some(s) = s {
                    let nlen = s;
                    let work = CString::new(&path_in[1..nlen]).expect("a path holds no NUL");
                    home = host.home_directory(Some(&work));
                    iidx = nlen;
                } else {
                    let work = CString::new(&path_in[1..]).expect("a path holds no NUL");
                    home = host.home_directory(Some(&work));
                    iidx = path_in.len();
                }
            }
            // If that user's directory isn't available or it begins with '~', give up.
            let Some(home) = home.filter(|home| home.to_bytes().first() != Some(&b'~')) else {
                return path_normalize_abnormal(buf, len, req_len, root_len);
            };
            // Process the user's directory through path_normalize() to guarantee that
            // it is normalized.
            let result = path_normalize(
                host,
                buf,
                len,
                &home,
                at(path_in, iidx) != 0,
                Some(&mut oidx_high),
                None,
            );
            if (result != 0 && result != 1) || oidx_high <= 1 {
                return path_normalize_abnormal(buf, len, req_len, root_len);
            }
            // Backup over the trailing null.
            oidx = oidx_high - 1;
            // Skip the '/' in the input since it's already been passed to the output.
            if at(path_in, iidx) != 0 {
                assert!(at(path_in, iidx) == PATH_SEPC);
                iidx += 1;
            }
        } else {
            // It's relative to the current working directory. Put the current working
            // directory at the start of the output.
            let work = match std::env::current_dir() {
                Ok(work) => work.into_os_string().into_vec_bytes(),
                // getcwd() failed with an error other than ERANGE (the buffer is
                // grown here): give up.
                Err(_) => return path_normalize_abnormal(buf, len, req_len, root_len),
            };
            // getcwd() is supposed to return an absolute path name. Process it through
            // path_normalize() in case it doesn't exclude having redundant path
            // separators or things like "/./" or "/../" in it.
            if work.first() != Some(&PATH_SEPC) {
                // Got a relative path.  Give up.
                return path_normalize_abnormal(buf, len, req_len, root_len);
            }
            let Ok(work) = CString::new(work) else {
                return path_normalize_abnormal(buf, len, req_len, root_len);
            };
            let result = path_normalize(
                host,
                buf,
                len,
                &work,
                at(path_in, 0) != 0,
                Some(&mut oidx_high),
                None,
            );
            if (result != 0 && result != 1) || oidx_high <= 1 {
                return path_normalize_abnormal(buf, len, req_len, root_len);
            }
            // Backup over the trailing null.
            oidx = oidx_high - 1;
            iidx = 0;
        }
    } else {
        // Copy the leading path separator.
        if len != 0 {
            buf[0] = PATH_SEPC;
        }
        oidx = 1;
        iidx = 1;
    }
    let root_size = 1;

    loop {
        if at(path_in, iidx) == 0 {
            break;
        }
        // The output path generated so far should end with a path separator, unless it
        // was necessary to truncate the result.
        assert!((oidx <= len && oidx > 0 && buf[oidx - 1] == PATH_SEPC) || oidx >= len);
        if at(path_in, iidx) == PATH_SEPC {
            // Strip redundant path separator.
            iidx += 1;
            continue;
        }
        if at(path_in, iidx) == b'.' {
            if at(path_in, iidx + 1) == 0 {
                // Trailing, PATH_SEPC + "." strips off the PATH_SEPC, if possible.
                if oidx > root_size {
                    // Remember what the size was before removing the path separator
                    // since that can affect the length of the buffer needed to for the
                    // normalization.
                    oidx_high = oidx.max(oidx_high);
                    oidx -= 1;
                    iidx += 1;
                }
                break;
            }
            if at(path_in, iidx + 1) == PATH_SEPC {
                // Interstitial PATH_SEPC + "." + PATH_SEPC turns into PATH_SEPC which
                // has already been transferred to the output.
                iidx += 2;
                continue;
            }
            if at(path_in, iidx + 1) == b'.'
                && (at(path_in, iidx + 2) == 0 || at(path_in, iidx + 2) == PATH_SEPC)
            {
                // Trailing or interstitial PATH_SEPC + ".." + PATH_SEPC removes the
                // last path component (if already at the root of the path, remain
                // there).  In this implementation, don't try to remove that component
                // if have already exceeded the size of the output buffer.
                if oidx > root_size && oidx <= len {
                    // Remember what the size was before removing the last component
                    // since that can influence what buffer size is needed to do the
                    // normalization with this implementation.
                    oidx_high = oidx.max(oidx_high);
                    // Back over the trailing path separator already in the output buffer.
                    oidx -= 1;
                    // Remove the last path component.  Leaving a trailing separator.
                    loop {
                        assert!(oidx > 0);
                        if buf[oidx - 1] == PATH_SEPC {
                            break;
                        }
                        oidx -= 1;
                    }
                }
                if at(path_in, iidx + 2) == 0 {
                    // Since ".." is at the end of the path, remove the trailing
                    // separator, unless that would cut into the root portion.
                    if oidx > root_size {
                        oidx -= 1;
                        // Leave at the end of the string for handling of trailing_sep.
                        iidx += 2;
                    }
                    break;
                }
                // Skip over the ".." + PATH_SEPC.
                iidx += 3;
                continue;
            }
        }

        // Copy up to and including the next path separator or the end, whichever
        // comes first.
        loop {
            if at(path_in, iidx) == 0 {
                break;
            }
            if at(path_in, iidx) == PATH_SEPC {
                if oidx < len {
                    buf[oidx] = path_in[iidx];
                }
                oidx += 1;
                iidx += 1;
                break;
            }
            if oidx < len {
                buf[oidx] = path_in[iidx];
            }
            oidx += 1;
            iidx += 1;
        }
    }

    // Add trailing path separator if requested, needed, and there's room.
    if trailing_sep {
        // The input doesn't end in a path separator so the output so far won't have
        // one at the end as well.
        if iidx == 0 || at(path_in, iidx - 1) != PATH_SEPC {
            if oidx < len {
                buf[oidx] = PATH_SEPC;
            }
            oidx += 1;
        }
    }

    // Guarantee null termination if len is greater than zero.
    let result = if oidx < len {
        buf[oidx] = 0;
        0
    } else {
        if len > 0 {
            buf[len - 1] = 0;
        }
        1
    };
    oidx += 1;

    if let Some(req_len) = req_len {
        *req_len = oidx.max(oidx_high);
    }
    if let Some(root_len) = root_len {
        *root_len = root_size;
    }

    result
}

/// `OsString` to its bytes (Unix).
trait IntoVecBytes {
    fn into_vec_bytes(self) -> Vec<u8>;
}

impl IntoVecBytes for std::ffi::OsString {
    fn into_vec_bytes(self) -> Vec<u8> {
        std::os::unix::ffi::OsStringExt::into_vec(self)
    }
}

/// Return the index of the filename in a path, using PATH_SEPC. If no path
/// separator is found, return 0.
/// Port of `src/z-file.c:path_filename_index:781-794`.
pub fn path_filename_index(path: &CStr) -> usize {
    let path = path.to_bytes();

    if path.is_empty() {
        return 0;
    }

    for i in (0..path.len()).rev() {
        if path[i] == PATH_SEPC {
            return i + 1;
        }
    }

    0
}

// ---------------------------------------------------------------------------
// File-handling API
// ---------------------------------------------------------------------------

/// Delete file 'fname'.
/// Port of `src/z-file.c:file_delete:837-845`.
pub fn file_delete(fname: &CStr) -> bool {
    // Get the system-specific paths
    let buf = path_parse(fname);

    // `remove()`: a file, or an empty directory
    let path = os_path(&buf);
    std::fs::remove_file(path).is_ok() || std::fs::remove_dir(path).is_ok()
}

/// Move file 'fname' to 'newname'.
/// Port of `src/z-file.c:file_move:850-860`.
pub fn file_move(fname: &CStr, newname: &CStr) -> bool {
    // Get the system-specific paths
    let buf = path_parse(fname);
    let aux = path_parse(newname);

    std::fs::rename(os_path(&buf), os_path(&aux)).is_ok()
}

/// Decide whether a file exists or not (`stat` succeeds: a directory counts).
/// Port of `src/z-file.c:file_exists:869-873`.
pub fn file_exists(fname: &CStr) -> bool {
    std::fs::metadata(os_path(fname.to_bytes())).is_ok()
}

/// Set filename to a new filename based on an existing filename, using
/// the specified file extension.  Make it shorter than the specified
/// maximum length.  Resulting filename doesn't usually exist yet.
/// Port of `src/z-file.c:file_get_savefile:909-930`.
pub fn file_get_savefile(rng: &mut Rng, filename: &mut [u8], max: usize, base: &CStr, ext: &CStr) {
    let mut count = 0u32;

    let text = |s: &CStr| VariadicArg::Text(s.to_owned());
    strnfmt(
        filename,
        max,
        Some(c"%s%lu.%s"),
        &[
            text(base),
            VariadicArg::Unsigned(u64::from(rand_simple(rng, 1000000))),
            text(ext),
        ],
    );
    while file_exists(CStr::from_bytes_until_nul(filename).expect("a terminated name")) && {
        count += 1;
        count - 1 < 100
    } {
        strnfmt(
            filename,
            max,
            Some(c"%s%lu%u.%s"),
            &[
                text(base),
                VariadicArg::Unsigned(u64::from(rand_simple(rng, 1000000))),
                VariadicArg::Unsigned(u64::from(count)),
                text(ext),
            ],
        );
    }
}

/// Set filename to a new filename based on an existing filename, using
/// the specified file extension.  Make it shorter than the specified
/// maximum length.
/// Port of `src/z-file.c:file_get_tempfile:937-947`.
pub fn file_get_tempfile(filename: &mut [u8], max: usize, base: &CStr, ext: &CStr) {
    strnfmt(
        filename,
        max,
        Some(c"%s.%s"),
        &[
            VariadicArg::Text(base.to_owned()),
            VariadicArg::Text(ext.to_owned()),
        ],
    );
}

/// Return true if first is newer than second, false otherwise.
/// Port of `src/z-file.c:file_newer:952-968`.
pub fn file_newer(first: &CStr, second: &CStr) -> bool {
    // If the first doesn't exist, the first is not newer.
    let Ok(stat1) = std::fs::metadata(os_path(first.to_bytes())) else {
        return false;
    };

    // If the second doesn't exist, the first is always newer.
    let Ok(stat2) = std::fs::metadata(os_path(second.to_bytes())) else {
        return true;
    };

    // Compare modification times (`st_mtime`: whole seconds).
    stat1.mtime() > stat2.mtime()
}

// ---------------------------------------------------------------------------
// File-handle functions
// ---------------------------------------------------------------------------

enum Handle {
    Reader(BufReader<File>),
    Writer(BufWriter<File>),
}

/// `struct ang_file` (`z-file.c:ang_file:817-822`): the open file, the path it was
/// opened with and its mode.
pub struct AngFile {
    fh: Handle,
    fname: CString,
    mode: FileMode,
}

impl AngFile {
    /// `f->fname`: the path as the system saw it.
    pub fn fname(&self) -> &CStr {
        &self.fname
    }

    /// `f->mode`.
    pub fn mode(&self) -> FileMode {
        self.mode
    }

    fn file(&self) -> &File {
        match &self.fh {
            Handle::Reader(reader) => reader.get_ref(),
            Handle::Writer(writer) => writer.get_ref(),
        }
    }
}

impl std::fmt::Debug for AngFile {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AngFile")
            .field("fname", &self.fname)
            .field("mode", &self.mode)
            .finish()
    }
}

/// Open file 'fname', in mode 'mode', with filetype 'ftype'.
/// Returns file handle or NULL.
///
/// A file opened for appending is write-only here; the C's `"a+"` also reads, from
/// the start, which no caller does.
/// Port of `src/z-file.c:file_open:981-1030`.
pub fn file_open(
    host: &mut dyn Host,
    fname: &CStr,
    mode: FileMode,
    ftype: FileType,
) -> Option<AngFile> {
    // Get the system-specific path
    let buf = path_parse(fname);
    let path = os_path(&buf);

    let fh = match mode {
        FileMode::Write => {
            let mut options = OpenOptions::new();
            if ftype == FileType::Save {
                // open only if the file does not exist
                options.write(true).create_new(true).mode(0o600);
            } else {
                options.write(true).create(true).truncate(true);
            }
            Handle::Writer(BufWriter::new(options.open(path).ok()?))
        }
        FileMode::Read => Handle::Reader(BufReader::new(File::open(path).ok()?)),
        FileMode::Append => Handle::Writer(BufWriter::new(
            OpenOptions::new()
                .read(true)
                .append(true)
                .create(true)
                .open(path)
                .ok()?,
        )),
    };

    let f = AngFile {
        fh,
        fname: CString::new(buf).expect("a path holds no NUL"),
        mode,
    };

    if mode != FileMode::Read {
        host.file_opened(&f.fname, ftype);
    }

    Some(f)
}

/// Close file handle 'f'.
/// Port of `src/z-file.c:file_close:1036-1045`.
pub fn file_close(f: AngFile) -> bool {
    match f.fh {
        // `fclose` reports the flush that closes a stream being written
        Handle::Writer(mut writer) => writer.flush().is_ok(),
        Handle::Reader(_) => true,
    }
}

/// Lock a file using POSIX locks, on platforms where this is supported
/// (an advisory whole-file lock; a read lock for a file opened for reading).
/// Port of `src/z-file.c:file_lock:1054-1065`.
pub fn file_lock(f: &mut AngFile) {
    let _ = if f.mode == FileMode::Read {
        f.file().lock_shared()
    } else {
        f.file().lock()
    };
}

/// Unlock a file locked using file_lock().
/// Port of `src/z-file.c:file_unlock:1070-1081`.
pub fn file_unlock(f: &mut AngFile) {
    let _ = f.file().unlock();
}

/// Seek to location 'pos' in file 'f'.
/// Port of `src/z-file.c:file_skip:1089-1092`.
pub fn file_skip(f: &mut AngFile, bytes: i32) -> bool {
    let offset = i64::from(bytes);
    match &mut f.fh {
        Handle::Reader(reader) => reader.seek_relative(offset).is_ok(),
        Handle::Writer(writer) => writer.seek(SeekFrom::Current(offset)).is_ok(),
    }
}

/// Read a single, 8-bit character from file 'f'.
/// Port of `src/z-file.c:file_readc:1097-1106`.
pub fn file_readc(f: &mut AngFile, b: &mut u8) -> bool {
    let Handle::Reader(reader) = &mut f.fh else {
        return false;
    };
    let mut byte = [0u8; 1];
    loop {
        match reader.read(&mut byte) {
            Ok(1) => {
                *b = byte[0];
                return true;
            }
            Ok(_) => return false,
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => return false,
        }
    }
}

/// Write a single, 8-bit character 'b' to file 'f'.
/// Port of `src/z-file.c:file_writec:1111-1114`.
pub fn file_writec(f: &mut AngFile, b: u8) -> bool {
    file_write(Some(f), &[b], 1)
}

/// Read 'n' bytes from file 'f' into array 'buf'.
/// Port of `src/z-file.c:file_read:1119-1127`.
pub fn file_read(f: &mut AngFile, buf: &mut [u8], n: usize) -> i32 {
    let Handle::Reader(reader) = &mut f.fh else {
        // fread on a stream not open for reading: an error with nothing read
        return -1;
    };
    let mut read = 0;
    let mut failed = false;
    while read < n {
        match reader.read(&mut buf[read..n]) {
            Ok(0) => break,
            Ok(count) => read += count,
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => {
                failed = true;
                break;
            }
        }
    }

    if read == 0 && failed {
        -1
    } else {
        read as i32
    }
}

/// Append 'n' bytes of array 'buf' to file 'f'.
/// Port of `src/z-file.c:file_write:1132-1135`.
pub fn file_write(f: Option<&mut AngFile>, buf: &[u8], n: usize) -> bool {
    let Some(f) = f else {
        return false;
    };
    match &mut f.fh {
        Handle::Writer(writer) => writer.write_all(&buf[..n]).is_ok(),
        // fwrite on a stream open for reading writes nothing
        Handle::Reader(_) => n == 0,
    }
}

/// Read a line of text from file 'f' into buffer 'buf' of size 'n' bytes.
///
/// Accepts carriage return + new line (ASCII 0xd + ASCII 0xa),
/// new line (ASCII 0xa), or carriage return (ASCII 0xa) as line endings.
/// Replaces any tab with one to TAB_COLUMNS spaces (i.e. the number of spaces
/// to move the offset within the string to the next multiple of TAB_COLUMNS).
/// Port of `src/z-file.c:file_getl:1149-1202`.
pub fn file_getl(f: &mut AngFile, buf: &mut [u8], len: usize) -> bool {
    const TAB_COLUMNS: usize = 4;
    let mut seen_cr = false;
    let mut b = 0u8;
    let mut i = 0usize;

    // Leave a byte for the terminating 0
    let max_len = len - 1;

    while i < max_len {
        if !file_readc(f, &mut b) {
            buf[i] = 0;
            return i != 0;
        }

        let c = b;

        if c == b'\r' {
            seen_cr = true;
            continue;
        }

        if seen_cr && c != b'\n' {
            file_skip(f, -1);
            buf[i] = 0;
            return true;
        }

        if c == b'\n' {
            buf[i] = 0;
            return true;
        }

        // Expand tabs
        if c == b'\t' {
            // Next tab stop
            let tabstop = ((i + TAB_COLUMNS) / TAB_COLUMNS) * TAB_COLUMNS;
            if tabstop >= len {
                break;
            }

            // Convert to spaces
            while i < tabstop {
                buf[i] = b' ';
                i += 1;
            }
            continue;
        }

        buf[i] = c;
        i += 1;
    }

    buf[i] = 0;
    true
}

/// Append a line of text 'buf' to the end of file 'f', using system-dependent
/// line ending.
/// Port of `src/z-file.c:file_put:1208-1211`.
pub fn file_put(f: Option<&mut AngFile>, buf: &CStr) -> bool {
    file_write(f, buf.to_bytes(), buf.to_bytes().len())
}

/// Append a formatted line of text to the end of file 'f'.
///
/// file_putf() is the ellipsis version. Most file output will call this
/// version. It calls file_vputf() to do the real work. It returns true
/// if the write was successful and false otherwise.
/// Port of `src/z-file.c:file_putf:1225-1237`.
pub fn file_putf(f: Option<&mut AngFile>, fmt: &CStr, args: &[VariadicArg]) -> bool {
    if f.is_none() {
        return false;
    }
    let mut vp = FormatArgs::new(args);
    file_vputf(f, fmt, &mut vp)
}

/// Append a formatted line of text to the end of file 'f'.
///
/// file_vputf() is the va_list version. It returns true if the write was
/// successful and false otherwise.
/// Port of `src/z-file.c:file_vputf:1245-1253`.
pub fn file_vputf(f: Option<&mut AngFile>, fmt: &CStr, vp: &mut FormatArgs) -> bool {
    let mut buf = [0u8; 1024];

    if f.is_none() {
        return false;
    }

    let _ = vstrnfmt(&mut buf, 1024, Some(fmt), vp);
    file_put(
        f,
        CStr::from_bytes_until_nul(&buf).expect("a terminated line"),
    )
}

/// `stat` succeeds and
/// `st_mode & S_IFDIR` (the one bit, as the C tests it).
/// Port of `src/z-file.c:dir_exists:1256-1269`.
pub fn dir_exists(path: &CStr) -> bool {
    match std::fs::metadata(os_path(path.to_bytes())) {
        Ok(stat) => stat.mode() & 0o040000 != 0,
        Err(_) => false,
    }
}

/// `mkdir(path, 0755)`.
fn my_mkdir(path: &[u8]) -> bool {
    std::fs::DirBuilder::new()
        .mode(0o755)
        .create(os_path(path))
        .is_ok()
}

/// create `path` and every missing
/// parent.
/// Port of `src/z-file.c:dir_create:1272-1312`.
pub fn dir_create(path: &CStr) -> bool {
    let path = path.to_bytes();

    // If the directory already exists then we're done
    if dir_exists(CString::new(path).expect("a path holds no NUL").as_c_str()) {
        return true;
    }

    // Iterate through the path looking for path segments. At each step, create the path
    // segment if it doesn't already exist.
    for ptr in 0..path.len() {
        if path[ptr] == PATH_SEPC {
            // Find the length of the parent path string
            let len = ptr;

            // Skip the initial slash
            if len == 0 {
                continue;
            }

            // If this is a duplicate path separator, continue
            if path[ptr - 1] == PATH_SEPC {
                continue;
            }

            // We can't handle really big filenames
            if len - 1 > 512 {
                return false;
            }

            // Create the parent path string (cut to the 512-byte buffer)
            let parent = &path[..len.min(511)];

            // Skip if the parent exists
            if dir_exists(
                CString::new(parent)
                    .expect("a path holds no NUL")
                    .as_c_str(),
            ) {
                continue;
            }

            // The parent doesn't exist, so create it or fail
            if !my_mkdir(parent) {
                return false;
            }
        }
    }

    my_mkdir(path)
}

// ---------------------------------------------------------------------------
// Directory scanning API
// ---------------------------------------------------------------------------

/// `struct ang_dir` (`z-file.c:ang_dir:1431-1436`).
pub struct AngDir {
    d: std::fs::ReadDir,
    dirname: CString,
    only_files: bool,
    // `.` and `..` that `readdir` returns and `read_dir` does not, still to give
    pending: Vec<&'static [u8]>,
}

impl std::fmt::Debug for AngDir {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AngDir")
            .field("dirname", &self.dirname)
            .field("only_files", &self.only_files)
            .finish()
    }
}

/// open a directory for scanning,
/// listing files only.
/// Port of `src/z-file.c:my_dopen:1439-1462`.
pub fn my_dopen(dirname: &CStr) -> Option<AngDir> {
    // Try to open the directory
    let d = std::fs::read_dir(os_path(dirname.to_bytes())).ok()?;

    // Set up the handle
    Some(AngDir {
        d,
        dirname: dirname.to_owned(),
        only_files: true,
        pending: vec![b"..", b"."],
    })
}

/// set whether
/// directories are skipped, and return the previous setting.
/// Port of `src/z-file.c:alter_ang_dir_only_files:1464-1470`.
pub fn alter_ang_dir_only_files(dir: &mut AngDir, newval: bool) -> bool {
    let oldval = dir.only_files;
    dir.only_files = newval;
    oldval
}

/// the next entry's name into `fname`
/// (cut to `len`), or false at the end.
///
/// `readdir` also returns `.` and `..`, which `read_dir` hides; they are given first
/// (the C's order is the file system's), and only when directories are listed.
/// Port of `src/z-file.c:my_dread:1472-1503`.
pub fn my_dread(host: &dyn Host, dir: &mut AngDir, fname: &mut [u8], len: usize) -> bool {
    // Try reading another entry
    loop {
        let name: Vec<u8> = if let Some(special) = dir.pending.pop() {
            special.to_vec()
        } else {
            match dir.d.next() {
                Some(Ok(entry)) => entry.file_name().as_bytes().to_vec(),
                _ => return false,
            }
        };
        let entry_name = CString::new(name.clone()).expect("a name holds no NUL");
        let mut path = [0u8; 1024];
        path_build(host, &mut path, 1024, Some(&dir.dirname), Some(&entry_name));

        // Check to see if it exists
        let Ok(filedata) = std::fs::metadata(os_path(text(&path))) else {
            continue;
        };

        // Check to see if it's a directory
        if dir.only_files && filedata.is_dir() {
            continue;
        }

        // We've found something worth returning: copy the filename
        crate::base::util::my_strcpy(fname, &entry_name, len);
        return true;
    }
}

/// the directory is closed when dropped.
/// Port of `src/z-file.c:my_dclose:1505-1514`.
pub fn my_dclose(dir: AngDir) {
    drop(dir);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::base::util::Quit;

    /// A host with two users and recorded calls.
    #[derive(Default)]
    struct FakeHost {
        gid_calls: Vec<i32>,
        setgid: bool,
        fail: bool,
        opened: Vec<(CString, FileType)>,
    }

    impl Host for FakeHost {
        fn home_directory(&self, user: Option<&CStr>) -> Option<CString> {
            match user.map(CStr::to_bytes) {
                None | Some(b"root") => Some(c"/root".to_owned()),
                Some(b"nodir") => None,
                Some(b"tilde") => Some(c"~elsewhere".to_owned()),
                _ => None,
            }
        }
        fn setgid_installed(&self) -> bool {
            self.setgid
        }
        fn getgid(&self) -> i32 {
            100
        }
        fn setegid(&mut self, gid: i32) -> bool {
            self.gid_calls.push(gid);
            !self.fail
        }
        fn player_egid(&self) -> i32 {
            7
        }
        fn file_opened(&mut self, path: &CStr, ftype: FileType) {
            self.opened.push((path.to_owned(), ftype));
        }
    }

    struct NoLog;
    impl Log for NoLog {}

    fn build(base: Option<&str>, leaf: Option<&str>, len: usize) -> (usize, String) {
        let host = FakeHost::default();
        let mut buf = [b'x'; 256];
        let base = base.map(|s| CString::new(s).unwrap());
        let leaf = leaf.map(|s| CString::new(s).unwrap());
        let n = path_build(&host, &mut buf, len, base.as_deref(), leaf.as_deref());
        (n, String::from_utf8(text(&buf).to_vec()).unwrap())
    }

    // The expectations are what the pin's `path_build` returned in a C program built on
    // z-file.c (the user `root` standing for the current user).
    #[test]
    fn path_build_follows_the_c() {
        for (base, leaf, n, out) in [
            (Some("/lib"), Some("gamedata"), 13, "/lib/gamedata"),
            (Some("/lib/"), Some("gamedata"), 13, "/lib/gamedata"),
            (Some(""), Some("x"), 1, "x"),
            (None, Some("y"), 1, "y"),
            (Some("/a"), Some("/abs"), 4, "/abs"),
            (Some("/a"), Some("~"), 6, "/root/"),
            (Some("/a"), Some("~/x"), 7, "/root/x"),
            (Some("~"), Some("u"), 8, "/root//u"),
            (Some("~root"), Some("z"), 8, "/root//z"),
            (Some("/a"), Some(""), 2, "/a"),
            (Some("/a"), None, 2, "/a"),
            (Some("~nosuchuserxyz"), Some("a"), 2, "/a"),
            (Some("/a/b"), Some("~root/r/s"), 9, "/root/r/s"),
        ] {
            assert_eq!(
                build(base, leaf, 256),
                (n, out.to_owned()),
                "{base:?} {leaf:?}"
            );
        }
        // truncated: the length is what was kept, the buffer stays terminated
        assert_eq!(
            build(Some("/abcd"), Some("efghijk"), 8),
            (7, "/abcd/e".to_owned())
        );
        // a long user name is refused
        let long = format!("~{}/x", "u".repeat(130));
        assert_eq!(build(Some("/a"), Some(&long), 256), (0, String::new()));
    }

    #[test]
    fn path_normalize_gives_up_on_a_bad_home() {
        let host = FakeHost::default();
        let mut buf = [b'x'; 64];
        let (mut req, mut root) = (9usize, 9usize);
        for path in [c"~nodir/x", c"~tilde/x", c"~nobody/x"] {
            let result = path_normalize(
                &host,
                &mut buf,
                64,
                path,
                false,
                Some(&mut req),
                Some(&mut root),
            );
            assert_eq!((result, buf[0], req, root), (2, 0, 0, 0), "{path:?}");
        }
        assert_eq!(
            path_normalize(&host, &mut buf, 64, c"~", false, None, None),
            0
        );
        assert_eq!(text(&buf), b"/root");
        assert_eq!(
            path_normalize(&host, &mut buf, 64, c"~root/a/../b/", false, None, None),
            0
        );
        assert_eq!(text(&buf), b"/root/b/");
    }

    fn temp_dir(label: &str) -> std::path::PathBuf {
        let dir =
            std::env::temp_dir().join(format!("angband-file-test-{}-{label}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn c_path(path: &std::path::Path) -> CString {
        CString::new(path.as_os_str().as_bytes()).unwrap()
    }

    // The expected lines are what the pin's `file_getl` produced for the same bytes.
    #[test]
    fn file_getl_splits_lines_and_expands_tabs() {
        let dir = temp_dir("getl");
        let path = c_path(&dir.join("getl.txt"));
        std::fs::write(dir.join("getl.txt"), b"a\tb\r\nc\rd\n\te").unwrap();
        let mut host = FakeHost::default();
        let mut f = file_open(&mut host, &path, FileMode::Read, FileType::Text).unwrap();
        let mut lines = Vec::new();
        let mut buf = [0u8; 16];
        while file_getl(&mut f, &mut buf, 16) {
            lines.push(String::from_utf8(text(&buf).to_vec()).unwrap());
        }
        assert_eq!(lines, ["a   b", "c", "d", "    e"]);
        assert!(file_close(f));
        // a buffer of 5 splits long lines and a tab that does not fit
        let mut f = file_open(&mut host, &path, FileMode::Read, FileType::Text).unwrap();
        let mut small = [0u8; 5];
        let mut lines = Vec::new();
        while lines.len() < 6 && file_getl(&mut f, &mut small, 5) {
            lines.push(String::from_utf8(text(&small).to_vec()).unwrap());
        }
        assert_eq!(lines, ["a   ", "b", "c", "d", "    ", "e"]);
        file_close(f);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn files_are_written_read_appended_and_the_host_hears_of_writes() {
        let dir = temp_dir("io");
        let path = c_path(&dir.join("f.txt"));
        let mut host = FakeHost::default();
        let mut f = file_open(&mut host, &path, FileMode::Write, FileType::Text).unwrap();
        assert!(file_put(Some(&mut f), c"hello\n"));
        assert!(file_putf(
            Some(&mut f),
            c"%d-%s\n",
            &[VariadicArg::Signed(42), VariadicArg::Text(c"x".to_owned())]
        ));
        assert!(file_writec(&mut f, b'z'));
        assert!(!file_putf(None, c"x", &[]));
        assert!(file_close(f));
        let mut f = file_open(&mut host, &path, FileMode::Append, FileType::Raw).unwrap();
        assert!(file_write(Some(&mut f), b"+tail", 5));
        assert!(file_close(f));
        // a read does not tell the host
        let mut f = file_open(&mut host, &path, FileMode::Read, FileType::Text).unwrap();
        assert_eq!(host.opened.len(), 2);
        assert_eq!(host.opened[1].1, FileType::Raw);
        let mut buf = [0u8; 64];
        assert_eq!(file_read(&mut f, &mut buf, 64), 17);
        assert_eq!(&buf[..17], b"hello\n42-x\nz+tail");
        // the end of the file reads nothing, and a byte read fails
        assert_eq!(file_read(&mut f, &mut buf, 64), 0);
        let mut byte = 0u8;
        assert!(!file_readc(&mut f, &mut byte));
        // a read file cannot be written
        assert!(!file_write(Some(&mut f), b"x", 1));
        assert!(file_skip(&mut f, -3));
        assert!(file_readc(&mut f, &mut byte) && byte == b'a');
        file_close(f);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_save_file_is_created_only_if_it_does_not_exist() {
        let dir = temp_dir("save");
        let path = c_path(&dir.join("s.sav"));
        let mut host = FakeHost::default();
        let f = file_open(&mut host, &path, FileMode::Write, FileType::Save).unwrap();
        assert!(file_close(f));
        assert!(file_open(&mut host, &path, FileMode::Write, FileType::Save).is_none());
        // a text file is truncated instead
        assert!(file_open(&mut host, &path, FileMode::Write, FileType::Text).is_some());
        assert!(file_open(
            &mut host,
            c"/nonexistent/dir/f",
            FileMode::Read,
            FileType::Text
        )
        .is_none());
        use std::os::unix::fs::PermissionsExt;
        let save = c_path(&dir.join("t.sav"));
        file_close(file_open(&mut host, &save, FileMode::Write, FileType::Save).unwrap());
        assert_eq!(
            std::fs::metadata(dir.join("t.sav"))
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o600
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn locks_are_advisory_and_do_not_fail() {
        let dir = temp_dir("lock");
        let path = c_path(&dir.join("l.txt"));
        let mut host = FakeHost::default();
        let mut w = file_open(&mut host, &path, FileMode::Write, FileType::Text).unwrap();
        file_lock(&mut w);
        file_unlock(&mut w);
        file_close(w);
        let mut r = file_open(&mut host, &path, FileMode::Read, FileType::Text).unwrap();
        file_lock(&mut r);
        file_unlock(&mut r);
        file_close(r);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn files_and_directories_are_tested_moved_and_deleted() {
        let dir = temp_dir("fs");
        let a = dir.join("a.txt");
        let b = dir.join("b.txt");
        std::fs::write(&a, b"x").unwrap();
        let (ca, cb) = (c_path(&a), c_path(&b));
        assert!(file_exists(&ca) && !file_exists(&cb));
        // a directory exists as a file and as a directory; a file is not a directory
        let cdir = c_path(&dir);
        assert!(file_exists(&cdir) && dir_exists(&cdir) && !dir_exists(&ca));
        assert!(!dir_exists(c"/nonexistent"));
        assert!(file_move(&ca, &cb) && !file_exists(&ca) && file_exists(&cb));
        assert!(!file_move(&ca, &cb));
        // newer: a missing first is never newer; a missing second always is
        assert!(!file_newer(&ca, &cb) && file_newer(&cb, &ca));
        std::fs::write(&a, b"y").unwrap();
        let later = std::time::SystemTime::now() + std::time::Duration::from_secs(10);
        std::fs::File::options()
            .write(true)
            .open(&a)
            .unwrap()
            .set_modified(later)
            .unwrap();
        assert!(file_newer(&ca, &cb) && !file_newer(&cb, &ca));
        assert!(file_delete(&ca) && file_delete(&cb) && !file_delete(&cb));
        // a nested path is created with its parents, and again without error
        let nested = c_path(&dir.join("p/q//r"));
        assert!(dir_create(&nested) && dir_exists(&nested) && dir_create(&nested));
        assert!(dir.join("p/q/r").is_dir());
        assert!(file_delete(&c_path(&dir.join("p/q/r"))));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_directory_scan_lists_files_or_everything() {
        let dir = temp_dir("scan");
        std::fs::write(dir.join("one.txt"), b"1").unwrap();
        std::fs::write(dir.join("two.txt"), b"2").unwrap();
        std::fs::create_dir(dir.join("sub")).unwrap();
        let host = FakeHost::default();
        let list = |only_files: bool| {
            let mut d = my_dopen(&c_path(&dir)).unwrap();
            assert!(alter_ang_dir_only_files(&mut d, only_files));
            let mut names = Vec::new();
            let mut name = [0u8; 32];
            while my_dread(&host, &mut d, &mut name, 32) {
                names.push(String::from_utf8(text(&name).to_vec()).unwrap());
            }
            my_dclose(d);
            names.sort();
            names
        };
        assert_eq!(list(true), ["one.txt", "two.txt"]);
        assert_eq!(list(false), [".", "..", "one.txt", "sub", "two.txt"]);
        assert!(my_dopen(c"/nonexistent").is_none());
        // a name longer than the buffer is cut, as my_strcpy cuts it
        let mut d = my_dopen(&c_path(&dir)).unwrap();
        let mut short = [0u8; 4];
        assert!(my_dread(&host, &mut d, &mut short, 4));
        assert_eq!(text(&short).len(), 3);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_save_and_temp_names_follow_the_c_formats() {
        let mut buf = [0u8; 128];
        file_get_tempfile(&mut buf, 128, c"/tmp/x", c"tmp");
        assert_eq!(text(&buf), b"/tmp/x.tmp");
        let mut rng = Rng::default();
        file_get_savefile(&mut rng, &mut buf, 128, c"/nonexistent/save", c"new");
        let name = String::from_utf8(text(&buf).to_vec()).unwrap();
        let digits = name
            .strip_prefix("/nonexistent/save")
            .unwrap()
            .strip_suffix(".new")
            .unwrap();
        assert!(
            !digits.is_empty()
                && digits.chars().all(|c| c.is_ascii_digit())
                && digits.parse::<u32>().unwrap() < 1000000
        );
    }

    #[test]
    fn the_setgid_functions_do_nothing_unless_installed_and_quit_on_failure() {
        let mut host = FakeHost::default();
        assert_eq!(safe_setuid_drop(&mut host, &mut NoLog), None);
        assert_eq!(safe_setuid_grab(&mut host, &mut NoLog), None);
        assert!(host.gid_calls.is_empty());
        host.setgid = true;
        assert_eq!(safe_setuid_drop(&mut host, &mut NoLog), None);
        assert_eq!(safe_setuid_grab(&mut host, &mut NoLog), None);
        assert_eq!(host.gid_calls, [100, 7]);
        host.fail = true;
        assert_eq!(
            safe_setuid_drop(&mut host, &mut NoLog),
            Some(Quit::Fatal(
                c"setegid(): cannot drop permissions correctly!".to_owned()
            ))
        );
        assert_eq!(
            safe_setuid_grab(&mut host, &mut NoLog),
            Some(Quit::Fatal(
                c"setegid(): cannot grab permissions correctly!".to_owned()
            ))
        );
    }

    #[test]
    fn the_std_host_reads_the_user_database() {
        // the current user has an entry whose directory is absolute
        let me = StdHost::getpwuid_self().expect("the running user is in /etc/passwd");
        assert_eq!(StdHost.home_directory(None), Some(me.dir.clone()));
        assert_eq!(StdHost.home_directory(Some(&me.name)), Some(me.dir));
        assert_eq!(StdHost.home_directory(Some(c"no-such-user-xyz")), None);
    }
}
