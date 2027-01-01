#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

/// Lets the transition's monster attempt to reproduce, which needs an empty
/// neighbouring grid. Returns true if it did.
/// Rust ownership signature.
/// Port of `src/mon-move.c:multiply_monster:983-1019`.
pub fn multiply_monster(
    transition: &mut crate::mon::util::MonsterTransition<'_>,
    paths: &crate::types::state::Paths,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    log: &mut dyn crate::types::state::Log,
) -> bool {
    use crate::cave::square::{square, square_isempty};
    use crate::cave::{cave_monster, scatter_ext};
    use crate::list::origins::ORIGIN_DROP_BREED;
    use crate::mon::make::place_new_monster;
    use crate::mon::predicate::{monster_is_camouflaged, monster_is_shape_unique};
    use crate::mon::types::MonsterGroupInfo;
    use crate::mon::util::become_aware;
    use crate::types::misc::{Loc, MonsterId};

    let chunk = transition.chunk;
    let level = transition.state.chunk(chunk).expect("the parent's level");
    let parent =
        cave_monster(level, i32::from(transition.monster.0)).expect("the multiplying monster");
    // Uniques never multiply, nor does a unique shape of a shapechanged one.
    if monster_is_shape_unique(&transition.data.monsters.records, Some(parent)) {
        return false;
    }
    let race = parent.race.expect("a live monster");
    let camouflaged = monster_is_camouflaged(Some(parent));
    let origin = parent.grid;
    let data = &*transition.data;
    let mut grid = [Loc::default()];
    let empty = |c: &_, at| square_isempty(data, c, at);
    if scatter_ext(
        data,
        transition.rng,
        level,
        &mut grid,
        1,
        origin,
        1,
        true,
        Some(&empty),
    ) <= 0
    {
        return false;
    }
    let grid = grid[0];
    // Create a new monster (awake, no groups)
    let placed = place_new_monster(
        paths,
        transition.data,
        transition.player,
        transition.rng,
        messages,
        command_queue,
        transition.events,
        transition.state,
        log,
        chunk,
        grid,
        race,
        false,
        false,
        MonsterGroupInfo::default(),
        ORIGIN_DROP_BREED as u8,
        false,
    );
    if placed {
        // Multiplying a revealed camouflaged monster creates another revealed one.
        let level = transition.state.chunk(chunk).expect("the parent's level");
        let child = square(level, grid).map_or(0, |square| square.mon);
        let hidden = cave_monster(level, i32::from(child))
            .is_some_and(|child| monster_is_camouflaged(Some(child)));
        if child > 0 && hidden && !camouflaged {
            become_aware(
                paths,
                transition.data,
                transition.player,
                transition.rng,
                messages,
                command_queue,
                transition.events,
                transition.state,
                log,
                chunk,
                MonsterId(child),
            );
        }
    }
    placed
}

// BEGIN GENERATED SIGNATURE STUBS

/// Process all the "live" monsters, once per game turn.
///
/// During each game turn, we scan through the list of all the "live" monsters,
/// (backwards, so we can excise any "freshly dead" monsters), energizing each
/// monster, and allowing fully energized monsters to move, attack, pass, etc.
///
/// This function and its children are responsible for a considerable fraction
/// of the processor time in normal situations, greater if the character is
/// resting.
/// Port of `src/mon-move.c:process_monsters:1877-1978`.
pub fn process_monsters(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    minimum_energy: i32,
) {
    todo!()
}
/// Clear 'moved' status from all monsters.
///
/// Clear noise if appropriate.
/// Port of `src/mon-move.c:reset_monsters:1985-1998`.
pub fn reset_monsters(
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
) {
    todo!()
}
/// Allow monsters on a frozen persistent level to recover
/// Port of `src/mon-move.c:restore_monsters:2003-2031`.
pub fn restore_monsters(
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
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
