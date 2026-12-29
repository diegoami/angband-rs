//! Stock character replay through the first headless input boundary.

use std::fmt;
use std::io::{self, Write};

use angband::base::util::{Log, Quit};
use angband::game::paths::Paths;
use angband::game::world::on_new_level;
use angband::gen::generate::prepare_next_level;
use angband::gen::ChunkList;
use angband::list::tvals::TV_LIGHT;
use angband::obj::util::lookup_sval;
use angband::player::calcs::{
    redraw_stuff_with_map_update, update_stuff, PlayerDisplay, PR_ITEMLIST, PR_MAP, PR_MONLIST,
    PR_REFRESH_MAP, PR_STATE,
};
use angband::types::misc::ObjectKindId;
use angband::types::state::Ui;
use angband::types::target::Target;

use crate::player_dump::write_player_dump;
use crate::stock_birth::{create_stock_character, StockBirth, StockBirthError, StockCharacter};
use crate::stock_setup::StockSetupError;

/// The two snapshots taken by the stock terminal replay.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StockTerminalStage {
    Town,
    LevelFive,
}

#[derive(Debug)]
pub enum StockTerminalError {
    Birth(StockBirthError),
    Town(Quit),
    Setup(StockSetupError),
    Output(io::Error),
}

impl fmt::Display for StockTerminalError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Birth(error) => error.fmt(out),
            Self::Town(Quit::Fatal(reason)) => {
                write!(out, "could not start town ({})", reason.to_string_lossy())
            }
            Self::Town(Quit::Clean) => out.write_str("town startup quit before the first input"),
            Self::Setup(error) => write!(out, "could not apply the stock replay setup ({error:?})"),
            Self::Output(error) => write!(out, "could not write player dump ({error})"),
        }
    }
}

impl std::error::Error for StockTerminalError {}

struct StockTerminalUi;
impl Ui for StockTerminalUi {}

const DISPLAY: PlayerDisplay<'static> = PlayerDisplay {
    character_generated: true,
    map_is_visible: &|| true,
};

/// Run ordinary birth, town preparation, level entry, and the initial display update.
pub fn start_stock_terminal_replay(
    paths: &Paths,
    profile: StockBirth<'_>,
    log: &mut dyn Log,
) -> Result<StockCharacter, StockTerminalError> {
    let mut character =
        create_stock_character(paths, profile, log).map_err(StockTerminalError::Birth)?;
    let mut target = Target::default();
    let mut ui = StockTerminalUi;
    character.player.upkeep.autosave = false;
    prepare_next_level(
        paths,
        &mut character.data,
        &mut character.state,
        &mut character.player,
        &mut ChunkList::default(),
        &mut target,
        &mut character.rng,
        &mut character.messages,
        &mut character.commands,
        &mut character.events,
        &mut ui,
        log,
        false,
    )
    .map_err(StockTerminalError::Town)?;
    on_new_level(
        &mut character.data,
        &mut character.state,
        &mut character.player,
        &mut target,
        &mut character.rng,
        &mut character.messages,
        &mut character.commands,
        &mut character.events,
        &DISPLAY,
        &mut |_, _, _, _, _| false,
    );
    // The pinned frontend refreshes these windows before delivering the first key.
    character.player.upkeep.redraw |= PR_MAP | PR_STATE | PR_MONLIST | PR_ITEMLIST;
    update_stuff(
        &mut character.data,
        &mut character.state,
        &mut character.rng,
        &mut character.messages,
        &mut character.commands,
        &mut character.events,
        &DISPLAY,
        &mut character.player,
    );
    redraw_stuff_with_map_update(
        &mut character.events,
        &DISPLAY,
        &mut character.player,
        |player| {
            // The whole-map event requests the terminal refresh (ui-display.c).
            player.upkeep.redraw |= PR_REFRESH_MAP;
        },
    );
    Ok(character)
}

/// Apply the pinned `set-player level 5` and `give-object light:Lantern` script.
pub fn apply_stock_terminal_setup(character: &mut StockCharacter) -> Result<(), StockSetupError> {
    character.set_replay_level(5, &DISPLAY)?;
    let kinds = &character.data.object_kinds.records;
    let sval = lookup_sval(kinds, TV_LIGHT, Some(c"Lantern"));
    let kind = kinds
        .iter()
        .find(|kind| kind.tval == TV_LIGHT && kind.sval == sval)
        .ok_or(StockSetupError::ObjectKind)?;
    character.give_replay_object(ObjectKindId(kind.kidx), None, &DISPLAY)
}

/// Write the selected stock terminal boundary as the ordinary player JSONL dump.
pub fn write_stock_terminal_dump(
    out: &mut impl Write,
    paths: &Paths,
    profile: StockBirth<'_>,
    stage: StockTerminalStage,
    log: &mut dyn Log,
) -> Result<(), StockTerminalError> {
    let mut character = start_stock_terminal_replay(paths, profile, log)?;
    if stage == StockTerminalStage::LevelFive {
        apply_stock_terminal_setup(&mut character).map_err(StockTerminalError::Setup)?;
    }
    write_player_dump(out, &character.data, &character.state, &character.player)
        .map_err(StockTerminalError::Output)
}
