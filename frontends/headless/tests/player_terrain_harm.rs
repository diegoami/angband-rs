use std::ffi::{CStr, CString};
use std::fmt::Write as _;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use angband::base::bitflag::flag_on;
use angband::base::util::{my_strcpy, Log};
use angband::cave::{cave_new, square::square_set_mon};
use angband::game::message::{message_str, message_type, messages_init, messages_num};
use angband::game::paths::Paths;
use angband::list::elements::ELEM_FIRE;
use angband::list::object_flags::OF_FEATHER;
use angband::list::options::OPT_SHOW_DAMAGE;
use angband::list::player_timed::TMD_INVULN;
use angband::list::terrain::{FEAT_FLOOR, FEAT_LAVA};
use angband::list::tvals::TV_WAND;
use angband::obj::gear::inven_carry;
use angband::obj::knowledge::object_set_base_known;
use angband::obj::make::object_prep;
use angband::obj::types::{DetachedObject, Object, EL_INFO_HATES};
use angband::player::timed::PlayerTimedContext;
use angband::player::util::player_take_terrain_damage;
use angband::types::misc::{Aspect, Loc, ObjectId, OF_SIZE};
use angband::types::state::Ui;
use angband_headless::stock_birth::{create_stock_character, StockBirth, StockCharacter};

struct ProbeFrontend;
impl Log for ProbeFrontend {}
impl Ui for ProbeFrontend {}

fn add_wands(character: &mut StockCharacter) -> ObjectId {
    let kind = character
        .data
        .object_kinds
        .records
        .iter()
        .skip(1)
        .find(|kind| kind.tval == TV_WAND && kind.name.is_some())
        .unwrap();
    let mut real = Object::default();
    object_prep(
        &character.data,
        &mut character.rng,
        &mut real,
        kind,
        0,
        Aspect::MINIMISE,
    );
    real.number = 20;
    real.pval = 20;
    let mut known = Object::default();
    object_set_base_known(
        &character.data,
        character.player.obj_k.as_deref().unwrap(),
        &real,
        &mut known,
    );
    let id = inven_carry(
        &mut character.data,
        &mut character.state,
        &mut character.messages,
        &mut character.events,
        &mut character.player,
        &mut Some(DetachedObject {
            real,
            known: Some(known),
        }),
        false,
        false,
    )
    .unwrap();
    let (obj, _) = character.player.gear_object_and_known_mut(id).unwrap();
    obj.el_info[ELEM_FIRE as usize].flags = EL_INFO_HATES as u8;
    id
}

fn terrain_harm(paths: &Paths, mode: usize, seed: u32) -> String {
    let mut character = create_stock_character(
        paths,
        StockBirth {
            seed: 17,
            race: 0,
            class: 0,
            name: Some(c"M6Fixture"),
        },
        &mut ProbeFrontend,
    )
    .unwrap();
    let cave = cave_new(&character.data, &mut character.state, 3, 3).unwrap();
    character.state.cave = Some(cave);
    character.player.cave = cave_new(&character.data, &mut character.state, 3, 3);
    let grid = Loc { x: 1, y: 1 };
    character.player.grid = grid;
    let chunk = character.state.chunk_mut(cave).unwrap();
    chunk.squares[1][1].feat = if mode == 0 { FEAT_FLOOR } else { FEAT_LAVA } as u8;
    square_set_mon(chunk, grid, -1);
    let fire = ELEM_FIRE as usize;
    for obj in character.player.gear_slots.iter_mut().flatten() {
        obj.el_info[fire].flags = 0;
    }
    let target = matches!(mode, 4 | 8).then(|| add_wands(&mut character));
    let player = &mut character.player;
    player.mhp = 500;
    player.chp = match mode {
        6 => 20,
        7 => 265,
        _ => 500,
    };
    player.opts.hitpoint_warn = 5;
    player.opts.opt[OPT_SHOW_DAMAGE as usize] = mode != 1;
    player.state.el_info[fire].res_level = match mode {
        3 => 3,
        5 => 1,
        9 => -1,
        _ => 0,
    };
    player.state.dam_red = if mode == 2 { 10 } else { 0 };
    player.state.perc_dam_red = match mode {
        2 => 30,
        4 => 100,
        _ => 0,
    };
    if mode == 5 {
        flag_on(&mut player.state.flags, OF_SIZE, OF_FEATHER);
    }
    if mode == 8 {
        player.timed[TMD_INVULN as usize] = 3;
    }
    let capacity = player.died_from.0.len();
    my_strcpy(&mut player.died_from.0, c"old cause", capacity);
    messages_init(&mut character.messages);
    player.upkeep.update = 0;
    player.upkeep.redraw = 0;
    player.upkeep.notice = 0;
    character.rng.rand_quick = true;
    character.rng.rand_value = seed;

    player_take_terrain_damage(
        paths,
        &mut PlayerTimedContext {
            data: &mut character.data,
            state: &mut character.state,
            player,
            rng: &mut character.rng,
            commands: &mut character.commands,
            events: &mut character.events,
        },
        &mut character.messages,
        &mut ProbeFrontend,
        &mut ProbeFrontend,
        grid,
    );

    let cause = CStr::from_bytes_until_nul(&player.died_from.0)
        .unwrap()
        .to_str()
        .unwrap();
    let remaining = target.map_or(-1, |id| {
        player
            .gear_object(id)
            .map_or(0, |item| i32::from(item.number))
    });
    let count = messages_num(&character.messages);
    let mut row = format!(
        "{mode}\t{seed}\t{}\t{}\t{cause}\t{remaining}\t{},{},{}\t{}\t{count}",
        player.chp,
        u8::from(player.is_dead),
        player.upkeep.update,
        player.upkeep.redraw,
        player.upkeep.notice,
        character.rng.randint0(100_000),
    );
    for age in (0..count).rev() {
        write!(
            row,
            "\t{}:{}",
            message_type(&character.messages, age),
            message_str(&character.messages, age).to_str().unwrap()
        )
        .unwrap();
    }
    row
}

#[test]
fn terrain_damage_matches_pinned_c_hp_gear_messages_and_rng() {
    let user = std::env::temp_dir().join(format!(
        "angband-terrain-harm-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos(),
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
    let fixture = include_str!("../../../parity/tests/fixtures/player-terrain-harm.tsv");
    let mut rows = fixture.lines();
    assert_eq!(
        rows.next(),
        Some("mode\tseed\thp\tdead\tcause\twands\tupdate,redraw,notice\tnext_rng\tmessages")
    );
    for mode in 0..10 {
        let seeds: &[u32] = if matches!(mode, 4 | 8) {
            &[1, 17, 47, 123, 837, 12345]
        } else {
            &[17]
        };
        for &seed in seeds {
            assert_eq!(Some(terrain_harm(&paths, mode, seed).as_str()), rows.next());
        }
    }
    assert_eq!(rows.next(), None);
    std::fs::remove_dir_all(user).unwrap();
}
