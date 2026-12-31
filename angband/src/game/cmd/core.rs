#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use std::ffi::{CStr, CString};

use crate::game::input::get_rep_dir;
use crate::list::player_timed::{TMD_BLOODLUST, TMD_COMMAND};
use crate::player::timed::PlayerTimedContext;
use crate::player::util::player_attack_random_monster;
use crate::types::cave::DIR_NONE;
use crate::types::cmd::{CmdCode, CmdContext};
use crate::types::misc::{Errr, Loc, ObjectContainer, ObjectRef};

// `src/cmd-core.c:239-244` and `src/player-calcs.h:66`.
const CMD_QUEUE_SIZE: usize = 20;
const PR_STATE: u32 = 0x0000_8000;

// `src/cmd-core.h:cmd_return_codes`.
const CMD_OK: i32 = 0;
const CMD_ARG_NOT_PRESENT: i32 = -1;
const CMD_ARG_WRONG_TYPE: i32 = -2;
const CMD_ARG_ABORTED: i32 = -3;

/// A typed queued argument from `src/cmd-core.h:cmd_arg_data`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CommandArgumentValue {
    Item(Option<ObjectRef>),
    Number(i32),
    Choice(i32),
    Direction(i32),
    Point(Loc),
    String(Option<CString>),
}

/// One named argument in the fixed-size command record.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommandArgument {
    pub name: CString,
    pub value: CommandArgumentValue,
}

/// Command fields retained in each ring slot, including consumed slots.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct QueuedCommand {
    pub context: CmdContext,
    pub code: CmdCode,
    pub nrepeats: i32,
    pub background_command: i32,
    pub args: [Option<CommandArgument>; 4],
}

/// A ring slot selected for execution by the command queue.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CommandSlot(usize);

/// Owned state for the command queue.
#[derive(Default)]
pub struct CommandQueue {
    /// The next slot to insert into and the next pending slot to consume.
    head: usize,
    tail: usize,
    slots: [QueuedCommand; CMD_QUEUE_SIZE],
    last_command_idx: Option<usize>,
    last_command: QueuedCommand,
    /// Whether processing is currently repeating (`src/cmd-core.c:261`).
    repeating: bool,
    /// Permission to repeat the previous command (`src/cmd-core.c:260`).
    repeat_prev_allowed: bool,
}

impl CommandQueue {
    /// Borrow the original ring entry selected for dispatch.
    pub fn command_in_slot_mut(&mut self, slot: CommandSlot) -> &mut QueuedCommand {
        &mut self.slots[slot.0]
    }
}

/// Do not allow the current command to be repeated by the user using the
/// "repeat last command" command.
/// Port of `src/cmd-core.c:cmd_disable_repeat:539-542`.
pub fn cmd_disable_repeat(command_queue: &mut crate::types::state::CommandQueue) {
    command_queue.repeat_prev_allowed = false;
}

/// Disable repeat when the most recently queued command used a floor item.
/// Port of `src/cmd-core.c:cmd_disable_repeat_floor_item:548-578`.
pub fn cmd_disable_repeat_floor_item(
    queue: &mut CommandQueue,
    game_state: &mut crate::types::state::GameState,
) {
    if !queue.repeat_prev_allowed {
        return;
    }
    let command = &queue.slots[previous_slot(queue.head)];
    if command.code == CmdCode::CMD_NULL {
        return;
    }
    let Some(cave) = game_state.cave.and_then(|id| game_state.chunk(id)) else {
        return;
    };
    let used_floor_item = command.args.iter().flatten().any(|argument| {
        let CommandArgumentValue::Item(Some(item)) = argument.value else {
            return false;
        };
        item.container == ObjectContainer::Chunk
            && cave
                .object(item.id)
                .is_some_and(|object| object.grid != Loc::default())
    });
    if used_floor_item {
        cmd_disable_repeat(queue);
    }
}

/// Mark the pending queue empty while retaining the ring slots and repeat state.
/// Port of `src/cmd-core.c:cmdq_flush:468-471`.
pub fn cmdq_flush(command_queue: &mut crate::types::state::CommandQueue) {
    command_queue.tail = command_queue.head;
}

fn previous_slot(index: usize) -> usize {
    (index + CMD_QUEUE_SIZE - 1) % CMD_QUEUE_SIZE
}

/// Cancel automatic repetition and schedule a state redraw when needed.
/// Port of `src/cmd-core.c:cmd_cancel_repeat:497-509`.
pub fn cmd_cancel_repeat(
    player: &mut crate::player::types::Player,
    command_queue: &mut crate::types::state::CommandQueue,
    _game_state: &mut crate::types::state::GameState,
) {
    let previous = previous_slot(command_queue.tail);
    if command_queue.slots[previous].nrepeats != 0 || command_queue.repeating {
        command_queue.slots[previous].nrepeats = 0;
        command_queue.repeating = false;
        player.upkeep.redraw |= PR_STATE;
    }
}

/// Borrow the last inserted slot, even if it is no longer pending.
/// Rust ownership signature.
/// Port of `src/cmd-core.c:cmdq_peek:264-267`.
pub fn cmdq_peek(command_queue: &mut CommandQueue) -> &mut QueuedCommand {
    let previous = previous_slot(command_queue.head);
    &mut command_queue.slots[previous]
}

/// Insert a command or a copy of the last non-background command.
/// Rust ownership signature.
/// Port of `src/cmd-core.c:cmdq_push_copy:276-323`.
pub fn cmdq_push_copy(command_queue: &mut CommandQueue, cmd: QueuedCommand) -> Errr {
    let head = command_queue.head;
    let next = (head + 1) % CMD_QUEUE_SIZE;
    if next == command_queue.tail {
        return 1;
    }

    if cmd.code != CmdCode::CMD_REPEAT {
        if command_queue.last_command_idx == Some(head) {
            command_queue.last_command = std::mem::take(&mut command_queue.slots[head]);
            command_queue.last_command_idx = None;
        }
        command_queue.slots[head] = cmd;
    } else if !command_queue.repeat_prev_allowed {
        return 1;
    } else if let Some(previous) = command_queue.last_command_idx {
        if previous != head {
            command_queue.slots[head] = command_queue.slots[previous].clone();
        }
    } else if command_queue.last_command.code != CmdCode::CMD_NULL {
        command_queue.slots[head] = command_queue.last_command.clone();
    } else {
        return 1;
    }

    command_queue.head = next;
    0
}

struct CommandPolicy {
    has_handler: bool,
    repeat_allowed: bool,
    can_use_energy: bool,
    auto_repeat_n: i32,
}

const NO_ENERGY: CommandPolicy = CommandPolicy {
    has_handler: true,
    repeat_allowed: false,
    can_use_energy: false,
    auto_repeat_n: 0,
};

const NO_HANDLER: CommandPolicy = CommandPolicy {
    has_handler: false,
    ..NO_ENERGY
};

const USES_ENERGY: CommandPolicy = CommandPolicy {
    can_use_energy: true,
    ..NO_ENERGY
};

const MAY_REPEAT: CommandPolicy = CommandPolicy {
    repeat_allowed: true,
    ..USES_ENERGY
};

const AUTO_REPEAT: CommandPolicy = CommandPolicy {
    auto_repeat_n: 99,
    ..MAY_REPEAT
};

struct CommandInfo {
    code: CmdCode,
    verb: &'static CStr,
    policy: CommandPolicy,
}

impl CommandInfo {
    const fn new(code: CmdCode, verb: &'static CStr, policy: CommandPolicy) -> Self {
        Self { code, verb, policy }
    }
}

// Keep the catalogue in `src/cmd-core.c:game_cmds` order.
const COMMANDS: &[CommandInfo] = {
    use CmdCode::*;

    &[
        CommandInfo::new(CMD_LOADFILE, c"load a savefile", NO_HANDLER),
        CommandInfo::new(CMD_NEWGAME, c"start a new game", NO_HANDLER),
        CommandInfo::new(
            CMD_BIRTH_INIT,
            c"start the character birth process",
            NO_ENERGY,
        ),
        CommandInfo::new(CMD_BIRTH_RESET, c"go back to the beginning", NO_ENERGY),
        CommandInfo::new(CMD_CHOOSE_RACE, c"select race", NO_ENERGY),
        CommandInfo::new(CMD_CHOOSE_CLASS, c"select class", NO_ENERGY),
        CommandInfo::new(CMD_BUY_STAT, c"buy points in a stat", NO_ENERGY),
        CommandInfo::new(CMD_SELL_STAT, c"sell points in a stat", NO_ENERGY),
        CommandInfo::new(CMD_RESET_STATS, c"reset stats", NO_ENERGY),
        CommandInfo::new(CMD_REFRESH_STATS, c"refresh stats", NO_ENERGY),
        CommandInfo::new(CMD_ROLL_STATS, c"roll new stats", NO_ENERGY),
        CommandInfo::new(CMD_PREV_STATS, c"use previously rolled stats", NO_ENERGY),
        CommandInfo::new(CMD_NAME_CHOICE, c"choose name", NO_ENERGY),
        CommandInfo::new(CMD_HISTORY_CHOICE, c"write history", NO_ENERGY),
        CommandInfo::new(CMD_ACCEPT_CHARACTER, c"accept character", NO_ENERGY),
        CommandInfo::new(CMD_GO_UP, c"go up stairs", USES_ENERGY),
        CommandInfo::new(CMD_GO_DOWN, c"go down stairs", USES_ENERGY),
        CommandInfo::new(CMD_WALK, c"walk", MAY_REPEAT),
        CommandInfo::new(CMD_RUN, c"run", MAY_REPEAT),
        CommandInfo::new(CMD_EXPLORE, c"explore", USES_ENERGY),
        CommandInfo::new(CMD_NAVIGATE_UP, c"navigate up", USES_ENERGY),
        CommandInfo::new(CMD_NAVIGATE_DOWN, c"navigate down", USES_ENERGY),
        CommandInfo::new(CMD_JUMP, c"jump", USES_ENERGY),
        CommandInfo::new(CMD_OPEN, c"open", AUTO_REPEAT),
        CommandInfo::new(CMD_CLOSE, c"close", AUTO_REPEAT),
        CommandInfo::new(CMD_TUNNEL, c"tunnel", AUTO_REPEAT),
        CommandInfo::new(CMD_HOLD, c"stay still", MAY_REPEAT),
        CommandInfo::new(CMD_DISARM, c"disarm", AUTO_REPEAT),
        CommandInfo::new(CMD_ALTER, c"alter", AUTO_REPEAT),
        CommandInfo::new(CMD_STEAL, c"steal", USES_ENERGY),
        CommandInfo::new(CMD_REST, c"rest", USES_ENERGY),
        CommandInfo::new(CMD_SLEEP, c"sleep", USES_ENERGY),
        CommandInfo::new(CMD_PATHFIND, c"walk", USES_ENERGY),
        CommandInfo::new(CMD_PICKUP, c"pickup", USES_ENERGY),
        CommandInfo::new(CMD_AUTOPICKUP, c"autopickup", USES_ENERGY),
        CommandInfo::new(CMD_WIELD, c"wear or wield", USES_ENERGY),
        CommandInfo::new(CMD_TAKEOFF, c"take off", USES_ENERGY),
        CommandInfo::new(CMD_DROP, c"drop", USES_ENERGY),
        CommandInfo::new(CMD_UNINSCRIBE, c"un-inscribe", NO_ENERGY),
        CommandInfo::new(CMD_AUTOINSCRIBE, c"autoinscribe", NO_ENERGY),
        CommandInfo::new(CMD_EAT, c"eat", USES_ENERGY),
        CommandInfo::new(CMD_QUAFF, c"quaff", USES_ENERGY),
        CommandInfo::new(CMD_USE_ROD, c"zap", AUTO_REPEAT),
        CommandInfo::new(CMD_USE_STAFF, c"use", AUTO_REPEAT),
        CommandInfo::new(CMD_USE_WAND, c"aim", AUTO_REPEAT),
        CommandInfo::new(CMD_READ_SCROLL, c"read", USES_ENERGY),
        CommandInfo::new(CMD_ACTIVATE, c"activate", AUTO_REPEAT),
        CommandInfo::new(CMD_REFILL, c"refuel with", USES_ENERGY),
        CommandInfo::new(CMD_FIRE, c"fire", USES_ENERGY),
        CommandInfo::new(CMD_THROW, c"throw", USES_ENERGY),
        CommandInfo::new(CMD_INSCRIBE, c"inscribe", NO_ENERGY),
        CommandInfo::new(CMD_STUDY, c"study", USES_ENERGY),
        CommandInfo::new(CMD_CAST, c"cast", USES_ENERGY),
        CommandInfo::new(CMD_SELL, c"sell", NO_ENERGY),
        CommandInfo::new(CMD_STASH, c"stash", NO_ENERGY),
        CommandInfo::new(CMD_BUY, c"buy", NO_ENERGY),
        CommandInfo::new(CMD_RETRIEVE, c"retrieve", NO_ENERGY),
        CommandInfo::new(CMD_USE, c"use", MAY_REPEAT),
        CommandInfo::new(CMD_RETIRE, c"retire character", NO_ENERGY),
        CommandInfo::new(CMD_HELP, c"help", NO_HANDLER),
        CommandInfo::new(CMD_REPEAT, c"repeat", NO_HANDLER),
        CommandInfo::new(CMD_COMMAND_MONSTER, c"make a monster act", USES_ENERGY),
        CommandInfo::new(
            CMD_SPOIL_ARTIFACT,
            c"generate spoiler file for artifacts",
            NO_ENERGY,
        ),
        CommandInfo::new(
            CMD_SPOIL_MON,
            c"generate spoiler file for monsters",
            NO_ENERGY,
        ),
        CommandInfo::new(
            CMD_SPOIL_MON_BRIEF,
            c"generate brief spoiler file for monsters",
            NO_ENERGY,
        ),
        CommandInfo::new(
            CMD_SPOIL_OBJ,
            c"generate spoiler file for objects",
            NO_ENERGY,
        ),
        CommandInfo::new(CMD_WIZ_ACQUIRE, c"acquire objects", NO_ENERGY),
        CommandInfo::new(CMD_WIZ_ADVANCE, c"make character powerful", NO_ENERGY),
        CommandInfo::new(CMD_WIZ_BANISH, c"banish nearby monsters", NO_ENERGY),
        CommandInfo::new(
            CMD_WIZ_CHANGE_ITEM_QUANTITY,
            c"change number of an item",
            NO_ENERGY,
        ),
        CommandInfo::new(
            CMD_WIZ_COLLECT_DISCONNECT_STATS,
            c"collect statistics about disconnected levels",
            NO_ENERGY,
        ),
        CommandInfo::new(
            CMD_WIZ_COLLECT_OBJ_MON_STATS,
            c"collect object/monster statistics",
            NO_ENERGY,
        ),
        CommandInfo::new(
            CMD_WIZ_COLLECT_PIT_STATS,
            c"collect pit statistics",
            NO_ENERGY,
        ),
        CommandInfo::new(
            CMD_WIZ_CREATE_ALL_ARTIFACT,
            c"create all artifacts",
            NO_ENERGY,
        ),
        CommandInfo::new(
            CMD_WIZ_CREATE_ALL_ARTIFACT_FROM_TVAL,
            c"create all artifacts of a tval",
            NO_ENERGY,
        ),
        CommandInfo::new(CMD_WIZ_CREATE_ALL_OBJ, c"create all objects", NO_ENERGY),
        CommandInfo::new(
            CMD_WIZ_CREATE_ALL_OBJ_FROM_TVAL,
            c"create all objects of a tval",
            NO_ENERGY,
        ),
        CommandInfo::new(CMD_WIZ_CREATE_ARTIFACT, c"create artifact", NO_ENERGY),
        CommandInfo::new(CMD_WIZ_CREATE_OBJ, c"create object", NO_ENERGY),
        CommandInfo::new(CMD_WIZ_CREATE_TRAP, c"create trap", NO_ENERGY),
        CommandInfo::new(CMD_WIZ_CURE_ALL, c"cure everything", NO_ENERGY),
        CommandInfo::new(CMD_WIZ_CURSE_ITEM, c"change a curse on an item", NO_ENERGY),
        CommandInfo::new(
            CMD_WIZ_DETECT_ALL_LOCAL,
            c"detect everything nearby",
            NO_ENERGY,
        ),
        CommandInfo::new(
            CMD_WIZ_DETECT_ALL_MONSTERS,
            c"detect all monsters",
            NO_ENERGY,
        ),
        CommandInfo::new(CMD_WIZ_DUMP_LEVEL_MAP, c"write map of level", NO_ENERGY),
        CommandInfo::new(
            CMD_WIZ_EDIT_PLAYER_EXP,
            c"change the player's experience",
            NO_ENERGY,
        ),
        CommandInfo::new(
            CMD_WIZ_EDIT_PLAYER_GOLD,
            c"change the player's gold",
            NO_ENERGY,
        ),
        CommandInfo::new(
            CMD_WIZ_EDIT_PLAYER_START,
            c"start editing the player",
            NO_ENERGY,
        ),
        CommandInfo::new(
            CMD_WIZ_EDIT_PLAYER_STAT,
            c"edit one of the player's stats",
            NO_ENERGY,
        ),
        CommandInfo::new(CMD_WIZ_HIT_ALL_LOS, c"hit all monsters in LOS", NO_ENERGY),
        CommandInfo::new(CMD_WIZ_INCREASE_EXP, c"increase experience", NO_ENERGY),
        CommandInfo::new(CMD_WIZ_JUMP_LEVEL, c"jump to a level", USES_ENERGY),
        CommandInfo::new(
            CMD_WIZ_LEARN_OBJECT_KINDS,
            c"learn about kinds of objects",
            NO_ENERGY,
        ),
        CommandInfo::new(CMD_WIZ_MAGIC_MAP, c"map local area", NO_ENERGY),
        CommandInfo::new(
            CMD_WIZ_PEEK_NOISE_SCENT,
            c"peek at noise and scent",
            NO_ENERGY,
        ),
        CommandInfo::new(CMD_WIZ_PERFORM_EFFECT, c"perform an effect", NO_ENERGY),
        CommandInfo::new(CMD_WIZ_PLAY_ITEM, c"play with item", NO_ENERGY),
        CommandInfo::new(CMD_WIZ_PUSH_OBJECT, c"push objects from square", NO_ENERGY),
        CommandInfo::new(
            CMD_WIZ_QUERY_FEATURE,
            c"highlight specific feature",
            NO_ENERGY,
        ),
        CommandInfo::new(CMD_WIZ_QUERY_SQUARE_FLAG, c"query square flag", NO_ENERGY),
        CommandInfo::new(CMD_WIZ_QUIT_NO_SAVE, c"quit without saving", NO_ENERGY),
        CommandInfo::new(CMD_WIZ_RECALL_MONSTER, c"recall monster", NO_ENERGY),
        CommandInfo::new(CMD_WIZ_RERATE, c"rerate hitpoints", NO_ENERGY),
        CommandInfo::new(CMD_WIZ_REROLL_ITEM, c"reroll an item", NO_ENERGY),
        CommandInfo::new(CMD_WIZ_STAT_ITEM, c"get statistics for an item", NO_ENERGY),
        CommandInfo::new(CMD_WIZ_SUMMON_NAMED, c"summon specific monster", NO_ENERGY),
        CommandInfo::new(CMD_WIZ_SUMMON_RANDOM, c"summon random monsters", NO_ENERGY),
        CommandInfo::new(CMD_WIZ_TELEPORT_RANDOM, c"teleport", NO_ENERGY),
        CommandInfo::new(CMD_WIZ_TELEPORT_TO, c"teleport to location", NO_ENERGY),
        CommandInfo::new(CMD_WIZ_TWEAK_ITEM, c"modify item attributes", NO_ENERGY),
        CommandInfo::new(CMD_WIZ_WIPE_RECALL, c"erase monster recall", NO_ENERGY),
        CommandInfo::new(CMD_WIZ_WIZARD_LIGHT, c"wizard light the level", NO_ENERGY),
    ]
};

/// Look up a command in the catalogue.
/// Port of `src/cmd-core.c:cmd_idx:222-232`.
fn cmd_idx(code: CmdCode) -> Option<usize> {
    COMMANDS.iter().position(|candidate| candidate.code == code)
}

#[test]
fn command_dispatch_policy_matches_pinned_c_catalogue() {
    use std::fmt::Write;

    let mut actual = String::from("code\thandler\trepeat\tenergy\tauto_repeat\n");
    for command in COMMANDS {
        let index = cmd_idx(command.code).expect("registered command");
        let policy = &COMMANDS[index].policy;
        writeln!(
            &mut actual,
            "{}\t{}\t{}\t{}\t{}",
            command.code as i32,
            u8::from(policy.has_handler),
            u8::from(policy.repeat_allowed),
            u8::from(policy.can_use_energy),
            policy.auto_repeat_n,
        )
        .unwrap();
    }
    assert_eq!(
        actual,
        include_str!("../../../../parity/tests/fixtures/command-dispatch-policy.tsv")
    );
}

/// Make a deep copy of a command and its arguments.
/// Rust ownership signature.
/// Port of `src/cmd-core.c:cmd_copy:179-191`.
pub fn cmd_copy(dest: &mut QueuedCommand, src: &QueuedCommand) {
    *dest = src.clone();
}

/// Release any resources for the command's arguments.
/// Rust ownership signature.
/// Port of `src/cmd-core.c:cmd_release:196-207`.
pub fn cmd_release(cmd: &mut QueuedCommand) {
    for slot in &mut cmd.args {
        if matches!(
            slot.as_ref().map(|arg| &arg.value),
            Some(CommandArgumentValue::String(_))
        ) {
            *slot = None;
        }
    }
}

/// Return the verb that goes alongside the given command.
/// Port of `src/cmd-core.c:cmd_verb:209-217`.
pub fn cmd_verb(cmd: CmdCode) -> Option<&'static CStr> {
    cmd_idx(cmd).map(|index| COMMANDS[index].verb)
}

/// Inserts a command in the queue to be carried out, with the given
/// number of repeats.
/// Rust ownership signature.
/// Port of `src/cmd-core.c:cmdq_push_repeat:428-445`.
pub fn cmdq_push_repeat(command_queue: &mut CommandQueue, c: CmdCode, nrepeats: i32) -> Errr {
    if cmd_idx(c).is_none() {
        return 1;
    }
    cmdq_push_copy(
        command_queue,
        QueuedCommand {
            code: c,
            nrepeats,
            ..QueuedCommand::default()
        },
    )
}

/// Inserts a command in the queue to be carried out.
/// Rust ownership signature.
/// Port of `src/cmd-core.c:cmdq_push:450-453`.
pub fn cmdq_push(command_queue: &mut CommandQueue, c: CmdCode) -> Errr {
    cmdq_push_repeat(command_queue, c, 0)
}

/// Set an existing argument or use the first available slot.
/// Port of `src/cmd-core.c:cmd_set_arg:588-625`.
pub(crate) fn cmd_set_arg(cmd: &mut QueuedCommand, name: &CStr, value: CommandArgumentValue) {
    const NAME_MAX: usize = 19; // cmd-core.h reserves byte 20 for the terminator.
    let bytes = name.to_bytes();
    assert!(!bytes.is_empty(), "a nonempty command argument name");
    let index = cmd
        .args
        .iter()
        .position(|arg| arg.as_ref().is_some_and(|arg| arg.name.as_c_str() == name))
        .or_else(|| cmd.args.iter().position(Option::is_none))
        .expect("an available command argument slot");
    let name = CString::new(&bytes[..bytes.len().min(NAME_MAX)]).expect("a C string prefix");
    cmd.args[index] = Some(CommandArgument { name, value });
}

/// Copy a matching payload into the output only if its type is correct.
/// Port of `src/cmd-core.c:cmd_get_arg:630-646`.
fn cmd_get_arg<'a, T>(
    cmd: &'a QueuedCommand,
    name: &CStr,
    output: &mut T,
    payload: impl FnOnce(&'a CommandArgumentValue) -> Option<T>,
) -> i32 {
    let slot = cmd.args.iter().find(|argument| match argument {
        Some(argument) => argument.name.as_c_str() == name,
        // The C lookup compares empty slots' names too. Their type is unset.
        None => name.to_bytes().is_empty(),
    });
    match slot {
        None => CMD_ARG_NOT_PRESENT,
        Some(argument) => match argument
            .as_ref()
            .and_then(|argument| payload(&argument.value))
        {
            None => CMD_ARG_WRONG_TYPE,
            Some(value) => {
                *output = value;
                CMD_OK
            }
        },
    }
}

/// Set the named choice argument.
/// Port of `src/cmd-core.c:cmd_set_arg_choice:674-679`.
pub fn cmd_set_arg_choice(cmd: &mut QueuedCommand, arg: &CStr, choice: i32) {
    cmd_set_arg(cmd, arg, CommandArgumentValue::Choice(choice));
}

/// Read the named choice argument.
/// Port of `src/cmd-core.c:cmd_get_arg_choice:684-693`.
pub fn cmd_get_arg_choice(cmd: &QueuedCommand, arg: &CStr, choice: &mut i32) -> i32 {
    cmd_get_arg(cmd, arg, choice, |value| match value {
        CommandArgumentValue::Choice(choice) => Some(*choice),
        _ => None,
    })
}

/// Store an owned copy of the named string argument.
/// Port of `src/cmd-core.c:cmd_set_arg_string:810-815`.
pub fn cmd_set_arg_string(cmd: &mut QueuedCommand, arg: &CStr, str: Option<&CStr>) {
    cmd_set_arg(
        cmd,
        arg,
        CommandArgumentValue::String(str.map(CStr::to_owned)),
    );
}

/// Borrow the named string argument from its command record.
/// Port of `src/cmd-core.c:cmd_get_arg_string:823-832`.
pub fn cmd_get_arg_string<'a>(
    cmd: &'a QueuedCommand,
    arg: &CStr,
    str: &mut Option<&'a CStr>,
) -> i32 {
    cmd_get_arg(cmd, arg, str, |value| match value {
        CommandArgumentValue::String(str) => Some(str.as_deref()),
        _ => None,
    })
}

/// Set the named direction argument.
/// Port of `src/cmd-core.c:cmd_set_arg_direction:873-878`.
pub fn cmd_set_arg_direction(cmd: &mut QueuedCommand, arg: &CStr, dir: i32) {
    cmd_set_arg(cmd, arg, CommandArgumentValue::Direction(dir));
}

/// Read the named direction argument.
/// Port of `src/cmd-core.c:cmd_get_arg_direction:883-892`.
pub fn cmd_get_arg_direction(cmd: &QueuedCommand, arg: &CStr, dir: &mut i32) -> i32 {
    cmd_get_arg(cmd, arg, dir, |value| match value {
        CommandArgumentValue::Direction(direction) => Some(*direction),
        _ => None,
    })
}

/// Get a direction, first from command or prompt otherwise.
/// Port of `src/cmd-core.c:cmd_get_direction:897-914`.
pub fn cmd_get_direction(
    player: &mut crate::player::types::Player,
    command_queue: &mut crate::types::state::CommandQueue,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    slot: CommandSlot,
    arg: &CStr,
    dir: &mut i32,
    allow_5: bool,
) -> i32 {
    let command = command_queue.command_in_slot_mut(slot);
    if cmd_get_arg_direction(command, arg, dir) == CMD_OK && *dir != DIR_NONE {
        return CMD_OK;
    }
    if get_rep_dir(ui, Some(dir), allow_5) {
        cmd_set_arg_direction(command, arg, *dir);
        return CMD_OK;
    }
    cmd_cancel_repeat(player, command_queue, game_state);
    CMD_ARG_ABORTED
}

/// Set the named item argument.
/// Rust ownership signature.
/// Port of `src/cmd-core.c:cmd_set_arg_item:1032-1037`.
pub fn cmd_set_arg_item(cmd: &mut QueuedCommand, arg: &CStr, item: Option<ObjectRef>) {
    cmd_set_arg(cmd, arg, CommandArgumentValue::Item(item));
}

/// Set the named numeric argument.
/// Rust ownership signature.
/// Port of `src/cmd-core.c:cmd_set_arg_number:1084-1089`.
pub fn cmd_set_arg_number(cmd: &mut QueuedCommand, arg: &CStr, amount: i32) {
    cmd_set_arg(cmd, arg, CommandArgumentValue::Number(amount));
}

/// Read the named number argument.
/// Port of `src/cmd-core.c:cmd_get_arg_number:1094-1103`.
pub fn cmd_get_arg_number(cmd: &QueuedCommand, arg: &CStr, amount: &mut i32) -> i32 {
    cmd_get_arg(cmd, arg, amount, |value| match value {
        CommandArgumentValue::Number(amount) => Some(*amount),
        _ => None,
    })
}

#[test]
fn command_insertion_and_record_lifecycle_match_the_pinned_c() {
    use std::fmt::Write;

    fn write_command(output: &mut String, command: &QueuedCommand) {
        write!(
            output,
            "{},{},{},{}",
            command.context as i32,
            command.code as i32,
            command.nrepeats,
            command.background_command
        )
        .unwrap();
        for arg in command.args.iter().flatten() {
            let name = arg.name.to_str().unwrap();
            match &arg.value {
                CommandArgumentValue::String(Some(value)) => {
                    write!(output, ",{name}:{}", value.to_str().unwrap()).unwrap();
                }
                CommandArgumentValue::Number(value) => {
                    write!(output, ",{name}:{value}").unwrap();
                }
                other => panic!("unexpected fixture argument {other:?}"),
            }
        }
    }

    let mut codes: Vec<_> = COMMANDS.iter().map(|command| command.code).collect();
    codes.extend([
        CmdCode::CMD_NULL,
        CmdCode::CMD_BROWSE_SPELL,
        CmdCode::CMD_IGNORE,
    ]);
    codes.sort_unstable_by_key(|&code| code as i32);
    assert!(codes
        .iter()
        .enumerate()
        .all(|(index, &code)| index as i32 == code as i32));
    let mut output = String::from("query\tvalue\tresult\n");
    let mut queue = CommandQueue::default();
    for code in codes {
        let value = code as i32;
        cmdq_flush(&mut queue);
        let result = cmdq_push_repeat(&mut queue, code, value % 9 - 4);
        let verb = cmd_verb(code).map_or("-", |verb| verb.to_str().unwrap());
        write!(output, "code\t{value}\t{result},{verb}").unwrap();
        if result == 0 {
            output.push(',');
            write_command(&mut output, cmdq_peek(&mut queue));
        }
        output.push('\n');
    }

    cmdq_flush(&mut queue);
    for index in 0..25 {
        let result = cmdq_push(&mut queue, CmdCode::CMD_DROP);
        write!(output, "full\t{index}\t{result},").unwrap();
        write_command(&mut output, cmdq_peek(&mut queue));
        output.push('\n');
    }

    for value in 0..3 {
        let mut source = QueuedCommand {
            context: CmdContext::CTX_STORE,
            code: CmdCode::CMD_DROP,
            nrepeats: -7,
            background_command: 1,
            ..QueuedCommand::default()
        };
        let label = if value == 0 { c"" } else { c"Lantern" };
        cmd_set_arg(
            &mut source,
            c"label",
            CommandArgumentValue::String(Some(label.to_owned())),
        );
        cmd_set_arg_number(&mut source, c"count", value);
        let mut dest = QueuedCommand::default();
        cmd_copy(&mut dest, &source);
        cmd_set_arg(
            &mut source,
            c"label",
            CommandArgumentValue::String(Some(c"changed".to_owned())),
        );
        write!(output, "copy\t{value}\t").unwrap();
        write_command(&mut output, &dest);
        output.push('\n');
        cmd_release(&mut source);
        cmd_release(&mut dest);
        write!(output, "release\t{value}\t").unwrap();
        write_command(&mut output, &dest);
        assert_eq!(dest.args[0], None);
        assert!(matches!(
            dest.args[1].as_ref().unwrap().value,
            CommandArgumentValue::Number(_)
        ));
        // `arg_NONE` and `arg_NUMBER` in the C fixture's final two fields.
        output.push_str(",0,4\n");
    }

    let expected = include_str!("../../../../parity/tests/fixtures/command-insertion.tsv");
    // The pinned C accepts arbitrary integers at its API boundary. Rust
    // enum values cover the full named command range.
    let expected: String = expected
        .split_inclusive('\n')
        .filter(|row| !row.starts_with("code\t-1\t") && !row.starts_with("code\t115\t"))
        .collect();
    assert_eq!(output, expected);
}

#[test]
fn floor_item_repeat_guard_matches_the_pinned_c_ring() {
    use std::fmt::Write as _;

    use crate::cave::cave_new;
    use crate::obj::types::Object;
    use crate::types::misc::ObjectId;
    use crate::types::state::{GameData, GameState};

    let mut game = GameState::default();
    let level = cave_new(&GameData::default(), &mut game, 3, 3).unwrap();
    game.cave = Some(level);
    let cave = game.chunk_mut(level).unwrap();
    for (id, grid) in [(1, Loc { x: 2, y: 0 }), (2, Loc { x: 0, y: 1 })] {
        cave.objects[id] = Some(Object {
            grid,
            ..Object::default()
        });
    }
    let carried = Some(ObjectRef {
        container: ObjectContainer::Gear,
        id: ObjectId(1),
    });
    let floor_x = Some(ObjectRef {
        container: ObjectContainer::Chunk,
        id: ObjectId(1),
    });
    let floor_y = Some(ObjectRef {
        container: ObjectContainer::Chunk,
        id: ObjectId(2),
    });

    let mut queue = CommandQueue::default();
    let mut output = String::from("step\tmode\trepeat_result\n");
    for step in 0..48 {
        let mode = step % 8;
        assert_eq!(cmdq_push(&mut queue, CmdCode::CMD_NEWGAME), 0);
        let command = cmdq_peek(&mut queue);
        match mode {
            1 => cmd_set_arg_item(command, c"item", carried),
            2 | 5 => cmd_set_arg_item(command, c"item", floor_y),
            3 => {
                cmd_set_arg_item(command, c"item", carried);
                cmd_set_arg_item(command, c"target", floor_x);
            }
            4 => cmd_set_arg_item(command, c"item", None),
            7 => {
                cmd_set_arg_number(command, c"item", 8);
                cmd_set_arg_item(command, c"target", floor_x);
            }
            _ => {}
        }
        // Retire one handler-free slot. Dispatch is owned separately.
        queue.tail = queue.head;
        queue.last_command_idx = Some(previous_slot(queue.tail));
        queue.repeat_prev_allowed = true;
        if mode == 5 {
            cmd_disable_repeat(&mut queue);
        }
        if mode == 6 {
            let mut empty = QueuedCommand::default();
            cmd_set_arg_item(&mut empty, c"item", floor_x);
            assert_eq!(cmdq_push_copy(&mut queue, empty), 0);
        }
        cmd_disable_repeat_floor_item(&mut queue, &mut game);
        let result = cmdq_push(&mut queue, CmdCode::CMD_REPEAT);
        writeln!(output, "{step}\t{mode}\t{result}").unwrap();
        cmdq_flush(&mut queue);
    }

    let expected = include_str!("../../../../parity/tests/fixtures/command-floor-repeat.tsv");
    assert_eq!(output, expected);
}

#[test]
fn floor_stack_use_disables_repeat_only_when_it_removes_the_stack() {
    use crate::cave::cave_new;
    use crate::cave::square::square_set_obj;
    use crate::obj::pile::floor_object_for_use;
    use crate::obj::types::Object;
    use crate::player::types::Player;
    use crate::types::misc::{Loc, ObjectId};
    use crate::types::state::{EventBus, GameData, GameState, Messages};

    let mut data = GameData::default();
    let mut state = GameState::default();
    let live = cave_new(&data, &mut state, 3, 3).unwrap();
    let remembered = cave_new(&data, &mut state, 3, 3).unwrap();
    state.cave = Some(live);
    let grid = Loc { x: 1, y: 1 };
    let mut player = Player {
        cave: Some(remembered),
        grid,
        ..Player::default()
    };
    let id = ObjectId(1);
    for (chunk, known) in [(live, Some(id)), (remembered, None)] {
        let chunk = state.chunk_mut(chunk).unwrap();
        chunk.objects[1] = Some(Object {
            known,
            oidx: id.0,
            number: 2,
            grid,
            ..Object::default()
        });
        square_set_obj(chunk, grid, Some(id));
    }

    let mut queue = CommandQueue {
        repeat_prev_allowed: true,
        ..CommandQueue::default()
    };
    let mut messages = Messages::default();
    let mut events = EventBus::default();
    let mut none_left = false;
    for expected in [true, false] {
        floor_object_for_use(
            &mut data,
            &mut state,
            &mut queue,
            &mut messages,
            &mut events,
            &mut player,
            id,
            1,
            false,
            &mut none_left,
        );
        assert_eq!(queue.repeat_prev_allowed, expected);
        assert_eq!(none_left, !expected);
    }
}

#[test]
fn queue_flush_moves_the_tail_and_retains_repeat_state() {
    let mut queue = CommandQueue::default();
    cmdq_flush(&mut queue);
    assert_eq!((queue.head, queue.tail), (0, 0));

    queue.head = 2;
    queue.tail = CMD_QUEUE_SIZE - 1;
    queue.slots[CMD_QUEUE_SIZE - 2].nrepeats = 4;
    queue.slots[1].nrepeats = 7;
    queue.repeating = true;
    queue.repeat_prev_allowed = true;
    let slots = queue.slots.clone();

    cmdq_flush(&mut queue);
    cmdq_flush(&mut queue);
    assert_eq!((queue.head, queue.tail), (2, 2));
    assert_eq!(queue.slots, slots);
    assert!(queue.repeating);
    assert!(queue.repeat_prev_allowed);

    let mut player = crate::player::types::Player::default();
    let mut state = crate::types::state::GameState::default();
    cmd_cancel_repeat(&mut player, &mut queue, &mut state);
    assert_eq!(queue.slots[1].nrepeats, 0);
    assert_eq!(queue.slots[CMD_QUEUE_SIZE - 2].nrepeats, 4);
}

#[test]
fn cancel_repeat_uses_the_wrapped_predecessor_and_preserves_other_redraw_bits() {
    const EXISTING_REDRAW: u32 = 1;
    let mut state = crate::types::state::GameState::default();
    for (count, repeating, redraw) in [
        (0, false, EXISTING_REDRAW),
        (-3, false, EXISTING_REDRAW | PR_STATE),
        (0, true, EXISTING_REDRAW | PR_STATE),
        (3, true, EXISTING_REDRAW | PR_STATE),
    ] {
        let mut player = crate::player::types::Player::default();
        player.upkeep.redraw = EXISTING_REDRAW;
        let mut queue = CommandQueue {
            head: 2,
            repeating,
            repeat_prev_allowed: true,
            ..CommandQueue::default()
        };
        queue.slots[CMD_QUEUE_SIZE - 1].nrepeats = count;
        queue.slots[1].nrepeats = 7;

        cmd_cancel_repeat(&mut player, &mut queue, &mut state);

        assert_eq!((queue.head, queue.tail), (2, 0));
        assert_eq!(queue.slots[CMD_QUEUE_SIZE - 1].nrepeats, 0);
        assert_eq!(queue.slots[1].nrepeats, 7);
        assert!(!queue.repeating);
        assert!(queue.repeat_prev_allowed);
        assert_eq!(player.upkeep.redraw, redraw);
    }
}

#[cfg(test)]
#[allow(clippy::items_after_test_module)] // Generated signatures remain at the end.
mod notice_queue_tests {
    use super::*;
    use crate::base::bitflag::flag_on;
    use crate::base::quark::{quark_add, quark_str, quarks_init};
    use crate::cave::cave_new;
    use crate::list::terrain_flags::TF_SHOP;
    use crate::obj::gear::gear_insert_end;
    use crate::obj::ignore::ignore_drop;
    use crate::obj::types::{DetachedObject, Object, OBJ_NOTICE_IGNORE};
    use crate::player::calcs::{PN_COMBINE, PU_INVEN};
    use crate::player::types::{EquipSlot, EquipSlotId, Player};
    use crate::types::cave::{Feature, TF_SIZE};
    use crate::types::misc::{ObjectContainer, ObjectId, ObjectKindId};
    use crate::types::state::{GameData, GameState};

    fn walk() -> QueuedCommand {
        QueuedCommand {
            code: CmdCode::CMD_WALK,
            ..QueuedCommand::default()
        }
    }

    fn item(id: ObjectId) -> ObjectRef {
        ObjectRef {
            container: ObjectContainer::Gear,
            id,
        }
    }

    fn ignored_gear(player: &mut Player, quantity: u8) -> ObjectId {
        let real = Object {
            kind: Some(ObjectKindId(0)),
            number: quantity,
            ..Object::default()
        };
        let known = Object {
            notice: OBJ_NOTICE_IGNORE as _,
            kind: real.kind,
            number: quantity,
            ..Object::default()
        };
        gear_insert_end(
            player,
            &mut Some(DetachedObject {
                real,
                known: Some(known),
            }),
        )
        .unwrap()
    }

    fn level() -> (GameData, GameState) {
        let data = GameData {
            features: vec![Feature::default()],
            ..GameData::default()
        };
        let mut state = GameState::default();
        quarks_init(&mut state.quarks);
        state.cave = cave_new(&data, &mut state, 3, 3);
        assert!(state.cave.is_some());
        (data, state)
    }

    #[test]
    fn repeat_insertion_copies_owned_arguments_across_ring_wrap() {
        let mut queue = CommandQueue::default();
        let repeat = QueuedCommand {
            code: CmdCode::CMD_REPEAT,
            ..QueuedCommand::default()
        };
        assert_eq!(cmdq_push_copy(&mut queue, repeat.clone()), 1);
        assert_eq!(queue.head, 0);
        queue.repeat_prev_allowed = true;
        assert_eq!(cmdq_push_copy(&mut queue, repeat.clone()), 1);

        queue.head = 19;
        queue.tail = 1;
        queue.last_command_idx = Some(19);
        let mut previous = walk();
        previous.nrepeats = 7;
        cmd_set_arg_number(&mut previous, c"quantity", 5);
        queue.slots[19] = previous.clone();
        let mut drop = walk();
        drop.code = CmdCode::CMD_DROP;
        drop.background_command = 2;
        assert_eq!(cmdq_push_copy(&mut queue, drop), 0);
        assert_eq!(queue.head, 0);
        assert_eq!(queue.last_command_idx, None);
        assert_eq!(queue.last_command, previous);
        queue.tail = 2;
        assert_eq!(cmdq_push_copy(&mut queue, repeat.clone()), 0);
        assert_eq!(cmdq_peek(&mut queue), &previous);

        queue.tail = 4;
        queue.last_command_idx = Some(0);
        assert_eq!(cmdq_push_copy(&mut queue, repeat.clone()), 0);
        cmd_set_arg_item(cmdq_peek(&mut queue), c"quantity", Some(item(ObjectId(8))));
        assert_eq!(queue.slots[0], previous);
        queue.last_command_idx = Some(2);
        queue.slots[2] = previous.clone();
        assert_eq!(cmdq_push_copy(&mut queue, repeat), 0);
        assert_eq!(cmdq_peek(&mut queue), &previous);
    }

    #[test]
    fn command_arguments_replace_by_name_and_keep_c_name_length() {
        let mut cmd = walk();
        cmd_set_arg_number(&mut cmd, c"quantity", 5);
        cmd_set_arg_item(&mut cmd, c"quantity", None);
        cmd_set_arg_number(&mut cmd, c"abcdefghijklmnopqrstlong", 8);
        let item = cmd.args[0].as_ref().unwrap();
        assert_eq!(item.name.as_c_str(), c"quantity");
        assert_eq!(item.value, CommandArgumentValue::Item(None));
        let number = cmd.args[1].as_ref().unwrap();
        assert_eq!(number.name.as_c_str(), c"abcdefghijklmnopqrs");
        assert_eq!(number.value, CommandArgumentValue::Number(8));
        assert!(cmd.args[2].is_none());
    }

    #[test]
    fn queued_movement_keeps_the_direction_and_destination_types() {
        let mut queue = CommandQueue::default();
        let mut cmd = QueuedCommand {
            code: CmdCode::CMD_PATHFIND,
            ..Default::default()
        };
        let point = Loc { x: 4, y: 7 };
        cmd_set_arg(&mut cmd, c"point", CommandArgumentValue::Point(point));
        assert_eq!(cmdq_push_copy(&mut queue, cmd), 0);
        let cmd = cmdq_peek(&mut queue);
        assert_eq!(
            cmd.args[0].as_ref().unwrap().value,
            CommandArgumentValue::Point(point)
        );
        cmd_set_arg(cmd, c"direction", CommandArgumentValue::Direction(6));
        cmd_set_arg(cmd, c"direction", CommandArgumentValue::Direction(0));
        assert_eq!(
            cmd.args[1].as_ref().unwrap().value,
            CommandArgumentValue::Direction(0)
        );
        assert!(cmd.args[2].is_none());
    }

    #[test]
    fn ignored_drops_walk_backwards_and_respect_equipment_and_shop_rules() {
        let (mut data, mut state) = level();
        let mut player = Player::default();
        let first = ignored_gear(&mut player, 3);
        let equipped = ignored_gear(&mut player, 1);
        let final_item = ignored_gear(&mut player, 6);
        for inscription in [c"!d", c"!*"] {
            let protected = ignored_gear(&mut player, 2);
            player.gear_slots[usize::from(protected.0)]
                .as_mut()
                .unwrap()
                .note = quark_add(&mut state.quarks, inscription);
        }
        player.gear_slots[usize::from(equipped.0)]
            .as_mut()
            .unwrap()
            .note = quark_add(&mut state.quarks, c"keep");
        player.body.count = 1;
        player.body.slots = Some(EquipSlotId(0));
        data.bodies.slots.push(EquipSlot {
            obj: Some(equipped),
            ..EquipSlot::default()
        });

        let mut queue = CommandQueue::default();
        ignore_drop(
            &data,
            &mut state,
            &mut queue,
            &mut player,
            &mut |_, _, _, id, prompt| {
                assert_eq!(id, equipped);
                assert_eq!(prompt, c"Really take off and drop");
                false
            },
        );
        assert_eq!(queue.head, 2);
        for (command, (id, quantity)) in queue.slots.iter().zip([(final_item, 6), (first, 3)]) {
            assert_eq!(command.code, CmdCode::CMD_DROP);
            assert_eq!(command.background_command, 2);
            assert_eq!(command.args[0].as_ref().unwrap().name.as_c_str(), c"item");
            assert_eq!(
                command.args[0].as_ref().unwrap().value,
                CommandArgumentValue::Item(Some(item(id)))
            );
            assert_eq!(
                command.args[1].as_ref().unwrap().name.as_c_str(),
                c"quantity"
            );
            assert_eq!(
                command.args[1].as_ref().unwrap().value,
                CommandArgumentValue::Number(quantity)
            );
        }
        let note = player.gear_object(equipped).unwrap().note;
        assert_eq!(quark_str(&state.quarks, note), Some(c"keep!d"));
        assert!(player.upkeep.dropping);
        assert_eq!(player.upkeep.update, PU_INVEN);
        assert_eq!(player.upkeep.notice, PN_COMBINE);

        flag_on(&mut data.features[0].flags, TF_SIZE, TF_SHOP);
        ignore_drop(
            &data,
            &mut state,
            &mut queue,
            &mut player,
            &mut |_, _, _, _, _| {
                panic!("protected equipment stays protected");
            },
        );
        assert_eq!(queue.head, 2);

        data.features[0] = Feature::default();
        player.unignoring = 1;
        ignore_drop(
            &data,
            &mut state,
            &mut queue,
            &mut player,
            &mut |_, _, _, _, _| {
                panic!("unignoring must not prompt");
            },
        );
        assert_eq!(queue.head, 2);
    }

    #[test]
    fn ignored_drop_at_capacity_annotates_the_previous_slot() {
        let (data, mut state) = level();
        let mut player = Player::default();
        let object = ignored_gear(&mut player, 3);
        let mut queue = CommandQueue::default();
        for _ in 0..CMD_QUEUE_SIZE - 1 {
            assert_eq!(cmdq_push_copy(&mut queue, walk()), 0);
        }
        assert_eq!(cmdq_push_copy(&mut queue, walk()), 1);
        ignore_drop(
            &data,
            &mut state,
            &mut queue,
            &mut player,
            &mut |_, _, _, _, _| {
                panic!("a pack item needs no confirmation");
            },
        );
        assert_eq!(queue.head, 19);
        let previous = cmdq_peek(&mut queue);
        assert_eq!(previous.code, CmdCode::CMD_WALK);
        assert_eq!(previous.background_command, 2);
        assert_eq!(
            previous.args[0].as_ref().unwrap().value,
            CommandArgumentValue::Item(Some(item(object)))
        );
        assert_eq!(
            previous.args[1].as_ref().unwrap().value,
            CommandArgumentValue::Number(3)
        );
        assert!(player.upkeep.dropping);
    }
}

/// Update the repeat count of the current command and schedule a state redraw.
/// Port of `src/cmd-core.c:cmd_set_repeat:514-524`.
pub fn cmd_set_repeat(
    player: &mut crate::player::types::Player,
    command_queue: &mut CommandQueue,
    _game_state: &mut crate::types::state::GameState,
    nrepeats: i32,
) {
    let previous = previous_slot(command_queue.tail);
    command_queue.slots[previous].nrepeats = nrepeats;
    command_queue.repeating = nrepeats != 0;
    player.upkeep.redraw |= PR_STATE;
}

/// Return the repeat count of the current command.
/// Port of `src/cmd-core.c:cmd_get_nrepeats:529-533`.
pub fn cmd_get_nrepeats(
    command_queue: &mut CommandQueue,
    _game_state: &mut crate::types::state::GameState,
) -> i32 {
    command_queue.slots[previous_slot(command_queue.tail)].nrepeats
}

/// Process an original queue slot with the live command and melee handlers.
/// The dispatcher receives the effective opcode and the unchanged original slot.
/// Callers return an error if they cannot dispatch a requested handler.
/// Port of `src/cmd-core.c:process_command:329-394`.
pub fn process_command<E>(
    context: &mut PlayerTimedContext<'_>,
    command_context: CmdContext,
    slot: CommandSlot,
    dispatch: &mut dyn FnMut(&mut PlayerTimedContext<'_>, CmdCode, CommandSlot) -> Result<(), E>,
    attack_grid: &mut dyn FnMut(&mut PlayerTimedContext<'_>, Loc) -> Result<(), E>,
) -> Result<(), E> {
    let command = context.commands.command_in_slot_mut(slot);
    let old_repeats = command.nrepeats;
    let code = if context.player.timed[TMD_COMMAND as usize] != 0 {
        CmdCode::CMD_COMMAND_MONSTER
    } else {
        command.code
    };
    context.player.upkeep.command_wrk = 0;
    let Some(index) = cmd_idx(code) else {
        return Ok(());
    };
    let policy = &COMMANDS[index].policy;

    if policy.repeat_allowed {
        if policy.auto_repeat_n > 0 && old_repeats == 0 {
            cmd_set_repeat(
                context.player,
                context.commands,
                context.state,
                policy.auto_repeat_n,
            );
        }
    } else {
        command.nrepeats = 0;
        context.commands.repeating = false;
    }

    context.commands.repeat_prev_allowed = true;
    let command = context.commands.command_in_slot_mut(slot);
    command.context = command_context;

    if policy.has_handler {
        if command.background_command > 1 {
            if context.player.skip_cmd_coercion != 0 && policy.can_use_energy {
                context.player.skip_cmd_coercion = 2;
            }
        } else if policy.can_use_energy && context.player.skip_cmd_coercion == 0 {
            let bloodlust = context.player.timed[TMD_BLOODLUST as usize];
            if context.rng.randint0(200) < i32::from(bloodlust) {
                let mut attack_result = Ok(());
                if player_attack_random_monster(context, &mut |context, grid| {
                    attack_result = attack_grid(context, grid);
                }) {
                    return attack_result;
                }
            } else if bloodlust != 0 {
                context.player.skip_cmd_coercion = 1;
            }
        }
        dispatch(context, code, slot)?;
    }

    // The handler may have moved the tail. Test the original slot, then
    // use the current relative repeat slot, as cmd_get/set_repeat do in C.
    if context.commands.command_in_slot_mut(slot).nrepeats > 0
        && old_repeats == cmd_get_nrepeats(context.commands, context.state)
    {
        cmd_set_repeat(
            context.player,
            context.commands,
            context.state,
            old_repeats - 1,
        );
    }
    Ok(())
}

#[test]
fn live_command_processing_matches_the_pinned_c_trace() {
    use crate::base::bitflag::flag_on;
    use crate::base::types::loc;
    use crate::cave::cave_new;
    use crate::cave::square::square_set_mon;
    use crate::game::message::{message_str, messages_init, messages_num};
    use crate::list::mon_temp_flags::MFLAG_CAMOUFLAGE;
    use crate::list::player_timed::{TMD_CONFUSED, TMD_MAX};
    use crate::mon::types::{Monster, MFLAG_SIZE};
    use crate::player::types::{Player, PlayerUpkeep};
    use crate::types::misc::{AngbandConstants, MonsterRaceId};
    use crate::types::state::{EventBus, GameData, GameState, Rng};

    let trace = include_str!("../../../../parity/tests/fixtures/live-command-processing.tsv");
    let mut data = GameData {
        constants: AngbandConstants {
            level_monster_max: 12,
            move_energy: 83,
            ..AngbandConstants::default()
        },
        ..GameData::default()
    };
    let mut rng = Rng::default();
    for row in trace.lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let [code, repeats, background, skip, bloodlust, commanded, confused, target, seed, pending_repeat, was_repeating, action] =
            std::array::from_fn(|index| fields[index + 1].parse::<i32>().unwrap());
        let code = if code == CmdCode::CMD_NULL as i32 {
            CmdCode::CMD_NULL
        } else {
            COMMANDS
                .iter()
                .find(|candidate| candidate.code as i32 == code)
                .unwrap()
                .code
        };
        let mut player = Player {
            grid: loc(2, 2),
            timed: vec![0; TMD_MAX as usize],
            skip_cmd_coercion: skip as u8,
            upkeep: Box::new(PlayerUpkeep {
                command_wrk: 37,
                energy_use: 23,
                redraw: 1,
                ..PlayerUpkeep::default()
            }),
            ..Player::default()
        };
        player.timed[TMD_BLOODLUST as usize] = bloodlust as i16;
        player.timed[TMD_COMMAND as usize] = commanded as i16;
        player.timed[TMD_CONFUSED as usize] = confused as i16;
        let mut state = GameState::default();
        messages_init(&mut state.messages);
        let cave_id = cave_new(&data, &mut state, 5, 5).unwrap();
        state.cave = Some(cave_id);
        if target != 0 {
            let cave = state.chunk_mut(cave_id).unwrap();
            let grid = loc(2, 1);
            let mut monster = Monster {
                grid,
                midx: 1,
                race: Some(MonsterRaceId(0)),
                ..Monster::default()
            };
            if target == 2 {
                flag_on(&mut monster.mflag, MFLAG_SIZE, MFLAG_CAMOUFLAGE);
            }
            cave.monsters[1] = Some(monster);
            square_set_mon(cave, grid, 1);
        }

        let mut command = QueuedCommand {
            code,
            nrepeats: repeats,
            background_command: background,
            ..QueuedCommand::default()
        };
        cmd_set_arg_number(&mut command, c"marker", 614);
        let mut queue = CommandQueue::default();
        assert_eq!(cmdq_push_copy(&mut queue, command), 0);
        assert_eq!(
            cmdq_push_copy(
                &mut queue,
                QueuedCommand {
                    context: CmdContext::CTX_DEATH,
                    code: CmdCode::CMD_HELP,
                    nrepeats: pending_repeat,
                    ..QueuedCommand::default()
                }
            ),
            0
        );
        if was_repeating != 0 {
            queue.repeating = true;
            queue.tail = 1;
        }

        rng.rand_value = seed as u32;
        let mut events = EventBus::default();
        let mut calls = 0;
        let mut attack_calls = 0;
        let mut handler_observations = [-1; 8];
        let mut attacked_grid = loc(-1, -1);
        let popped = cmdq_pop(
            &mut queue,
            CmdContext::CTX_STORE,
            &mut |queue, ctx, slot| {
                let mut context = PlayerTimedContext {
                    data: &mut data,
                    state: &mut state,
                    player: &mut player,
                    rng: &mut rng,
                    commands: queue,
                    events: &mut events,
                };
                process_command(
                    &mut context,
                    ctx,
                    slot,
                    &mut |context, code, slot| {
                        calls += 1;
                        let command = context.commands.command_in_slot_mut(slot);
                        let mut marker = 0;
                        assert_eq!(cmd_get_arg_number(command, c"marker", &mut marker), 0);
                        handler_observations = [
                            slot.0 as i32,
                            command.context as i32,
                            code as i32,
                            command.code as i32,
                            marker,
                            command.nrepeats,
                            i32::from(context.player.skip_cmd_coercion),
                            context.player.upkeep.command_wrk,
                        ];
                        match action {
                            0 => {}
                            1 => cmdq_flush(context.commands),
                            2 => cmd_set_repeat(context.player, context.commands, context.state, 8),
                            3 => cmd_disable_repeat(context.commands),
                            _ => panic!("unrecognized fixture handler action {action}"),
                        }
                        Ok::<(), ()>(())
                    },
                    &mut |_, grid| {
                        attack_calls += 1;
                        attacked_grid = grid;
                        Ok(())
                    },
                )
                .unwrap();
            },
        );

        let messages = messages_num(&state.messages);
        let observed = [i32::from(popped), calls]
            .into_iter()
            .chain(handler_observations)
            .chain([
                queue.tail as i32,
                queue.last_command_idx.map_or(-1, |index| index as i32),
                queue.slots[0].context as i32,
                queue.slots[0].nrepeats,
                queue.slots[1].context as i32,
                queue.slots[1].nrepeats,
                cmd_get_nrepeats(&mut queue, &mut state),
                i32::from(queue.repeating),
                i32::from(queue.repeat_prev_allowed),
                player.upkeep.command_wrk,
                i32::from(player.skip_cmd_coercion),
                player.upkeep.redraw as i32,
                player.upkeep.energy_use,
                attack_calls,
                attacked_grid.x,
                attacked_grid.y,
                i32::from(messages),
            ])
            .map(|value| value.to_string())
            .collect::<Vec<_>>()
            .join("\t");
        let message = if messages == 0 {
            "-"
        } else {
            message_str(&state.messages, 0).to_str().unwrap()
        };
        let next = rng.randint0(100000);
        assert_eq!(
            format!("{observed}\t{message}\t{next}"),
            fields[13..].join("\t"),
            "{}",
            fields[0]
        );
    }
}

#[test]
fn command_repeat_counts_match_the_pinned_c_ring() {
    use crate::player::types::Player;
    use crate::types::state::GameState;
    use std::fmt::Write;

    let mut game = GameState::default();
    let mut player = Player::default();
    let mut queue = CommandQueue::default();
    let mut output =
        String::from("step\tread_before\trequested\tread_after\tredraw\tcanceled\tcancel_redraw\n");
    for step in 0..42 {
        let cmd = QueuedCommand {
            code: CmdCode::CMD_NULL,
            nrepeats: step + 3,
            ..QueuedCommand::default()
        };
        assert_eq!(cmdq_push_copy(&mut queue, cmd), 0);
        cmdq_flush(&mut queue);
        let before = cmd_get_nrepeats(&mut queue, &mut game);
        let requested = (step % 5 - 2) * 7;
        player.upkeep.redraw = 1;
        cmd_set_repeat(&mut player, &mut queue, &mut game, requested);
        let after = cmd_get_nrepeats(&mut queue, &mut game);
        let redraw = player.upkeep.redraw;
        player.upkeep.redraw = 1;
        cmd_cancel_repeat(&mut player, &mut queue, &mut game);
        let canceled = cmd_get_nrepeats(&mut queue, &mut game);
        writeln!(
            output,
            "{step}\t{before}\t{requested}\t{after}\t{redraw}\t{canceled}\t{}",
            player.upkeep.redraw
        )
        .unwrap();
    }
    let expected = include_str!("../../../../parity/tests/fixtures/command-repeat-counts.tsv");
    assert_eq!(output, expected);
}

/// Get the next game command from the queue and process it.
/// Port of `src/cmd-core.c:cmdq_pop:399-422`.
pub fn cmdq_pop(
    queue: &mut CommandQueue,
    context: CmdContext,
    process: &mut dyn FnMut(&mut CommandQueue, CmdContext, CommandSlot),
) -> bool {
    let index = if queue.repeating {
        previous_slot(queue.tail)
    } else if queue.head != queue.tail {
        let index = queue.tail;
        queue.tail = (queue.tail + 1) % CMD_QUEUE_SIZE;
        index
    } else {
        return false;
    };

    if queue.slots[index].background_command == 0 {
        queue.last_command_idx = Some(index);
    }
    process(queue, context, CommandSlot(index));
    true
}
/// Shorthand to execute all commands in the queue right now, no waiting
/// for input.
/// Port of `src/cmd-core.c:cmdq_execute:460-463`.
pub fn cmdq_execute(
    queue: &mut CommandQueue,
    context: CmdContext,
    process: &mut dyn FnMut(&mut CommandQueue, CmdContext, CommandSlot),
) {
    while cmdq_pop(queue, context, process) {}
}

#[test]
fn command_queue_consumption_matches_the_pinned_c_ring() {
    use crate::player::types::Player;
    use crate::types::state::GameState;
    use std::fmt::Write;

    fn insert(queue: &mut CommandQueue, code: CmdCode, background: i32, marker: i32) {
        let mut command = QueuedCommand {
            code,
            background_command: background,
            ..QueuedCommand::default()
        };
        cmd_set_arg_number(&mut command, c"marker", marker);
        assert_eq!(cmdq_push_copy(queue, command), 0);
    }

    fn record(
        output: &mut String,
        step: &str,
        queue: &CommandQueue,
        selected: Option<CommandSlot>,
    ) {
        let previous = queue.last_command_idx.map_or(-1, |index| index as i32);
        write!(
            output,
            "{step}\t{}\t{previous}",
            u8::from(selected.is_some())
        )
        .unwrap();
        if let Some(CommandSlot(index)) = selected {
            let command = &queue.slots[index];
            let CommandArgumentValue::Number(marker) = command.args[0].as_ref().unwrap().value
            else {
                panic!("expected the original numeric marker");
            };
            write!(
                output,
                "\t{index}\t{}\t{}\t{marker}",
                command.context as i32, command.code as i32,
            )
            .unwrap();
        }
        output.push('\n');
    }

    fn dispatch(queue: &mut CommandQueue, context: CmdContext, slot: CommandSlot) {
        // The probe uses C commands with null handlers and no automatic repeat.
        let command = queue.command_in_slot_mut(slot);
        command.context = context;
        command.nrepeats = 0;
        queue.repeating = false;
    }

    fn pop(output: &mut String, step: &str, queue: &mut CommandQueue, context: CmdContext) {
        let mut selected = None;
        let popped = cmdq_pop(queue, context, &mut |queue, context, slot| {
            assert!(selected.replace(slot).is_none());
            dispatch(queue, context, slot);
        });
        assert_eq!(popped, selected.is_some());
        record(output, step, queue, selected);
    }

    let mut queue = CommandQueue::default();
    let mut output = String::from("step\tpopped\tprevious\tslot\tcontext\tcode\tmarker\n");
    pop(&mut output, "empty", &mut queue, CmdContext::CTX_GAME);

    insert(&mut queue, CmdCode::CMD_LOADFILE, 0, 10);
    insert(&mut queue, CmdCode::CMD_HELP, 1, 20);
    insert(&mut queue, CmdCode::CMD_NEWGAME, 2, 30);

    pop(&mut output, "foreground", &mut queue, CmdContext::CTX_BIRTH);
    pop(&mut output, "background", &mut queue, CmdContext::CTX_STORE);
    cmd_set_repeat(
        &mut Player::default(),
        &mut queue,
        &mut GameState::default(),
        2,
    );
    pop(&mut output, "repeat", &mut queue, CmdContext::CTX_GAME);
    pop(
        &mut output,
        "next-after-repeat",
        &mut queue,
        CmdContext::CTX_DEATH,
    );
    pop(
        &mut output,
        "empty-after-repeat",
        &mut queue,
        CmdContext::CTX_GAME,
    );

    for index in 0..19 {
        let code = if index % 2 == 0 {
            CmdCode::CMD_NEWGAME
        } else {
            CmdCode::CMD_HELP
        };
        insert(&mut queue, code, index % 3, 100 + index);
    }
    for index in 0..6 {
        pop(
            &mut output,
            &format!("pop-{index:02}"),
            &mut queue,
            CmdContext::CTX_BIRTH,
        );
    }
    let mut drained = Vec::new();
    cmdq_execute(
        &mut queue,
        CmdContext::CTX_STORE,
        &mut |queue, context, slot| {
            dispatch(queue, context, slot);
            drained.push(slot);
        },
    );
    for (index, slot) in drained.into_iter().enumerate() {
        record(
            &mut output,
            &format!("drain-{:02}", index + 6),
            &queue,
            Some(slot),
        );
    }
    pop(
        &mut output,
        "empty-after-drain",
        &mut queue,
        CmdContext::CTX_GAME,
    );
    assert_eq!(
        output,
        include_str!("../../../../parity/tests/fixtures/command-queue-consumption.tsv"),
    );
}

/// Choose an effect from a list, first try the command but then prompt
/// \param cmd is the command to use.
/// \param arg is the name of the argument to consult in the command
/// \param choice When the return value is CMD_OK, *choice will be set to the
/// index in the list for the selected effect or to -2 if the user selected the
/// random option enabled by allow_random.
/// \param prompt Is the text for the prompt displayed when querying the user.
/// May be NULL to use a default prompt.
/// \param effect points to the first effect in the linked list of effects.
/// \param count is the number of effects from which to choose.  If count is -1,
/// all the effects in the list will be used.
/// \param allow_random when true, present the user an additional option which
/// will choose one of the effects at random; when false, only present the
/// options that correspond to the effects in the list.
/// \return CMD_OK if *choice was updated with a valid selection; otherwise
/// return CMD_ARG_ABORTED.
/// Port of `src/cmd-core.c:cmd_get_effect_from_list:769-800`.
pub fn cmd_get_effect_from_list(
    cmd: &mut QueuedCommand,
    runtime: &mut crate::rules::effects::EffectRuntime<'_, '_>,
    effects: &crate::rules::effects::EffectChainSource<'_>,
    arg: &CStr,
    choice: &mut i32,
    prompt: Option<&CStr>,
    effect: Option<crate::types::misc::EffectId>,
    mut count: i32,
    allow_random: bool,
) -> i32 {
    if count == -1 {
        let mut cursor = effect;
        count = 0;
        while cursor.is_some() {
            count += 1;
            cursor = crate::rules::info::effect_next(runtime, effects, cursor);
        }
    }

    let mut selection = 0;
    if cmd_get_arg_choice(cmd, arg, &mut selection) != CMD_OK
        || ((selection != -2 || !allow_random) && (selection < 0 || selection >= count))
    {
        // It isn't in the command or is invalid; prompt (`cmd-core.c:788-790`).
        let store = match effects {
            crate::rules::effects::EffectChainSource::Loaded(table) => table(runtime.context.data),
            crate::rules::effects::EffectChainSource::Standalone(store) => store,
        };
        selection = crate::game::input::get_effect_from_list(
            runtime.ui,
            prompt,
            store,
            effect,
            count,
            allow_random,
        );
    }

    if (selection == -2 && allow_random) || (selection >= 0 && selection < count) {
        // Record the selection in the command (`cmd-core.c:794-797`).
        cmd_set_arg_choice(cmd, arg, selection);
        *choice = selection;
        return CMD_OK;
    }

    CMD_ARG_ABORTED
}

// BEGIN GENERATED SIGNATURE STUBS

/// Remove all commands from the queue and release any allocated resources.
/// Rust ownership signature.
/// Port of `src/cmd-core.c:cmdq_release:476-487`.
pub fn cmdq_release(command_queue: &mut CommandQueue) {
    todo!()
}
/// Get a spell from the user, trying the command first but then prompting
///
/// \param cmd is the command to use.
/// \param arg is the name of the command's argument that stores the spell's
/// index.
/// \param p is the player.
/// \param spell is dereferenced and set to the index of the spell selected.
/// \param verb is the string describing the action for which the spell is
/// requested.  It is typically "cast" or "study".
/// \param book_filter is the function (if any) to test that an object is
/// appropriate for use as a spellbook by the player.
/// \param book_error is the message to display if no valid book is available.
/// If NULL, no message will be displayed.
/// \param spell_filter is the function to call to test if a spell is a valid
/// selection for the request.
/// \param spell_error is the message to display if no valid spell is available.
/// If NULL, no message will be displayed.
/// \return CMD_OK if a valid spell index was assigned to *spell or
/// CMD_ARG_ABORTED if no valid spell index was assigned to *spell.
/// Port of `src/cmd-core.c:cmd_get_spell:717-749`.
pub fn cmd_get_spell(
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
    arg: Option<&std::ffi::CStr>,
    p: Option<&mut crate::player::types::Player>,
    spell: Option<&mut i32>,
    verb: Option<&std::ffi::CStr>,
    book_filter: Option<&dyn Fn(Option<&crate::obj::types::Object>) -> bool>,
    book_error: Option<&std::ffi::CStr>,
    spell_filter: Option<&dyn Fn(Option<&crate::player::types::Player>, i32) -> bool>,
    spell_error: Option<&std::ffi::CStr>,
) -> i32 {
    todo!()
}
/// Get a string, first from the command or failing that prompt the user
///
/// Note that the command itself retains ownership of the pointer returned in
/// *str:  the caller should not free that pointer.
/// Port of `src/cmd-core.c:cmd_get_string:840-863`.
pub fn cmd_get_string(
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
    arg: Option<&std::ffi::CStr>,
    str: Option<&mut Option<&std::ffi::CStr>>,
    initial: Option<&std::ffi::CStr>,
    title: Option<&std::ffi::CStr>,
    prompt: Option<&std::ffi::CStr>,
) -> i32 {
    todo!()
}
/// Set arg 'n' to target
/// Port of `src/cmd-core.c:cmd_set_arg_target:931-936`.
pub fn cmd_set_arg_target(
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
    arg: Option<&std::ffi::CStr>,
    target: i32,
) {
    todo!()
}
/// Retrieve arg 'n' if it's a target
/// Port of `src/cmd-core.c:cmd_get_arg_target:941-950`.
pub fn cmd_get_arg_target(
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
    arg: Option<&std::ffi::CStr>,
    target: Option<&mut i32>,
) -> i32 {
    todo!()
}
/// Get a target, first from command or prompt otherwise
/// Port of `src/cmd-core.c:cmd_get_target:955-969`.
pub fn cmd_get_target(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    target_state: &mut crate::types::target::Target,
    ui: &mut dyn crate::types::state::Ui,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
    arg: Option<&std::ffi::CStr>,
    target: Option<&mut i32>,
) -> i32 {
    todo!()
}
/// Set argument 'n' to point grid
/// Port of `src/cmd-core.c:cmd_set_arg_point:979-984`.
pub fn cmd_set_arg_point(
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
    arg: Option<&std::ffi::CStr>,
    grid: crate::types::misc::Loc,
) {
    todo!()
}
/// Retrieve argument 'n' if it's a point
/// Port of `src/cmd-core.c:cmd_get_arg_point:989-999`.
pub fn cmd_get_arg_point(
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
    arg: Option<&std::ffi::CStr>,
    grid: Option<&mut crate::types::misc::Loc>,
) -> i32 {
    todo!()
}
/// Get a point, first from command or prompt otherwise.
///
/// It would likely be useful to have a function pointer argument to select
/// allowable locations.  For the text UI, that would require some reworking
/// of the targeting interface - likely to allow the caller to set what an
/// "interesting" grid is and to allow the caller to restrict the targeting
/// system from using free targeting.
/// Port of `src/cmd-core.c:cmd_get_point:1010-1022`.
pub fn cmd_get_point(
    ui: &mut dyn crate::types::state::Ui,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
    arg: Option<&std::ffi::CStr>,
    grid: Option<&mut crate::types::misc::Loc>,
) -> i32 {
    todo!()
}
/// Retrieve argument 'n' as an item
/// Port of `src/cmd-core.c:cmd_get_arg_item:1042-1051`.
pub fn cmd_get_arg_item(
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
    arg: Option<&std::ffi::CStr>,
    obj: Option<&mut Option<&mut crate::obj::types::Object>>,
) -> i32 {
    todo!()
}
/// Get an item, first from the command or try the UI otherwise
/// Port of `src/cmd-core.c:cmd_get_item:1056-1074`.
pub fn cmd_get_item(
    player: &crate::player::types::Player,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
    arg: Option<&std::ffi::CStr>,
    obj: Option<&mut Option<&mut crate::obj::types::Object>>,
    prompt: Option<&std::ffi::CStr>,
    reject: Option<&std::ffi::CStr>,
    filter: Option<&dyn Fn(Option<&crate::obj::types::Object>) -> bool>,
    mode: i32,
) -> i32 {
    todo!()
}
/// Get argument 'n' as a number; failing that, prompt for input
/// Port of `src/cmd-core.c:cmd_get_quantity:1108-1120`.
pub fn cmd_get_quantity(
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
    arg: Option<&std::ffi::CStr>,
    amt: Option<&mut i32>,
    max: i32,
) -> i32 {
    todo!()
}
// END GENERATED SIGNATURE STUBS
