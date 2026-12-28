//! Standalone headless diagnostics. The scripted run contract belongs to P9.11.

use std::ffi::{CStr, CString, OsStr};
use std::io;
use std::process::ExitCode;

use angband::base::util::Log;
use angband::game::paths::Paths;
use angband_headless::stock_birth::{write_stock_birth_dump, StockBirth};

const USAGE: &str =
    "Usage: angband-headless dump-player-at-birth GAMEDATA USER SEED RACE CLASS [NAME]";

struct HeadlessLog;
impl Log for HeadlessLog {
    fn argv0(&self) -> Option<&CStr> {
        Some(c"angband-headless")
    }
}

fn integer(value: &OsStr, name: &str) -> Result<u32, String> {
    value
        .to_str()
        .and_then(|value| value.parse().ok())
        .ok_or_else(|| format!("{name} must be an unsigned integer"))
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() == 1 && args[0] == "--help" {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let [command, gamedata, user, seed, race, class, name @ ..] = args.as_slice() else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    if command != "dump-player-at-birth" || name.len() > 1 {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    let result = (|| {
        let paths = Paths {
            gamedata: CString::new(gamedata.as_encoded_bytes())
                .map_err(|error| error.to_string())?,
            user: CString::new(user.as_encoded_bytes()).map_err(|error| error.to_string())?,
            ..Paths::default()
        };
        let name = name
            .first()
            .map(|name| CString::new(name.as_encoded_bytes()))
            .transpose()
            .map_err(|error| error.to_string())?;
        let profile = StockBirth {
            seed: integer(seed, "SEED")?,
            race: integer(race, "RACE")?,
            class: integer(class, "CLASS")?,
            name: name.as_deref(),
        };
        write_stock_birth_dump(&mut io::stdout().lock(), &paths, profile, &mut HeadlessLog)
            .map_err(|error| error.to_string())
    })();
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("angband-headless: {error}");
            ExitCode::FAILURE
        }
    }
}
