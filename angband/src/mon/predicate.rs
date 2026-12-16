#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Undead monsters
/// Port of `src/mon-predicate.c:monster_is_undead:33-36`.
pub fn monster_is_undead(mon: Option<&crate::mon::types::Monster>) -> bool {
    todo!()
}
/// Nonliving monsters are immune to life drain
/// Port of `src/mon-predicate.c:monster_is_nonliving:41-44`.
pub fn monster_is_nonliving(mon: Option<&crate::mon::types::Monster>) -> bool {
    todo!()
}
/// Living monsters
/// Port of `src/mon-predicate.c:monster_is_living:49-52`.
pub fn monster_is_living(mon: Option<&crate::mon::types::Monster>) -> bool {
    todo!()
}
/// Nonliving and stupid monsters are destroyed rather than dying
/// Port of `src/mon-predicate.c:monster_is_destroyed:57-60`.
pub fn monster_is_destroyed(mon: Option<&crate::mon::types::Monster>) -> bool {
    todo!()
}
/// Monster can pass through walls
/// Port of `src/mon-predicate.c:monster_passes_walls:66-70`.
pub fn monster_passes_walls(mon: Option<&crate::mon::types::Monster>) -> bool {
    todo!()
}
/// Monster is invisible
/// Port of `src/mon-predicate.c:monster_is_invisible:75-78`.
pub fn monster_is_invisible(mon: Option<&crate::mon::types::Monster>) -> bool {
    todo!()
}
/// Monster is visible, in principle
/// Port of `src/mon-predicate.c:monster_is_not_invisible:83-86`.
pub fn monster_is_not_invisible(mon: Option<&crate::mon::types::Monster>) -> bool {
    todo!()
}
/// Monster's unshifted form is unique
/// Port of `src/mon-predicate.c:monster_is_unique:91-95`.
pub fn monster_is_unique(mon: Option<&crate::mon::types::Monster>) -> bool {
    todo!()
}
/// Monster's current form is unique
/// Port of `src/mon-predicate.c:monster_is_shape_unique:100-103`.
pub fn monster_is_shape_unique(mon: Option<&crate::mon::types::Monster>) -> bool {
    todo!()
}
/// Monster is stupid
/// Port of `src/mon-predicate.c:monster_is_stupid:108-111`.
pub fn monster_is_stupid(mon: Option<&crate::mon::types::Monster>) -> bool {
    todo!()
}
/// Monster is (or was) smart
/// Port of `src/mon-predicate.c:monster_is_smart:116-122`.
pub fn monster_is_smart(mon: Option<&crate::mon::types::Monster>) -> bool {
    todo!()
}
/// Monster is (or was) detectable by telepathy
///
/// Note that weirdness may result if WEIRD_MIND monsters shapechange
/// Port of `src/mon-predicate.c:monster_is_esp_detectable:129-148`.
pub fn monster_is_esp_detectable(mon: Option<&crate::mon::types::Monster>) -> bool {
    todo!()
}
/// Monster has a spirit
/// Port of `src/mon-predicate.c:monster_has_spirit:153-156`.
pub fn monster_has_spirit(mon: Option<&crate::mon::types::Monster>) -> bool {
    todo!()
}
/// Monster is evil
/// Port of `src/mon-predicate.c:monster_is_evil:161-164`.
pub fn monster_is_evil(mon: Option<&crate::mon::types::Monster>) -> bool {
    todo!()
}
/// Monster can be frightened
/// Port of `src/mon-predicate.c:monster_is_fearful:169-172`.
pub fn monster_is_fearful(mon: Option<&crate::mon::types::Monster>) -> bool {
    todo!()
}
/// Monster is powerful
/// Port of `src/mon-predicate.c:monster_is_powerful:177-180`.
pub fn monster_is_powerful(mon: Option<&crate::mon::types::Monster>) -> bool {
    todo!()
}
/// Monster has spells
/// Port of `src/mon-predicate.c:monster_has_spells:185-188`.
pub fn monster_has_spells(mon: Option<&crate::mon::types::Monster>) -> bool {
    todo!()
}
/// Monster has damaging breath
/// Port of `src/mon-predicate.c:monster_breathes:193-208`.
pub fn monster_breathes(
    game_state: &mut crate::types::state::GameState,
    mon: Option<&crate::mon::types::Monster>,
) -> bool {
    todo!()
}
/// Monster has innate spells
/// Port of `src/mon-predicate.c:monster_has_innate_spells:213-228`.
pub fn monster_has_innate_spells(
    game_state: &mut crate::types::state::GameState,
    mon: Option<&crate::mon::types::Monster>,
) -> bool {
    todo!()
}
/// Monster has non-innate spells
/// Port of `src/mon-predicate.c:monster_has_non_innate_spells:233-252`.
pub fn monster_has_non_innate_spells(
    game_state: &mut crate::types::state::GameState,
    mon: Option<&crate::mon::types::Monster>,
) -> bool {
    todo!()
}
/// Monster has frequent and good archery attacks
/// Port of `src/mon-predicate.c:monster_loves_archery:257-273`.
pub fn monster_loves_archery(
    game_state: &mut crate::types::state::GameState,
    mon: Option<&crate::mon::types::Monster>,
) -> bool {
    todo!()
}
/// Monster is in the player's field of view
/// Port of `src/mon-predicate.c:monster_is_in_view:283-286`.
pub fn monster_is_in_view(mon: Option<&crate::mon::types::Monster>) -> bool {
    todo!()
}
/// Monster is visible to the player
/// Port of `src/mon-predicate.c:monster_is_visible:291-294`.
pub fn monster_is_visible(mon: Option<&crate::mon::types::Monster>) -> bool {
    todo!()
}
/// Player doesn't recognise the monster as a monster
/// Port of `src/mon-predicate.c:monster_is_camouflaged:299-302`.
pub fn monster_is_camouflaged(mon: Option<&crate::mon::types::Monster>) -> bool {
    todo!()
}
/// Monster is recognisably a monster to the player
/// Port of `src/mon-predicate.c:monster_is_obvious:307-310`.
pub fn monster_is_obvious(mon: Option<&crate::mon::types::Monster>) -> bool {
    todo!()
}
/// Monster is currently mimicking an item
/// Port of `src/mon-predicate.c:monster_is_mimicking:315-318`.
pub fn monster_is_mimicking(mon: Option<&crate::mon::types::Monster>) -> bool {
    todo!()
}
/// Monster can be frightened
///
/// Note that differing group roles imply a chance of avoiding fear:
/// - bodyguards are fearless
/// - servants have a one in 3 chance
/// - others have a chance depending on the size of the group
/// Port of `src/mon-predicate.c:monster_can_be_scared:328-342`.
pub fn monster_can_be_scared(
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &mut crate::types::state::Rng,
    mon: Option<&crate::mon::types::Monster>,
) -> bool {
    todo!()
}
/// Monster attracted to a decoy, not the player
/// Port of `src/mon-predicate.c:monster_is_decoyed:347-358`.
pub fn monster_is_decoyed(
    game_data: &crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    mon: Option<&crate::mon::types::Monster>,
) -> bool {
    todo!()
}
// END GENERATED SIGNATURE STUBS
