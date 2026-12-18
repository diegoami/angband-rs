//! `unit-test.h`, `unit-test-types.h` and `unit-test.c` at the pin.
//!
//! Test state and run options are explicit Rust values instead of C globals.
//! Macros return a structured failure; the runner emits the C output protocol.
//! The passed/total summary follows `unit-test.c:main:50-64`. A failed case
//! also sets the process exit status so `cargo test` detects the suite failure.

use std::fmt::Write as _;
use std::io::{self, Write};
use std::process::ExitCode;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RunOptions {
    pub verbose: bool,
    pub forcepath: bool,
}

impl RunOptions {
    pub fn from_environment_and(arguments: impl IntoIterator<Item = String>) -> Self {
        let mut options = Self {
            verbose: std::env::var_os("VERBOSE").is_some_and(|value| !value.is_empty()),
            forcepath: std::env::var_os("FORCE_PATH").is_some_and(|value| !value.is_empty()),
        };
        for argument in arguments {
            if let Some(flags) = argument.strip_prefix('-') {
                options.verbose |= flags.contains('v');
                options.forcepath |= flags.contains('f');
            }
        }
        options
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestFailure {
    kind: FailureKind,
    line: u32,
    left_expression: String,
    right_expression: Option<String>,
    left_value: Option<String>,
    right_value: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FailureKind {
    Require,
    Equal,
    NotEqual,
    PointerEqual,
    Null,
    NotNull,
}

impl TestFailure {
    pub fn require(line: u32, expression: &str) -> Self {
        Self {
            kind: FailureKind::Require,
            line,
            left_expression: expression.to_owned(),
            right_expression: None,
            left_value: None,
            right_value: None,
        }
    }

    pub fn equal<T: CInteger, U: CInteger>(line: u32, left: (&str, T), right: (&str, U)) -> Self {
        Self::comparison(FailureKind::Equal, line, left, right)
    }

    pub fn not_equal<T: CInteger, U: CInteger>(
        line: u32,
        left: (&str, T),
        right: (&str, U),
    ) -> Self {
        Self::comparison(FailureKind::NotEqual, line, left, right)
    }

    fn comparison<T: CInteger, U: CInteger>(
        kind: FailureKind,
        line: u32,
        left: (&str, T),
        right: (&str, U),
    ) -> Self {
        Self {
            kind,
            line,
            left_expression: left.0.to_owned(),
            right_expression: Some(right.0.to_owned()),
            left_value: Some(format!("{:16}", left.1.c_integer())),
            right_value: Some(format!("{:16}", right.1.c_integer())),
        }
    }

    pub fn pointers<T: Nullable>(line: u32, left: (&str, T), right: (&str, T)) -> Self {
        Self {
            kind: FailureKind::PointerEqual,
            line,
            left_expression: left.0.to_owned(),
            right_expression: Some(right.0.to_owned()),
            left_value: Some(left.1.render_pointer()),
            right_value: Some(right.1.render_pointer()),
        }
    }

    pub fn null<T: Nullable>(line: u32, expression: &str, value: T, expected_null: bool) -> Self {
        Self {
            kind: if expected_null {
                FailureKind::Null
            } else {
                FailureKind::NotNull
            },
            line,
            left_expression: expression.to_owned(),
            right_expression: None,
            left_value: Some(value.render_pointer()),
            right_value: None,
        }
    }

    pub fn render(&self, suite_name: &str) -> String {
        let mut output = String::new();
        match self.kind {
            FailureKind::Require => {
                writeln!(
                    output,
                    "    {suite_name}:{}: requirement '{}' failed",
                    self.line, self.left_expression
                )
                .unwrap();
            }
            FailureKind::Equal | FailureKind::NotEqual | FailureKind::PointerEqual => {
                let operator = match self.kind {
                    FailureKind::Equal | FailureKind::PointerEqual => "==",
                    FailureKind::NotEqual => "!=",
                    _ => unreachable!(),
                };
                writeln!(
                    output,
                    "    {suite_name}:{}: requirement '{}' {} '{}' failed",
                    self.line,
                    self.left_expression,
                    operator,
                    self.right_expression.as_deref().unwrap()
                )
                .unwrap();
            }
            FailureKind::Null | FailureKind::NotNull => {
                let operator = if self.kind == FailureKind::Null {
                    "=="
                } else {
                    "!="
                };
                writeln!(
                    output,
                    "    {suite_name}:{}: requirement '{}' {} NULL failed",
                    self.line, self.left_expression, operator
                )
                .unwrap();
            }
        }
        if let Some(value) = &self.left_value {
            writeln!(output, "      {}: {}", self.left_expression, value).unwrap();
        }
        if let (Some(expression), Some(value)) = (&self.right_expression, &self.right_value) {
            writeln!(output, "      {expression}: {value}").unwrap();
        }
        output
    }
}

pub type TestResult = Result<(), TestFailure>;
pub type TestFunction<S> = fn(&mut S, &RunOptions) -> TestResult;

/// `struct test` (`unit-test-types.h:10-13`), without the C sentinel entry.
pub struct TestCase<S> {
    pub name: &'static str,
    pub function: TestFunction<S>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    pub passed: usize,
    pub total: usize,
    pub exit_code: u8,
}

/// The C `NOSETUP` adaptation for a `()` test state.
pub fn no_setup(_options: &RunOptions) -> Result<(), String> {
    Ok(())
}

/// The C `NOTEARDOWN` adaptation for a `()` test state.
pub fn no_teardown(_state: &mut ()) -> Result<(), String> {
    Ok(())
}

pub fn run_suite<S>(
    suite_name: &str,
    setup: fn(&RunOptions) -> Result<S, String>,
    teardown: fn(&mut S) -> Result<(), String>,
    tests: &[TestCase<S>],
    options: RunOptions,
    output: &mut dyn Write,
) -> io::Result<Report> {
    let mut report = Report {
        passed: 0,
        total: 0,
        exit_code: 0,
    };
    if options.verbose {
        writeln!(output, "{suite_name}: starting...")?;
        output.flush()?;
    }
    let mut state = match setup(&options) {
        Ok(state) => state,
        Err(_) => {
            writeln!(output, "ERROR: {suite_name} setup failed")?;
            report.exit_code = 1;
            return Ok(report);
        }
    };
    for test in tests {
        if options.verbose {
            write!(output, "  {:16}  ", test.name)?;
        }
        output.flush()?;
        match (test.function)(&mut state, &options) {
            Ok(()) => {
                report.passed += 1;
                showpass(options.verbose, output)?;
            }
            Err(failure) => {
                report.exit_code = 1;
                if options.verbose {
                    showfail(true, output)?;
                    write!(output, "{}", failure.render(suite_name))?;
                }
            }
        }
        report.total += 1;
        output.flush()?;
    }
    if teardown(&mut state).is_err() {
        writeln!(output, "ERROR: {suite_name} teardown failed")?;
        report.exit_code = 1;
        return Ok(report);
    }
    writeln!(
        output,
        "{suite_name} finished: {}/{} passed",
        report.passed, report.total
    )?;
    Ok(report)
}

pub fn suite_main<S>(
    suite_name: &str,
    setup: fn(&RunOptions) -> Result<S, String>,
    teardown: fn(&mut S) -> Result<(), String>,
    tests: &[TestCase<S>],
) -> ExitCode {
    let options = RunOptions::from_environment_and(std::env::args().skip(1));
    let result = {
        let stdout = io::stdout();
        let mut output = stdout.lock();
        run_suite(suite_name, setup, teardown, tests, options, &mut output)
    };
    match result {
        Ok(report) => ExitCode::from(report.exit_code),
        Err(error) => {
            eprintln!("ERROR: {suite_name} output failed: {error}");
            ExitCode::from(1)
        }
    }
}

pub fn showpass(verbose: bool, output: &mut dyn Write) -> io::Result<()> {
    if verbose {
        writeln!(output, "\x1b[01;32mPassed\x1b[00m")?;
    }
    Ok(())
}

pub fn showfail(verbose: bool, output: &mut dyn Write) -> io::Result<()> {
    if verbose {
        writeln!(output, "\x1b[01;31mFailed\x1b[00m")?;
    }
    Ok(())
}

pub trait CInteger: Copy {
    fn c_integer(&self) -> i128;
}

macro_rules! c_integer {
    ($($type:ty),* $(,)?) => {$(
        impl CInteger for $type {
            fn c_integer(&self) -> i128 { *self as i128 }
        }
    )*};
}
c_integer!(i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize);
impl CInteger for bool {
    fn c_integer(&self) -> i128 {
        i128::from(*self)
    }
}

/// Pointer-like values used by `ptreq`, `null` and `notnull`. Raw pointers use
/// C's 64-bit hex display. Typed Rust links use `Option`; `Some` deliberately
/// displays as a symbolic non-null value rather than inventing a C address.
pub trait Nullable {
    fn is_null(&self) -> bool;
    fn render_pointer(&self) -> String;
}

impl<T> Nullable for *const T {
    fn is_null(&self) -> bool {
        <*const T>::is_null(*self)
    }

    fn render_pointer(&self) -> String {
        format!("0x{:016x}", *self as usize)
    }
}

impl<T> Nullable for *mut T {
    fn is_null(&self) -> bool {
        <*mut T>::is_null(*self)
    }

    fn render_pointer(&self) -> String {
        format!("0x{:016x}", *self as usize)
    }
}

impl<T> Nullable for Option<T> {
    fn is_null(&self) -> bool {
        self.is_none()
    }

    fn render_pointer(&self) -> String {
        if self.is_some() {
            "Some(<non-null>)".to_owned()
        } else {
            "0x0000000000000000".to_owned()
        }
    }
}

#[macro_export]
macro_rules! ok {
    () => {
        return Ok(())
    };
}

#[macro_export]
macro_rules! require {
    ($condition:expr $(,)?) => {
        if !$condition {
            return Err($crate::common::runner::TestFailure::require(
                line!(),
                stringify!($condition),
            ));
        }
    };
}

#[macro_export]
macro_rules! eq {
    ($left:expr, $right:expr $(,)?) => {
        if $left != $right {
            return Err($crate::common::runner::TestFailure::equal(
                line!(),
                (stringify!($left), $left),
                (stringify!($right), $right),
            ));
        }
    };
}

#[macro_export]
macro_rules! noteq {
    ($left:expr, $right:expr $(,)?) => {
        if $left == $right {
            return Err($crate::common::runner::TestFailure::not_equal(
                line!(),
                (stringify!($left), $left),
                (stringify!($right), $right),
            ));
        }
    };
}

#[macro_export]
macro_rules! ptreq {
    ($left:expr, $right:expr $(,)?) => {
        // Option links compare by their typed value. Raw pointers compare by
        // identity; no pointer is dereferenced by this framework.
        if $left != $right {
            return Err($crate::common::runner::TestFailure::pointers(
                line!(),
                (stringify!($left), $left),
                (stringify!($right), $right),
            ));
        }
    };
}

#[macro_export]
macro_rules! null {
    ($value:expr $(,)?) => {
        if !$crate::common::runner::Nullable::is_null(&$value) {
            return Err($crate::common::runner::TestFailure::null(
                line!(),
                stringify!($value),
                $value,
                true,
            ));
        }
    };
}

#[macro_export]
macro_rules! notnull {
    ($value:expr $(,)?) => {
        if $crate::common::runner::Nullable::is_null(&$value) {
            return Err($crate::common::runner::TestFailure::null(
                line!(),
                stringify!($value),
                $value,
                false,
            ));
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options_follow_environment_style_flags() {
        let options = RunOptions::from_environment_and(["-vf".to_owned(), "plain".to_owned()]);
        assert!(options.verbose && options.forcepath);
    }

    #[test]
    fn runner_preserves_order_counts_and_output() {
        fn setup(_: &RunOptions) -> Result<Vec<&'static str>, String> {
            Ok(Vec::new())
        }
        fn teardown(_: &mut Vec<&'static str>) -> Result<(), String> {
            Ok(())
        }
        fn empty(state: &mut Vec<&'static str>, _: &RunOptions) -> TestResult {
            state.push("empty");
            ok!();
        }
        fn required(state: &mut Vec<&'static str>, _: &RunOptions) -> TestResult {
            require!(1 == 1);
            state.push("require");
            ok!();
        }
        let tests = [
            TestCase {
                name: "empty",
                function: empty,
            },
            TestCase {
                name: "require",
                function: required,
            },
        ];
        let mut output = Vec::new();
        let report = run_suite(
            "trivial/trivial",
            setup,
            teardown,
            &tests,
            RunOptions::default(),
            &mut output,
        )
        .unwrap();
        assert_eq!(
            report,
            Report {
                passed: 2,
                total: 2,
                exit_code: 0
            }
        );
        assert_eq!(
            String::from_utf8(output).unwrap(),
            "trivial/trivial finished: 2/2 passed\n"
        );

        let mut verbose_output = Vec::new();
        run_suite(
            "trivial/trivial",
            setup,
            teardown,
            &tests,
            RunOptions {
                verbose: true,
                forcepath: false,
            },
            &mut verbose_output,
        )
        .unwrap();
        let text = String::from_utf8(verbose_output).unwrap();
        let first = format!(
            "trivial/trivial: starting...\n  {:16}  \x1b[01;32mPassed\x1b[00m\n",
            "empty"
        );
        let second = format!("  {:16}  \x1b[01;32mPassed\x1b[00m\n", "require");
        assert!(text.starts_with(&first), "{text:?}");
        assert!(text.contains(&second), "{text:?}");
        assert!(text.ends_with("trivial/trivial finished: 2/2 passed\n"));
    }

    #[test]
    fn failures_name_the_assertion_and_do_not_stop_later_cases() {
        fn bad(_: &mut (), _: &RunOptions) -> TestResult {
            eq!(2i32, 3i32);
            ok!();
        }
        fn good(_: &mut (), _: &RunOptions) -> TestResult {
            require!(true);
            ok!();
        }
        let tests = [
            TestCase {
                name: "bad",
                function: bad,
            },
            TestCase {
                name: "good",
                function: good,
            },
        ];
        let mut output = Vec::new();
        let report = run_suite(
            "fixture",
            no_setup,
            no_teardown,
            &tests,
            RunOptions {
                verbose: true,
                forcepath: false,
            },
            &mut output,
        )
        .unwrap();
        assert_eq!(
            report,
            Report {
                passed: 1,
                total: 2,
                exit_code: 1,
            }
        );
        let text = String::from_utf8(output).unwrap();
        assert!(text.contains("requirement '2i32' == '3i32' failed"));
        assert!(text.contains("2i32:                2"));
        assert!(text.contains("fixture finished: 1/2 passed"));
    }

    #[test]
    fn pointer_and_option_assertions_are_checked() {
        let value = 1u8;
        let pointer = &value as *const u8;
        let null_pointer = std::ptr::null::<u8>();
        let result = (|| {
            ptreq!(pointer, pointer);
            notnull!(pointer);
            null!(null_pointer);
            let some = Some(1u8);
            let none = Option::<u8>::None;
            ptreq!(some, some);
            notnull!(some);
            null!(none);
            noteq!(1i32, 2i32);
            ok!()
        })();
        assert_eq!(result, Ok(()));
    }
}
