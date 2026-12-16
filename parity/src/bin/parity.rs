use angband_parity::check::{Check, CheckOutcome};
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
        Err(error) => {
            eprintln!("parity: {error}");
            eprintln!("Try `parity check --help` for usage.");
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<Option<CheckOutcome>> {
    let Some(arguments) = parse_arguments()? else {
        return Ok(None);
    };
    Repository::from_parity_manifest()
        .check(&arguments.check, arguments.actual.as_deref())
        .map(Some)
}

fn parse_arguments() -> Result<Option<Arguments>> {
    let mut arguments = std::env::args().skip(1).peekable();
    match arguments.next().as_deref() {
        Some("check") => {}
        Some("-h" | "--help") | None => {
            print!("{USAGE}");
            return Ok(None);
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
