#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Port of `src/mon-spell.c:monster_spell_by_index:276-285`.
pub fn monster_spell_by_index(
    game_data: &crate::types::state::GameData,
    index: i32,
) -> Option<&crate::mon::types::MonsterSpell> {
    todo!()
}
/// Process a monster spell
///
/// \param index is the monster spell flag (RSF_FOO)
/// \param mon is the attacking monster
/// \param seen is whether the player can see the monster at this moment
/// Port of `src/mon-spell.c:do_mon_spell:345-388`.
pub fn do_mon_spell(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    index: i32,
    mon: Option<&mut crate::mon::types::Monster>,
    seen: bool,
) {
    todo!()
}
/// Port of `src/mon-spell.c:mon_spell_is_innate:422-425`.
pub fn mon_spell_is_innate(index: i32) -> bool {
    todo!()
}
/// Test a spell bitflag for a type of spell.
/// Returns true if any desired type is among the flagset
///
/// \param f is the set of spell flags we're testing
/// \param types is the spell type(s) we're looking for
/// Port of `src/mon-spell.c:test_spells:434-443`.
pub fn test_spells(f: Option<&mut crate::types::misc::Bitflag>, types: i32) -> bool {
    todo!()
}
/// Set a spell bitflag to ignore a specific set of spell types.
///
/// \param f is the set of spell flags we're pruning
/// \param types is the spell type(s) we're ignoring
/// Port of `src/mon-spell.c:ignore_spells:451-458`.
pub fn ignore_spells(f: Option<&mut crate::types::misc::Bitflag>, types: i32) {
    todo!()
}
/// Turn off spells with a side effect or a proj_type that is resisted by
/// something in flags, subject to intelligence and chance.
///
/// \param spells is the set of spells we're pruning
/// \param flags is the set of object flags we're testing
/// \param pflags is the set of player flags we're testing
/// \param el is what we know about the player's elemental resists
/// \param mon is the monster whose spells we are considering
/// Port of `src/mon-spell.c:unset_spells:470-561`.
pub fn unset_spells(
    game_data: &crate::types::state::GameData,
    rng: &mut crate::types::state::Rng,
    spells: Option<&mut crate::types::misc::Bitflag>,
    flags: Option<&mut crate::types::misc::Bitflag>,
    pflags: Option<&mut crate::types::misc::Bitflag>,
    el: Option<&mut crate::obj::types::ElementInfo>,
    mon: Option<&crate::mon::types::Monster>,
) {
    todo!()
}
/// Determine the damage of a monster breath attack
///
/// \param type is the attack element type
/// \param hp is the monster's hp
/// Port of `src/mon-spell.c:breath_dam:614-627`.
pub fn breath_dam(game_data: &mut crate::types::state::GameData, r#type: i32, hp: i32) -> i32 {
    todo!()
}
/// Create a mask of monster spell flags of a specific type.
///
/// \param f is the flag array we're filling.  Given the contents of ..., the
/// result in f is known at compile time:  it only depends on ... and what is in
/// list-mon-spells.h.  So, if used repeatedly, compute the result once and
/// memorize it for later use.
/// \param ... is the list of flags we're looking for
///
/// N.B. RST_NONE must be the last item in the ... list
/// Port of `src/mon-spell.c:create_mon_spell_mask:660-682`.
pub fn create_mon_spell_mask(
    f: Option<&mut crate::types::misc::Bitflag>,
    args: &[crate::types::state::VariadicArg],
) {
    todo!()
}
/// Port of `src/mon-spell.c:mon_spell_lore_description:684-699`.
pub fn mon_spell_lore_description<'a>(
    game_data: &'a crate::types::state::GameData,
    index: i32,
    race: Option<&'a crate::mon::types::MonsterRace>,
) -> Option<&'a std::ffi::CStr> {
    todo!()
}
/// Port of `src/mon-spell.c:mon_spell_lore_damage:701-710`.
pub fn mon_spell_lore_damage(
    game_data: &mut crate::types::state::GameData,
    rng: &mut crate::types::state::Rng,
    index: i32,
    race: Option<&crate::mon::types::MonsterRace>,
    know_hp: bool,
) -> i32 {
    todo!()
}
// END GENERATED SIGNATURE STUBS
