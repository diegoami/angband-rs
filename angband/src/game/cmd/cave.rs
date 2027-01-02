#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::cave::map::{expose_to_sun, square_light_spot};
use crate::cave::square::{
    square, square_apparent_name, square_digging, square_forget, square_hasgoldvein,
    square_iscloseddoor, square_isdiggable, square_isknown, square_isperm, square_isrubble,
    square_isseen, square_memorize, square_object, square_tunnel_wall,
};
use crate::game::message::{msg, sound};
use crate::game::world::is_daytime;
use crate::gen::util::{place_gold, place_object};
use crate::list::message::MSG_DIG;
use crate::list::options::OPT_BIRTH_FEELINGS;
use crate::list::origins::{ORIGIN_FLOOR, ORIGIN_RUBBLE};
use crate::obj::ignore::ignore_item_ok;
use crate::player::path::{digging_preview, DiggingTool};
use crate::player::types::{ChunkId, Player};
use crate::player::util::disturb;
use crate::types::misc::Loc;
use crate::types::state::{
    CommandQueue, EventBus, GameData, GameState, Messages, Rng, VariadicArg,
};
use std::ffi::{CStr, CString};

const PU_UPDATE_VIEW: u32 = 0x0000_0020; // src/player-calcs.h
const PU_MONSTERS: u32 = 0x0000_0040; // src/player-calcs.h

/// Check the tunnel destination and correct stale terrain memory on rejection.
/// Port of `src/cmd-cave.c:do_cmd_tunnel_test:452-484`.
fn do_cmd_tunnel_test(
    data: &GameData,
    state: &mut GameState,
    player: &mut Player,
    messages: &mut Messages,
    events: &mut EventBus,
    chunk: ChunkId,
    grid: Loc,
) -> bool {
    if !square_isknown(state, player, chunk, grid) {
        msg(messages, events, Some(c"You see nothing there."), &[]);
        return false;
    }

    let live = state.chunk(chunk).expect("the live cave");
    let remembered = state
        .chunk(player.cave.expect("the player's known cave"))
        .expect("the remembered cave");
    if square_isperm(data, live, grid) {
        msg(
            messages,
            events,
            Some(c"This seems to be permanent rock."),
            &[],
        );
        if !square_isperm(data, remembered, grid) {
            square_memorize(state, player, chunk, grid);
            square_light_spot(state, player, events, chunk, grid);
        }
        return false;
    }

    if !(square_isdiggable(data, live, grid) || square_iscloseddoor(data, live, grid)) {
        msg(
            messages,
            events,
            Some(c"You see nothing there to tunnel."),
            &[],
        );
        if square_isdiggable(data, remembered, grid) || square_iscloseddoor(data, remembered, grid)
        {
            square_forget(state, player, chunk, grid);
            square_light_spot(state, player, events, chunk, grid);
        }
        return false;
    }

    true
}

/// Remove a tunnelable feature, signal its sound and schedule visual updates.
/// Port of `src/cmd-cave.c:twall:497-517`.
fn twall(
    data: &mut GameData,
    state: &mut GameState,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    events: &mut EventBus,
    chunk: ChunkId,
    grid: Loc,
) -> bool {
    let live = state.chunk(chunk).expect("the live cave");
    if !(square_isdiggable(data, live, grid) || square_iscloseddoor(data, live, grid)) {
        return false;
    }

    sound(player, events, MSG_DIG);
    square_forget(state, player, chunk, grid);
    square_tunnel_wall(data, player, rng, messages, events, state, chunk, grid);
    player.upkeep.update |= PU_UPDATE_VIEW | PU_MONSTERS;
    true
}

/// Attempt one terrain-only tunnel action and report whether it can repeat.
/// Port of `src/cmd-cave.c:do_cmd_tunnel_aux:527-644`.
fn do_cmd_tunnel_aux(
    data: &mut GameData,
    state: &mut GameState,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    events: &mut EventBus,
    chunk: ChunkId,
    grid: Loc,
) -> bool {
    if !do_cmd_tunnel_test(data, state, player, messages, events, chunk, grid) {
        return false;
    }

    let live = state.chunk(chunk).expect("the live cave");
    let rubble = square_isrubble(data, live, grid);
    let gold = square_hasgoldvein(data, live, grid);
    let (chances, tool) = digging_preview(data, state, player);
    let tool = VariadicArg::Text(match tool {
        DiggingTool::Hands => c"with your hands".into(),
        DiggingTool::Weapon => c"with your weapon".into(),
        DiggingTool::SwapDigger => c"with your swap digger".into(),
    });
    let dig = square_digging(data, live, grid);
    let chance = if let Some(chance) = chances.get((dig - 1) as usize) {
        *chance
    } else {
        let feature = &data.features[usize::from(square(live, grid).expect("the dig grid").feat)];
        let name = feature.name.clone().unwrap_or_else(|| {
            CString::new(format!("Terrain index {}", feature.fidx)).expect("the terrain index")
        });
        msg(
            messages,
            events,
            Some(c"%s has misconfigured digging chance; please report this bug."),
            &[VariadicArg::Text(name)],
        );
        chances[3] // DIGGING_GRANITE
    };
    let succeeded = chance > rng.randint0(1600);

    if succeeded && twall(data, state, player, rng, messages, events, chunk, grid) {
        let level = i32::from(player.depth);
        if rubble {
            msg(
                messages,
                events,
                Some(c"You have removed the rubble %s."),
                &[tool],
            );
            if rng.randint0(100) < 10 && level != 0 {
                place_object(
                    data,
                    state,
                    player,
                    rng,
                    messages,
                    events,
                    chunk,
                    grid,
                    level,
                    false,
                    false,
                    ORIGIN_RUBBLE as u8,
                    0,
                );
                let live = state.chunk(chunk).expect("the live cave");
                if let Some(object) = square_object(live, grid).and_then(|id| live.object(id)) {
                    let known = player
                        .cave
                        .and_then(|id| state.chunk(id))
                        .and_then(|memory| memory.object(object.known?));
                    if !ignore_item_ok(data, state, Some(player), Some(object), known)
                        && square_isseen(live, grid)
                    {
                        msg(messages, events, Some(c"You have found something!"), &[]);
                    }
                }
            }
        } else if gold {
            place_gold(
                data,
                state,
                player,
                rng,
                messages,
                events,
                chunk,
                grid,
                level,
                ORIGIN_FLOOR as u8,
            );
            msg(
                messages,
                events,
                Some(c"You have found something digging %s!"),
                &[tool],
            );
        } else {
            msg(
                messages,
                events,
                Some(c"You have finished the tunnel %s."),
                &[tool],
            );
        }

        if state.chunk(chunk).expect("the live cave").depth == 0 {
            let daytime = is_daytime(data, state);
            let live = state.chunk_mut(chunk).expect("the live cave");
            expose_to_sun(data, live, grid, daytime);
        }
        square_memorize(state, player, chunk, grid);
        square_light_spot(state, player, events, chunk, grid);
        player.upkeep.update |= PU_UPDATE_VIEW | PU_MONSTERS;
        return false;
    }

    let repeat = chance > 0;
    if rubble {
        let text = if repeat {
            c"You dig in the rubble %s."
        } else {
            c"You dig in the rubble %s with little effect."
        };
        msg(messages, events, Some(text), &[tool]);
    } else {
        let remembered = state
            .chunk(player.cave.expect("the player's known cave"))
            .expect("the remembered cave");
        let name = VariadicArg::Text(
            square_apparent_name(data, remembered, grid)
                .unwrap_or(c"")
                .into(),
        );
        if repeat {
            msg(
                messages,
                events,
                Some(c"You tunnel into the %s %s."),
                &[name, tool],
            );
        } else {
            msg(
                messages,
                events,
                Some(c"You chip away futilely %s at the %s."),
                &[tool, name],
            );
        }
    }
    repeat
}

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

#[test]
fn tunnel_terrain_matches_pinned_c_memory_features_and_events() {
    use crate::base::bitflag::flag_on;
    use crate::base::types::loc;
    use crate::cave::cave_new;
    use crate::data::gamedata::GameSeeds;
    use crate::game::event::event_add_handler;
    use crate::game::message::{message_str, messages_init, messages_num};
    use crate::list::message::MSG_GENERIC;
    use crate::list::options::OPT_USE_SOUND;
    use crate::list::square_flags::SQUARE_SEEN;
    use crate::list::terrain::FEAT_FLOOR;
    use crate::types::cave::SQUARE_SIZE;
    use crate::types::event::{GameEventData, GameEventType};
    use crate::types::misc::HostDataId;
    use crate::types::state::Paths;
    use std::cell::RefCell;
    use std::ffi::CString;
    use std::path::Path;

    thread_local! {
        static EVENTS: RefCell<String> = const { RefCell::new(String::new()) };
    }

    fn observe(kind: GameEventType, data: Option<&mut GameEventData>, _user: Option<HostDataId>) {
        let event = match (kind, data) {
            (GameEventType::EVENT_MAP, Some(GameEventData::Point(grid))) => {
                assert_eq!(*grid, loc(2, 1));
                'r'
            }
            (GameEventType::EVENT_SOUND, Some(GameEventData::Message(message))) => {
                assert_eq!(message.r#type, MSG_DIG);
                assert!(message.msg.is_none());
                's'
            }
            (GameEventType::EVENT_MESSAGE, Some(GameEventData::Message(message))) => {
                assert_eq!(message.r#type, MSG_GENERIC);
                assert!(message.msg.is_some());
                'm'
            }
            _ => panic!("unexpected tunneling event {kind:?}"),
        };
        EVENTS.with(|trace| trace.borrow_mut().push(event));
    }

    let gamedata = Path::new(env!("CARGO_MANIFEST_DIR")).join("../engine/angband/lib/gamedata");
    let user = std::env::temp_dir().join(format!("angband-tunnel-terrain-{}", std::process::id()));
    std::fs::create_dir_all(&user).unwrap();
    let paths = Paths {
        gamedata: CString::new(gamedata.as_os_str().as_encoded_bytes()).unwrap(),
        user: CString::new(user.as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let (mut data, mut state) = GameData::load(&paths, GameSeeds::default()).unwrap();
    std::fs::remove_dir_all(user).unwrap();
    let live_id = cave_new(&data, &mut state, 4, 5).unwrap();
    let known_id = cave_new(&data, &mut state, 4, 5).unwrap();
    state.cave = Some(live_id);
    state.character_dungeon = true;
    let grid = loc(2, 1);
    let mut events = EventBus::default();
    for kind in [
        GameEventType::EVENT_MAP,
        GameEventType::EVENT_SOUND,
        GameEventType::EVENT_MESSAGE,
    ] {
        event_add_handler(&mut events, kind, observe, None);
    }

    let vectors = include_str!("../../../../parity/tests/fixtures/live-tunnel-terrain.tsv");
    assert_eq!(vectors.lines().count(), 29);
    for row in vectors.lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let [name, operation, live, known, seen, use_sound, expected @ ..] = fields.as_slice()
        else {
            panic!("invalid tunneling vector: {row}");
        };
        let live: u8 = live.parse().unwrap();
        let known: i32 = known.parse().unwrap();
        let mut player = Player {
            cave: (known >= 0).then_some(known_id),
            ..Player::default()
        };
        player.upkeep.update = 1; // PU_BONUS
        player.upkeep.redraw = 2; // PR_TITLE
        player.opts.opt[OPT_USE_SOUND as usize] = *use_sound == "1";
        let chunk = state.chunk_mut(live_id).unwrap();
        chunk.feat_count.fill(0);
        chunk.feat_count[usize::from(live)] = 1;
        let tile = &mut chunk.squares[1][2];
        tile.feat = live;
        tile.info = [0; SQUARE_SIZE];
        if *seen == "1" {
            flag_on(&mut tile.info, SQUARE_SIZE, SQUARE_SEEN);
        }
        if player.cave.is_some() {
            state.chunk_mut(known_id).unwrap().squares[1][2].feat = u8::try_from(known).unwrap();
        }
        let mut messages = Messages::default();
        messages_init(&mut messages);
        let mut rng = Rng::default();
        let result = match *operation {
            "test" => do_cmd_tunnel_test(
                &data,
                &mut state,
                &mut player,
                &mut messages,
                &mut events,
                live_id,
                grid,
            ),
            "remove" => twall(
                &mut data,
                &mut state,
                &mut player,
                &mut rng,
                &mut messages,
                &mut events,
                live_id,
                grid,
            ),
            _ => panic!("invalid tunneling operation: {operation}"),
        };
        let trace = EVENTS.with(|trace| trace.take());
        let chunk = state.chunk(live_id).unwrap();
        let remembered = player.cave.map_or(-1, |id| {
            i32::from(state.chunk(id).unwrap().squares[1][2].feat)
        });
        let message = message_str(&messages, 0).to_str().unwrap();
        let actual = format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            i32::from(result),
            chunk.squares[1][2].feat,
            remembered,
            chunk.feat_count[usize::from(live)],
            chunk.feat_count[FEAT_FLOOR as usize],
            player.upkeep.update,
            player.upkeep.redraw,
            if trace.is_empty() { "-" } else { &trace },
            messages_num(&messages),
            if message.is_empty() { "-" } else { message },
        );
        assert_eq!(actual, expected.join("\t"), "{name}");
    }
}

/// Tunnel through "walls" (including rubble and doors, secret or otherwise)
///
/// Digging is very difficult without a "digger" weapon, but can be
/// accomplished by strong players using heavy weapons.
/// Port of `src/cmd-cave.c:do_cmd_tunnel:653-693`.
pub fn do_cmd_tunnel(
    paths: &crate::types::state::Paths,
    context: &mut crate::player::timed::PlayerTimedContext<'_>,
    messages: &mut crate::types::state::Messages,
    target: &mut crate::types::target::Target,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    timed_hooks: &mut dyn crate::player::timed::PlayerTimedHooks,
    panel_contains: &dyn Fn(crate::types::misc::Loc) -> bool,
    relocate: &mut crate::mon::util::ShapeRelocation<'_>,
    slot: crate::game::cmd::core::CommandSlot,
) {
    use crate::base::types::loc_sum;
    use crate::cave::DDGRID;
    use crate::game::cmd::core::cmd_get_direction;
    use crate::player::attack::py_attack;
    use crate::player::util::player_confuse_dir;

    const CMD_OK: i32 = 0;

    let mut dir = 0i32;
    let mut more = false;

    /* Get arguments */
    if cmd_get_direction(
        context.player,
        context.commands,
        context.state,
        ui,
        slot,
        c"direction",
        &mut dir,
        false,
    ) != CMD_OK
    {
        return;
    }

    let Some(chunk) = context.state.cave else {
        return;
    };

    /* Get location */
    let mut grid = loc_sum(context.player.grid, DDGRID[dir as usize]);

    /* Oops */
    if !do_cmd_tunnel_test(
        context.data,
        context.state,
        context.player,
        messages,
        context.events,
        chunk,
        grid,
    ) {
        /* Cancel repeat */
        disturb(
            context.commands,
            context.events,
            context.state,
            Some(context.player),
        );
        return;
    }

    /* Take a turn */
    context.player.upkeep.energy_use = i32::from(context.data.constants.move_energy);

    /* Apply confusion */
    if player_confuse_dir(
        context.rng,
        messages,
        context.events,
        Some(context.player),
        Some(&mut dir),
        false,
    ) {
        /* Get location */
        grid = loc_sum(context.player.grid, DDGRID[dir as usize]);
    }

    /* Attack any monster we run into */
    let has_monster = context
        .state
        .chunk(chunk)
        .and_then(|cave| square(cave, grid))
        .is_some_and(|sq| sq.mon > 0);
    if has_monster {
        msg(
            messages,
            context.events,
            Some(c"There is a monster in the way!"),
            &[],
        );
        py_attack(
            paths,
            context,
            messages,
            target,
            ui,
            log,
            timed_hooks,
            panel_contains,
            relocate,
            grid,
        );
    } else {
        /* Tunnel through walls */
        more = do_cmd_tunnel_aux(
            context.data,
            context.state,
            context.player,
            context.rng,
            messages,
            context.events,
            chunk,
            grid,
        );
    }

    /* Cancel repetition unless we can continue */
    if !more {
        disturb(
            context.commands,
            context.events,
            context.state,
            Some(context.player),
        );
    }
}

#[cfg(test)]
#[allow(clippy::items_after_test_module)] // Generated signatures remain at the end.
#[path = "../../../../parity/tests/fixtures/live-tunnel-terrain-action.rs"]
mod tunnel_terrain_action_tests;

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
