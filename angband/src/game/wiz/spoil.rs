#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use std::ffi::{CStr, CString};

use crate::base::bitflag::flag_has;
use crate::base::color::{attr_to_text, Colors};
use crate::base::textblock::{text_out, textblock_append, TextOut, Textblock};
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

/// Prepare a known kind with all bonuses cleared and return its cost and level.
/// Port of `src/wiz-spoil.c:kind_info:141-200` (description and display formatting are in the writer).
fn prepare_spoiler_kind(
    game_data: &crate::types::state::GameData,
    player: &crate::player::types::Player,
    rng: &mut crate::types::state::Rng,
    index: usize,
) -> (crate::obj::types::Object, (i32, i32)) {
    use crate::obj::make::object_prep;
    use crate::obj::power::object_value;
    use crate::obj::types::Object;
    use crate::types::misc::Aspect;

    let kind = &game_data.object_kinds.records[index];
    let mut item = Object::default();
    object_prep(game_data, rng, &mut item, kind, 0, Aspect::MAXIMISE);
    item.modifiers.fill(0);
    item.to_a = 0;
    item.to_h = 0;
    item.to_d = 0;
    let cost = object_value(game_data, player, &item, Some(&item), 1);
    (item, (cost, kind.level))
}

/// Create a spoiler file for items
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
    use crate::base::file::{file_close, file_open, file_putf, path_build, FileMode, FileType};
    use crate::base::form::strnfmt;
    use crate::base::util::{utf8_clipto, utf8_strlen};
    use crate::game::message::msg;
    use crate::list::kind_flags::KF_INSTA_ART;
    use crate::list::tvals::*;
    use crate::obj::desc::{object_desc, ODESC_BASE, ODESC_SPOIL};
    use crate::obj::tval::{tval_is_ammo, tval_is_armor, tval_is_melee_weapon};
    use crate::obj::types::KF_SIZE;
    use crate::obj::util::object_weight_one;

    // src/wiz-spoil.c:group_item:84-132.
    const GROUPS: &[(&CStr, &[i32])] = &[
        (c"Ammo", &[TV_SHOT, TV_ARROW, TV_BOLT]),
        (c"Bows", &[TV_BOW]),
        (c"Weapons", &[TV_SWORD, TV_POLEARM, TV_HAFTED, TV_DIGGING]),
        (
            c"Armour (Body)",
            &[TV_SOFT_ARMOR, TV_HARD_ARMOR, TV_DRAG_ARMOR],
        ),
        (
            c"Armour (Misc)",
            &[TV_CLOAK, TV_SHIELD, TV_HELM, TV_CROWN, TV_GLOVES, TV_BOOTS],
        ),
        (c"Amulets", &[TV_AMULET]),
        (c"Rings", &[TV_RING]),
        (c"Scrolls", &[TV_SCROLL]),
        (c"Potions", &[TV_POTION]),
        (c"Food", &[TV_FOOD]),
        (c"Mushrooms", &[TV_MUSHROOM]),
        (c"Rods", &[TV_ROD]),
        (c"Wands", &[TV_WAND]),
        (c"Staffs", &[TV_STAFF]),
        (c"Magic Books", &[TV_MAGIC_BOOK]),
        (c"Holy Books", &[TV_PRAYER_BOOK]),
        (c"Nature Books", &[TV_NATURE_BOOK]),
        (c"Shadow Books", &[TV_SHADOW_BOOK]),
        (c"Mystery Books", &[TV_OTHER_BOOK]),
        (c"Chests", &[TV_CHEST]),
        (c"Lights and fuel", &[TV_LIGHT, TV_FLASK]),
    ];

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
        c"Spoiler File -- Basic Items (%s)\n\n\n",
        &[Text(build_id.to_owned())],
    );
    for columns in [
        [c"Description", c"Dam/AC", c"Wgt", c"Lev", c"Cost"],
        [
            c"----------------------------------------",
            c"------",
            c"---",
            c"---",
            c"----",
        ],
    ] {
        file_putf(
            Some(&mut file),
            c"%-51s  %7s%6s%4s%9s\n",
            &columns.map(|column| Text(column.to_owned())),
        );
    }

    for &(heading, tvals) in GROUPS {
        file_putf(Some(&mut file), c"\n\n%s\n\n", &[Text(heading.to_owned())]);
        let mut kinds = Vec::new();
        let records = &game_data.object_kinds.records[..usize::from(game_data.constants.k_max)];
        for tval in tvals {
            for (index, kind) in records.iter().enumerate().skip(1) {
                if kind.tval == *tval && !flag_has(&kind.kind_flags, KF_SIZE, KF_INSTA_ART) {
                    kinds.push(index);
                }
            }
        }
        // Preparing a kind can draw curse timeouts. Repeat both preparations
        // in each comparison and keep the original bubble-sort passes.
        let comparisons = kinds.len().saturating_sub(1);
        for _ in 0..comparisons {
            for left in 0..comparisons {
                let (_, left_key) = prepare_spoiler_kind(game_data, player, rng, kinds[left]);
                let (_, right_key) = prepare_spoiler_kind(game_data, player, rng, kinds[left + 1]);
                if left_key > right_key {
                    kinds.swap(left, left + 1);
                }
            }
        }

        for index in kinds {
            let (item, (cost, level)) = prepare_spoiler_kind(game_data, player, rng, index);
            let mut description = [0; 1024];
            object_desc(
                game_data,
                game_state,
                &mut description,
                1024,
                Some(&item),
                Some(&item),
                ODESC_BASE | ODESC_SPOIL,
                None,
            );
            let width = utf8_strlen(
                CStr::from_bytes_until_nul(&description).expect("a terminated description"),
            );
            if width > 51 {
                utf8_clipto(&mut description, 51);
            }
            let description =
                CStr::from_bytes_until_nul(&description).expect("a terminated description");
            file_putf(
                Some(&mut file),
                c"  %s%*s",
                &[
                    Text(description.to_owned()),
                    Signed(51usize.saturating_sub(width) as i64),
                    Text(c"".to_owned()),
                ],
            );

            let weight = i64::from(object_weight_one(game_data, Some(&item)));
            let mut weight_text = [0; 80];
            strnfmt(
                &mut weight_text,
                80,
                Some(c"%3d.%d"),
                &[Signed(weight / 10), Signed(weight % 10)],
            );
            let mut damage_text = [0; 80];
            if tval_is_ammo(Some(&item)) || tval_is_melee_weapon(Some(&item)) {
                strnfmt(
                    &mut damage_text,
                    80,
                    Some(c"%dd%d"),
                    &[Signed(i64::from(item.dd)), Signed(i64::from(item.ds))],
                );
            } else if tval_is_armor(Some(&item)) {
                strnfmt(
                    &mut damage_text,
                    80,
                    Some(c"%d"),
                    &[Signed(i64::from(item.ac))],
                );
            }
            file_putf(
                Some(&mut file),
                c"%7s%6s%4d%9ld\n",
                &[
                    Text(
                        CStr::from_bytes_until_nul(&damage_text)
                            .expect("terminated damage")
                            .to_owned(),
                    ),
                    Text(
                        CStr::from_bytes_until_nul(&weight_text)
                            .expect("terminated weight")
                            .to_owned(),
                    ),
                    Signed(i64::from(level)),
                    Signed(i64::from(cost)),
                ],
            );
        }
    }

    let result = if file_close(file) {
        c"Successfully created a spoiler file."
    } else {
        c"Cannot close spoiler file."
    };
    msg(messages, event_bus, Some(result), &[]);
}

/// Port of `src/wiz-spoil.c:spoiler_underline:71-77`.
fn spoiler_underline(out: &mut TextOut, label: &CStr, underline: u8) {
    use crate::base::file::file_write;

    text_out(out, c"%s", &[Text(label.to_owned())]);
    text_out(out, c"\n", &[]);
    let rule = vec![underline; label.to_bytes().len()];
    file_write(out.file.as_mut(), &rule, rule.len());
    text_out(out, c"\n", &[]);
}

/// Write a catalogue of the loaded artifacts in spoiler group and index order.
/// Port of `src/wiz-spoil.c:spoil_artifact:381-484`.
pub fn spoil_artifact(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &crate::types::state::GameState,
    host: &mut dyn crate::base::file::Host,
    build_id: &CStr,
    fname: Option<&CStr>,
) {
    use crate::base::file::{file_close, file_open, file_put, path_build, FileMode, FileType};
    use crate::base::form::{format, FormatBuffer};
    use crate::base::textblock::TextOutHook;
    use crate::game::message::msg;
    use crate::list::options::OPT_BIRTH_RANDARTS;
    use crate::list::tvals::*;
    use crate::obj::desc::{object_desc, ODESC_FULL, ODESC_PREFIX, ODESC_SPOIL};
    use crate::obj::info::object_info_spoil;
    use crate::obj::make::make_fake_artifact;
    use crate::obj::pile::object_copy;
    use crate::obj::power::object_power;
    use crate::obj::types::{DetachedObject, Object, ObjectLocation};
    use crate::obj::util::object_weight_one;
    use crate::types::state::VariadicArg::Unsigned;

    // src/wiz-spoil.c:group_artifact:351-375.
    const GROUPS: &[(&CStr, &[i32])] = &[
        (c"Edged Weapons", &[TV_SWORD]),
        (c"Polearms", &[TV_POLEARM]),
        (c"Hafted Weapons", &[TV_HAFTED]),
        (c"Bows", &[TV_BOW]),
        (c"Diggers", &[TV_DIGGING]),
        (
            c"Body Armor",
            &[TV_SOFT_ARMOR, TV_HARD_ARMOR, TV_DRAG_ARMOR],
        ),
        (c"Cloaks", &[TV_CLOAK]),
        (c"Shields", &[TV_SHIELD]),
        (c"Helms/Crowns", &[TV_HELM, TV_CROWN]),
        (c"Gloves", &[TV_GLOVES]),
        (c"Boots", &[TV_BOOTS]),
        (c"Light Sources", &[TV_LIGHT]),
        (c"Amulets", &[TV_AMULET]),
        (c"Rings", &[TV_RING]),
    ];

    let mut filename = [0; 1024];
    path_build(host, &mut filename, 1024, Some(&paths.user), fname);
    let path = CStr::from_bytes_until_nul(&filename).expect("a terminated spoiler path");
    let Some(file) = file_open(host, path, FileMode::Write, FileType::Text) else {
        msg(
            messages,
            event_bus,
            Some(c"Cannot create spoiler file."),
            &[],
        );
        return;
    };
    let mut out = TextOut {
        hook: Some(TextOutHook::ToFile),
        wrap: 75,
        file: Some(file),
        ..TextOut::default()
    };
    let mut buffer = FormatBuffer::default();
    let header = format(
        &mut buffer,
        Some(c"Artifact Spoilers for %s"),
        &[Text(build_id.to_owned())],
    );
    spoiler_underline(&mut out, header, b'=');
    text_out(
        &mut out,
        c"\n Randart seed is %lu\n",
        &[Unsigned(u64::from(game_state.seed_randart))],
    );

    let artifact_count = usize::from(game_data.constants.a_max);
    for (name, types) in GROUPS {
        file_put(out.file.as_mut(), c"\n\n");
        spoiler_underline(&mut out, name, b'=');
        file_put(out.file.as_mut(), c"\n");

        for &tval in *types {
            for index in 1..artifact_count {
                let artifact = &game_data.artifacts.records[index];
                if artifact.tval != tval {
                    continue;
                }
                let mut real = Object::default();
                if !make_fake_artifact(game_data, rng, messages, event_bus, &mut real, artifact) {
                    continue;
                }
                let mut known = Object::default();
                object_copy(&mut known, &real);

                let mut title = [0; 80];
                object_desc(
                    game_data,
                    game_state,
                    &mut title,
                    80,
                    Some(&real),
                    Some(&known),
                    ODESC_PREFIX | ODESC_FULL | ODESC_SPOIL,
                    None,
                );
                let title =
                    CStr::from_bytes_until_nul(&title).expect("a terminated artifact title");
                spoiler_underline(&mut out, title, b'-');

                let mut pair = Some(DetachedObject {
                    real,
                    known: Some(known),
                });
                // C hides the artifact text on its temporary record while retaining the kind.
                let text = game_data.artifacts.records[index].text.take();
                object_info_spoil(
                    game_data,
                    game_state,
                    player,
                    rng,
                    out.file.as_mut().expect("an open spoiler file"),
                    ObjectLocation::Detached(&mut pair),
                    80,
                );
                game_data.artifacts.records[index].text = text;

                let real = &pair.as_ref().expect("the described artifact").real;
                let artifact = &game_data.artifacts.records[index];
                let weight = object_weight_one(game_data, Some(real));
                let power = object_power(game_data, player, real, false, None);
                text_out(
                    &mut out,
                    c"\nMin Level %u, Max Level %u, Generation chance %u, Power %ld, %d.%d lbs\n",
                    &[
                        Unsigned(u64::from(artifact.alloc_min as u32)),
                        Unsigned(u64::from(artifact.alloc_max as u32)),
                        Unsigned(u64::from(artifact.alloc_prob as u32)),
                        Signed(i64::from(power)),
                        Signed(i64::from(weight / 10)),
                        Signed(i64::from(weight % 10)),
                    ],
                );
                if player.opts.opt[OPT_BIRTH_RANDARTS as usize] {
                    text_out(
                        &mut out,
                        c"%s.\n",
                        &[Text(
                            artifact.text.as_deref().unwrap_or_default().to_owned(),
                        )],
                    );
                }
                file_put(out.file.as_mut(), c"\n\n");
            }
        }
    }

    let result = if file_close(out.file.take().expect("an open spoiler file")) {
        c"Successfully created a spoiler file."
    } else {
        c"Cannot close spoiler file."
    };
    msg(messages, event_bus, Some(result), &[]);
}
