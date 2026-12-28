#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// Energy per 100 movement energy units, in groups of ten speeds (game-world.c:68-90).
#[rustfmt::skip]
const EXTRACT_ENERGY: [u8; 200] = [
     1,  1,  1,  1,  1,  1,  1,  1,  1,  1,
     1,  1,  1,  1,  1,  1,  1,  1,  1,  1,
     1,  1,  1,  1,  1,  1,  1,  1,  1,  1,
     1,  1,  1,  1,  1,  1,  1,  1,  1,  1,
     1,  1,  1,  1,  1,  1,  1,  1,  1,  1,
     1,  1,  1,  1,  1,  1,  1,  1,  1,  1,
     1,  1,  1,  1,  1,  1,  1,  1,  1,  1,
     2,  2,  2,  2,  2,  2,  2,  2,  2,  2,
     2,  2,  2,  2,  2,  2,  2,  3,  3,  3,
     3,  3,  3,  3,  3,  4,  4,  4,  4,  4,
     5,  5,  5,  5,  6,  6,  7,  7,  8,  9,
    10, 11, 12, 13, 14, 15, 16, 17, 18, 19,
    20, 21, 22, 23, 24, 25, 26, 27, 28, 29,
    30, 31, 32, 33, 34, 35, 36, 36, 37, 37,
    38, 38, 39, 39, 40, 40, 40, 41, 41, 41,
    42, 42, 42, 43, 43, 43, 44, 44, 44, 44,
    45, 45, 45, 45, 45, 46, 46, 46, 46, 46,
    47, 47, 47, 47, 47, 48, 48, 48, 48, 48,
    49, 49, 49, 49, 49, 49, 49, 49, 49, 49,
    49, 49, 49, 49, 49, 49, 49, 49, 49, 49,
];

/// Return the amount of energy gained in a turn for a speed index in `0..200`.
/// Port of `src/game-world.c:turn_energy:136-139`.
pub fn turn_energy(game_data: &crate::types::state::GameData, speed: i32) -> i32 {
    i32::from(EXTRACT_ENERGY[speed as usize]) * i32::from(game_data.constants.move_energy) / 100
}

/// Check the first half of the configured day against the game clock.
/// Port of `src/game-world.c:is_daytime:125-131`.
pub fn is_daytime(
    game_data: &crate::types::state::GameData,
    game_state: &crate::types::state::GameState,
) -> bool {
    let cycle = 10 * i64::from(game_data.constants.day_length);
    cycle != 0 && i64::from(game_state.turn) % cycle < cycle / 2
}

/// Play an ambient sound dependent on dungeon level, and day or night in town
/// Port of `src/game-world.c:play_ambient_sound:257-275`.
pub fn play_ambient_sound(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &crate::types::state::GameState,
) {
    use crate::game::message::sound;
    use crate::list::message::{
        MSG_AMBIENT_DAY, MSG_AMBIENT_DNG1, MSG_AMBIENT_DNG2, MSG_AMBIENT_DNG3, MSG_AMBIENT_DNG4,
        MSG_AMBIENT_DNG5, MSG_AMBIENT_NITE,
    };

    let message = match player.depth {
        0 if is_daytime(game_data, game_state) => MSG_AMBIENT_DAY,
        0 => MSG_AMBIENT_NITE,
        ..=20 => MSG_AMBIENT_DNG1,
        21..=40 => MSG_AMBIENT_DNG2,
        41..=60 => MSG_AMBIENT_DNG3,
        61..=80 => MSG_AMBIENT_DNG4,
        _ => MSG_AMBIENT_DNG5,
    };
    sound(player, event_bus, message);
}
// BEGIN GENERATED SIGNATURE STUBS

/// Find a level by its name
/// Port of `src/game-world.c:level_by_name:95-105`.
pub fn level_by_name<'a>(
    game_state: &'a crate::types::state::GameState,
    name: Option<&'a std::ffi::CStr>,
) -> Option<&'a mut crate::types::state::OpaqueLevel> {
    todo!()
}
/// Find a level by its depth
/// Port of `src/game-world.c:level_by_depth:110-120`.
pub fn level_by_depth(
    game_state: &crate::types::state::GameState,
    depth: i32,
) -> Option<&mut crate::types::state::OpaqueLevel> {
    todo!()
}
/// Handle things that need updating once every 10 game turns
/// Port of `src/game-world.c:process_world:457-763`.
pub fn process_world(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
) {
    todo!()
}
/// Process player commands from the command queue, finishing when there is a
/// command using energy (any regular game command), or we run out of commands
/// and need another from the user, or the character changes level or dies, or
/// the game is stopped.
///
/// Notice the annoying code to handle "pack overflow", which
/// must come first just in case somebody manages to corrupt
/// the savefiles by clever use of menu commands or something. (Can go? NRM)
///
/// Notice the annoying code to handle "monster memory" changes,
/// which allows us to avoid having to update the window flags
/// every time we change any internal monster memory field, and
/// also reduces the number of times that the recall window must
/// be redrawn.
/// Port of `src/game-world.c:process_player:863-927`.
pub fn process_player(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
) {
    todo!()
}
/// Housekeeping on arriving on a new level
/// Port of `src/game-world.c:on_new_level:932-988`.
pub fn on_new_level(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
) {
    todo!()
}
/// The main game loop.
///
/// This function will run until the player needs to enter a command, or closes
/// the game, or the character dies.
/// Port of `src/game-world.c:run_game_loop:1016-1144`.
pub fn run_game_loop(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    chunk_list: &mut crate::types::state::ChunkList,
    dun: &mut crate::types::state::Dun,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
) {
    todo!()
}
/// Recompute the noise, from the player, that monsters can use to track the
/// player.
///
/// \param p is the player making the noise.
/// \param origin will, if not NULL, cause the position in *origin to be
/// used as the source of the noise rather than p->grid.
/// \param falloff will, if not NULL, cause the falloff with an additional
/// grid of distance to be *falloff rather than a value dependent on the current
/// state in p.
///
/// Every turn, the character makes enough noise that nearby monsters can use
/// it to home in.
///
/// This function actually just computes distance from the player; this is
/// used in combination with the player's stealth value to determine what
/// monsters can hear.  We mark the player's grid with 0, then fill in the noise
/// field of every grid that the player can reach with that "noise"
/// (actally distance) plus the number of steps needed to reach that grid
/// - so higher values mean further from the player.
///
/// Monsters use this information by moving to adjacent grids with lower noise
/// values, thereby homing in on the player even though twisty tunnels and
/// mazes.  Monsters have a hearing value, which is the largest sound value
/// they can detect.
/// Port of `src/game-world.c:make_noise:1173-1238`.
pub fn make_noise(
    game_data: &crate::types::state::GameData,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::player::types::Player>,
    origin: Option<&crate::types::misc::Loc>,
    falloff: Option<&u16>,
) {
    todo!()
}
/// Remove all noise caused by the player.
/// Port of `src/game-world.c:forget_noise:1244-1253`.
pub fn forget_noise(
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
) {
    todo!()
}
/// Fast-forward player caused scent for a cave restored from the chunk list.
/// Port of `src/game-world.c:age_scent:1259-1288`.
pub fn age_scent(
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    game_state: &crate::types::state::GameState,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS

#[cfg(test)]
mod tests {
    use super::play_ambient_sound;
    use crate::game::event::event_add_handler;
    use crate::list::options::OPT_USE_SOUND;
    use crate::player::types::Player;
    use crate::types::event::{GameEventData, EVENT_SOUND};
    use crate::types::state::{EventBus, GameData, GameState};
    use std::cell::Cell;

    #[test]
    fn level_entry_emits_the_pinned_ambient_sound() {
        thread_local! {
            static SOUND: Cell<Option<i32>> = const { Cell::new(None) };
        }

        let mut data = GameData::default();
        data.constants.day_length = 100;
        let mut state = GameState::default();
        let mut player = Player::default();
        player.opts.opt[OPT_USE_SOUND as usize] = true;
        let mut bus = EventBus::default();
        event_add_handler(
            &mut bus,
            EVENT_SOUND,
            |_, data, _| {
                let Some(GameEventData::Message(message)) = data else {
                    panic!("expected a sound message");
                };
                assert!(message.msg.is_none());
                assert_eq!(SOUND.replace(Some(message.r#type)), None);
            },
            None,
        );

        // Depth, turn, and message from game-world.c and list-message.h at the pin.
        for (depth, turn, message) in [
            (0, 0, 131),
            (0, 499, 131),
            (0, 500, 132),
            (0, 999, 132),
            (0, 1000, 131),
            (1, 500, 133),
            (20, 0, 133),
            (21, 0, 134),
            (40, 0, 134),
            (41, 0, 135),
            (60, 0, 135),
            (61, 0, 136),
            (80, 0, 136),
            (81, 0, 137),
        ] {
            player.depth = depth;
            state.turn = turn;
            play_ambient_sound(&data, &mut player, &mut bus, &state);
            assert_eq!(SOUND.take(), Some(message), "depth {depth}, turn {turn}");
        }

        player.opts.opt[OPT_USE_SOUND as usize] = false;
        play_ambient_sound(&data, &mut player, &mut bus, &state);
        assert_eq!(SOUND.take(), None);
    }
}
