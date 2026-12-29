#![allow(clippy::ptr_arg)]
#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::player::types::{MagicRealmId, PlayerClass};
use crate::types::state::GameData;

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

// BEGIN GENERATED SIGNATURE STUBS

/// Initialise player spells
/// Port of `src/player-spell.c:player_spells_init:139-153`.
pub fn player_spells_init(p: Option<&mut crate::player::types::Player>) {
    todo!()
}
/// Free player spells
/// Port of `src/player-spell.c:player_spells_free:158-162`.
pub fn player_spells_free(p: Option<&mut crate::player::types::Player>) {
    todo!()
}
/// Get the spellbook structure from an object which is a book the player can
/// cast from
/// Rust ownership signature.
/// Port of `src/player-spell.c:player_object_to_book:237-248`.
pub fn player_object_to_book<'a>(
    game_data: &'a GameData,
    p: Option<&crate::player::types::Player>,
    obj: Option<&crate::obj::types::Object>,
) -> Option<&'a crate::player::types::ClassBook> {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/player-spell.c:spell_by_index:250-265`.
pub fn spell_by_index<'a>(
    game_data: &'a GameData,
    p: Option<&crate::player::types::Player>,
    index: i32,
) -> Option<&'a crate::player::types::ClassSpell> {
    todo!()
}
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
/// Return the number of castable spells in the spellbook 'obj'.
/// Rust ownership signature.
/// Port of `src/player-spell.c:spell_book_count_spells:299-314`.
pub fn spell_book_count_spells(
    game_data: &GameData,
    p: Option<&crate::player::types::Player>,
    obj: Option<&crate::obj::types::Object>,
    tester: Option<&dyn Fn(Option<&crate::player::types::Player>, i32) -> bool>,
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
/// True if the spell can be studied.
/// Rust ownership signature.
/// Port of `src/player-spell.c:spell_okay_to_study:345-350`.
pub fn spell_okay_to_study(
    game_data: &GameData,
    p: Option<&crate::player::types::Player>,
    spell_index: i32,
) -> bool {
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
