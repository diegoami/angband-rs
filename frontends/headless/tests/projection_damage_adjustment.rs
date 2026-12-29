use std::ffi::CString;
use std::fmt::Write as _;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use angband::base::rand::{rand_state_init, Rng};
use angband::base::util::Log;
use angband::cave::cave_new;
use angband::game::message::{
    message_count, message_str, message_type, messages_init, messages_num,
};
use angband::game::paths::Paths;
use angband::list::elements::{ELEM_ACID, ELEM_COLD, ELEM_ICE};
use angband::list::projections::{
    PROJ_ACID, PROJ_COLD, PROJ_ICE, PROJ_LIGHT_WEAK, PROJ_MANA, PROJ_NETHER,
};
use angband::obj::gear::equipped_item_by_slot_name;
use angband::obj::types::EL_INFO_IGNORE;
use angband::rules::project::player::adjust_dam;
use angband::types::misc::Aspect;
use angband::types::state::{GameState, Stores};
use angband_headless::stock_birth::{create_stock_character, StockBirth};

struct TestLog;
impl Log for TestLog {}

fn seed_rng(rng: &mut Rng, seed: u32) {
    rng.state_i = 0;
    rand_state_init(rng, seed);
    rng.rand_quick = false;
}

#[test]
fn ordinary_projection_damage_matches_pinned_c_arithmetic_and_equipment() {
    let user = std::env::temp_dir().join(format!(
        "angband-adjust-dam-{}-{}",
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
    let stock = || {
        create_stock_character(
            &paths,
            StockBirth {
                seed: 17,
                race: 0,
                class: 0,
                name: Some(c"M6Fixture"),
            },
            &mut TestLog,
        )
        .unwrap()
    };
    let mut character = stock();
    let mut chunk_state = GameState::default();
    let chunk_id = cave_new(&character.data, &mut chunk_state, 1, 1).unwrap();
    let chunk = chunk_state.chunk(chunk_id).unwrap();
    let mut rows =
        include_str!("../../../parity/tests/fixtures/projection-damage-adjustment.tsv").lines();
    let aspects = [
        Aspect::MINIMISE,
        Aspect::AVERAGE,
        Aspect::MAXIMISE,
        Aspect::EXTREMIFY,
        Aspect::RANDOMISE,
    ];
    for kind in [
        PROJ_ACID,
        PROJ_COLD,
        PROJ_ICE,
        PROJ_NETHER,
        PROJ_MANA,
        PROJ_LIGHT_WEAK,
    ] {
        for resist in -1..=3 {
            for (index, aspect) in aspects.into_iter().enumerate() {
                for (seed, damage) in [0, 1, 37, 220].into_iter().enumerate() {
                    seed_rng(&mut character.rng, 1234 + seed as u32);
                    let adjusted = adjust_dam(
                        &mut character.data,
                        chunk,
                        &mut Stores,
                        &mut character.rng,
                        &mut character.messages,
                        &mut character.events,
                        &mut character.state,
                        None,
                        kind,
                        damage,
                        aspect,
                        resist,
                        false,
                    );
                    let next = character.rng.randint0(100_000);
                    let actual =
                        format!("number\t{kind}\t{resist}\t{index}\t{damage}\t{adjusted}\t{next}");
                    assert_eq!(rows.next(), Some(actual.as_str()));
                }
            }
        }
    }

    let acid = ELEM_ACID as usize;
    let cold = ELEM_COLD as usize;
    let ice = ELEM_ICE as usize;
    for mode in 0..7 {
        let mut character = stock();
        let player = &mut character.player;
        let body =
            equipped_item_by_slot_name(&character.data.bodies.slots, player, c"body").unwrap();
        let (armour, known) = player.gear_object_and_known_mut(body).unwrap();
        armour.ac = 5;
        armour.to_a = -2;
        known.unwrap().to_a = 5;
        armour.el_info[acid].flags = if mode == 3 { EL_INFO_IGNORE as u8 } else { 0 };
        armour.el_info[cold].res_level = i16::from(mode >= 4);
        let learned = player.obj_k.as_deref_mut().unwrap();
        learned.to_a = 1;
        learned.el_info[cold].res_level = 0;
        player.state.el_info[acid].res_level = [0, 3, -1, 2][if mode < 4 { mode } else { 0 }];
        player.state.el_info[cold].res_level = 2;
        player.state.el_info[ice].res_level = 3;
        player.upkeep.update = 0;
        player.upkeep.redraw = 0;
        messages_init(&mut character.messages);
        seed_rng(&mut character.rng, 1239);
        let kind = match mode {
            0..=3 => PROJ_ACID,
            4..=5 => PROJ_ICE,
            _ => PROJ_LIGHT_WEAK,
        };
        let adjusted = adjust_dam(
            &mut character.data,
            chunk,
            &mut Stores,
            &mut character.rng,
            &mut character.messages,
            &mut character.events,
            &mut character.state,
            Some(player),
            kind,
            37,
            Aspect::RANDOMISE,
            3,
            mode >= 5,
        );
        let (enchantment, known_enchantment, known_cold) = {
            let (armour, known) = player.gear_object_and_known_mut(body).unwrap();
            let known = known.unwrap();
            (armour.to_a, known.to_a, known.el_info[cold].res_level)
        };
        let count = messages_num(&character.messages);
        let mut actual = format!(
            "live\t{mode}\t{adjusted}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{count}",
            character.rng.randint0(100_000),
            enchantment,
            known_enchantment,
            known_cold,
            player.obj_k.as_deref().unwrap().el_info[cold].res_level,
            player.upkeep.update,
            player.upkeep.redraw
        );
        for age in 0..count {
            write!(
                actual,
                "\t{}:{}:{}",
                message_type(&character.messages, age),
                message_count(&character.messages, age),
                message_str(&character.messages, age).to_str().unwrap()
            )
            .unwrap();
        }
        assert_eq!(rows.next(), Some(actual.as_str()));
    }
    assert_eq!(rows.next(), None);
    std::fs::remove_dir_all(user).unwrap();
}
