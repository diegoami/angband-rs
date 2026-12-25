#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::bitflag::{flag_has, flag_is_subset};
use crate::list::kind_flags::KF_EASY_KNOW;
use crate::obj::curse::curses_are_equal;
use crate::obj::types::{Object, ObjectKind, ObjectLocation, ELEM_MAX, KF_SIZE, OF_SIZE};
use crate::player::types::{ChunkId, Player};
use crate::types::misc::ObjectId;
use crate::types::state::{EventBus, GameData, GameState, Messages, Rng};

/// Whether the remembered record has the object's effect.
/// Port of `src/obj-knowledge.c:object_effect_is_known:540-545`.
pub fn object_effect_is_known(obj: &Object, known: Option<&Object>) -> bool {
    known.is_some_and(|known| known.effect == obj.effect)
}

/// Whether the remembered record identifies the object as an artifact.
/// Port of `src/obj-knowledge.c:object_is_known_artifact:552-556`.
pub fn object_is_known_artifact(obj: &Object, known: Option<&Object>) -> bool {
    known.is_some_and(|known| known.artifact.is_some())
}

/// Compare the presence of brands or slays indexed by a loaded table. An empty
/// slice represents an absent table on the object.
fn indexed_flags_known(actual: &[bool], known: &[bool], count: usize) -> bool {
    actual.is_empty()
        || (!known.is_empty()
            && actual
                .iter()
                .take(count)
                .enumerate()
                .all(|(index, &present)| !present || known.get(index) == Some(&true)))
}

/// Compare the non-curse properties of an actual and remembered object.
/// `src/obj-knowledge.c:object_non_curse_runes_known:678-727` (static).
fn object_non_curse_runes_known(game_data: &GameData, obj: &Object, known: &Object) -> bool {
    (obj.to_a, obj.to_h, obj.to_d) == (known.to_a, known.to_h, known.to_d)
        && obj.modifiers == known.modifiers
        && obj
            .el_info
            .iter()
            .zip(&known.el_info)
            .all(|(actual, known)| actual.res_level == 0 || known.res_level != 0)
        && indexed_flags_known(&obj.brands, &known.brands, game_data.brands.len())
        && indexed_flags_known(&obj.slays, &known.slays, game_data.slays.len())
        && flag_is_subset(&known.flags, &obj.flags, OF_SIZE)
}

/// Whether the remembered record accounts for all the object's runes.
/// Port of `src/obj-knowledge.c:object_runes_known:734-746`.
pub fn object_runes_known(game_data: &GameData, obj: &Object, known: Option<&Object>) -> bool {
    let Some(known) = known else {
        return false;
    };
    curses_are_equal(game_data, Some(obj), Some(known))
        && object_non_curse_runes_known(game_data, obj, known)
}

/// Whether the object's runes and its effect are known.
/// Port of `src/obj-knowledge.c:object_fully_known:754-763`.
pub fn object_fully_known(game_data: &GameData, obj: &Object, known: Option<&Object>) -> bool {
    object_runes_known(game_data, obj, known) && object_effect_is_known(obj, known)
}

/// Whether the player can determine the presence of a flag on the object.
/// Port of `src/obj-knowledge.c:object_flag_is_known:773-786`.
pub fn object_flag_is_known(
    game_data: &GameData,
    p: &Player,
    obj: &Object,
    known: Option<&Object>,
    flag: i32,
) -> bool {
    object_fully_known(game_data, obj, known)
        || p.obj_k
            .as_ref()
            .is_some_and(|learned| flag_has(&learned.flags, OF_SIZE, flag))
        || known.is_some_and(|known| flag_has(&known.flags, OF_SIZE, flag))
}

/// Whether the player knows the object's properties for an element.
/// Port of `src/obj-knowledge.c:object_element_is_known:795-810`.
pub fn object_element_is_known(
    game_data: &GameData,
    p: &Player,
    obj: &Object,
    known: Option<&Object>,
    element: i32,
) -> bool {
    if !(0..ELEM_MAX as i32).contains(&element) {
        return false;
    }
    let element = element as usize;
    object_fully_known(game_data, obj, known)
        || p.obj_k
            .as_ref()
            .is_some_and(|learned| learned.el_info[element].res_level != 0)
        || known.is_some_and(|known| known.el_info[element].res_level != 0)
}

fn flavor_kind<'a>(game_data: &'a GameData, obj: &Object) -> &'a ObjectKind {
    let id = obj.kind.expect("flavor queries require an object kind");
    &game_data.object_kinds.records[id.0 as usize]
}

/// Whether the object's kind is aware and has the easy-know flag.
/// Port of `src/obj-knowledge.c:easy_know:2247-2254`.
pub fn easy_know(game_data: &GameData, obj: &Object) -> bool {
    let kind = flavor_kind(game_data, obj);
    kind.aware && flag_has(&kind.kind_flags, KF_SIZE, KF_EASY_KNOW)
}

/// Whether the object's kind is aware.
/// Port of `src/obj-knowledge.c:object_flavor_is_aware:2261-2265`.
pub fn object_flavor_is_aware(game_data: &GameData, obj: &Object) -> bool {
    flavor_kind(game_data, obj).aware
}

/// Whether an object of this kind has been tried.
/// Port of `src/obj-knowledge.c:object_flavor_was_tried:2272-2276`.
pub fn object_flavor_was_tried(game_data: &GameData, obj: &Object) -> bool {
    flavor_kind(game_data, obj).tried
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::base::bitflag::flag_on;
    use crate::list::elements::ELEM_FIRE;
    use crate::list::object_flags::{OF_FREE_ACT, OF_REGEN};
    use crate::obj::types::{ArtifactId, Brand, Curse, CurseData, Slay};
    use crate::types::misc::{EffectId, ObjectKindId};

    fn check(name: &str, observed: bool, expected: bool) {
        println!("knowledge-case {name} {}", u8::from(observed));
        assert_eq!(observed, expected, "{name}");
    }

    #[test]
    fn remembered_properties_distinguish_partial_and_complete_records() {
        let mut data = GameData {
            brands: vec![Brand::default(); 2],
            slays: vec![Slay::default(); 2],
            ..GameData::default()
        };
        data.curses.records = vec![Curse::default(); 2];
        let mut actual = Object {
            to_h: 2,
            artifact: Some(ArtifactId(1)),
            effect: Some(EffectId(1)),
            ..Object::default()
        };
        let mut known = Object::default();
        check("no-record", object_runes_known(&data, &actual, None), false);
        check(
            "artifact-hidden",
            object_is_known_artifact(&actual, Some(&known)),
            false,
        );
        check(
            "effect-hidden",
            object_effect_is_known(&actual, Some(&known)),
            false,
        );
        check(
            "combat-hidden",
            object_runes_known(&data, &actual, Some(&known)),
            false,
        );
        known.to_h = actual.to_h;
        actual.modifiers[0] = 4;
        check(
            "modifier-hidden",
            object_runes_known(&data, &actual, Some(&known)),
            false,
        );
        known.modifiers[0] = actual.modifiers[0];

        let fire = ELEM_FIRE as usize;
        actual.el_info[fire].res_level = -1;
        check(
            "resistance-hidden",
            object_runes_known(&data, &actual, Some(&known)),
            false,
        );
        known.el_info[fire].res_level = 1;

        actual.brands = vec![false, true];
        check(
            "brand-table-absent",
            object_runes_known(&data, &actual, Some(&known)),
            false,
        );
        known.brands = vec![false, false];
        check(
            "brand-hidden",
            object_runes_known(&data, &actual, Some(&known)),
            false,
        );
        known.brands[1] = true;
        actual.slays = vec![false, true];
        known.slays = vec![false, false];
        check(
            "slay-hidden",
            object_runes_known(&data, &actual, Some(&known)),
            false,
        );
        known.slays[1] = true;

        flag_on(&mut actual.flags, OF_SIZE, OF_FREE_ACT);
        flag_on(&mut known.flags, OF_SIZE, OF_REGEN);
        check(
            "flag-hidden",
            object_runes_known(&data, &actual, Some(&known)),
            false,
        );
        flag_on(&mut known.flags, OF_SIZE, OF_FREE_ACT);
        check(
            "extra-observed-flag",
            object_runes_known(&data, &actual, Some(&known)),
            true,
        );

        actual.curses = vec![
            CurseData::default(),
            CurseData {
                power: 5,
                timeout: 1,
            },
        ];
        known.curses = vec![
            CurseData::default(),
            CurseData {
                power: 4,
                timeout: 8,
            },
        ];
        check(
            "curse-power-hidden",
            object_runes_known(&data, &actual, Some(&known)),
            false,
        );
        known.curses[1].power = 5;
        check(
            "curse-timeout-differs",
            object_runes_known(&data, &actual, Some(&known)),
            true,
        );
        check(
            "runes-known-effect-hidden",
            object_fully_known(&data, &actual, Some(&known)),
            false,
        );
        known.effect = actual.effect;
        known.artifact = actual.artifact;
        check(
            "fully-known",
            object_fully_known(&data, &actual, Some(&known)),
            true,
        );
        check(
            "artifact-known",
            object_is_known_artifact(&actual, Some(&known)),
            true,
        );
    }

    #[test]
    fn learned_and_observed_properties_are_independent() {
        let data = GameData::default();
        let actual = Object {
            to_h: 2,
            ..Object::default()
        };
        let mut known = Object::default();
        let mut player = Player {
            obj_k: Some(Box::default()),
            ..Player::default()
        };
        let fire = ELEM_FIRE as usize;

        check(
            "flag-unobserved",
            object_flag_is_known(&data, &player, &actual, Some(&known), OF_FREE_ACT),
            false,
        );
        flag_on(
            &mut player.obj_k.as_mut().unwrap().flags,
            OF_SIZE,
            OF_FREE_ACT,
        );
        check(
            "flag-learned",
            object_flag_is_known(&data, &player, &actual, Some(&known), OF_FREE_ACT),
            true,
        );
        flag_on(&mut known.flags, OF_SIZE, OF_REGEN);
        check(
            "flag-observed",
            object_flag_is_known(&data, &player, &actual, Some(&known), OF_REGEN),
            true,
        );

        check(
            "element-unobserved",
            object_element_is_known(&data, &player, &actual, Some(&known), ELEM_FIRE),
            false,
        );
        player.obj_k.as_mut().unwrap().el_info[fire].res_level = 1;
        check(
            "element-learned",
            object_element_is_known(&data, &player, &actual, Some(&known), ELEM_FIRE),
            true,
        );
        player.obj_k.as_mut().unwrap().el_info[fire].res_level = 0;
        known.el_info[fire].res_level = -1;
        check(
            "element-observed",
            object_element_is_known(&data, &player, &actual, Some(&known), ELEM_FIRE),
            true,
        );
        known.to_h = actual.to_h;
        known.el_info[fire].res_level = 0;
        check(
            "element-fully-known",
            object_element_is_known(&data, &player, &actual, Some(&known), ELEM_FIRE),
            true,
        );
        check(
            "element-out-of-range",
            object_element_is_known(&data, &player, &actual, Some(&known), ELEM_MAX as i32),
            false,
        );
        check(
            "element-negative",
            object_element_is_known(&data, &player, &actual, Some(&known), -1),
            false,
        );
    }

    #[test]
    fn flavor_knowledge_uses_the_loaded_kind() {
        let mut data = GameData::default();
        let mut kind = ObjectKind::default();
        flag_on(&mut kind.kind_flags, KF_SIZE, KF_EASY_KNOW);
        data.object_kinds.records.push(kind);
        let actual = Object {
            kind: Some(ObjectKindId(0)),
            ..Object::default()
        };
        check(
            "flavor-before-try",
            object_flavor_was_tried(&data, &actual),
            false,
        );
        check("easy-kind-unaware", easy_know(&data, &actual), false);
        data.object_kinds.records[0].tried = true;
        check(
            "flavor-tried",
            object_flavor_was_tried(&data, &actual),
            true,
        );
        check(
            "flavor-unaware",
            object_flavor_is_aware(&data, &actual),
            false,
        );
        data.object_kinds.records[0].aware = true;
        check("flavor-aware", object_flavor_is_aware(&data, &actual), true);
        check("easy-kind-aware", easy_know(&data, &actual), true);
    }
}

// BEGIN GENERATED SIGNATURE STUBS

/// The number of runes
/// Port of `src/obj-knowledge.c:max_runes:234-237`.
pub fn max_runes(game_state: &crate::types::state::GameState) -> i32 {
    todo!()
}
/// The variety of a rune
/// Port of `src/obj-knowledge.c:rune_variety:242-245`.
pub fn rune_variety(
    game_state: &crate::types::state::GameState,
    i: usize,
) -> crate::types::state::OpaqueRuneVariety {
    todo!()
}
/// Reports if the player knows a given rune
///
/// \param p is the player
/// \param i is the rune's number in the rune list
/// Port of `src/obj-knowledge.c:player_knows_rune:253-320`.
pub fn player_knows_rune(
    game_data: &crate::types::state::GameData,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
    i: usize,
) -> bool {
    todo!()
}
/// The name of a rune
/// Port of `src/obj-knowledge.c:rune_name:325-341`.
pub fn rune_name(
    game_state: &mut crate::types::state::GameState,
    i: usize,
) -> Option<&std::ffi::CStr> {
    todo!()
}
/// The description of a rune
/// Port of `src/obj-knowledge.c:rune_desc:346-401`.
pub fn rune_desc<'a>(
    game_data: &'a crate::types::state::GameData,
    game_state: &'a mut crate::types::state::GameState,
    i: usize,
) -> Option<&'a std::ffi::CStr> {
    todo!()
}
/// The autoinscription index (if any) of a rune
/// Port of `src/obj-knowledge.c:rune_note:406-409`.
pub fn rune_note(
    game_state: &crate::types::state::GameState,
    i: usize,
) -> crate::obj::types::Quark {
    todo!()
}
/// Set an autoinscription on a rune
/// Port of `src/obj-knowledge.c:rune_set_note:414-422`.
pub fn rune_set_note(
    game_state: &mut crate::types::state::GameState,
    i: usize,
    inscription: Option<&std::ffi::CStr>,
) {
    todo!()
}
/// Check if a brand is known to the player
///
/// \param p is the player
/// \param i is the index of the brand
/// Port of `src/obj-knowledge.c:player_knows_brand:436-439`.
pub fn player_knows_brand(p: Option<&mut crate::player::types::Player>, i: i32) -> bool {
    todo!()
}
/// Check if a slay is known to the player
///
/// \param p is the player
/// \param i is the index of the slay
/// Port of `src/obj-knowledge.c:player_knows_slay:447-450`.
pub fn player_knows_slay(p: Option<&mut crate::player::types::Player>, i: i32) -> bool {
    todo!()
}
/// Check if a curse is known to the player
///
/// \param p is the player
/// \param index is the index of the curse
/// Port of `src/obj-knowledge.c:player_knows_curse:458-461`.
pub fn player_knows_curse(p: Option<&mut crate::player::types::Player>, index: i32) -> bool {
    todo!()
}
/// Check if an ego item type is known to the player
///
/// \param p is the player
/// \param ego is the ego item type
/// \param obj may be NULL to test whether the player knows the ego in general;
/// if obj is not NULL, the test is for whether the ego is known for that
/// specific object (allows for the ego to be known for the object in the
/// case where an ego has range of at least two values, including zero, for
/// a modifier, the player doesn't know that modifier, and the object has
/// zero for that modifier)
/// Port of `src/obj-knowledge.c:player_knows_ego:475-533`.
pub fn player_knows_ego(
    game_data: &crate::types::state::GameData,
    rng: &mut crate::types::state::Rng,
    p: Option<&mut crate::player::types::Player>,
    ego: Option<&mut crate::obj::types::EgoItem>,
    obj: Option<&crate::obj::types::Object>,
) -> bool {
    todo!()
}
/// Checks whether the object is in a store (not the home)
///
/// \param obj is the object
/// Port of `src/obj-knowledge.c:object_is_in_store:563-577`.
pub fn object_is_in_store(
    game_data: &crate::types::state::GameData,
    stores: &mut crate::types::state::Stores,
    obj: Option<&crate::obj::types::Object>,
) -> bool {
    todo!()
}
/// Checks whether the object has the usual to-hit value
///
/// \param obj is the object
/// Port of `src/obj-knowledge.c:object_has_standard_to_h:584-595`.
pub fn object_has_standard_to_h(
    rng: &mut crate::types::state::Rng,
    obj: Option<&crate::obj::types::Object>,
) -> bool {
    todo!()
}
/// Check if an object has a rune
///
/// \param obj is the object
/// \param rune_no is the rune's number in the rune list
/// Port of `src/obj-knowledge.c:object_has_rune:603-671`.
pub fn object_has_rune(
    game_data: &mut crate::types::state::GameData,
    rng: &mut crate::types::state::Rng,
    game_state: &mut crate::types::state::GameState,
    obj: Option<&crate::obj::types::Object>,
    rune_no: i32,
) -> bool {
    todo!()
}
/// Sets the basic details on a known object
/// Rust ownership signature.
/// Port of `src/obj-knowledge.c:object_set_base_known:820-857`.
pub fn object_set_base_known(game_data: &GameData, p: &Object, obj: &Object, known: &mut Object) {
    todo!()
}
/// Gain knowledge based on sensing an object on the floor
/// Rust ownership signature.
/// Port of `src/obj-knowledge.c:object_sense:862-898`.
pub fn object_sense(
    game_data: &GameData,
    game_state: &mut GameState,
    c: ChunkId,
    p: &Player,
    obj: ObjectId,
) {
    todo!()
}
/// Gain knowledge based on seeing an object on the floor
/// Rust ownership signature.
/// Port of `src/obj-knowledge.c:object_see:903-955`.
pub fn object_see(
    game_data: &GameData,
    game_state: &mut GameState,
    c: ChunkId,
    p: &Player,
    obj: ObjectId,
) {
    todo!()
}
/// Gain knowledge based on being an the same square as an object
/// Rust ownership signature.
/// Port of `src/obj-knowledge.c:object_touch:960-972`.
pub fn object_touch(
    game_data: &mut GameData,
    game_state: &mut GameState,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    p: &mut Player,
    obj: ObjectLocation<'_>,
) {
    todo!()
}
/// Gain knowledge based on grabbing an object from a monster
/// Rust ownership signature.
/// Port of `src/obj-knowledge.c:object_grab:978-1013`.
pub fn object_grab(
    game_data: &mut GameData,
    game_state: &mut GameState,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    p: &mut Player,
    obj: ObjectId,
) {
    todo!()
}
/// Transfer player object knowledge to an object
///
/// \param p is the player
/// \param obj is the object
/// Rust ownership signature.
/// Port of `src/obj-knowledge.c:player_know_object:1022-1211`.
pub fn player_know_object(
    game_data: &mut GameData,
    game_state: &mut GameState,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    p: &mut Player,
    obj: ObjectLocation<'_>,
) {
    todo!()
}
/// Propagate player knowledge of objects to all objects
///
/// \param p is the player
/// Rust ownership signature.
/// Port of `src/obj-knowledge.c:update_player_object_knowledge:1218-1250`.
pub fn update_player_object_knowledge(
    game_data: &mut GameData,
    game_state: &mut GameState,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    p: &mut Player,
) {
    todo!()
}
/// Learn a flag
/// Port of `src/obj-knowledge.c:player_learn_flag:1379-1383`.
pub fn player_learn_flag(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
    flag: i32,
) {
    todo!()
}
/// Learn a slay.
/// Port of `src/obj-knowledge.c:player_learn_slay:1388-1406`.
pub fn player_learn_slay(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
    index: i32,
) {
    todo!()
}
/// Learn a brand.
/// Port of `src/obj-knowledge.c:player_learn_brand:1411-1429`.
pub fn player_learn_brand(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
    index: i32,
) {
    todo!()
}
/// Learn a curse
/// Port of `src/obj-knowledge.c:player_learn_curse:1435-1442`.
pub fn player_learn_curse(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
    curse: Option<&mut crate::obj::types::Curse>,
) {
    todo!()
}
/// Learn all innate runes
///
/// \param p is the player
/// Port of `src/obj-knowledge.c:player_learn_innate:1449-1467`.
pub fn player_learn_innate(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
) {
    todo!()
}
/// Learn absolutely everything
///
/// \param p is the player
/// Port of `src/obj-knowledge.c:player_learn_all_runes:1474-1480`.
pub fn player_learn_all_runes(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
) {
    todo!()
}
/// Learn a random unknown rune from an object
///
/// \param p is the player
/// \param obj is the object
/// Rust ownership signature.
/// Port of `src/obj-knowledge.c:object_learn_unknown_rune:1798-1812`.
pub fn object_learn_unknown_rune(
    game_data: &mut GameData,
    game_state: &mut GameState,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    p: &mut Player,
    obj: ObjectLocation<'_>,
) {
    todo!()
}
/// Learn object properties that become obvious on wielding or wearing
///
/// \param p is the player
/// \param obj is the wielded object
/// Rust ownership signature.
/// Port of `src/obj-knowledge.c:object_learn_on_wield:1820-1883`.
pub fn object_learn_on_wield(
    game_data: &mut GameData,
    game_state: &mut GameState,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    p: &mut Player,
    obj: ObjectLocation<'_>,
) {
    todo!()
}
/// Learn object properties that become obvious on making a shapechange
///
/// \param p is the player
/// \param name is the name of the assumed shape
/// Port of `src/obj-knowledge.c:shape_learn_on_assume:1891-1911`.
pub fn shape_learn_on_assume(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
    name: Option<&std::ffi::CStr>,
) {
    todo!()
}
/// Learn object properties that become obvious on use, mark it as
/// aware and reward the player with some experience.
///
/// \param p is the player
/// \param obj is the used object
/// Rust ownership signature.
/// Port of `src/obj-knowledge.c:object_learn_on_use:1920-1931`.
pub fn object_learn_on_use(
    game_data: &mut GameData,
    game_state: &mut GameState,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    p: &mut Player,
    obj: ObjectLocation<'_>,
) {
    todo!()
}
/// Learn attack bonus on making a ranged attack.
/// Can be applied to the missile or the missile launcher
///
/// \param p is the player
/// \param obj is the missile or launcher
/// Port of `src/obj-knowledge.c:missile_learn_on_ranged_attack:1940-1956`.
pub fn missile_learn_on_ranged_attack(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
    obj: Option<&mut crate::obj::types::Object>,
) {
    todo!()
}
/// Learn things which happen on defending.
///
/// \param p is the player
/// Port of `src/obj-knowledge.c:equip_learn_on_defend:1969-1994`.
pub fn equip_learn_on_defend(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
) {
    todo!()
}
/// Learn to-hit bonus on making a ranged attack.
/// Does not apply to weapon or bow
///
/// \param p is the player
/// Port of `src/obj-knowledge.c:equip_learn_on_ranged_attack:2002-2029`.
pub fn equip_learn_on_ranged_attack(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
) {
    todo!()
}
/// Learn things which happen on making a melee attack.
/// Does not apply to bow
///
/// \param p is the player
/// Port of `src/obj-knowledge.c:equip_learn_on_melee_attack:2038-2074`.
pub fn equip_learn_on_melee_attack(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
) {
    todo!()
}
/// Learn a given object flag of wielded items or shape.
///
/// \param p is the player
/// \param flag is the flag to notice
/// Port of `src/obj-knowledge.c:equip_learn_flag:2083-2123`.
pub fn equip_learn_flag(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
    flag: i32,
) {
    todo!()
}
/// Learn the elemental resistance properties of wielded items or shape.
///
/// \param p is the player
/// \param element is the element to notice
/// Port of `src/obj-knowledge.c:equip_learn_element:2131-2172`.
pub fn equip_learn_element(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
    element: i32,
) {
    todo!()
}
/// Learn things that would be noticed in time.
///
/// \param p is the player
/// Port of `src/obj-knowledge.c:equip_learn_after_time:2179-2234`.
pub fn equip_learn_after_time(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
) {
    todo!()
}
/// Mark an object's flavour as as one the player is aware of.
///
/// \param p is the player becoming aware of the flavor
/// \param obj is the object whose flavour should be marked as aware
/// Rust ownership signature.
/// Port of `src/obj-knowledge.c:object_flavor_aware:2284-2331`.
pub fn object_flavor_aware(
    game_data: &mut GameData,
    game_state: &mut GameState,
    event_bus: &mut EventBus,
    p: &mut Player,
    obj: ObjectLocation<'_>,
) {
    todo!()
}
/// Mark an object's flavour as tried.
///
/// \param obj is the object whose flavour should be marked
/// Rust ownership signature.
/// Port of `src/obj-knowledge.c:object_flavor_tried:2338-2347`.
pub fn object_flavor_tried(game_data: &mut GameData, obj: &Object) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
