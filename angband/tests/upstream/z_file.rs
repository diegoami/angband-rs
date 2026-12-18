//! Port of `src/tests/z-file/{filename-index,path-normalize}.c` at the pin (the Unix
//! branches: the `#ifdef WINDOWS` cases are Windows paths and are not ported).
//!
//! One binary runs the two suites in the C's order. The C's `getpwuid(getuid())` and
//! `getpwnam` are the [`StdHost`] lookups (`/etc/passwd`, `/proc/self`); `getcwd` is
//! `std::env::current_dir`.

// The loops and the late `adj` are the C's, kept as written.
#![allow(clippy::needless_range_loop, clippy::needless_late_init)]

#[path = "../common/mod.rs"]
mod common;

use angband::base::file::*;
use angband::base::rand::{rand_init, Rng};
use common::runner::{no_setup, no_teardown, run_suite, RunOptions, TestCase, TestResult};
use std::ffi::{CStr, CString};
use std::process::ExitCode;

fn setup(_options: &RunOptions) -> Result<Rng, String> {
    let mut rng = Rng::default();
    rand_init(&mut rng);
    Ok(rng)
}

fn teardown(_state: &mut Rng) -> Result<(), String> {
    Ok(())
}

fn cs(s: &str) -> CString {
    CString::new(s).unwrap()
}

/// The text of a buffer from `at`, as `strcmp` sees it.
fn text(buf: &[u8], at: usize) -> &[u8] {
    let rest = &buf[at..];
    &rest[..rest.iter().position(|&b| b == 0).unwrap_or(rest.len())]
}

/// `memset(buf, '*', sizeof(buf))`.
fn stars(buf: &mut [u8]) {
    buf.fill(b'*');
}

// ---------------------------------------------------------------------------
// z-file/filename-index
// ---------------------------------------------------------------------------

fn test_empty(_state: &mut (), _options: &RunOptions) -> TestResult {
    eq!(path_filename_index(c""), 0);
    ok!()
}

fn test_no_separator(_state: &mut (), _options: &RunOptions) -> TestResult {
    eq!(path_filename_index(c"abcde"), 0);
    ok!()
}

fn test_separator(_state: &mut (), _options: &RunOptions) -> TestResult {
    let cases: [(&CStr, usize); 4] = [(c"/", 1), (c"/var", 1), (c"/var/", 5), (c"/var/tmp", 5)];

    for (path, expected) in cases {
        eq!(path_filename_index(path), expected);
    }
    ok!()
}

// ---------------------------------------------------------------------------
// z-file/path-normalize
// ---------------------------------------------------------------------------

fn test_unchanged(_state: &mut Rng, _options: &RunOptions) -> TestResult {
    let host = StdHost;
    let unchanged_cases: [(&str, usize); 6] = [
        ("/", 1),
        ("/var", 1),
        ("/etc/fstab", 1),
        ("/etc/.hidden", 1),
        ("/etc/..hidden2", 1),
        ("/etc/hello.txt~", 1),
    ];
    let mut buf = [0u8; 256];
    let (mut lreq, mut lroot) = (0usize, 0usize);

    for (path, exp_root_sz) in unchanged_cases {
        let path_c = cs(path);
        let lo = path.len();

        stars(&mut buf);
        let result = path_normalize(
            &host,
            &mut buf[10..],
            256 - 10,
            &path_c,
            false,
            Some(&mut lreq),
            Some(&mut lroot),
        );
        eq!(result, 0);
        require!(text(&buf, 10) == path.as_bytes());
        eq!(lreq, lo + 1);
        eq!(lroot, exp_root_sz);
        for j in 0..10 {
            eq!(buf[j], b'*');
        }
        for j in lo + 11..buf.len() {
            eq!(buf[j], b'*');
        }

        stars(&mut buf);
        let result = path_normalize(&host, &mut buf[10..], 256 - 10, &path_c, true, None, None);
        eq!(result, 0);
        let adj;
        if path.as_bytes()[lo - 1] == PATH_SEPC {
            require!(text(&buf, 10) == path.as_bytes());
            adj = 0;
        } else {
            require!(
                text(&buf, 10).starts_with(path.as_bytes())
                    && text(&buf, 10).len() == lo + 1
                    && buf[10 + lo] == PATH_SEPC
            );
            adj = 1;
        }
        for j in 0..10 {
            eq!(buf[j], b'*');
        }
        for j in lo + adj + 11..buf.len() {
            eq!(buf[j], b'*');
        }

        let result = path_normalize(&host, &mut [], 0, &path_c, false, Some(&mut lreq), None);
        eq!(result, 1);
        eq!(lreq, lo + 1);

        if lo > 5 {
            stars(&mut buf);
            let result = path_normalize(
                &host,
                &mut buf[10..],
                lo - 5,
                &path_c,
                true,
                None,
                Some(&mut lroot),
            );
            eq!(result, 1);
            eq!(lroot, exp_root_sz);
            for j in 0..10 {
                eq!(buf[j], b'*');
            }
            for j in 10..lo + 4 {
                eq!(buf[j], path.as_bytes()[j - 10]);
            }
            eq!(buf[lo + 4], 0);
            for j in lo + 5..buf.len() {
                eq!(buf[j], b'*');
            }
        }
    }
    ok!()
}

fn test_relative_parts(_state: &mut Rng, _options: &RunOptions) -> TestResult {
    let host = StdHost;
    // path, path_out, exp_req_sz, exp_trunc_req_sz, exp_root_sz
    let relative_cases: [(&str, &str, usize, usize, usize); 9] = [
        ("/var/.", "/var", 5, 5, 1),
        ("/var/./", "/var/", 6, 6, 1),
        ("/var/..", "/", 5, 5, 1),
        ("/var/../", "/", 5, 6, 1),
        ("/var/tmp/../", "/var/", 9, 10, 1),
        ("/.", "/", 2, 2, 1),
        ("/..", "/", 2, 2, 1),
        ("/var/./tmp", "/var/tmp", 9, 9, 1),
        ("/var/../vmlinuz", "/vmlinuz", 9, 13, 1),
    ];
    let mut buf = [0u8; 256];
    let (mut lreq, mut lroot) = (0usize, 0usize);

    for (path, path_out, exp_req_sz, exp_trunc_req_sz, exp_root_sz) in relative_cases {
        let path_c = cs(path);
        let lo = path_out.len();

        stars(&mut buf);
        let result = path_normalize(
            &host,
            &mut buf[10..],
            246,
            &path_c,
            false,
            Some(&mut lreq),
            Some(&mut lroot),
        );
        eq!(result, 0);
        require!(text(&buf, 10) == path_out.as_bytes());
        eq!(lreq, exp_req_sz);
        eq!(lroot, exp_root_sz);
        for j in 0..10 {
            eq!(buf[j], b'*');
        }
        for j in lreq + 10..buf.len() {
            eq!(buf[j], b'*');
        }

        stars(&mut buf);
        let result = path_normalize(&host, &mut buf[10..], 246, &path_c, true, None, None);
        eq!(result, 0);
        let adj;
        if path_out.as_bytes()[lo - 1] == PATH_SEPC {
            require!(text(&buf, 10) == path_out.as_bytes());
            adj = 0;
        } else {
            require!(
                text(&buf, 10).starts_with(path_out.as_bytes())
                    && text(&buf, 10).len() == lo + 1
                    && buf[10 + lo] == PATH_SEPC
            );
            adj = 1;
        }
        for j in 0..10 {
            eq!(buf[j], b'*');
        }
        for j in lreq + adj + 10..buf.len() {
            eq!(buf[j], b'*');
        }

        let result = path_normalize(&host, &mut [], 0, &path_c, false, Some(&mut lreq), None);
        eq!(result, 1);
        eq!(lreq, exp_trunc_req_sz);

        if lo > 4 {
            stars(&mut buf);
            let result = path_normalize(
                &host,
                &mut buf[10..],
                lo - 4,
                &path_c,
                true,
                None,
                Some(&mut lroot),
            );
            eq!(result, 1);
            eq!(lroot, exp_root_sz);
            for j in 0..10 {
                eq!(buf[j], b'*');
            }
            eq!(buf[lo + 5], 0);
            for j in lo + 6..buf.len() {
                eq!(buf[j], b'*');
            }
        }
    }

    ok!()
}

fn test_redundant_separators(_state: &mut Rng, _options: &RunOptions) -> TestResult {
    let host = StdHost;
    let redundant_cases: [(&str, &str, usize); 6] = [
        ("/var//tmp", "/var/tmp", 1),
        ("/var///tmp", "/var/tmp", 1),
        ("/var/tmp//", "/var/tmp/", 1),
        ("/var/tmp///", "/var/tmp/", 1),
        ("//", "/", 1),
        ("///", "/", 1),
    ];
    let mut buf = [0u8; 256];
    let (mut lreq, mut lroot) = (0usize, 0usize);

    for (path, path_out, exp_root_sz) in redundant_cases {
        let path_c = cs(path);
        let lo = path_out.len();

        stars(&mut buf);
        let result = path_normalize(
            &host,
            &mut buf[10..],
            246,
            &path_c,
            false,
            Some(&mut lreq),
            Some(&mut lroot),
        );
        eq!(result, 0);
        require!(text(&buf, 10) == path_out.as_bytes());
        eq!(lreq, lo + 1);
        eq!(lroot, exp_root_sz);
        for j in 0..10 {
            eq!(buf[j], b'*');
        }
        for j in lo + 11..buf.len() {
            eq!(buf[j], b'*');
        }

        stars(&mut buf);
        let result = path_normalize(&host, &mut buf[10..], 246, &path_c, true, None, None);
        eq!(result, 0);
        let adj;
        if path_out.as_bytes()[lo - 1] == PATH_SEPC {
            require!(text(&buf, 10) == path_out.as_bytes());
            adj = 0;
        } else {
            require!(
                text(&buf, 10).starts_with(path_out.as_bytes())
                    && text(&buf, 10).len() == lo + 1
                    && buf[10 + lo] == PATH_SEPC
            );
            adj = 1;
        }
        for j in 0..10 {
            eq!(buf[j], b'*');
        }
        for j in lo + adj + 11..buf.len() {
            eq!(buf[j], b'*');
        }
    }

    ok!()
}

/// `strnfmt(expected, ..., fmt, base)` of the two directory tests: `%s` is the base.
fn expected_path(fmt_out: &str, base: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut rest = fmt_out.as_bytes();
    while let Some(at) = rest.windows(2).position(|w| w == b"%s") {
        out.extend_from_slice(&rest[..at]);
        out.extend_from_slice(base);
        rest = &rest[at + 2..];
    }
    out.extend_from_slice(rest);
    out
}

/// A directory prefix as the tests build it: the directory, a trailing separator
/// added if missing, and the version with its last non-root component stripped off.
fn with_separator(dir: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let mut full = dir.to_vec();
    if full.last() != Some(&PATH_SEPC) {
        full.push(PATH_SEPC);
    }
    let mut trunc_1 = full.clone();
    if full.len() > 1 {
        let mut lo = full.len() - 1;
        loop {
            assert!(lo > 0);
            if trunc_1[lo - 1] == PATH_SEPC {
                trunc_1.truncate(lo);
                break;
            }
            lo -= 1;
        }
    }
    (full, trunc_1)
}

/// The expected path of a case: the directory with its trailing separator removed
/// when the case does not need one (and the root is longer than `root`).
fn expected_for(fmt_out: &str, need_sep: bool, base: &[u8], root: usize) -> Vec<u8> {
    let mut base = base.to_vec();
    if !need_sep && base.len() > root {
        base.pop();
    }
    expected_path(fmt_out, &base)
}

fn test_working_directory(_state: &mut Rng, _options: &RunOptions) -> TestResult {
    let host = StdHost;
    // path, fmt_out, exp_root_sz, need_sep, work_trunc_1
    let working_cases: [(&str, &str, usize, bool, bool); 17] = [
        ("", "%s", 1, false, false),
        ("hello.txt", "%shello.txt", 1, true, false),
        ("work/hello.txt", "%swork/hello.txt", 1, true, false),
        (".hidden", "%s.hidden", 1, true, false),
        ("..hidden2", "%s..hidden2", 1, true, false),
        ("./hello.txt", "%shello.txt", 1, true, false),
        ("./work/hello.txt", "%swork/hello.txt", 1, true, false),
        ("./.hidden", "%s.hidden", 1, true, false),
        ("./..hidden2", "%s..hidden2", 1, true, false),
        (".", "%s", 1, false, false),
        ("./", "%s", 1, true, false),
        ("../hello.txt", "%shello.txt", 1, true, true),
        ("../work/hello.txt", "%swork/hello.txt", 1, true, true),
        ("../.hidden", "%s.hidden", 1, true, true),
        ("../..hidden2", "%s..hidden2", 1, true, true),
        ("..", "%s", 1, false, true),
        ("../", "%s", 1, true, true),
    ];
    let mut buf = [0u8; 1024];
    let (mut lreq, mut lroot) = (0usize, 0usize);

    let wd = std::env::current_dir().ok();
    notnull!(wd);
    let wd = std::os::unix::ffi::OsStringExt::into_vec(wd.unwrap().into_os_string());
    let lwd_raw = wd.len();
    require!(lwd_raw > 0 && wd[0] == PATH_SEPC);
    let root = 1;
    let (wd, wd_trunc_1) = with_separator(&wd);
    let lwd = wd.len();

    for (path, fmt_out, exp_root_sz, need_sep, work_trunc_1) in working_cases {
        let path_c = cs(path);
        let base = if work_trunc_1 { &wd_trunc_1 } else { &wd };
        let expected = expected_for(fmt_out, need_sep, base, exp_root_sz);
        let lo = expected.len();

        stars(&mut buf);
        let result = path_normalize(
            &host,
            &mut buf[10..],
            1024 - 10,
            &path_c,
            false,
            Some(&mut lreq),
            Some(&mut lroot),
        );
        eq!(result, 0);
        require!(text(&buf, 10) == expected.as_slice());
        let lreq_exp = (lwd + usize::from(!path.is_empty())).max(lo + 1);
        eq!(lreq, lreq_exp);
        eq!(lroot, exp_root_sz);
        for j in 0..10 {
            eq!(buf[j], b'*');
        }
        for j in lreq_exp + 10..buf.len() {
            eq!(buf[j], b'*');
        }

        stars(&mut buf);
        let result = path_normalize(&host, &mut buf[10..], 1024 - 10, &path_c, true, None, None);
        eq!(result, 0);
        let adj;
        if expected[lo - 1] == PATH_SEPC {
            require!(text(&buf, 10) == expected.as_slice());
            adj = 0;
        } else {
            require!(
                text(&buf, 10).starts_with(&expected)
                    && text(&buf, 10).len() == lo + 1
                    && buf[10 + lo] == PATH_SEPC
            );
            adj = 1;
        }
        for j in 0..10 {
            eq!(buf[j], b'*');
        }
        let lreq_exp = (lwd + usize::from(!path.is_empty())).max(lo + 1 + adj);
        for j in lreq_exp + 10..buf.len() {
            eq!(buf[j], b'*');
        }
    }
    let _ = root;

    ok!()
}

fn test_home_directory(_state: &mut Rng, _options: &RunOptions) -> TestResult {
    let host = StdHost;
    // path, fmt_out, need_sep, home_trunc_1
    let home_cases: [(&str, &str, bool, bool); 14] = [
        ("", "%s", false, false),
        ("/", "%s", true, false),
        ("/hello.txt", "%shello.txt", true, false),
        ("/work/hello.txt", "%swork/hello.txt", true, false),
        ("/.hidden", "%s.hidden", true, false),
        ("/..hidden2", "%s..hidden2", true, false),
        ("/./hello.txt", "%shello.txt", true, false),
        ("/./work/hello.txt", "%swork/hello.txt", true, false),
        ("/./.hidden", "%s.hidden", true, false),
        ("/./..hidden2", "%s..hidden2", true, false),
        ("/../hello.txt", "%shello.txt", true, true),
        ("/../work/hello.txt", "%swork/hello.txt", true, true),
        ("/../.hidden", "%s.hidden", true, true),
        ("/../..hidden2", "%s..hidden2", true, true),
    ];
    let mut buf = [0u8; 1024];
    let (mut lreq, mut lroot) = (0usize, 0usize);

    let pw = StdHost::getpwuid_self();
    notnull!(pw);
    let pw = pw.unwrap();
    let dir = pw.dir.as_bytes();
    require!(!dir.is_empty() && dir[0] == PATH_SEPC);
    require!(dir.len() < 1024);
    let (hd, hd_trunc_1) = with_separator(dir);
    let lhd = hd.len();
    require!(pw.name.as_bytes().len() < 128 && !pw.name.as_bytes().is_empty());
    let user = pw.name.to_str().unwrap();

    for (path, fmt_out, need_sep, home_trunc_1) in home_cases {
        let base = if home_trunc_1 { &hd_trunc_1 } else { &hd };
        let expected = expected_for(fmt_out, need_sep, base, 1);
        let lo = expected.len();

        let path_in = cs(&format!("~{path}"));

        stars(&mut buf);
        let result = path_normalize(
            &host,
            &mut buf[10..],
            1024 - 10,
            &path_in,
            false,
            Some(&mut lreq),
            Some(&mut lroot),
        );
        eq!(result, 0);
        require!(text(&buf, 10) == expected.as_slice());
        let lreq_exp = (lhd + usize::from(!path.is_empty())).max(lo + 1);
        eq!(lreq, lreq_exp);
        eq!(lroot, 1);
        for j in 0..10 {
            eq!(buf[j], b'*');
        }
        for j in lreq_exp + 10..buf.len() {
            eq!(buf[j], b'*');
        }

        stars(&mut buf);
        let result = path_normalize(&host, &mut buf[10..], 1024 - 10, &path_in, true, None, None);
        eq!(result, 0);
        let adj;
        if expected[lo - 1] == PATH_SEPC {
            require!(text(&buf, 10) == expected.as_slice());
            adj = 0;
        } else {
            require!(
                text(&buf, 10).starts_with(&expected)
                    && text(&buf, 10).len() == lo + 1
                    && buf[10 + lo] == PATH_SEPC
            );
            adj = 1;
        }
        for j in 0..10 {
            eq!(buf[j], b'*');
        }
        let lreq_exp = (lhd + usize::from(!path.is_empty())).max(lo + 1 + adj);
        for j in lreq_exp + 10..buf.len() {
            eq!(buf[j], b'*');
        }

        let path_in = cs(&format!("~{user}{path}"));

        stars(&mut buf);
        let result = path_normalize(
            &host,
            &mut buf[10..],
            1024 - 10,
            &path_in,
            false,
            Some(&mut lreq),
            Some(&mut lroot),
        );
        eq!(result, 0);
        require!(text(&buf, 10) == expected.as_slice());
        let lreq_exp = (lhd + usize::from(!path.is_empty())).max(lo + 1);
        eq!(lreq, lreq_exp);
        eq!(lroot, 1);
        for j in 0..10 {
            eq!(buf[j], b'*');
        }
        for j in lreq_exp + 10..buf.len() {
            eq!(buf[j], b'*');
        }
    }

    ok!()
}

fn test_invalid_user(rng: &mut Rng, _options: &RunOptions) -> TestResult {
    let host = StdHost;
    let letters = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
    let mut out = [0u8; 256];
    let (mut nreq, mut nroot);

    let mut name = vec![b'~'];
    for _ in 1..33 {
        name.push(letters[rng.randint0(letters.len() as i32) as usize]);
    }
    let buf = CString::new(name.clone()).unwrap();
    let result = path_normalize(&host, &mut [], 0, &buf, false, None, None);
    eq!(result, 2);
    out[0] = b'a';
    nreq = 99;
    nroot = 99;
    let result = path_normalize(
        &host,
        &mut out,
        256,
        &buf,
        false,
        Some(&mut nreq),
        Some(&mut nroot),
    );
    eq!(result, 2);
    eq!(out[0], 0);
    eq!(nreq, 0);
    eq!(nroot, 0);

    name.push(PATH_SEPC);
    let buf = CString::new(name).unwrap();
    let result = path_normalize(&host, &mut [], 0, &buf, false, None, None);
    eq!(result, 2);
    out[0] = b'a';
    nreq = 99;
    nroot = 99;
    let result = path_normalize(
        &host,
        &mut out,
        256,
        &buf,
        false,
        Some(&mut nreq),
        Some(&mut nroot),
    );
    eq!(result, 2);
    eq!(out[0], 0);
    eq!(nreq, 0);
    eq!(nroot, 0);

    ok!()
}

fn main() -> ExitCode {
    let options = RunOptions::from_environment_and(std::env::args().skip(1));
    let stdout = std::io::stdout();
    let mut output = stdout.lock();
    let mut exit_code = 0u8;

    let filename_index = [
        TestCase {
            name: "empty",
            function: test_empty,
        },
        TestCase {
            name: "no_separator",
            function: test_no_separator,
        },
        TestCase {
            name: "separator",
            function: test_separator,
        },
    ];
    let path_normalize_tests = [
        TestCase {
            name: "unchanged",
            function: test_unchanged,
        },
        TestCase {
            name: "relative_parts",
            function: test_relative_parts,
        },
        TestCase {
            name: "redundant_separators",
            function: test_redundant_separators,
        },
        TestCase {
            name: "working_directory",
            function: test_working_directory,
        },
        TestCase {
            name: "home_directory",
            function: test_home_directory,
        },
        TestCase {
            name: "invalid_user",
            function: test_invalid_user,
        },
    ];

    match run_suite(
        "z-file/filename-index",
        no_setup,
        no_teardown,
        &filename_index,
        options,
        &mut output,
    ) {
        Ok(report) => exit_code |= report.exit_code,
        Err(error) => {
            eprintln!("ERROR: output failed: {error}");
            exit_code |= 1;
        }
    }
    match run_suite(
        "z-file/path-normalize",
        setup,
        teardown,
        &path_normalize_tests,
        options,
        &mut output,
    ) {
        Ok(report) => exit_code |= report.exit_code,
        Err(error) => {
            eprintln!("ERROR: output failed: {error}");
            exit_code |= 1;
        }
    }

    ExitCode::from(exit_code)
}
