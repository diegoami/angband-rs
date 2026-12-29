//! Standalone headless diagnostics. The scripted run contract belongs to P9.11.

use std::ffi::{CStr, CString, OsStr};
use std::io;
use std::process::ExitCode;

use angband::base::color::Colors;
use angband::base::file::StdHost;
use angband::base::util::{Log, TextHooks};
use angband::game::message::message_str;
use angband::game::paths::Paths;
use angband::game::wiz::spoil::spoil_mon_info;
use angband::obj::util::flavor_set_all_aware;
use angband::{PARITY_BASELINE, VERSION_NAME};
use angband_headless::stock_birth::{create_stock_character, write_stock_birth_dump, StockBirth};
use angband_headless::stock_terminal::{write_stock_terminal_dump, StockTerminalStage};

const USAGE: &str =
    "Usage: angband-headless dump-player-at-birth GAMEDATA USER SEED RACE CLASS [NAME]\n\
       angband-headless dump-player-at-terminal GAMEDATA USER SEED RACE CLASS LEVEL [NAME]\n\
       angband-headless spoil-monsters GAMEDATA USER FILE\n\
LEVEL is 1 after town startup or 5 after replay setup.";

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

fn command_paths(gamedata: &OsStr, user: &OsStr) -> Result<Paths, String> {
    Ok(Paths {
        gamedata: CString::new(gamedata.as_encoded_bytes()).map_err(|error| error.to_string())?,
        user: CString::new(user.as_encoded_bytes()).map_err(|error| error.to_string())?,
        ..Paths::default()
    })
}

fn write_monster_spoiler(gamedata: &OsStr, user: &OsStr, filename: &OsStr) -> Result<(), String> {
    let paths = command_paths(gamedata, user)?;
    let filename = CString::new(filename.as_encoded_bytes()).map_err(|error| error.to_string())?;
    let profile = StockBirth {
        seed: 17,
        race: 0,
        class: 0,
        name: Some(c"Spoiler"),
    };
    let mut character = create_stock_character(&paths, profile, &mut HeadlessLog)
        .map_err(|error| error.to_string())?;
    flavor_set_all_aware(&mut character.data);
    let build_id = CString::new(format!("{VERSION_NAME} {PARITY_BASELINE}")).expect("a build ID");
    spoil_mon_info(
        &paths,
        &character.data,
        &mut character.state,
        &character.player,
        &mut character.rng,
        &mut character.messages,
        &mut character.events,
        &mut StdHost,
        &TextHooks::default(),
        &Colors::default(),
        &build_id,
        Some(&filename),
    );

    let message = message_str(&character.messages, 0);
    if message == c"Successfully created a spoiler file." {
        Ok(())
    } else {
        Err(message.to_string_lossy().into_owned())
    }
}

fn report_result(result: Result<(), String>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("angband-headless: {error}");
            ExitCode::FAILURE
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() == 1 && args[0] == "--help" {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    if let [command, gamedata, user, filename] = args.as_slice() {
        if command == "spoil-monsters" {
            return report_result(write_monster_spoiler(gamedata, user, filename));
        }
    }
    let [command, gamedata, user, seed, race, class, tail @ ..] = args.as_slice() else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let (stage, name) = match (command.to_str(), tail) {
        (Some("dump-player-at-birth"), name) if name.len() <= 1 => (None, name),
        (Some("dump-player-at-terminal"), [level, name @ ..]) if name.len() <= 1 => {
            let stage = match level.to_str() {
                Some("1") => StockTerminalStage::Town,
                Some("5") => StockTerminalStage::LevelFive,
                _ => {
                    eprintln!("{USAGE}");
                    return ExitCode::from(2);
                }
            };
            (Some(stage), name)
        }
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    let result = (|| {
        let paths = command_paths(gamedata, user)?;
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
        let mut output = io::stdout().lock();
        match stage {
            Some(stage) => {
                write_stock_terminal_dump(&mut output, &paths, profile, stage, &mut HeadlessLog)
                    .map_err(|error| error.to_string())
            }
            None => write_stock_birth_dump(&mut output, &paths, profile, &mut HeadlessLog)
                .map_err(|error| error.to_string()),
        }
    })();
    report_result(result)
}
