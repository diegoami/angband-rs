use std::ffi::CStr;

use angband::base::util::{Log, Quit};
use angband::game::save::load::rd_options;
use angband::list::options::{OPT_BIRTH_CONNECT_STAIRS, OPT_PICKUP_INVEN};
use angband::player::types::Player;
use angband::types::option::PlayerOptions;
use angband::types::savefile::{SaveCodecState, SaveReader};
use angband::types::state::Terminals;
use angband::ui::terminals::TerminalId;
use angband::ui::types::Term;

struct TestLog;
impl Log for TestLog {
    fn plog_aux(&mut self, _: &CStr) -> bool {
        true
    }
}

#[test]
fn saved_options_match_pinned_c_on_complete_and_short_blocks() {
    let mut rows = include_str!("fixtures/saved-options.tsv").lines();
    assert_eq!(
        rows.next(),
        Some("case\tprimary_present\tinput\tresult\tposition\tchecksum\tdelay\thp_warning\tlazy_delay\tprimary_mode\talternate_mode\toptions")
    );
    assert_eq!(rows.clone().count(), 20);
    for row in rows {
        let fields: Vec<_> = row.split('\t').collect();
        let [case, present, input, result, position, checksum, delay, hp_warning, lazy_delay, primary_mode, alternate_mode, options] =
            fields.as_slice()
        else {
            panic!("invalid saved-options row: {row}");
        };
        let buffer = (0..input.len())
            .step_by(2)
            .map(|index| u8::from_str_radix(&input[index..index + 2], 16).unwrap())
            .collect();
        let mut reader = SaveReader {
            codec: SaveCodecState {
                buffer,
                buffer_pos: 0,
                buffer_check: u32::MAX - 100,
            },
            ..SaveReader::default()
        };
        let mut player = Player {
            opts: PlayerOptions {
                delay_factor: 19,
                hitpoint_warn: 4,
                lazymove_delay: 21,
                ..PlayerOptions::default()
            },
            ..Player::default()
        };
        player.opts.opt[OPT_PICKUP_INVEN as usize] = true;
        player.opts.opt[OPT_BIRTH_CONNECT_STAIRS as usize] = true;

        let with_primary = *present == "1";
        let mut primary = Some(Box::new(Term {
            sidebar_mode: 1,
            ..Term::default()
        }));
        let mut terminals = Terminals {
            active: Some(TerminalId(1)),
            ..Terminals::default()
        };
        if with_primary {
            terminals.windows[0] = primary.take();
        }
        terminals.windows[1] = Some(Box::new(Term {
            sidebar_mode: 2,
            ..Term::default()
        }));

        let observed = rd_options(&mut player, &mut reader, &mut terminals, &mut TestLog);
        let expected = match *result {
            "ok" => Ok(()),
            "broken" => Err(Quit::Fatal(
                c"Broken savefile - probably from a development version".to_owned(),
            )),
            _ => panic!("unknown saved-options result: {result}"),
        };
        assert_eq!(observed, expected, "{case}: {row}");
        assert_eq!(
            reader.codec.buffer_pos,
            position.parse::<u32>().unwrap(),
            "{row}"
        );
        assert_eq!(
            reader.codec.buffer_check,
            checksum.parse::<u32>().unwrap(),
            "{row}"
        );
        assert_eq!(
            (
                player.opts.delay_factor,
                player.opts.hitpoint_warn,
                player.opts.lazymove_delay,
            ),
            (
                delay.parse::<u8>().unwrap(),
                hp_warning.parse::<u8>().unwrap(),
                lazy_delay.parse::<u8>().unwrap(),
            ),
            "{row}"
        );
        assert_eq!(terminals.windows[0].is_some(), with_primary, "{row}");
        assert_eq!(terminals.active, Some(TerminalId(1)), "{row}");
        let primary = terminals.windows[0]
            .as_deref()
            .or(primary.as_deref())
            .unwrap();
        assert_eq!(
            primary.sidebar_mode,
            primary_mode.parse::<i32>().unwrap(),
            "{row}"
        );
        let alternate = terminals.windows[1].as_deref().unwrap();
        assert_eq!(
            alternate.sidebar_mode,
            alternate_mode.parse::<i32>().unwrap(),
            "{row}"
        );
        let observed_options: String = player
            .opts
            .opt
            .iter()
            .map(|&enabled| if enabled { '1' } else { '0' })
            .collect();
        assert_eq!(observed_options, *options, "{row}");
    }
}
