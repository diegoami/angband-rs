use angband_parity::check::{Check, CheckError, CheckOutcome};
use angband_parity::reference::DataKind;
use angband_parity::{ParityError, Repository, Result};
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "\
Usage:
  parity check --vector NAME [--actual FILE]
  parity check --data [after-store-init|after-init|options|graphics] [--actual DIR]
  parity check --cave [--actual DIR]
  parity check --levels [--actual DIR]
  parity check --transcript SUITE/CASE [--actual CASE_DIR]
  parity check --save REFERENCE_DIR [--actual DIR]
  parity check --frames [--actual DIR]

`--actual` names a separately produced Rust candidate. During M1 the engine
producers are not wired: omitting it reports the owning future milestone and
fails; it never compares the C reference with itself as a substitute.

The references are those of the checkout the command runs in (the nearest
ancestor of the working directory with pins.json and parity/reference), or of
ANGBAND_RS_ROOT; never those of the tree the binary was built in.

Exit status:
  0  the candidate matches (`OK ...`), or help was asked for
  1  the candidate differs (the first difference is printed)
  2  the command is wrong: bad arguments or selector, a missing or malformed
     reference or candidate, or no checkout found
  3  the check is well formed but has no producer (or no reference) yet
";

struct Arguments {
    check: Check,
    actual: Option<PathBuf>,
}

fn main() -> ExitCode {
    match run() {
        Ok(None) => ExitCode::SUCCESS,
        Ok(Some(CheckOutcome::Match(summary))) => {
            println!("OK {summary}");
            ExitCode::SUCCESS
        }
        Ok(Some(CheckOutcome::Different(difference))) => {
            println!("{difference}");
            ExitCode::from(1)
        }
        Err(error) if error.is_unavailable() => {
            eprintln!("parity: {error}");
            ExitCode::from(3)
        }
        Err(error) => {
            eprintln!("parity: {error}");
            eprintln!("Try `parity check --help` for usage.");
            ExitCode::from(2)
        }
    }
}

fn run() -> std::result::Result<Option<CheckOutcome>, CheckError> {
    let Some(arguments) = parse_arguments()? else {
        return Ok(None);
    };
    Repository::discover()?
        .check(&arguments.check, arguments.actual.as_deref())
        .map(Some)
}

fn parse_arguments() -> Result<Option<Arguments>> {
    let mut arguments = std::env::args().skip(1).peekable();
    match arguments.next().as_deref() {
        Some("check") => {}
        Some("-h" | "--help") => {
            print!("{USAGE}");
            return Ok(None);
        }
        // Nothing asked for is a usage error, not a pass: show the usage on
        // stderr and fail, so that a script that forgot its arguments notices.
        None => {
            return Err(ParityError::new(format!(
                "no command given\n{}",
                USAGE.trim_end()
            )));
        }
        Some(command) => {
            return Err(ParityError::new(format!(
                "unknown command {command:?}; expected `check`"
            )));
        }
    }
    if arguments
        .peek()
        .is_some_and(|arg| matches!(arg.as_str(), "-h" | "--help"))
    {
        print!("{USAGE}");
        return Ok(None);
    }

    let mut check = None;
    let mut actual = None;
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--actual" => {
                if actual.is_some() {
                    return Err(ParityError::new("--actual was given more than once"));
                }
                actual = Some(PathBuf::from(required_value(&mut arguments, "--actual")?));
            }
            "--vector" => {
                let name = required_value(&mut arguments, "--vector")?;
                set_check(&mut check, Check::Vector(name))?;
            }
            "--data" => {
                let selection = arguments
                    .next_if(|next| !next.starts_with('-'))
                    .map(|name| {
                        DataKind::selector(&name).ok_or_else(|| {
                            ParityError::new(format!(
                                "unknown data dump {name:?}; expected after-store-init, after-init, options or graphics"
                            ))
                        })
                    })
                    .transpose()?;
                set_check(&mut check, Check::Data(selection))?;
            }
            "--cave" => set_check(&mut check, Check::Cave)?,
            "--levels" => set_check(&mut check, Check::Levels)?,
            "--transcript" => {
                let selector = required_value(&mut arguments, "--transcript")?;
                let (suite, case) = selector
                    .split_once('/')
                    .ok_or_else(|| ParityError::new("--transcript expects exactly SUITE/CASE"))?;
                if suite.is_empty() || case.is_empty() || case.contains('/') {
                    return Err(ParityError::new("--transcript expects exactly SUITE/CASE"));
                }
                set_check(
                    &mut check,
                    Check::Transcript {
                        suite: suite.to_owned(),
                        case: case.to_owned(),
                    },
                )?;
            }
            "--save" => {
                let directory = required_value(&mut arguments, "--save")?;
                set_check(&mut check, Check::Save(PathBuf::from(directory)))?;
            }
            "--frames" => set_check(&mut check, Check::Frames)?,
            "-h" | "--help" => {
                print!("{USAGE}");
                return Ok(None);
            }
            _ => {
                return Err(ParityError::new(format!(
                    "unknown or misplaced argument {argument:?}"
                )));
            }
        }
    }
    let check = check.ok_or_else(|| {
        ParityError::new(
            "select one of --vector, --data, --cave, --levels, --transcript, --save or --frames",
        )
    })?;
    Ok(Some(Arguments { check, actual }))
}

fn required_value(arguments: &mut impl Iterator<Item = String>, option: &str) -> Result<String> {
    arguments
        .next()
        .filter(|value| !value.starts_with('-'))
        .ok_or_else(|| ParityError::new(format!("{option} requires a value")))
}

fn set_check(check: &mut Option<Check>, selected: Check) -> Result<()> {
    if check.is_some() {
        return Err(ParityError::new("select exactly one parity evidence level"));
    }
    *check = Some(selected);
    Ok(())
}
