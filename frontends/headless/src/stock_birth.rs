//! Stock character snapshots at the birth acceptance boundary.

use std::ffi::CStr;
use std::fmt;
use std::io::{self, Write};

use angband::base::file::StdHost;
use angband::base::rand::{rand_state_init, Rng};
use angband::base::util::{Log, Quit, TextHooks};
use angband::data::datafile::{FileParseError, FileParserContext};
use angband::data::gamedata::{GameData, GameSeeds, GameState};
use angband::data::option::options_init_defaults;
use angband::game::cmd::core::CommandQueue;
use angband::game::event::EventBus;
use angband::game::message::{messages_init, Messages};
use angband::game::paths::Paths;
use angband::list::options::{
    OPT_BIRTH_KNOW_FLAVORS, OPT_BIRTH_KNOW_RUNES, OPT_BIRTH_RANDARTS, OPT_BIRTH_START_KIT,
};
use angband::player::birth::{player_init, try_make_simple_player, BirthContext, BirthError};
use angband::player::types::Player;
use angband::rules::store::store_reset;

use crate::player_dump::write_player_dump;

/// The seed and catalogue IDs equivalent to the pinned C birth selection.
#[derive(Clone, Copy)]
pub struct StockBirth<'a> {
    pub seed: u32,
    pub race: u32,
    pub class: u32,
    pub name: Option<&'a CStr>,
}

#[derive(Debug)]
pub enum StockBirthError {
    Data(FileParseError),
    Options(Quit),
    Birth(BirthError),
    Output(io::Error),
}

impl fmt::Display for StockBirthError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Data(error) => write!(out, "could not load game data ({error:?})"),
            Self::Options(error) => write!(out, "could not load birth options ({error:?})"),
            Self::Birth(BirthError::UnknownRace) => out.write_str("unknown race ID"),
            Self::Birth(BirthError::UnknownClass) => out.write_str("unknown class ID"),
            Self::Birth(error) => write!(out, "could not complete birth ({error:?})"),
            Self::Output(error) => write!(out, "could not write player dump ({error})"),
        }
    }
}

impl std::error::Error for StockBirthError {}

/// Run ordinary birth with stock stores and emit the accepted character's JSONL.
/// The snapshot precedes town generation and terminal replay setup.
pub fn write_stock_birth_dump(
    out: &mut impl Write,
    paths: &Paths,
    profile: StockBirth<'_>,
    log: &mut dyn Log,
) -> Result<(), StockBirthError> {
    let character = create_stock_character(paths, profile, log)?;
    write_player_dump(out, &character.data, &character.state, &character.player)
        .map_err(StockBirthError::Output)
}

/// The live engine state at the stock birth acceptance boundary.
pub struct StockCharacter {
    pub data: GameData,
    pub state: GameState,
    pub player: Player,
    pub rng: Rng,
    pub messages: Messages,
    pub commands: CommandQueue,
    pub events: EventBus,
}

pub fn create_stock_character(
    paths: &Paths,
    profile: StockBirth<'_>,
    log: &mut dyn Log,
) -> Result<StockCharacter, StockBirthError> {
    let (mut data, mut state) =
        GameData::load(paths, GameSeeds::default()).map_err(StockBirthError::Data)?;
    let race = data
        .player_races
        .iter()
        .find(|race| race.ridx == profile.race)
        .and_then(|race| race.name.clone())
        .ok_or(StockBirthError::Birth(BirthError::UnknownRace))?;
    let class = data
        .classes
        .records
        .iter()
        .find(|class| class.cidx == profile.class)
        .and_then(|class| class.name.clone())
        .ok_or(StockBirthError::Birth(BirthError::UnknownClass))?;
    let mut player = Player::default();
    options_init_defaults(
        &mut FileParserContext {
            user_dir: &paths.user,
            gamedata_dir: &paths.gamedata,
            text: &TextHooks::default(),
            host: &mut StdHost,
            log,
            error_limit: 0,
        },
        &mut player.opts,
    )
    .map_err(StockBirthError::Options)?;
    // These are the stock birth controls used by the pinned C capture.
    player.opts.opt[OPT_BIRTH_START_KIT as usize] = true;
    player.opts.opt[OPT_BIRTH_RANDARTS as usize] = false;
    player.opts.opt[OPT_BIRTH_KNOW_FLAVORS as usize] = false;
    player.opts.opt[OPT_BIRTH_KNOW_RUNES as usize] = false;

    let mut events = EventBus::default();
    let mut messages = std::mem::take(&mut state.messages);
    messages_init(&mut messages);
    player_init(&mut data, &mut state, &mut events, &mut player);
    let mut rng = Rng::default();
    rand_state_init(&mut rng, profile.seed);
    rng.rand_quick = false;
    let mut commands = CommandQueue::default();
    let mut ctx = BirthContext {
        data: &mut data,
        state: &mut state,
        player: &mut player,
        rng: &mut rng,
        messages: &mut messages,
        commands: &mut commands,
        events: &mut events,
    };
    try_make_simple_player(
        &mut ctx,
        paths,
        log,
        Some(&race),
        Some(&class),
        profile.name,
        |ctx, log| {
            store_reset(
                ctx.data,
                ctx.state,
                ctx.player,
                ctx.rng,
                ctx.messages,
                ctx.events,
                log,
            )
        },
    )
    .map_err(StockBirthError::Birth)?;
    Ok(StockCharacter {
        data,
        state,
        player,
        rng,
        messages,
        commands,
        events,
    })
}
