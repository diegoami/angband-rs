#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::cave::scatter;
use crate::cave::square::{square_changeable, square_isdoor, square_ispassable, square_set_feat};
use crate::game::message::msg;
use crate::list::terrain::FEAT_MORE;
use crate::mon::types::Monster;
use crate::obj::pile::{push_objects, PushMimicContext};
use crate::obj::types::Object;
use crate::player::types::{Player, Quest};
use crate::types::cave::Chunk;
use crate::types::misc::{Loc, MonsterRaceId};
use crate::types::state::{
    ArtifactUpkeep, CommandQueue, EventBus, GameData, GameState, Log, Lore, Messages, Paths, Rng,
    Stores, Ui,
};
use crate::types::target::Target;

const PU_UPDATE_VIEW: u32 = 0x0000_0020;
const PU_MONSTERS: u32 = 0x0000_0040;
const PR_TITLE: u32 = 0x0000_0002;

/// Copy the quest definitions into private, unstarted player records.
/// Rust ownership signature.
/// Port of `src/player-quest.c:player_quests_reset:157-171`.
pub fn player_quests_reset(game_data: &GameData, p: &mut Player) {
    p.quests = game_data
        .quests
        .iter()
        .map(|quest| Quest {
            name: quest.name.clone(),
            level: quest.level,
            race: quest.race,
            max_num: quest.max_num,
            ..Quest::default()
        })
        .collect();
}

/// Check if the given level is a quest level.
/// Port of `src/player-quest.c:is_quest:140-152`.
pub fn is_quest(_game_data: &GameData, p: Option<&mut Player>, level: i32) -> bool {
    level != 0 && p.is_some_and(|p| p.quests.iter().any(|quest| i32::from(quest.level) == level))
}

/// Free the player's quest records.
/// Port of `src/player-quest.c:player_quests_free:176-183`.
pub fn player_quests_free(_game_data: &GameData, p: Option<&mut Player>) {
    if let Some(p) = p {
        p.quests = Vec::new();
    }
}

/// Compatibility entry point for the generated quest-check signature.
///
/// The active cave is selected through `GameState`, as in the pinned C.
/// Port of `src/player-quest.c:quest_check:219-258`.
pub fn quest_check(
    paths: &Paths,
    game_data: &mut GameData,
    _chunk: &mut Chunk<Object, Monster>,
    _stores: &mut Stores,
    _lore: &mut Lore,
    _artifact_upkeep: &mut ArtifactUpkeep,
    rng: &mut Rng,
    messages: &mut Messages,
    command_queue: &mut CommandQueue,
    event_bus: &mut EventBus,
    target: &mut Target,
    game_state: &mut GameState,
    ui: &mut dyn Ui,
    log: &mut dyn Log,
    p: Option<&mut Player>,
    m: Option<&Monster>,
) -> bool {
    let (Some(p), Some(m)) = (p, m) else {
        return false;
    };
    let Some(race) = m.race else {
        return false;
    };
    check_defeated_monster(
        paths,
        game_data,
        rng,
        messages,
        command_queue,
        event_bus,
        target,
        game_state,
        ui,
        log,
        p,
        race,
        m.grid,
    )
}

/// Record a defeated monster against its quests and create stairs on completion.
/// Port of `src/player-quest.c:build_quest_stairs:188-214` and
/// `src/player-quest.c:quest_check:219-258`.
pub fn check_defeated_monster(
    paths: &Paths,
    game_data: &mut GameData,
    rng: &mut Rng,
    messages: &mut Messages,
    command_queue: &mut CommandQueue,
    event_bus: &mut EventBus,
    target: &mut Target,
    game_state: &mut GameState,
    ui: &mut dyn Ui,
    log: &mut dyn Log,
    p: &mut Player,
    race: MonsterRaceId,
    defeated_grid: Loc,
) -> bool {
    let Some(cave) = game_state.cave else {
        return false;
    };
    let Some(chunk) = game_state.chunk(cave) else {
        return false;
    };

    let mut completed = false;
    let mut remaining = 0;
    for quest in &mut p.quests {
        if i32::from(quest.level) == chunk.depth && quest.race == Some(race) {
            quest.cur_num += 1;
            if quest.cur_num == quest.max_num {
                quest.level = 0;
                completed = true;
            }
        }
        remaining += usize::from(quest.level != 0);
    }
    if !completed {
        return false;
    }

    let mut grid = defeated_grid;
    let mut next = p.grid;
    while !square_changeable(game_data, chunk, grid)
        && square_ispassable(game_data, chunk, grid)
        && !square_isdoor(game_data, chunk, grid)
    {
        scatter(game_data, rng, chunk, &mut next, grid, 1, false);
        grid = next;
    }

    push_objects(
        game_data,
        game_state,
        p,
        rng,
        messages,
        event_bus,
        grid,
        Some(PushMimicContext {
            paths,
            command_queue,
            target,
            ui,
            log,
        }),
    );
    msg(
        messages,
        event_bus,
        Some(c"A magical staircase appears..."),
        &[],
    );
    square_set_feat(
        game_data, p, rng, messages, event_bus, game_state, cave, grid, FEAT_MORE,
    );
    p.upkeep.update |= PU_UPDATE_VIEW | PU_MONSTERS;

    if remaining == 0 {
        p.total_winner = 1;
        p.upkeep.redraw |= PR_TITLE;
        msg(messages, event_bus, Some(c"*** CONGRATULATIONS ***"), &[]);
        msg(messages, event_bus, Some(c"You have won the game!"), &[]);
        msg(
            messages,
            event_bus,
            Some(c"You may retire (key is shift-q) when you are ready."),
            &[],
        );
    }
    true
}
