#![allow(clippy::ptr_arg)]
#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::obj::types::Object;
use crate::player::types::{ClassBook, ClassSpell, MagicRealmId, Player, PlayerClass};
use crate::types::state::GameData;

// A learned spell is recorded in the player's spell flags (`src/player.h:86`).
const PY_SPELL_LEARNED: u8 = 0x01;

/// Get the spellbook structure from any object which is a book
/// Port of `src/player-spell.c:object_kind_to_book:216-231`.
pub fn object_kind_to_book<'a>(
    classes: &'a [crate::player::types::PlayerClass],
    kind: Option<&crate::obj::types::ObjectKind>,
) -> Option<&'a crate::player::types::ClassBook> {
    let kind = kind?;
    classes.iter().find_map(|class| {
        class
            .magic
            .books
            .iter()
            .take(class.magic.num_books.max(0) as usize)
            .find(|book| kind.tval == book.tval && kind.sval == book.sval)
    })
}

/// Return the unique realms of the class's spellbooks in list order.
/// Port of `src/player-spell.c:class_magic_realms:167-210`.
pub fn class_magic_realms(
    game_data: &GameData,
    c: &PlayerClass,
    count: Option<&mut i32>,
) -> Vec<MagicRealmId> {
    let mut realms: Vec<MagicRealmId> = Vec::new();
    if c.magic.total_spells != 0 {
        for id in c
            .magic
            .books
            .iter()
            .take(c.magic.num_books.max(0) as usize)
            .filter_map(|book| book.realm)
        {
            let name = &game_data.realms[id.0].name;
            if !realms
                .iter()
                .any(|known| game_data.realms[known.0].name == *name)
            {
                realms.push(id);
            }
        }
        // The C list prepends each first occurrence.
        realms.reverse();
    }
    if let Some(count) = count {
        *count = realms.len() as i32;
    }
    realms
}

/// Get the spellbook structure from an object which is a book the player can
/// cast from
/// Rust ownership signature.
/// Port of `src/player-spell.c:player_object_to_book:237-248`.
pub fn player_object_to_book<'a>(
    game_data: &'a GameData,
    p: Option<&Player>,
    obj: Option<&Object>,
) -> Option<&'a ClassBook> {
    let class = game_data.classes.records.get(p?.r#class?.0 as usize)?;
    let obj = obj?;
    class
        .magic
        .books
        .iter()
        .take(class.magic.num_books.max(0) as usize)
        .find(|book| i32::from(obj.tval) == book.tval && i32::from(obj.sval) == book.sval)
}

/// Rust ownership signature.
/// Port of `src/player-spell.c:spell_by_index:250-265`.
pub fn spell_by_index<'a>(
    game_data: &'a GameData,
    p: Option<&Player>,
    index: i32,
) -> Option<&'a ClassSpell> {
    let class = game_data.classes.records.get(p?.r#class?.0 as usize)?;
    if !(0..class.magic.total_spells).contains(&index) {
        return None;
    }
    class
        .magic
        .books
        .iter()
        .take(class.magic.num_books.max(0) as usize)
        .flat_map(|book| book.spells.iter().take(book.num_spells.max(0) as usize))
        .nth(index as usize)
}

/// Return the number of castable spells in the spellbook 'obj'.
/// Rust ownership signature.
/// Port of `src/player-spell.c:spell_book_count_spells:299-314`.
pub fn spell_book_count_spells(
    game_data: &GameData,
    p: Option<&Player>,
    obj: Option<&Object>,
    tester: Option<&dyn Fn(Option<&Player>, i32) -> bool>,
) -> i32 {
    let Some(book) = player_object_to_book(game_data, p, obj) else {
        return 0;
    };
    book.spells
        .iter()
        .take(book.num_spells.max(0) as usize)
        .filter(|spell| tester.expect("a spell tester")(p, spell.sidx))
        .count() as i32
}

/// True if the spell can be studied.
/// Rust ownership signature.
/// Port of `src/player-spell.c:spell_okay_to_study:345-350`.
pub fn spell_okay_to_study(game_data: &GameData, p: Option<&Player>, spell_index: i32) -> bool {
    let Some(player) = p else {
        return false;
    };
    spell_by_index(game_data, Some(player), spell_index).is_some_and(|spell| {
        spell.slevel <= i32::from(player.lev)
            && player
                .spell_flags
                .get(spell_index as usize)
                .is_some_and(|flags| flags & PY_SPELL_LEARNED == 0)
    })
}

/// Allocate the flags and learning order for the player's class spells.
/// Port of `src/player-spell.c:player_spells_init:139-153`.
pub fn player_spells_init(game_data: &GameData, p: &mut Player) {
    let Some(class) = p
        .r#class
        .and_then(|id| game_data.classes.records.get(id.0 as usize))
    else {
        return;
    };
    let count = class.magic.total_spells;
    if count > 0 {
        p.spell_flags = vec![0; count as usize];
        p.spell_order = vec![99; count as usize];
    }
}

/// Release the player's spell flags and learning order.
/// Port of `src/player-spell.c:player_spells_free:158-162`.
pub fn player_spells_free(p: Option<&mut Player>) {
    if let Some(player) = p {
        player.spell_flags = Vec::new();
        player.spell_order = Vec::new();
    }
}

// BEGIN GENERATED SIGNATURE STUBS

/// Collect spells from a book into the spells[] array, allocating
/// appropriate memory.
/// Port of `src/player-spell.c:spell_collect_from_book:271-293`.
pub fn spell_collect_from_book(
    p: Option<&crate::player::types::Player>,
    obj: Option<&crate::obj::types::Object>,
    spells: &mut Vec<i32>,
) -> i32 {
    todo!()
}
/// True if at least one spell in spells[] is OK according to spell_test.
/// Port of `src/player-spell.c:spell_okay_list:320-332`.
pub fn spell_okay_list(
    p: Option<&crate::player::types::Player>,
    spell_test: Option<&dyn Fn(Option<&crate::player::types::Player>, i32) -> bool>,
    spells: &[i32],
    n_spells: i32,
) -> bool {
    todo!()
}
/// True if the spell is castable.
/// Port of `src/player-spell.c:spell_okay_to_cast:337-340`.
pub fn spell_okay_to_cast(p: Option<&crate::player::types::Player>, spell: i32) -> bool {
    todo!()
}
/// True if the spell is browsable.
/// Port of `src/player-spell.c:spell_okay_to_browse:355-359`.
pub fn spell_okay_to_browse(p: Option<&crate::player::types::Player>, spell_index: i32) -> bool {
    todo!()
}
/// Returns chance of failure for a spell
/// Port of `src/player-spell.c:spell_chance:382-449`.
pub fn spell_chance(
    player: &crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    spell_index: i32,
) -> i16 {
    todo!()
}
/// Learn the specified spell.
/// Port of `src/player-spell.c:spell_learn:455-484`.
pub fn spell_learn(
    player: &mut crate::player::types::Player,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    spell_index: i32,
) {
    todo!()
}
/// Cast the specified spell
/// Port of `src/player-spell.c:spell_cast:495-560`.
pub fn spell_cast(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    spell_index: i32,
    dir: i32,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) -> bool {
    todo!()
}
/// Port of `src/player-spell.c:spell_needs_aim:563-568`.
pub fn spell_needs_aim(player: &crate::player::types::Player, spell_index: i32) -> bool {
    todo!()
}
/// Port of `src/player-spell.c:get_spell_info:708-720`.
pub fn get_spell_info(
    game_data: &crate::types::state::GameData,
    player: &crate::player::types::Player,
    rng: &mut crate::types::state::Rng,
    spell_index: i32,
    p: &mut [u8],
    len: usize,
) {
    todo!()
}
/// Port of `src/player-spell.h:cast_spell:42-42`.
pub fn cast_spell(tval: i32, index: i32, dir: i32) -> bool {
    todo!()
}
// END GENERATED SIGNATURE STUBS
