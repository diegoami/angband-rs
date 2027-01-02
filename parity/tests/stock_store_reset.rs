//! Stock pairs and RNG at the pinned, unmodified C birth store callback.

use std::{
    ffi::{CStr, CString},
    fmt::Write,
};

use angband::base::file::StdHost;
use angband::base::rand::{rand_state_init, Rng};
use angband::base::util::{Log, Quit, TextHooks};
use angband::data::datafile::FileParserContext;
use angband::data::gamedata::{GameData, GameSeeds, GameState};
use angband::data::option::options_init_defaults;
use angband::game::cmd::core::CommandQueue;
use angband::game::event::EventBus;
use angband::game::message::messages_init;
use angband::game::paths::Paths;
use angband::list::options::{
    OPT_BIRTH_KNOW_FLAVORS, OPT_BIRTH_KNOW_RUNES, OPT_BIRTH_RANDARTS, OPT_BIRTH_START_KIT,
};
use angband::list::terrain::FEAT_HOME;
use angband::obj::types::Object;
use angband::player::birth::{make_simple_player, player_init, BirthContext};
use angband::player::types::Player;
use angband::rules::store::store_reset;
use angband::types::store::Store;
use angband_parity::reference::read_text;

mod common;
use common::{repository_root, TempDir};

struct TestLog;
impl Log for TestLog {}

fn record_rng(out: &mut String, seed: u32, phase: &str, rng: &Rng, state: &GameState) {
    write!(
        out,
        "rng\t{seed}\t{phase}\t{}\t{}\t{}\t{}\t{}",
        rng.state_i,
        rng.rand_value,
        u8::from(rng.rand_quick),
        state.seed_flavor,
        state.seed_randart
    )
    .unwrap();
    for word in rng.state {
        write!(out, "\t{word}").unwrap();
    }
    out.push('\n');
}

fn record_object(out: &mut String, obj: &Object) {
    write!(
        out,
        "\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        obj.kind.map_or(-1, |kind| kind.0 as i32),
        obj.tval,
        obj.sval,
        obj.number,
        obj.to_h,
        obj.to_d,
        obj.to_a,
        obj.pval,
        obj.timeout,
        obj.ego.map_or(-1, |ego| ego.0 as i32),
        obj.weight,
        obj.ac,
        obj.dd,
        obj.ds,
        obj.notice,
        obj.origin
    )
    .unwrap();
    for value in obj.modifiers {
        write!(out, "\t{value}").unwrap();
    }
    for value in obj.flags {
        write!(out, "\t{value}").unwrap();
    }
    for element in obj.el_info {
        write!(out, "\t{}\t{}", element.res_level, element.flags).unwrap();
    }
}

fn record_stock(out: &mut String, seed: u32, data: &GameData, state: &GameState) {
    for (index, store) in state.stores.iter().enumerate() {
        writeln!(
            out,
            "store\t{seed}\t{index}\t{}\t{}\t{}",
            store.feat,
            store.owner.unwrap().0,
            store.stock_num
        )
        .unwrap();
        let mut real_slot = store.stock;
        let mut known_slot = store.stock_k;
        let mut prev_real = None;
        let mut prev_known = None;
        for position in 0..store.stock_num {
            let id = real_slot.expect("stock count matches real pile");
            let real = store.stock_object(id).expect("stock slot occupied");
            let known_id = known_slot.expect("stock count matches known pile");
            let known = store.known_stock_slots[usize::from(known_id.0)]
                .as_ref()
                .unwrap();
            assert_eq!(real.known, Some(known_id));
            assert_eq!((real.prev, known.prev), (prev_real, prev_known));
            assert_eq!((real.oidx, known.oidx), (0, 0));
            assert!(real.artifact.is_none());
            assert!(real.curses.is_empty());
            let aware = data.object_kinds.records[real.kind.unwrap().0 as usize].aware;
            write!(
                out,
                "item\t{seed}\t{index}\t{position}\t{}",
                u8::from(aware)
            )
            .unwrap();
            record_object(out, real);
            record_object(out, known);
            out.push('\n');
            (prev_real, prev_known) = (real_slot, known_slot);
            (real_slot, known_slot) = (real.next, known.next);
        }
        assert_eq!((real_slot, known_slot), (None, None));
        assert_eq!(
            store.stock_slots.iter().flatten().count(),
            usize::from(store.stock_num)
        );
        assert_eq!(
            store.known_stock_slots.iter().flatten().count(),
            usize::from(store.stock_num)
        );
        if store.feat == FEAT_HOME {
            assert_eq!(store.stock_num, 0);
        }
    }
}

#[test]
fn five_successive_births_stock_stores_like_the_oracle() {
    let root = repository_root();
    let user = TempDir::new("m6-stock-store-reset");
    let paths = Paths {
        gamedata: CString::new(
            root.join("engine/angband/lib/gamedata")
                .as_os_str()
                .as_encoded_bytes(),
        )
        .unwrap(),
        user: CString::new(user.path().as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let (mut data, mut state) = GameData::load(&paths, GameSeeds::default()).unwrap();
    let mut log = TestLog;
    let mut out = String::new();
    for seed in [1, 17, 101, 2026, 65535] {
        let mut player = Player::default();
        let mut commands = CommandQueue::default();
        let mut events = EventBus::default();
        let mut messages = std::mem::take(&mut state.messages);
        messages_init(&mut messages);
        state.seed_randart = 0;
        player_init(&mut data, &mut state, &mut events, &mut player);
        options_init_defaults(
            &mut FileParserContext {
                user_dir: &paths.user,
                gamedata_dir: &paths.gamedata,
                text: &TextHooks::default(),
                host: &mut StdHost,
                log: &mut log,
                error_limit: 0,
            },
            &mut player.opts,
        )
        .unwrap();
        player.opts.opt[OPT_BIRTH_START_KIT as usize] = true;
        player.opts.opt[OPT_BIRTH_RANDARTS as usize] = false;
        player.opts.opt[OPT_BIRTH_KNOW_RUNES as usize] = false;
        player.opts.opt[OPT_BIRTH_KNOW_FLAVORS as usize] = false;
        let mut rng = Rng::default();
        rand_state_init(&mut rng, seed);
        rng.rand_quick = false;
        let owners_before: Vec<_> = state.stores.iter().map(|store| store.owner).collect();
        let mut resets = 0;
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
            Some(c"Human"),
            Some(c"Warrior"),
            Some(c"Stock probe"),
            |ctx| {
                resets += 1;
                record_rng(&mut out, seed, "before", ctx.rng, ctx.state);
                store_reset(
                    ctx.data,
                    ctx.state,
                    ctx.player,
                    ctx.rng,
                    ctx.messages,
                    ctx.events,
                    &mut TestLog,
                )
                .unwrap();
                record_rng(&mut out, seed, "after", ctx.rng, ctx.state);
                record_stock(&mut out, seed, ctx.data, ctx.state);
            },
        )
        .unwrap();
        assert_eq!(resets, 1);
        for (old_owner, store) in owners_before.into_iter().zip(&state.stores) {
            assert_ne!(old_owner, store.owner);
        }
        record_rng(&mut out, seed, "birth", &rng, &state);
    }

    let expected = read_text(&root.join("parity/tests/fixtures/stock-store-reset.tsv.xz")).unwrap();
    for (index, (expected, observed)) in expected.lines().zip(out.lines()).enumerate() {
        assert_eq!(observed, expected, "stock reset corpus row {}", index + 1);
    }
    assert_eq!(expected.lines().count(), 467);
    assert_eq!(out.lines().count(), 467);
}

#[test]
fn reset_propagates_the_owner_lookup_quit() {
    #[derive(Default)]
    struct CaptureLog(Vec<CString>);

    impl Log for CaptureLog {
        fn quit_aux(&mut self, text: Option<&CStr>) {
            self.0.push(text.unwrap().to_owned());
        }

        fn plog_aux(&mut self, text: &CStr) -> bool {
            self.0.push(text.to_owned());
            true
        }
    }

    let mut data = GameData::default();
    data.constants.store_max = 1;
    let mut state = GameState {
        stores: vec![Store::default()],
        ..GameState::default()
    };
    let mut log = CaptureLog::default();
    let mut rng = Rng::default();
    let before = rng.clone();
    let result = store_reset(
        &mut data,
        &mut state,
        &mut Player::default(),
        &mut rng,
        &mut Default::default(),
        &mut EventBus::default(),
        &mut log,
    );
    let message = c"Bad call to store_ownerbyidx: idx is 0\n".to_owned();
    assert_eq!(result, Err(Quit::Fatal(message.clone())));
    assert_eq!(log.0, [message.clone(), message]);
    assert_eq!(rng, before);
}
