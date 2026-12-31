//! Compare the original queued movement direction accessor with pinned C.

use angband::game::cmd::core::{
    cmd_get_arg_direction, cmd_get_direction, cmd_get_nrepeats, cmd_set_arg_direction,
    cmd_set_arg_number, cmd_set_repeat, cmdq_pop, cmdq_push, CommandQueue,
};
use angband::player::types::Player;
use angband::types::cave::DIR_NONE;
use angband::types::cmd::{CmdCode, CmdContext};
use angband::types::state::{GameState, Ui};
use std::fmt::Write;

struct NoPrompt;
impl Ui for NoPrompt {}

struct MovementPrompt {
    answer: Option<i32>,
    calls: i32,
    initial_direction: i32,
    allows_center: i32,
}

impl Ui for MovementPrompt {
    fn get_rep_dir(&mut self, direction: Option<&mut i32>, allow_none: bool) -> bool {
        let direction = direction.expect("the movement direction to update");
        self.calls += 1;
        self.initial_direction = *direction;
        self.allows_center = i32::from(allow_none);
        if let Some(answer) = self.answer {
            *direction = answer;
            true
        } else {
            false
        }
    }
}

enum Argument {
    Direction(i32),
    Number(i32),
}

#[test]
fn queued_movement_direction_matches_pinned_c() {
    use Argument::{Direction, Number};

    let mut queue = CommandQueue::default();
    let mut game = GameState::default();
    let mut observed = String::from(concat!(
        "scenario\tresult\tdirection\targument_result\targument\tprompt_calls\t",
        "prompt_initial\tprompt_center\trepeats\tredraw\n",
    ));
    for (scenario, argument, has_prompt, answer, allow_center, repeats) in [
        ("stored", Some(Direction(6)), true, Some(4), false, 3),
        ("accepted", None, true, Some(4), false, 3),
        ("center", None, true, Some(5), true, 3),
        (
            "stored-center",
            Some(Direction(DIR_NONE)),
            true,
            Some(8),
            false,
            3,
        ),
        ("argument-type", Some(Number(2)), true, Some(7), false, 3),
        ("declined", None, true, None, true, 3),
        ("declined-idle", None, true, None, false, 0),
        ("hook-absent", None, false, None, false, 3),
        (
            "stored-center-declined",
            Some(Direction(DIR_NONE)),
            true,
            None,
            false,
            3,
        ),
        (
            "stored-out-of-range",
            Some(Direction(42)),
            true,
            Some(4),
            false,
            3,
        ),
    ] {
        let mut player = Player::default();
        let mut absent = NoPrompt;
        let mut prompt = MovementPrompt {
            answer,
            calls: 0,
            initial_direction: -1,
            allows_center: -1,
        };
        let mut remaining = 0;
        assert_eq!(cmdq_push(&mut queue, CmdCode::CMD_TUNNEL), 0);
        assert!(cmdq_pop(
            &mut queue,
            CmdContext::CTX_GAME,
            &mut |queue, _, slot| {
                let command = queue.command_in_slot_mut(slot);
                assert_eq!(command.code, CmdCode::CMD_TUNNEL);
                match argument {
                    Some(Direction(direction)) => {
                        cmd_set_arg_direction(command, c"direction", direction)
                    }
                    Some(Number(number)) => cmd_set_arg_number(command, c"direction", number),
                    None => {}
                }
                cmd_set_repeat(&mut player, queue, &mut game, repeats);
                player.upkeep.redraw = 0;

                let ui: &mut dyn Ui = if has_prompt { &mut prompt } else { &mut absent };
                let mut direction = 91;
                let result = cmd_get_direction(
                    &mut player,
                    queue,
                    &mut game,
                    ui,
                    slot,
                    c"direction",
                    &mut direction,
                    allow_center,
                );
                let mut cached = -1;
                let argument_result = cmd_get_arg_direction(
                    queue.command_in_slot_mut(slot),
                    c"direction",
                    &mut cached,
                );
                remaining = cmd_get_nrepeats(queue, &mut game);
                writeln!(
                observed,
                "{scenario}\t{result}\t{direction}\t{argument_result}\t{cached}\t{}\t{}\t{}\t{remaining}\t{}",
                prompt.calls, prompt.initial_direction, prompt.allows_center, player.upkeep.redraw,
            )
            .unwrap();
            }
        ));
        if remaining == 0 {
            assert!(!cmdq_pop(
                &mut queue,
                CmdContext::CTX_GAME,
                &mut |_, _, _| { panic!("queued command unexpectedly repeated in {scenario}") }
            ));
        }
        cmd_set_repeat(&mut player, &mut queue, &mut game, 0);
    }
    assert_eq!(
        observed,
        include_str!("fixtures/queued-movement-direction.tsv")
    );
}
