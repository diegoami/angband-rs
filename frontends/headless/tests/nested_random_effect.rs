use std::ffi::{CStr, CString};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use angband::base::dice::{dice_new, dice_parse_string};
use angband::base::util::Log;
use angband::game::paths::Paths;
use angband::list::effects::EF_RANDOM;
use angband::obj::source::source_player;
use angband::obj::types::Effect;
use angband::player::calcs::PlayerDisplay;
use angband::player::timed::{LivePlayerTimedHooks, PlayerTimedContext};
use angband::rules::effects::{
    effect_do, EffectChainSource, EffectInvocation, EffectRuntime, EffectStore,
};
use angband::types::state::Ui;
use angband::types::target::Target;
use angband_headless::stock_birth::{create_stock_character, StockBirth};

struct TestLog;
impl Log for TestLog {}

struct TestUi;
impl Ui for TestUi {}

/// The C's handlers for RANDOM and SELECT return true
/// (`src/effect-handler-general.c:493-496, 3614-3617`), so a chosen sub-effect
/// that is itself RANDOM completes the chain.
#[test]
fn a_random_effect_chosen_by_another_completes() {
    let user = std::env::temp_dir().join(format!(
        "angband-nested-random-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&user).unwrap();
    let paths = Paths {
        gamedata: CString::new(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../engine/angband/lib/gamedata")
                .as_os_str()
                .as_encoded_bytes(),
        )
        .unwrap(),
        user: CString::new(user.as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let mut character = create_stock_character(
        &paths,
        StockBirth {
            seed: 17,
            race: 0,
            class: 0,
            name: Some(c"M6Fixture"),
        },
        &mut TestLog,
    )
    .unwrap();

    let dice = |text: &CStr| {
        let mut dice = dice_new();
        dice_parse_string(Some(&mut dice), Some(text));
        dice
    };
    let mut store = EffectStore::default();
    let choices = store.insert_dice(dice(c"1"));
    let inner = store.insert_effect(Effect {
        index: EF_RANDOM as u16,
        ..Effect::default()
    });
    let outer = store.insert_effect(Effect {
        index: EF_RANDOM as u16,
        dice: Some(choices),
        next: inner,
        ..Effect::default()
    });

    let map_is_visible = || true;
    let panel_contains = |_| true;
    let mut relocate = |_: &mut _, _: &mut _, _: &mut _, _: &mut _, _: &mut _, _, _, _| {
        panic!("an effect relocated a monster")
    };
    let mut hooks = LivePlayerTimedHooks::for_timed_table(PlayerDisplay {
        character_generated: true,
        map_is_visible: &map_is_visible,
    });
    let mut invocation = EffectInvocation {
        origin: source_player(),
        object: None,
        aware: true,
        direction: 0,
        beam: 0,
        boost: 0,
    };
    let mut ident = false;
    let completed = effect_do(
        &mut EffectRuntime {
            paths: &paths,
            context: &mut PlayerTimedContext {
                data: &mut character.data,
                state: &mut character.state,
                player: &mut character.player,
                rng: &mut character.rng,
                commands: &mut character.commands,
                events: &mut character.events,
            },
            messages: &mut character.messages,
            target: &mut Target::default(),
            ui: &mut TestUi,
            log: &mut TestLog,
            timed_hooks: &mut hooks,
            panel_contains: &panel_contains,
            relocate: &mut relocate,
        },
        EffectChainSource::Standalone(&store),
        outer,
        &mut invocation,
        &mut ident,
        None,
    );
    assert!(completed);
    std::fs::remove_dir_all(user).unwrap();
}
