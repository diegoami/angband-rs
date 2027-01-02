#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

/// Calculate the base to-hit value for a monster attack based on race only.
/// See also: chance_of_spell_hit_base
///
/// \param race The monster race
/// \param effect The attack
/// Port of `src/mon-attack.c:chance_of_monster_hit_base:337-341`.
pub fn chance_of_monster_hit_base(
    race: Option<&crate::mon::types::MonsterRace>,
    effect: Option<&crate::mon::types::BlowEffect>,
) -> i32 {
    let race = race.expect("a monster race");
    let effect = effect.expect("a monster blow effect");
    race.level.max(1) * 3 + effect.power
}

/// Determine if an attack against the player succeeds.
/// Port of `src/mon-attack.c:check_hit:518-525`.
pub fn check_hit(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
    to_hit: i32,
) -> bool {
    let player = p.expect("the target player");
    crate::obj::knowledge::equip_learn_on_defend(
        game_data,
        chunk,
        stores,
        rng,
        messages,
        event_bus,
        game_state,
        Some(player),
    );
    crate::player::attack::test_hit(rng, to_hit, player.state.ac + player.state.to_a)
}

// BEGIN GENERATED SIGNATURE STUBS

/// Have a monster choose a spell to cast.
///
/// Note that the monster's spell list has already had "useless" spells
/// (bolts that won't hit the player, summons without room, etc.) removed.
/// Perhaps that should be done by this function.
///
/// Stupid monsters will just pick a spell randomly.  Smart monsters
/// will choose more "intelligently".
///
/// This function could be an efficiency bottleneck.
/// Port of `src/mon-attack.c:choose_attack_spell:282-303`.
pub fn choose_attack_spell(
    rng: &mut crate::types::state::Rng,
    f: &mut [crate::types::misc::Bitflag],
    innate: bool,
    non_innate: bool,
) -> i32 {
    todo!()
}
/// Creatures can cast spells, shoot missiles, and breathe.
///
/// Returns "true" if a spell (or whatever) was (successfully) cast.
///
/// Perhaps monsters should breathe at locations *near* the player,
/// since this would allow them to inflict "partial" damage.
///
/// It will not be possible to "correctly" handle the case in which a
/// monster attempts to attack a location which is thought to contain
/// the player, but which in fact is nowhere near the player, since this
/// might induce all sorts of messages about the attack itself, and about
/// the effects of the attack, which the player might or might not be in
/// a position to observe.  Thus, for simplicity, it is probably best to
/// only allow "faulty" attacks by a monster if one of the important grids
/// (probably the initial or final grid) is in fact in view of the player.
/// It may be necessary to actually prevent spell attacks except when the
/// monster actually has line of sight to the player.  Note that a monster
/// could be left in a bizarre situation after the player ducked behind a
/// pillar and then teleported away, for example.
///
/// Note that this function attempts to optimize the use of spells for the
/// cases in which the monster has no spells, or has spells but cannot use
/// them, or has spells but they will have no "useful" effect.  Note that
/// this function has been an efficiency bottleneck in the past.
///
/// Note the special "MFLAG_NICE" flag, which prevents a monster from using
/// any spell attacks until the player has had a single chance to move.
///
/// Note the interaction between innate attacks and non-innate attacks (true
/// spells).  Because the check for spells is done first, actual innate attack
/// frequencies are affected by the spell frequency.
/// Port of `src/mon-attack.c:make_ranged_attack:395-479`.
pub fn make_ranged_attack(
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
    mon: Option<&mut crate::mon::types::Monster>,
) -> bool {
    todo!()
}
/// Calculate how much damage remains after armor is taken into account
/// (does for a physical attack what adjust_dam does for an elemental attack).
/// Port of `src/mon-attack.c:adjust_dam_armor:531-534`.
pub fn adjust_dam_armor(damage: i32, ac: i32) -> i32 {
    todo!()
}
/// Attack the player via physical attacks.
/// Port of `src/mon-attack.c:make_attack_normal:539-753`.
pub fn make_attack_normal(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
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
    mon: Option<&mut crate::mon::types::Monster>,
    p: Option<&mut crate::player::types::Player>,
) -> bool {
    todo!()
}
/// Attack another monster via physical attacks.
/// Port of `src/mon-attack.c:monster_attack_monster:758-896`.
pub fn monster_attack_monster(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    mon: Option<&mut crate::mon::types::Monster>,
    t_mon: Option<&mut crate::mon::types::Monster>,
) -> bool {
    todo!()
}
// END GENERATED SIGNATURE STUBS
