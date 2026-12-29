#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::game::message::msg;
use crate::list::options::OPT_BIRTH_FEELINGS;
use crate::player::types::{ChunkId, Player};
use crate::player::util::disturb;
use crate::types::state::{CommandQueue, EventBus, GameData, GameState, Messages, VariadicArg};
use std::ffi::CStr;

// Pinned obj_feeling_text (src/cmd-cave.c:1695-1708).
const OBJ_FEELING_TEXT: [&CStr; 11] = [
    c"Looks like any other level.",
    c"you sense an item of wondrous power!",
    c"there are superb treasures here.",
    c"there are excellent treasures here.",
    c"there are very good treasures here.",
    c"there are good treasures here.",
    c"there may be something worthwhile here.",
    c"there may not be much interesting here.",
    c"there aren't many treasures here.",
    c"there are only scraps of junk here.",
    c"there is naught but cobwebs here.",
];

// Pinned mon_feeling_text (src/cmd-cave.c:1715-1730).
const MON_FEELING_TEXT: [&CStr; 10] = [
    c"You are still uncertain about this place",
    c"Omens of death haunt this place",
    c"This place seems murderous",
    c"This place seems terribly dangerous",
    c"You feel anxious about this place",
    c"You feel nervous about this place",
    c"This place does not seem too risky",
    c"This place seems reasonably safe",
    c"This seems a tame, sheltered place",
    c"This seems a quiet, peaceful place",
];

/// Announce monster danger and, once known, the quality of items on this level.
/// Port of `src/cmd-cave.c:display_feeling:1737-1782`.
pub fn display_feeling(
    game_data: &GameData,
    player: &mut Player,
    chunk_id: ChunkId,
    messages: &mut Messages,
    command_queue: &mut CommandQueue,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    obj_only: bool,
) {
    if !player.opts.opt[OPT_BIRTH_FEELINGS as usize] {
        return;
    }
    if player.depth == 0 {
        msg(
            messages,
            event_bus,
            Some(c"Looks like a typical town."),
            &[],
        );
        return;
    }

    let chunk = game_state.chunk(chunk_id).expect("a chunk of the game");
    let (feeling, feeling_squares) = (chunk.feeling, chunk.feeling_squares);
    let obj_feeling = usize::from(feeling / 10);
    let mon_feeling = usize::from(feeling % 10);
    if obj_only {
        disturb(command_queue, event_bus, game_state, Some(player));
        msg(
            messages,
            event_bus,
            Some(c"You feel that %s"),
            &[VariadicArg::Text(OBJ_FEELING_TEXT[obj_feeling].into())],
        );
        return;
    }
    if feeling_squares < game_data.constants.feeling_need {
        msg(
            messages,
            event_bus,
            Some(c"%s."),
            &[VariadicArg::Text(MON_FEELING_TEXT[mon_feeling].into())],
        );
        return;
    }

    let obj_feeling = obj_feeling.min(OBJ_FEELING_TEXT.len() - 1);
    let mon_feeling = mon_feeling.min(MON_FEELING_TEXT.len() - 1);
    let join = if (mon_feeling <= 5) != (obj_feeling <= 6) {
        c", yet"
    } else {
        c", and"
    };
    msg(
        messages,
        event_bus,
        Some(c"%s%s %s"),
        &[
            VariadicArg::Text(MON_FEELING_TEXT[mon_feeling].into()),
            VariadicArg::Text(join.into()),
            VariadicArg::Text(OBJ_FEELING_TEXT[obj_feeling].into()),
        ],
    );
}

/// Repeat the current level feeling at the player's request.
/// Port of `src/cmd-cave.c:do_cmd_feeling:1785-1788`.
pub fn do_cmd_feeling(
    game_data: &GameData,
    player: &mut Player,
    chunk_id: ChunkId,
    messages: &mut Messages,
    command_queue: &mut CommandQueue,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
) {
    display_feeling(
        game_data,
        player,
        chunk_id,
        messages,
        command_queue,
        event_bus,
        game_state,
        false,
    );
}

#[test]
fn level_feelings_match_pinned_c_messages_and_disturbance() {
    use crate::cave::cave_new;
    use crate::game::message::{message_str, messages_init};

    let mut game_data = GameData::default();
    game_data.constants.feeling_need = 20;
    let mut game = GameState::default();
    let id = cave_new(&game_data, &mut game, 5, 6).unwrap();
    game.cave = Some(id);
    let mut rows = include_str!("../../../../parity/tests/fixtures/level-feeling.tsv").lines();
    assert_eq!(rows.next(), Some("mode\tfeeling\trunning\tupdate\tmessage"));
    for row in rows {
        let fields: Vec<&str> = row.split('\t').collect();
        let mode: i32 = fields[0].parse().unwrap();
        let feeling: u8 = fields[1].parse().unwrap();
        let mut player = Player {
            depth: if mode == 1 { 0 } else { 10 },
            ..Player::default()
        };
        player.opts.opt[OPT_BIRTH_FEELINGS as usize] = mode != 0;
        player.upkeep.running = 3;
        let chunk = game.chunk_mut(id).unwrap();
        chunk.feeling = feeling;
        chunk.feeling_squares = if mode == 2 { 19 } else { 20 };
        let mut messages = Messages::default();
        let mut event_bus = EventBus::default();
        let mut queue = CommandQueue::default();
        messages_init(&mut messages);
        if mode == 3 {
            do_cmd_feeling(
                &game_data,
                &mut player,
                id,
                &mut messages,
                &mut queue,
                &mut event_bus,
                &mut game,
            );
        } else {
            display_feeling(
                &game_data,
                &mut player,
                id,
                &mut messages,
                &mut queue,
                &mut event_bus,
                &mut game,
                mode == 4,
            );
        }
        let actual = message_str(&messages, 0).to_str().unwrap();
        let expected = if fields[4] == "-" { "" } else { fields[4] };
        assert_eq!(actual, expected, "mode {mode}, feeling {feeling}");
        assert_eq!(
            player.upkeep.running,
            fields[2].parse::<i32>().unwrap(),
            "{row}"
        );
        assert_eq!(
            player.upkeep.update,
            fields[3].parse::<u32>().unwrap(),
            "{row}"
        );
    }
}

// BEGIN GENERATED SIGNATURE STUBS

/// Go up one level
/// Port of `src/cmd-cave.c:do_cmd_go_up:56-95`.
pub fn do_cmd_go_up(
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
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Go down one level
/// Port of `src/cmd-cave.c:do_cmd_go_down:101-142`.
pub fn do_cmd_go_down(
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
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Open a closed/locked/jammed door or a closed/locked chest.
///
/// Unlocking a locked chest is worth one experience point; since doors are
/// player lockable, there is no experience for unlocking doors.
/// Port of `src/cmd-cave.c:do_cmd_open:235-316`.
pub fn do_cmd_open(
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
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Close an open door.
/// Port of `src/cmd-cave.c:do_cmd_close:395-446`.
pub fn do_cmd_close(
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
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Tunnel through "walls" (including rubble and doors, secret or otherwise)
///
/// Digging is very difficult without a "digger" weapon, but can be
/// accomplished by strong players using heavy weapons.
/// Port of `src/cmd-cave.c:do_cmd_tunnel:653-693`.
pub fn do_cmd_tunnel(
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
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Disarms a trap, or a chest
///
/// Traps must be visible, chests must be known trapped
/// Port of `src/cmd-cave.c:do_cmd_disarm:858-937`.
pub fn do_cmd_disarm(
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
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Port of `src/cmd-cave.c:do_cmd_alter:1005-1014`.
pub fn do_cmd_alter(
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
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Port of `src/cmd-cave.c:do_cmd_steal:1039-1048`.
pub fn do_cmd_steal(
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
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Move player in the given direction.
///
/// This routine should only be called when energy has been expended.
///
/// Note that this routine handles monsters in the destination grid,
/// and also handles attempting to move into walls/doors/rubble/etc.
/// Port of `src/cmd-cave.c:move_player:1058-1202`.
pub fn move_player(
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
    dir: i32,
    disarm: bool,
) {
    todo!()
}
/// Walk in the given direction.
/// Port of `src/cmd-cave.c:do_cmd_walk:1277-1313`.
pub fn do_cmd_walk(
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
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Walk into a trap.
/// Port of `src/cmd-cave.c:do_cmd_jump:1319-1352`.
pub fn do_cmd_jump(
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
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Start running.
///
/// Note that running while confused is not allowed.
/// Port of `src/cmd-cave.c:do_cmd_run:1359-1401`.
pub fn do_cmd_run(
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
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Automatically navigate to the nearest downstairs location.
///
/// Note that navigating while confused is not allowed.
/// Port of `src/cmd-cave.c:do_cmd_navigate_down:1408-1447`.
pub fn do_cmd_navigate_down(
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
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Automatically navigate to the nearest upstairs location.
///
/// Note that navigating while confused is not allowed.
/// Port of `src/cmd-cave.c:do_cmd_navigate_up:1454-1493`.
pub fn do_cmd_navigate_up(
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
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Start exploring.
///
/// Note that exploring while confused is not allowed.
/// Port of `src/cmd-cave.c:do_cmd_explore:1500-1543`.
pub fn do_cmd_explore(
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
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Start running with pathfinder.
///
/// Note that running while confused is not allowed.
/// Port of `src/cmd-cave.c:do_cmd_pathfind:1551-1572`.
pub fn do_cmd_pathfind(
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
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Stay still.  Search.  Enter stores.
/// Pick up treasure if "pickup" is true.
/// Port of `src/cmd-cave.c:do_cmd_hold:1580-1613`.
pub fn do_cmd_hold(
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
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Rest (restores hit points and mana and such)
/// Port of `src/cmd-cave.c:do_cmd_rest:1619-1677`.
pub fn do_cmd_rest(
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
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Spend a turn doing nothing
/// Port of `src/cmd-cave.c:do_cmd_sleep:1683-1687`.
pub fn do_cmd_sleep(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Make a monster perform an action.
///
/// Currently possible actions are cast a random spell, drop a random item,
/// stand still, or move (attacking any intervening monster).
/// Port of `src/cmd-cave.c:do_cmd_mon_command:1796-1987`.
pub fn do_cmd_mon_command(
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
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
