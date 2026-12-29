#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use std::ffi::{CStr, CString};

use crate::types::cmd::{CmdCode, CmdContext};
use crate::types::misc::{Errr, Loc, ObjectRef};

// `src/cmd-core.c:239-244` and `src/player-calcs.h:66`.
const CMD_QUEUE_SIZE: usize = 20;
const PR_STATE: u32 = 0x0000_8000;

/// A typed queued argument from `src/cmd-core.h:cmd_arg_data`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CommandArgumentValue {
    Item(Option<ObjectRef>),
    Number(i32),
    Direction(i32),
    Point(Loc),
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

/// Do not allow the current command to be repeated by the user using the
/// "repeat last command" command.
/// Port of `src/cmd-core.c:cmd_disable_repeat:539-542`.
pub fn cmd_disable_repeat(command_queue: &mut crate::types::state::CommandQueue) {
    command_queue.repeat_prev_allowed = false;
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

// BEGIN GENERATED SIGNATURE STUBS

/// Make a deep copy of a command and its arguments.
/// Port of `src/cmd-core.c:cmd_copy:179-191`.
pub fn cmd_copy(
    dest: Option<&mut crate::types::state::OpaqueCommand>,
    src: Option<&crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Release any resources for the command's arguments.
/// Port of `src/cmd-core.c:cmd_release:196-207`.
pub fn cmd_release(cmd: Option<&mut crate::types::state::OpaqueCommand>) {
    todo!()
}
/// Return the verb that goes alongside the given command.
/// Port of `src/cmd-core.c:cmd_verb:209-217`.
pub fn cmd_verb<'a>(cmd: crate::types::cmd::CmdCode) -> Option<&'a std::ffi::CStr> {
    todo!()
}
/// Get the next game command from the queue and process it.
/// Port of `src/cmd-core.c:cmdq_pop:399-422`.
pub fn cmdq_pop(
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
    c: crate::types::cmd::CmdContext,
) -> bool {
    todo!()
}
/// Inserts a command in the queue to be carried out, with the given
/// number of repeats.
/// Port of `src/cmd-core.c:cmdq_push_repeat:428-445`.
pub fn cmdq_push_repeat(
    command_queue: &mut crate::types::state::CommandQueue,
    game_state: &mut crate::types::state::GameState,
    c: crate::types::cmd::CmdCode,
    nrepeats: i32,
) -> crate::types::misc::Errr {
    todo!()
}
/// Inserts a command in the queue to be carried out.
/// Port of `src/cmd-core.c:cmdq_push:450-453`.
pub fn cmdq_push(
    command_queue: &mut crate::types::state::CommandQueue,
    game_state: &mut crate::types::state::GameState,
    c: crate::types::cmd::CmdCode,
) -> crate::types::misc::Errr {
    todo!()
}
/// Shorthand to execute all commands in the queue right now, no waiting
/// for input.
/// Port of `src/cmd-core.c:cmdq_execute:460-463`.
pub fn cmdq_execute(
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
    ctx: crate::types::cmd::CmdContext,
) {
    todo!()
}
/// Remove all commands from the queue and release any allocated resources.
/// Port of `src/cmd-core.c:cmdq_release:476-487`.
pub fn cmdq_release(
    command_queue: &mut crate::types::state::CommandQueue,
    game_state: &crate::types::state::GameState,
) {
    todo!()
}
/// Do not allow the current command to be repeated by the user using the
/// "repeat last command" command if that command used an item from the floor.
/// Port of `src/cmd-core.c:cmd_disable_repeat_floor_item:548-578`.
pub fn cmd_disable_repeat_floor_item(
    command_queue: &mut crate::types::state::CommandQueue,
    game_state: &mut crate::types::state::GameState,
) {
    todo!()
}
/// Set arg 'n' to 'choice'
/// Port of `src/cmd-core.c:cmd_set_arg_choice:674-679`.
pub fn cmd_set_arg_choice(
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
    arg: Option<&std::ffi::CStr>,
    choice: i32,
) {
    todo!()
}
/// Retrive an argument 'n' if it's a choice
/// Port of `src/cmd-core.c:cmd_get_arg_choice:684-693`.
pub fn cmd_get_arg_choice(
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
    arg: Option<&std::ffi::CStr>,
    choice: Option<&mut i32>,
) -> i32 {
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
    rng: &mut crate::types::state::Rng,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
    arg: Option<&std::ffi::CStr>,
    choice: Option<&mut i32>,
    prompt: Option<&std::ffi::CStr>,
    effect: Option<&mut crate::obj::types::Effect>,
    count: i32,
    allow_random: bool,
) -> i32 {
    todo!()
}
/// Set arg 'n' to given string
/// Port of `src/cmd-core.c:cmd_set_arg_string:810-815`.
pub fn cmd_set_arg_string(
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
    arg: Option<&std::ffi::CStr>,
    str: Option<&std::ffi::CStr>,
) {
    todo!()
}
/// Retrieve arg 'n' if a string
///
/// Note that the command itself retains ownership of the pointer returned in
/// *str:  the caller should not free that pointer.
/// Port of `src/cmd-core.c:cmd_get_arg_string:823-832`.
pub fn cmd_get_arg_string(
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
    arg: Option<&std::ffi::CStr>,
    str: Option<&mut Option<&std::ffi::CStr>>,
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
/// Set arg 'n' to given direction
/// Port of `src/cmd-core.c:cmd_set_arg_direction:873-878`.
pub fn cmd_set_arg_direction(
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
    arg: Option<&std::ffi::CStr>,
    dir: i32,
) {
    todo!()
}
/// Retrieve arg 'n' if a direction
/// Port of `src/cmd-core.c:cmd_get_arg_direction:883-892`.
pub fn cmd_get_arg_direction(
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
    arg: Option<&std::ffi::CStr>,
    dir: Option<&mut i32>,
) -> i32 {
    todo!()
}
/// Get a direction, first from command or prompt otherwise
/// Port of `src/cmd-core.c:cmd_get_direction:897-914`.
pub fn cmd_get_direction(
    player: &mut crate::player::types::Player,
    command_queue: &mut crate::types::state::CommandQueue,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
    arg: Option<&std::ffi::CStr>,
    dir: Option<&mut i32>,
    allow_5: bool,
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
/// Get argument 'n' as a number
/// Port of `src/cmd-core.c:cmd_get_arg_number:1094-1103`.
pub fn cmd_get_arg_number(
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
    arg: Option<&std::ffi::CStr>,
    amt: Option<&mut i32>,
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
