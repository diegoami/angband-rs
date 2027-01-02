use std::ffi::{CStr, CString};
use std::fmt::Write;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use angband::base::bitflag::{flag_off, flag_on};
use angband::base::quark::{quark_add, quark_str};
use angband::base::rand::rand_state_init;
use angband::base::util::Log;
use angband::cave::cave_new;
use angband::cave::square::square_set_obj;
use angband::game::message::{
    message_count, message_str, message_type, messages_init, messages_num,
};
use angband::game::paths::Paths;
use angband::game::score::{highscore_read, ScoreDate};
use angband::list::history_types::HIST_ARTIFACT_UNKNOWN;
use angband::list::object_flags::OF_AGGRAVATE;
use angband::list::options::OPT_SCORE_HEAR;
use angband::list::terrain::FEAT_HOME;
use angband::obj::gear::equipped_item_by_slot_name;
use angband::obj::ignore::rune_autoinscribe;
use angband::obj::knowledge::{object_set_base_known, rune_name, rune_set_note};
use angband::obj::pile::object_copy;
use angband::obj::types::{Object, OF_SIZE};
use angband::player::calcs::PlayerDisplay;
use angband::player::history::{history_add, history_entries};
use angband::player::util::death_knowledge;
use angband::types::misc::{Loc, ObjectId};
use angband::types::score::{HighScore, MAX_HISCORES};
use angband_headless::stock_birth::{create_stock_character, StockBirth, StockCharacter};

// `src/player.h:95`.
const NOSCORE_WIZARD: u16 = 0x0002;

struct TestLog;
impl Log for TestLog {}

fn text(bytes: &[u8]) -> &str {
    CStr::from_bytes_until_nul(bytes).unwrap().to_str().unwrap()
}

/// The fields every row ends with.
fn tail(row: &mut String, character: &mut StockCharacter) {
    let count = messages_num(&character.messages);
    write!(
        row,
        "\t{}\t{}\t{count}",
        character.player.upkeep.update,
        character.rng.randint0(100_000)
    )
    .unwrap();
    for age in 0..count {
        write!(
            row,
            "\t{}:{}:{}",
            message_type(&character.messages, age),
            message_count(&character.messages, age),
            message_str(&character.messages, age).to_str().unwrap()
        )
        .unwrap();
    }
}

fn autoinscribe(mode: i32, character: &mut StockCharacter) -> String {
    let data = &mut character.data;
    let state = &mut character.state;
    let player = &mut character.player;
    let weapon = equipped_item_by_slot_name(&data.bodies.slots, player, c"weapon").unwrap();
    let rune = (0..state.runes.len())
        .find(|&i| rune_name(state, i).as_deref() == Some(c"aggravation"))
        .unwrap();
    let (item, _) = player.gear_object_and_known_mut(weapon).unwrap();
    flag_on(&mut item.flags, OF_SIZE, OF_AGGRAVATE);
    let learned = player.obj_k.as_mut().unwrap();
    if mode != 0 {
        flag_on(&mut learned.flags, OF_SIZE, OF_AGGRAVATE);
    } else {
        flag_off(&mut learned.flags, OF_SIZE, OF_AGGRAVATE);
    }
    rune_set_note(state, rune, (mode != 4).then_some(c"@A"));
    let existing = match mode {
        2 => Some(c"keep"),
        3 => Some(c"x@Ay"),
        6 => {
            Some(c"012345678901234567890123456789012345678901234567890123456789012345678901234567")
        }
        _ => None,
    };
    if let Some(existing) = existing {
        let note = quark_add(&mut state.quarks, existing);
        player.gear_object_and_known_mut(weapon).unwrap().0.note = note;
    }
    let floor = (mode == 5).then(|| {
        let cave = cave_new(data, state, 5, 5).unwrap();
        state.cave = Some(cave);
        player.grid = Loc { x: 2, y: 2 };
        let mut floor = Object::default();
        object_copy(&mut floor, player.gear_object(weapon).unwrap());
        (floor.prev, floor.next, floor.known) = (None, None, None);
        let chunk = state.chunk_mut(cave).unwrap();
        chunk.objects = vec![None, Some(floor)];
        square_set_obj(chunk, player.grid, Some(ObjectId(1)));
        cave
    });

    rune_autoinscribe(data, state, player, if mode == 7 { 0 } else { rune as i32 });

    let note_of = |object: &Object| {
        quark_str(&state.quarks, object.note)
            .map_or("-", |note| note.to_str().unwrap())
            .to_owned()
    };
    let floor_note = floor.map_or("-".to_owned(), |cave| {
        note_of(state.chunk(cave).unwrap().object(ObjectId(1)).unwrap())
    });
    let mut row = format!("{mode}\t{floor_note}");
    let mut next = player.gear;
    while let Some(id) = next {
        let object = player.gear_object(id).unwrap();
        next = object.next;
        write!(row, "\t{}", note_of(object)).unwrap();
    }
    tail(&mut row, character);
    row
}

fn die(mode: i32, paths: &Paths, character: &mut StockCharacter) -> String {
    let data = &mut character.data;
    let state = &mut character.state;
    let player = &mut character.player;
    let home = usize::from(data.features[FEAT_HOME as usize].shopnum - 1);

    let mut source = None;
    let mut gear = Vec::new();
    let mut next = player.gear;
    while let Some(id) = next {
        let (object, known) = player.gear_object_and_known_mut(id).unwrap();
        next = object.next;
        let known = known.unwrap();
        known.effect = None;
        known.activation = None;
        data.object_kinds.records[object.kind.unwrap().0 as usize].aware = false;
        if source.is_none() && object.effect.is_some() {
            let mut copy = Object::default();
            object_copy(&mut copy, object);
            source = Some(copy);
        }
        gear.push(id);
    }
    let mut stored = source.unwrap();
    (stored.prev, stored.next) = (None, None);
    stored.known = Some(ObjectId(0));
    let mut stored_known = Object::default();
    object_set_base_known(
        data,
        player.obj_k.as_ref().unwrap(),
        &stored,
        &mut stored_known,
    );
    state.stores[home].stock = Some(ObjectId(0));
    state.stores[home].stock_num = 1;
    state.stores[home].stock_slots = vec![Some(stored)];
    state.stores[home].known_stock_slots = vec![Some(stored_known)];
    history_add(Some(player), Some(c"Missed a thing"), HIST_ARTIFACT_UNKNOWN);

    player.is_dead = true;
    player.depth = 30;
    player.exp = 120;
    player.max_exp = 500;
    player.au = 77;
    player.total_winner = u16::from(mode == 11);
    let how: &[u8] = if mode == 13 {
        b"Retiring\0"
    } else {
        b"a cruel test\0"
    };
    player.died_from.0[..how.len()].copy_from_slice(how);
    if mode == 12 {
        player.noscore |= NOSCORE_WIZARD;
    }
    if mode == 14 {
        player.opts.opt[OPT_SCORE_HEAR as usize] = true;
    }

    let _ = std::fs::remove_file(Path::new(paths.scores.to_str().unwrap()).join("scores.raw"));
    let map_is_visible = || true;
    death_knowledge(
        paths,
        data,
        state,
        &mut character.rng,
        &mut character.messages,
        &mut character.commands,
        &mut character.events,
        &PlayerDisplay {
            character_generated: false,
            map_is_visible: &map_is_visible,
        },
        player,
        c"4.2.6",
        1000,
        Some(ScoreDate {
            year: 2000,
            month: 1,
            day: 2,
        }),
    );

    let learned = player.obj_k.as_ref().unwrap();
    let flags: String = learned
        .flags
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let mut row = format!(
        "{mode}\t{}\t{}\t{}\t{flags}",
        learned.to_a, learned.to_h, learned.to_d
    );
    let item = |row: &mut String, object: &Object, known: &Object| {
        write!(
            row,
            "\t{}:{}:{}",
            u8::from(data.object_kinds.records[object.kind.unwrap().0 as usize].aware),
            u8::from(known.effect.is_some()),
            u8::from(known.activation.is_some())
        )
        .unwrap();
    };
    for id in gear {
        let object = player.gear_object(id).unwrap();
        let known = &player.known_gear_slots[usize::from(object.known.unwrap().0)];
        item(&mut row, object, known.as_ref().unwrap());
    }
    let store = &state.stores[home];
    item(
        &mut row,
        store.stock_slots[0].as_ref().unwrap(),
        store.known_stock_slots[0].as_ref().unwrap(),
    );
    let entries = history_entries(player);
    write!(row, "\t{}", entries.len()).unwrap();
    for entry in entries {
        row.push(':');
        for byte in entry.r#type {
            write!(row, "{byte:02x}").unwrap();
        }
    }
    write!(
        row,
        "\t{}\t{}\t{}\t{}\t{}",
        player.depth,
        player.exp,
        player.lev,
        player.au,
        text(&player.died_from.0)
    )
    .unwrap();
    let mut scores = [HighScore::default(); MAX_HISCORES];
    let count = highscore_read(paths, &mut scores, MAX_HISCORES);
    write!(row, "\t{count}").unwrap();
    for score in &scores[..count] {
        for field in [
            &score.pts.0[..],
            &score.gold.0,
            &score.cur_lev.0,
            &score.cur_dun.0,
            &score.max_lev.0,
            &score.who.0,
            &score.how.0,
        ] {
            write!(row, "|{}", text(field)).unwrap();
        }
    }
    tail(&mut row, character);
    row
}

#[test]
fn rune_and_death_knowledge_match_the_pinned_c() {
    let user = std::env::temp_dir().join(format!(
        "angband-rune-death-knowledge-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&user).unwrap();
    let paths = Paths {
        scores: CString::new(user.as_os_str().as_encoded_bytes()).unwrap(),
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
    let mut rows = include_str!("../../../parity/tests/fixtures/rune-death-knowledge.tsv").lines();
    for mode in (0..8).chain(10..15) {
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
        character.player.upkeep.update = 0;
        messages_init(&mut character.messages);
        character.rng.state_i = 0;
        rand_state_init(&mut character.rng, 0x6712);
        character.rng.rand_quick = false;
        let row = if mode < 10 {
            autoinscribe(mode, &mut character)
        } else {
            die(mode, &paths, &mut character)
        };
        assert_eq!(Some(row.as_str()), rows.next(), "mode {mode}");
    }
    assert_eq!(rows.next(), None);
    std::fs::remove_dir_all(user).unwrap();
}
