//! Numeric birth at the pinned C birth command boundary with a controlled store callback.

use std::{ffi::CString, fmt::Write};

use angband::base::file::StdHost;
use angband::base::rand::{rand_div, rand_state_init};
use angband::base::util::{quit, Log, Quit, TextHooks};
use angband::cave::cave_new;
use angband::data::datafile::{set_archive_user_prefix, FileParserContext};
use angband::data::gamedata::GameSeeds;
use angband::data::option::options_init_defaults;
use angband::game::cmd::core::{
    cmd_set_arg_choice, cmd_set_arg_string, cmdq_peek, cmdq_pop, QueuedCommand,
};
use angband::game::event::event_add_handler;
use angband::game::message::messages_init;
use angband::list::options::{
    OPT_BIRTH_KNOW_FLAVORS, OPT_BIRTH_KNOW_RUNES, OPT_BIRTH_RANDARTS, OPT_BIRTH_START_KIT,
};
use angband::list::{player_timed::TMD_FOOD, stats::STAT_STR};
use angband::player::birth::{
    do_cmd_accept_character, do_cmd_birth_init, do_cmd_birth_reset, do_cmd_buy_stat,
    do_cmd_choose_class, do_cmd_choose_name, do_cmd_choose_race, do_cmd_prev_stats,
    do_cmd_refresh_stats, do_cmd_reset_stats, do_cmd_roll_stats, do_cmd_sell_stat,
    make_simple_player, player_init, try_make_simple_player, BirthContext, BirthError, PlayerBirth,
};
use angband::player::types::Player;
use angband::types::cmd::{CmdCode, CmdContext};
use angband::types::event::GameEventType::EVENT_LEAVE_BIRTH;
use angband::types::state::{CommandQueue, EventBus, GameData, Paths, Rng};
use angband_parity::reference::read_text;

mod common;
use common::{repository_root, TempDir};

struct TestLog;
impl Log for TestLog {}

fn birth_choice(code: CmdCode, choice: i32) -> QueuedCommand {
    let mut command = QueuedCommand {
        code,
        context: CmdContext::CTX_BIRTH,
        ..Default::default()
    };
    cmd_set_arg_choice(&mut command, c"choice", choice);
    command
}

fn reference() -> String {
    read_text(&repository_root().join("parity/tests/fixtures/player-birth-controlled-store.tsv.xz"))
        .unwrap()
}

#[test]
fn seeded_birth_matches_the_controlled_store_oracle() {
    let root = repository_root();
    let data_dir = root.join("engine/angband/lib/gamedata");
    let user = TempDir::new("m6-player-birth");
    let paths = Paths {
        gamedata: CString::new(data_dir.as_os_str().as_encoded_bytes()).unwrap(),
        user: CString::new(user.path().as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let (mut data, mut state) = GameData::load(&paths, GameSeeds::default()).unwrap();
    let mut log = TestLog;
    let mut base_player = Player::default();
    options_init_defaults(
        &mut FileParserContext {
            user_dir: &paths.user,
            gamedata_dir: &paths.gamedata,
            text: &TextHooks::default(),
            host: &mut StdHost,
            log: &mut log,
            error_limit: 0,
        },
        &mut base_player.opts,
    )
    .unwrap();
    let text = reference();
    let mut counts = [0; 2];
    let mut matched_artifact = false;
    for row in text.lines() {
        let mut fields = row.split('\t');
        if fields.next() != Some("birth") {
            let item = &data.artifacts.records[20];
            let observation = format!(
                "artifact\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                item.tval, item.sval, item.to_h, item.to_d, item.to_a, item.alloc_prob, item.level
            );
            assert_eq!(observation, row);
            matched_artifact = true;
            break;
        }
        let seed: u32 = fields.next().unwrap().parse().unwrap();
        let race_id: u32 = fields.next().unwrap().parse().unwrap();
        let class_id: u32 = fields.next().unwrap().parse().unwrap();
        let mode: usize = fields.next().unwrap().parse().unwrap();
        counts[mode] += 1;
        let race = data
            .player_races
            .iter()
            .find(|race| race.ridx == race_id)
            .unwrap()
            .name
            .clone()
            .unwrap();
        let class = data
            .classes
            .records
            .iter()
            .find(|class| class.cidx == class_id)
            .unwrap()
            .name
            .clone()
            .unwrap();

        let mut player = Player {
            opts: base_player.opts.clone(),
            ..Player::default()
        };
        player.opts.opt[OPT_BIRTH_START_KIT as usize] = mode == 0;
        player.opts.opt[OPT_BIRTH_RANDARTS as usize] = mode != 0;
        player.opts.opt[OPT_BIRTH_KNOW_RUNES as usize] = mode != 0;
        player.opts.opt[OPT_BIRTH_KNOW_FLAVORS as usize] = mode != 0;
        let mut events = EventBus::default();
        let mut messages = std::mem::take(&mut state.messages);
        messages_init(&mut messages);
        state.seed_randart = 0;
        player_init(&mut data, &mut state, &mut events, &mut player);
        let mut commands = CommandQueue::default();
        let mut rng = Rng::default();
        rand_state_init(&mut rng, seed);
        rng.rand_quick = false;
        let mut store_resets = 0;
        make_simple_player(
            &mut BirthContext {
                data: &mut data,
                state: &mut state,
                player: &mut player,
                rng: &mut rng,
                messages: &mut messages,
                commands: &mut commands,
                events: &mut events,
            },
            &paths,
            &mut log,
            Some(&race),
            Some(&class),
            (mode != 0).then_some(c"Randart"),
            |ctx| {
                store_resets += 1;
                assert!(!ctx.player.upkeep.playing && ctx.player.gear.is_none());
                assert_eq!(ctx.player.au, i32::from(ctx.data.constants.start_gold));
                assert!(ctx.player.spell_flags.iter().all(|&flag| flag == 0));
                assert!(ctx.player.spell_order.iter().all(|&order| order == 99));
                let command = cmdq_peek(ctx.commands);
                assert_eq!(command.context, CmdContext::CTX_BIRTH);
                assert_eq!(command.code, CmdCode::CMD_ACCEPT_CHARACTER);
                ctx.rng.randint0(13);
                ctx.rng.randint0(127);
                ctx.rng.randint1(23);
            },
        )
        .unwrap();
        assert_eq!(store_resets, 1);
        assert!(!cmdq_pop(
            &mut commands,
            CmdContext::CTX_BIRTH,
            &mut |_, _, _| { panic!("simple birth left a pending command") }
        ));
        assert!(player.upkeep.playing && !player.is_dead);
        assert_eq!(
            data.player_races[player.race.unwrap().0 as usize].ridx,
            race_id
        );
        assert_eq!(
            data.classes.records[player.r#class.unwrap().0 as usize].cidx,
            class_id
        );

        let mut observed = format!("birth\t{seed}\t{race_id}\t{class_id}\t{mode}");
        let mut fields_out = vec![
            i32::from(player.age),
            i32::from(player.ht),
            i32::from(player.wt),
            i32::from(player.hitdie),
            i32::from(player.expfact),
            i32::from(player.lev),
            i32::from(player.mhp),
            i32::from(player.chp),
            i32::from(player.msp),
            i32::from(player.csp),
            player.au,
            player.au_birth,
            i32::from(player.timed[TMD_FOOD as usize]),
            player.upkeep.total_weight,
            player.upkeep.equip_cnt,
            state.seed_flavor as i32,
            state.seed_randart as i32,
            player.state.speed,
            player.state.num_blows,
            player.state.cur_light,
            player.state.ac,
            player.state.to_h,
            player.state.to_d,
        ];
        fields_out.extend(player.stat_birth.map(i32::from));
        fields_out.extend(player.player_hp.map(i32::from));
        let knowledge = player.obj_k.as_ref().unwrap();
        fields_out.extend(knowledge.flags.map(i32::from));
        fields_out.extend(knowledge.el_info.map(|info| i32::from(info.res_level)));
        fields_out.push(i32::try_from(player.spell_flags.len()).unwrap());
        for value in fields_out {
            write!(observed, "\t{value}").unwrap();
        }
        write!(observed, "\t{}\t{}", rng.state_i, rng.rand_value).unwrap();

        let mut gear = player.gear;
        let mut known = player.gear_k;
        let slots = player.body.slots.unwrap().0;
        for _ in 0..player.gear_slots.len() {
            let Some(id) = gear else {
                break;
            };
            let obj = player.gear_object(id).unwrap();
            let remembered = player.known_gear_slots[known.unwrap().0 as usize]
                .as_ref()
                .unwrap();
            let slot = data.bodies.slots[slots..slots + usize::from(player.body.count)]
                .iter()
                .position(|slot| slot.obj == Some(id))
                .map_or(-1, |slot| slot as i32);
            write!(
                observed,
                "\t{},{},{},{slot},{},{},{},{},{},{},{},{},{},{}",
                obj.tval,
                obj.sval,
                obj.number,
                obj.timeout,
                obj.pval,
                obj.weight,
                obj.to_h,
                obj.to_d,
                obj.to_a,
                remembered.number,
                remembered.pval,
                remembered.notice,
                u8::from(data.object_kinds.records[obj.kind.unwrap().0 as usize].aware)
            )
            .unwrap();
            gear = obj.next;
            known = remembered.next;
        }
        assert!(gear.is_none() && known.is_none());
        write!(
            observed,
            "\t{}\t{}",
            rand_div(&mut rng, 100000),
            player.hist.next
        )
        .unwrap();
        let expected = row.split('\t').collect::<Vec<_>>();
        let actual = observed.split('\t').collect::<Vec<_>>();
        let label = format!("seed {seed}, race {race:?}, class {class:?}, mode {mode}");
        assert_eq!(actual.len(), expected.len(), "{label}");
        for (index, (&actual, &expected)) in actual.iter().zip(&expected).enumerate() {
            assert_eq!(actual, expected, "{label}, field {index}");
        }
        state.messages = messages;
    }
    assert_eq!(counts, [495, 1]);
    assert!(matched_artifact);
}

#[test]
fn point_buy_roll_previous_and_quickstart_match_the_pinned_birth_commands() {
    fn snapshot(ctx: &BirthContext<'_>, id: &str) -> String {
        let player = &ctx.player;
        let name = std::ffi::CStr::from_bytes_until_nul(&player.full_name.0)
            .unwrap()
            .to_string_lossy();
        let mut row = format!(
            "controls\t{id}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{name}",
            player.age,
            player.ht,
            player.wt,
            player.chp,
            player.csp,
            player.au_birth,
            ctx.rng.state_i
        );
        for stat in player.stat_birth {
            write!(row, "\t{stat}").unwrap();
        }
        row
    }

    let data_dir = repository_root().join("engine/angband/lib/gamedata");
    let paths = Paths {
        gamedata: CString::new(data_dir.as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let (mut data, mut state) = GameData::load(&paths, GameSeeds::default()).unwrap();
    let mut player = Player::default();
    let mut rng = Rng::default();
    rand_state_init(&mut rng, 777);
    rng.rand_quick = false;
    let mut messages = std::mem::take(&mut state.messages);
    let mut commands = CommandQueue::default();
    let mut events = EventBus::default();
    player_init(&mut data, &mut state, &mut events, &mut player);
    let mut ctx = BirthContext {
        data: &mut data,
        state: &mut state,
        player: &mut player,
        rng: &mut rng,
        messages: &mut messages,
        commands: &mut commands,
        events: &mut events,
    };
    let mut birth = PlayerBirth::default();
    do_cmd_birth_init(&mut birth, &mut ctx).unwrap();
    do_cmd_birth_reset(&mut birth, &mut ctx);
    do_cmd_choose_class(
        &mut birth,
        &mut ctx,
        &birth_choice(CmdCode::CMD_CHOOSE_CLASS, 1),
    );
    let points = snapshot(&ctx, "points");
    let history = ctx.player.history.clone();
    do_cmd_roll_stats(&mut birth, &mut ctx);
    let rolled = snapshot(&ctx, "rolled");
    let buy_command = birth_choice(CmdCode::CMD_BUY_STAT, STAT_STR);
    let sell_command = birth_choice(CmdCode::CMD_SELL_STAT, STAT_STR);
    do_cmd_buy_stat(&mut birth, &mut ctx, &buy_command);
    do_cmd_sell_stat(&mut birth, &mut ctx, &sell_command);
    assert_eq!(snapshot(&ctx, "rolled"), rolled);
    do_cmd_prev_stats(&mut birth, &mut ctx);
    assert_eq!(ctx.player.history, history);
    let previous = snapshot(&ctx, "previous");
    let mut command = QueuedCommand {
        code: CmdCode::CMD_NAME_CHOICE,
        context: CmdContext::CTX_BIRTH,
        ..Default::default()
    };
    cmd_set_arg_string(&mut command, c"name", Some(c"Tester IV"));
    do_cmd_choose_name(ctx.player, &command);
    do_cmd_birth_init(&mut birth, &mut ctx).unwrap();
    do_cmd_birth_reset(&mut birth, &mut ctx);
    assert_eq!(ctx.player.history, history);
    let quickstart = snapshot(&ctx, "quickstart");
    do_cmd_buy_stat(&mut birth, &mut ctx, &buy_command);
    let buy = snapshot(&ctx, "buy");
    do_cmd_sell_stat(&mut birth, &mut ctx, &sell_command);
    let sell = snapshot(&ctx, "sell");
    let text = reference();
    let oracle = text
        .lines()
        .filter(|line| line.starts_with("controls\t"))
        .collect::<Vec<_>>();
    assert_eq!(
        [points, rolled, previous, quickstart, buy, sell],
        oracle.as_slice()
    );
}

#[test]
fn queued_birth_state_matches_pinned_transitions_and_events() {
    use angband::types::event::GameEventType::{
        EVENT_AC, EVENT_BIRTHPOINTS, EVENT_ENTER_BIRTH, EVENT_GOLD, EVENT_HP, EVENT_STATS,
    };
    use angband::types::event::{GameEventData, GameEventType};
    use angband::types::misc::HostDataId;
    use std::sync::Mutex;

    static EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());

    fn record_event(event: GameEventType, data: Option<&mut GameEventData>, _: Option<HostDataId>) {
        let mut observed = (event as i32).to_string();
        match data {
            Some(GameEventData::Flag(flag)) => {
                write!(observed, ":{}", i32::from(*flag)).unwrap();
            }
            Some(GameEventData::Birthpoints(points)) => {
                write!(observed, ":{}", points.remaining).unwrap();
                for (spent, cost) in points.points.iter().zip(&points.inc_points) {
                    write!(observed, ":{spent}:{cost}").unwrap();
                }
            }
            _ => {}
        }
        EVENTS.lock().unwrap().push(observed);
    }

    let data_dir = repository_root().join("engine/angband/lib/gamedata");
    let paths = Paths {
        gamedata: CString::new(data_dir.as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let (mut data, mut state) = GameData::load(&paths, GameSeeds::default()).unwrap();
    let mut player = Player::default();
    let mut rng = Rng::default();
    rand_state_init(&mut rng, 777);
    rng.rand_quick = false;
    let mut messages = std::mem::take(&mut state.messages);
    let mut commands = CommandQueue::default();
    let mut events = EventBus::default();
    player_init(&mut data, &mut state, &mut events, &mut player);
    for event in [
        EVENT_ENTER_BIRTH,
        EVENT_BIRTHPOINTS,
        EVENT_GOLD,
        EVENT_AC,
        EVENT_HP,
        EVENT_STATS,
    ] {
        event_add_handler(&mut events, event, record_event, None);
    }
    let mut ctx = BirthContext {
        data: &mut data,
        state: &mut state,
        player: &mut player,
        rng: &mut rng,
        messages: &mut messages,
        commands: &mut commands,
        events: &mut events,
    };
    let mut trace = Vec::new();
    let mut record = |id: &str, ctx: &BirthContext<'_>| {
        let player = &ctx.player;
        let race = &ctx.data.player_races[player.race.unwrap().0 as usize];
        let class = &ctx.data.classes.records[player.r#class.unwrap().0 as usize];
        let events = std::mem::take(&mut *EVENTS.lock().unwrap());
        let events = if events.is_empty() {
            "-".to_owned()
        } else {
            events.join(",")
        };
        let mut row = format!(
            "{id}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{events}",
            race.ridx,
            class.cidx,
            ctx.rng.state_i,
            player.age,
            player.chp,
            player.csp,
            player.au_birth,
            player.ht,
            player.wt,
        );
        for stat in player.stat_birth {
            write!(row, "\t{stat}").unwrap();
        }
        trace.push(row);
    };

    let mut birth = PlayerBirth::default();
    do_cmd_birth_init(&mut birth, &mut ctx).unwrap();
    record("init", &ctx);
    do_cmd_birth_reset(&mut birth, &mut ctx);
    record("reset", &ctx);
    do_cmd_choose_race(
        &mut birth,
        &mut ctx,
        &birth_choice(CmdCode::CMD_CHOOSE_RACE, 2),
    );
    record("race", &ctx);
    do_cmd_choose_class(
        &mut birth,
        &mut ctx,
        &birth_choice(CmdCode::CMD_CHOOSE_CLASS, 1),
    );
    record("class", &ctx);
    do_cmd_refresh_stats(&birth, ctx.events);
    record("refresh", &ctx);
    do_cmd_reset_stats(
        &mut birth,
        &mut ctx,
        &birth_choice(CmdCode::CMD_RESET_STATS, 0),
    );
    record("points-reset", &ctx);
    let buy = birth_choice(CmdCode::CMD_BUY_STAT, STAT_STR);
    let sell = birth_choice(CmdCode::CMD_SELL_STAT, STAT_STR);
    do_cmd_buy_stat(&mut birth, &mut ctx, &buy);
    record("buy", &ctx);
    do_cmd_sell_stat(&mut birth, &mut ctx, &sell);
    record("sell", &ctx);
    do_cmd_reset_stats(
        &mut birth,
        &mut ctx,
        &birth_choice(CmdCode::CMD_RESET_STATS, 1),
    );
    record("points-generate", &ctx);
    do_cmd_prev_stats(&mut birth, &mut ctx);
    record("no-previous", &ctx);
    do_cmd_roll_stats(&mut birth, &mut ctx);
    record("roll", &ctx);
    do_cmd_refresh_stats(&birth, ctx.events);
    record("rolled-refresh", &ctx);
    do_cmd_buy_stat(&mut birth, &mut ctx, &buy);
    do_cmd_sell_stat(&mut birth, &mut ctx, &sell);
    record("rolled-points", &ctx);
    do_cmd_prev_stats(&mut birth, &mut ctx);
    record("previous", &ctx);
    PlayerBirth::choose_name(ctx.player, c"Tester IV");
    do_cmd_birth_init(&mut birth, &mut ctx).unwrap();
    record("quickstart-init", &ctx);
    do_cmd_birth_reset(&mut birth, &mut ctx);
    record("quickstart-reset", &ctx);
    trace.push(format!("next\t{}", ctx.rng.randint0(100_000)));

    let expected = include_str!("fixtures/queued-birth-state.tsv")
        .lines()
        .skip(1);
    assert_eq!(trace.len(), expected.clone().count());
    for (row, expected) in trace.iter().zip(expected) {
        assert_eq!(row, expected);
    }
}

#[test]
fn birth_rejects_bad_selections_without_mutating_the_player_or_rng() {
    let data_dir = repository_root().join("engine/angband/lib/gamedata");
    let paths = Paths {
        gamedata: CString::new(data_dir.as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let (mut data, mut state) = GameData::load(&paths, GameSeeds::default()).unwrap();
    let mut player = Player::default();
    let mut rng = Rng::default();
    let mut messages = std::mem::take(&mut state.messages);
    let mut commands = CommandQueue::default();
    let mut events = EventBus::default();
    let mut ctx = BirthContext {
        data: &mut data,
        state: &mut state,
        player: &mut player,
        rng: &mut rng,
        messages: &mut messages,
        commands: &mut commands,
        events: &mut events,
    };
    assert!(matches!(
        make_simple_player(
            &mut ctx,
            &paths,
            &mut TestLog,
            Some(c"nonexistent"),
            None,
            None,
            |_| panic!("invalid choice reached store reset")
        ),
        Err(BirthError::UnknownRace)
    ));
    assert!(matches!(
        try_make_simple_player(
            &mut ctx,
            &paths,
            &mut TestLog,
            None,
            Some(c"nonexistent"),
            None,
            |_, _| panic!("invalid choice reached store reset")
        ),
        Err(BirthError::UnknownClass)
    ));
    let mut birth = PlayerBirth::default();
    assert!(!birth.choose_race(&mut ctx, u32::MAX));
    assert!(!birth.choose_class(&mut ctx, u32::MAX));
    let mut invalid = birth_choice(CmdCode::CMD_CHOOSE_RACE, -1);
    do_cmd_choose_race(&mut birth, &mut ctx, &invalid);
    cmd_set_arg_string(&mut invalid, c"choice", Some(c"1"));
    do_cmd_choose_class(&mut birth, &mut ctx, &invalid);
    do_cmd_reset_stats(&mut birth, &mut ctx, &invalid);
    do_cmd_buy_stat(
        &mut birth,
        &mut ctx,
        &birth_choice(CmdCode::CMD_BUY_STAT, -1),
    );
    do_cmd_sell_stat(
        &mut birth,
        &mut ctx,
        &birth_choice(CmdCode::CMD_SELL_STAT, i32::MAX),
    );
    assert_eq!(*ctx.player, Player::default());
    assert_eq!(*ctx.rng, Rng::default());
}

#[test]
fn store_reset_quit_stops_birth_at_the_original_callback_boundary() {
    #[derive(Default)]
    struct RecordingLog {
        calls: Vec<(&'static str, CString)>,
    }
    impl Log for RecordingLog {
        fn quit_aux(&mut self, text: Option<&std::ffi::CStr>) {
            self.calls.push(("quit", text.unwrap().to_owned()));
        }

        fn plog_aux(&mut self, text: &std::ffi::CStr) -> bool {
            self.calls.push(("log", text.to_owned()));
            true
        }
    }

    let data_dir = repository_root().join("engine/angband/lib/gamedata");
    let paths = Paths {
        gamedata: CString::new(data_dir.as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let (mut data, mut state) = GameData::load(&paths, GameSeeds::default()).unwrap();
    let mut player = Player::default();
    let mut rng = Rng::default();
    rand_state_init(&mut rng, 777);
    rng.rand_quick = false;
    let mut messages = std::mem::take(&mut state.messages);
    let mut commands = CommandQueue::default();
    let mut events = EventBus::default();
    player_init(&mut data, &mut state, &mut events, &mut player);
    let mut ctx = BirthContext {
        data: &mut data,
        state: &mut state,
        player: &mut player,
        rng: &mut rng,
        messages: &mut messages,
        commands: &mut commands,
        events: &mut events,
    };
    let mut birth = PlayerBirth::default();
    birth.begin(&mut ctx).unwrap();
    birth.reset(&mut ctx);
    ctx.player.opts.opt[OPT_BIRTH_RANDARTS as usize] = true;
    ctx.player.is_dead = true;
    ctx.state.seed_randart = 13;
    ctx.state.seed_flavor = 29;
    let saved_chunk = cave_new(ctx.data, ctx.state, 3, 3).unwrap();
    event_add_handler(
        ctx.events,
        EVENT_LEAVE_BIRTH,
        |_, _, _| panic!("birth signaled leave after a store reset failure"),
        None,
    );

    let mut log = RecordingLog::default();
    let mut rng_at_reset = None;
    let reason = c"store reset failed";
    let command = QueuedCommand {
        code: CmdCode::CMD_ACCEPT_CHARACTER,
        context: CmdContext::CTX_BIRTH,
        ..QueuedCommand::default()
    };
    let result = do_cmd_accept_character(
        &mut birth,
        &mut ctx,
        &paths,
        &mut log,
        &command,
        |ctx, log| {
            assert_eq!(ctx.player.au, i32::from(ctx.data.constants.start_gold));
            ctx.rng.randint0(13);
            rng_at_reset = Some(ctx.rng.clone());
            Err(quit(log, Some(reason)))
        },
    );

    assert!(matches!(
        result,
        Err(BirthError::StoreReset(Quit::Fatal(text))) if text.as_c_str() == reason
    ));
    assert_eq!(
        log.calls,
        [("quit", reason.to_owned()), ("log", reason.to_owned())]
    );
    assert_eq!(ctx.rng, &rng_at_reset.unwrap());
    assert_eq!((ctx.state.seed_randart, ctx.state.seed_flavor), (13, 29));
    assert!(ctx.state.chunk(saved_chunk).is_some());
    assert!(ctx.player.gear.is_none());
    assert!(ctx.player.is_dead);
    assert!(!ctx.player.upkeep.playing);
}

#[test]
fn birth_acceptance_archives_the_active_randart_file_after_store_reset() {
    use std::fs;

    let data_dir = repository_root().join("engine/angband/lib/gamedata");
    let user = TempDir::new("m6-birth-randart-archive");
    let archive_dir = user.path().join("archive");
    fs::create_dir(&archive_dir).unwrap();
    let paths = Paths {
        gamedata: CString::new(data_dir.as_os_str().as_encoded_bytes()).unwrap(),
        user: CString::new(user.path().as_os_str().as_encoded_bytes()).unwrap(),
        archive: CString::new(archive_dir.as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let (mut data, mut state) = GameData::load(&paths, GameSeeds::default()).unwrap();
    let mut player = Player::default();
    let mut events = EventBus::default();
    let mut messages = std::mem::take(&mut state.messages);
    messages_init(&mut messages);
    player_init(&mut data, &mut state, &mut events, &mut player);
    let mut rng = Rng::default();
    rand_state_init(&mut rng, 17);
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
    let mut birth = PlayerBirth::default();
    birth.begin(&mut ctx).unwrap();
    birth.reset(&mut ctx);
    ctx.player.opts.opt[OPT_BIRTH_RANDARTS as usize] = false;
    ctx.state.seed_randart = 0x0123_abcd;
    set_archive_user_prefix(ctx.state, Some(c"M6-"));
    let active = user.path().join("randart.txt");
    let archive = archive_dir.join("M6-randart_0123abcd.txt");
    fs::write(&active, b"active artifact archive\n").unwrap();
    fs::write(&archive, b"older archive\n").unwrap();

    let command = QueuedCommand {
        code: CmdCode::CMD_ACCEPT_CHARACTER,
        context: CmdContext::CTX_BIRTH,
        ..QueuedCommand::default()
    };
    do_cmd_accept_character(
        &mut birth,
        &mut ctx,
        &paths,
        &mut TestLog,
        &command,
        |_, _| {
            assert_eq!(fs::read(&active).unwrap(), b"active artifact archive\n");
            assert_eq!(fs::read(&archive).unwrap(), b"older archive\n");
            Ok(())
        },
    )
    .unwrap();

    assert!(!active.exists());
    assert_eq!(fs::read(archive).unwrap(), b"active artifact archive\n");
    assert_eq!(ctx.state.seed_randart, 0x0123_abcd);
    assert!(ctx.player.upkeep.playing);
}
