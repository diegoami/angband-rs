#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use std::ffi::{CStr, CString};

use crate::base::bitflag::flag_has;
use crate::base::color::{attr_to_text, Colors};
use crate::base::textblock::{textblock_append, Textblock};
use crate::base::util::{text_wcsz, text_wctomb, TextHooks};
use crate::list::mon_race_flags::{RF_QUESTOR, RF_UNIQUE};
use crate::mon::types::MonsterRace;
use crate::types::misc::RF_SIZE;
use crate::types::state::VariadicArg::{Signed, Text};

fn monster_spoiler_prefix(race: &MonsterRace) -> &'static CStr {
    if flag_has(&race.flags, RF_SIZE, RF_QUESTOR) {
        c"[Q] "
    } else if flag_has(&race.flags, RF_SIZE, RF_UNIQUE) {
        c"[U] "
    } else {
        c"The "
    }
}

/// Append the name and statistics lines for a named monster in an extended spoiler.
/// Port of the record header in `src/wiz-spoil.c:spoil_mon_info:685-726`.
pub fn append_monster_spoiler_header(
    block: &mut Textblock,
    hooks: &TextHooks,
    colors: &Colors,
    race: &MonsterRace,
    index: i32,
) {
    let Some(name) = race.name.as_ref() else {
        return;
    };
    textblock_append(block, hooks, monster_spoiler_prefix(race), &[]);
    textblock_append(
        block,
        hooks,
        c"%s  (%s",
        &[
            Text(name.clone()),
            Text(CString::new(attr_to_text(colors, race.d_attr)).expect("a colour name")),
        ],
    );
    let mut symbol = vec![0; text_wcsz(hooks) as usize];
    let len = text_wctomb(hooks, &mut symbol, race.d_char);
    if len > 0 {
        symbol.truncate(len as usize);
        // A converted NUL is the empty symbol when formatted as a C string.
        if symbol == [0] {
            symbol.clear();
        }
        let symbol = CString::new(symbol).expect("a converted symbol");
        textblock_append(block, hooks, c" '%s')\n", &[Text(symbol)]);
    } else {
        textblock_append(block, hooks, c" (invalid character))\n", &[]);
    }
    textblock_append(
        block,
        hooks,
        c"=== Num:%d  Lev:%d  Rar:%d  Spd:%+d  Hp:%d  Ac:%d  Exp:%ld\n",
        &[
            Signed(i64::from(index)),
            Signed(i64::from(race.level)),
            Signed(i64::from(race.rarity)),
            Signed(i64::from(race.speed) - 110),
            Signed(i64::from(race.avg_hp)),
            Signed(i64::from(race.ac)),
            Signed(i64::from(race.mexp)),
        ],
    );
}

/// Create a spoiler file for monsters (-SHAWN-)
/// Port of `src/wiz-spoil.c:spoil_mon_info:642-749`.
pub fn spoil_mon_info(
    paths: &crate::types::state::Paths,
    game_data: &crate::types::state::GameData,
    game_state: &mut crate::types::state::GameState,
    player: &crate::player::types::Player,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    host: &mut dyn crate::base::file::Host,
    hooks: &TextHooks,
    colors: &Colors,
    build_id: &std::ffi::CStr,
    fname: Option<&std::ffi::CStr>,
) {
    use crate::base::file::{file_close, file_open, path_build, FileMode, FileType};
    use crate::base::textblock::{textblock_new, textblock_to_file};
    use crate::game::message::msg;
    use crate::ui::knowledge::monster_spoiler_order;
    use crate::ui::mon_lore::{lore_description, LoreVisuals};
    use std::ffi::CStr;

    let mut filename = [0; 1024];
    let capacity = filename.len();
    path_build(host, &mut filename, capacity, Some(&paths.user), fname);
    let path = CStr::from_bytes_until_nul(&filename).expect("a terminated spoiler path");
    let Some(mut file) = file_open(host, path, FileMode::Write, FileType::Text) else {
        msg(
            messages,
            event_bus,
            Some(c"Cannot create spoiler file."),
            &[],
        );
        return;
    };

    let mut preamble = textblock_new();
    textblock_append(
        &mut preamble,
        hooks,
        c"Monster Spoilers for %s\n",
        &[Text(build_id.into())],
    );
    textblock_append(
        &mut preamble,
        hooks,
        c"------------------------------------------\n\n",
        &[],
    );
    textblock_to_file(&preamble, hooks, Some(&mut file), 0, 75);

    for index in monster_spoiler_order(game_data) {
        let race = &game_data.monsters.records[index];
        let lore = game_state.lore.records[index].clone();
        let mut block = textblock_new();
        append_monster_spoiler_header(&mut block, hooks, colors, race, index as i32);
        lore_description(
            game_data,
            game_state,
            player,
            rng,
            LoreVisuals::default(),
            Some(&mut block),
            Some(race),
            Some(&lore),
            true,
        );
        textblock_append(&mut block, hooks, c"\n", &[]);
        textblock_to_file(&block, hooks, Some(&mut file), 0, 75);
    }

    if file_close(file) {
        msg(
            messages,
            event_bus,
            Some(c"Successfully created a spoiler file."),
            &[],
        );
    } else {
        msg(
            messages,
            event_bus,
            Some(c"Cannot close spoiler file."),
            &[],
        );
    }
}

/// Write a brief table of monsters from the loaded catalogue.
/// Port of `src/wiz-spoil.c:spoil_mon_desc:494-628`.
pub fn spoil_mon_desc(
    paths: &crate::types::state::Paths,
    game_data: &crate::types::state::GameData,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    host: &mut dyn crate::base::file::Host,
    hooks: &TextHooks,
    colors: &Colors,
    build_id: &CStr,
    fname: Option<&CStr>,
) {
    use crate::base::file::{
        file_close, file_open, file_put, file_putf, path_build, FileMode, FileType,
    };
    use crate::base::form::strnfmt;
    use crate::base::util::{utf8_clipto, utf8_strlen};
    use crate::game::message::msg;
    use crate::ui::knowledge::monster_spoiler_order;

    let mut filename = [0; 1024];
    path_build(host, &mut filename, 1024, Some(&paths.user), fname);
    let path = CStr::from_bytes_until_nul(&filename).expect("a terminated spoiler path");
    let Some(mut file) = file_open(host, path, FileMode::Write, FileType::Text) else {
        msg(
            messages,
            event_bus,
            Some(c"Cannot create spoiler file."),
            &[],
        );
        return;
    };

    file_putf(
        Some(&mut file),
        c"Monster Spoilers for %s\n",
        &[Text(build_id.to_owned())],
    );
    file_put(
        Some(&mut file),
        c"------------------------------------------\n\n",
    );
    for columns in [
        [
            c"Name",
            c"Lev",
            c"Rar",
            c"Spd",
            c"Hp",
            c"Ac",
            c"Visual Info",
        ],
        [
            c"----",
            c"---",
            c"---",
            c"---",
            c"--",
            c"--",
            c"-----------",
        ],
    ] {
        file_putf(
            Some(&mut file),
            c"%-40.40s%4s%4s%6s%8s%4s  %11.11s\n",
            &columns.map(|label| Text(label.to_owned())),
        );
    }

    let mut symbol = vec![0; text_wcsz(hooks).max(0) as usize + 1];
    let last = usize::from(game_data.constants.r_max).saturating_sub(1);
    for index in monster_spoiler_order(game_data)
        .into_iter()
        .filter(|&index| index < last)
    {
        let race = &game_data.monsters.records[index];
        let name = race.name.as_deref().expect("a named spoiler record");
        let mut label = [0; 80];
        strnfmt(
            &mut label,
            80,
            Some(c"%s%s"),
            &[
                Text(monster_spoiler_prefix(race).to_owned()),
                Text(name.to_owned()),
            ],
        );
        let width = utf8_strlen(CStr::from_bytes_until_nul(&label).expect("a terminated label"));
        if width > 40 {
            utf8_clipto(&mut label, 40);
        }
        let label = CStr::from_bytes_until_nul(&label).expect("a terminated label");
        file_put(Some(&mut file), label);
        if width < 40 {
            file_putf(
                Some(&mut file),
                c"%*s",
                &[Signed((40 - width) as i64), Text(c" ".to_owned())],
            );
        }

        let color = CString::new(attr_to_text(colors, race.d_attr)).expect("a colour name");
        let mut visual = [0; 80];
        let len = text_wctomb(hooks, &mut symbol, race.d_char);
        if len > 0 && (len as usize) < symbol.len() {
            symbol[len as usize] = 0;
            let glyph = CStr::from_bytes_until_nul(&symbol).expect("a terminated symbol");
            strnfmt(
                &mut visual,
                80,
                Some(c"%s '%s'"),
                &[Text(color), Text(glyph.to_owned())],
            );
        } else {
            strnfmt(
                &mut visual,
                80,
                Some(c"%s (invalid character)"),
                &[Text(color)],
            );
        }
        let visual = CStr::from_bytes_until_nul(&visual).expect("a terminated visual");
        file_putf(
            Some(&mut file),
            c"%4d%4d%+6d%8d%4d  %11.11s\n",
            &[
                Signed(i64::from(race.level)),
                Signed(i64::from(race.rarity)),
                Signed(i64::from(race.speed) - 110),
                Signed(i64::from(race.avg_hp)),
                Signed(i64::from(race.ac)),
                Text(visual.to_owned()),
            ],
        );
    }
    file_put(Some(&mut file), c"\n");
    let result = if file_close(file) {
        c"Successfully created a spoiler file."
    } else {
        c"Cannot close spoiler file."
    };
    msg(messages, event_bus, Some(result), &[]);
}

#[cfg(test)]
#[test]
fn brief_monster_spoiler_matches_c() {
    use crate::base::bitflag::flag_on;
    use crate::base::color::{COLOUR_BLUE, COLOUR_GREEN, COLOUR_L_RED, COLOUR_RED, COLOUR_SLATE};
    use crate::base::file::StdHost;
    use crate::game::message::{message_str, messages_init};
    use crate::types::state::{EventBus, GameData, Messages, Paths};
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    let mut data = GameData::default();
    data.constants.r_max = 8;
    data.monsters.records = vec![
        MonsterRace {
            name: Some(c"Excluded first record".to_owned()),
            ..MonsterRace::default()
        },
        MonsterRace {
            name: Some(c"Prism".to_owned()),
            level: 12,
            rarity: 6,
            speed: 108,
            avg_hp: 25,
            ac: 18,
            mexp: 600,
            d_attr: COLOUR_BLUE,
            d_char: i32::from(b'P'),
            ..MonsterRace::default()
        },
        MonsterRace {
            name: Some(c"Mélange".to_owned()),
            level: 1,
            rarity: 2,
            speed: 110,
            avg_hp: 7,
            ac: 5,
            mexp: 4,
            d_attr: COLOUR_RED,
            ..MonsterRace::default()
        },
        MonsterRace::default(),
        MonsterRace {
            name: Some(c"Trellis".to_owned()),
            level: 12,
            rarity: 4,
            speed: 123,
            avg_hp: 140,
            ac: 55,
            mexp: 400,
            d_attr: COLOUR_L_RED,
            d_char: i32::from(b'T'),
            ..MonsterRace::default()
        },
        MonsterRace {
            name: Some(c"Écho d'une clairière aux mille lumières hautes".to_owned()),
            level: 2,
            rarity: 3,
            speed: 110,
            avg_hp: 11,
            ac: 9,
            mexp: 30,
            d_attr: COLOUR_GREEN,
            d_char: 'Ω' as i32,
            ..MonsterRace::default()
        },
        MonsterRace {
            name: Some(c"Pebble".to_owned()),
            level: 4,
            rarity: 1,
            speed: 105,
            avg_hp: 80,
            ac: 34,
            mexp: 9,
            d_attr: COLOUR_SLATE,
            d_char: 0xd800,
            ..MonsterRace::default()
        },
        MonsterRace {
            name: Some(c"Excluded final record".to_owned()),
            ..MonsterRace::default()
        },
    ];
    for (index, race) in data.monsters.records.iter_mut().enumerate() {
        race.ridx = index as u32;
    }
    flag_on(&mut data.monsters.records[1].flags, RF_SIZE, RF_UNIQUE);
    flag_on(&mut data.monsters.records[5].flags, RF_SIZE, RF_QUESTOR);
    flag_on(&mut data.monsters.records[5].flags, RF_SIZE, RF_UNIQUE);
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "angband-brief-spoiler-{}-{nonce}",
        std::process::id()
    ));
    fs::create_dir(&dir).unwrap();
    let paths = Paths {
        user: CString::new(dir.as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let mut messages = Messages::default();
    messages_init(&mut messages);
    let mut events = EventBus::default();
    let hooks = TextHooks::default();
    let colors = Colors::default();
    spoil_mon_desc(
        &paths,
        &data,
        &mut messages,
        &mut events,
        &mut StdHost,
        &hooks,
        &colors,
        c"Angband 4.2.6",
        Some(c"synthetic-monsters.txt"),
    );
    let actual = fs::read(dir.join("synthetic-monsters.txt")).unwrap();
    fs::remove_dir_all(&dir).unwrap();
    assert_eq!(
        std::str::from_utf8(&actual).unwrap(),
        include_str!("../../../../parity/tests/fixtures/brief-monster-spoiler.txt"),
    );
    assert_eq!(
        message_str(&messages, 0),
        c"Successfully created a spoiler file."
    );
}

// BEGIN GENERATED SIGNATURE STUBS

/// Create a spoiler file for items
/// Rust ownership signature.
/// Port of `src/wiz-spoil.c:spoil_obj_desc:205-336`.
pub fn spoil_obj_desc(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &crate::player::types::Player,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &crate::types::state::GameState,
    host: &mut dyn crate::base::file::Host,
    build_id: &CStr,
    fname: Option<&CStr>,
) {
    todo!()
}
/// Create a spoiler file for artifacts
/// Port of `src/wiz-spoil.c:spoil_artifact:381-484`.
pub fn spoil_artifact(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    fname: Option<&std::ffi::CStr>,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
