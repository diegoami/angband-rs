#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use std::ffi::CString;

use crate::base::bitflag::flag_has;
use crate::base::color::{attr_to_text, Colors};
use crate::base::textblock::{textblock_append, Textblock};
use crate::base::util::{text_wcsz, text_wctomb, TextHooks};
use crate::list::mon_race_flags::{RF_QUESTOR, RF_UNIQUE};
use crate::mon::types::MonsterRace;
use crate::types::misc::RF_SIZE;
use crate::types::state::VariadicArg::{Signed, Text};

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
    let prefix = if flag_has(&race.flags, RF_SIZE, RF_QUESTOR) {
        c"[Q] "
    } else if flag_has(&race.flags, RF_SIZE, RF_UNIQUE) {
        c"[U] "
    } else {
        c"The "
    };
    textblock_append(block, hooks, prefix, &[]);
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

// BEGIN GENERATED SIGNATURE STUBS

/// Create a spoiler file for items
/// Port of `src/wiz-spoil.c:spoil_obj_desc:205-336`.
pub fn spoil_obj_desc(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    fname: Option<&std::ffi::CStr>,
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
/// Create a brief spoiler file for monsters
/// Rust ownership signature.
/// Port of `src/wiz-spoil.c:spoil_mon_desc:494-628`.
pub fn spoil_mon_desc(
    paths: &crate::types::state::Paths,
    game_data: &crate::types::state::GameData,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    host: &mut dyn crate::base::file::Host,
    hooks: &TextHooks,
    colors: &Colors,
    build_id: &std::ffi::CStr,
    fname: Option<&std::ffi::CStr>,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
