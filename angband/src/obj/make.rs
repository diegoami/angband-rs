#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::obj::types::{Artifact, Object, ObjectKind};
use crate::player::types::{ChunkId, Player};
use crate::types::misc::{Aspect, Loc, ObjectKindId};
use crate::types::state::{EventBus, GameData, GameState, Messages, Rng};
use std::ffi::CStr;

// BEGIN GENERATED SIGNATURE STUBS

/// Apply generation magic to an ego-item.
/// Rust ownership signature.
/// Port of `src/obj-make.c:ego_apply_magic:391-458`.
pub fn ego_apply_magic(game_data: &GameData, rng: &mut Rng, obj: &mut Object, level: i32) {
    todo!()
}
/// Copy artifact data to a normal object.
/// Rust ownership signature.
/// Port of `src/obj-make.c:copy_artifact_data:520-565`.
pub fn copy_artifact_data(game_data: &GameData, rng: &mut Rng, obj: &mut Object, art: &Artifact) {
    todo!()
}
/// Create a fake artifact directly from a blank object
///
/// This function is used for describing artifacts, and for creating them for
/// debugging.
///
/// Since this is now in no way marked as fake, we must make sure this function
/// is never used to create an actual game object
/// Rust ownership signature.
/// Port of `src/obj-make.c:make_fake_artifact:728-745`.
pub fn make_fake_artifact(
    game_data: &GameData,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    obj: &mut Object,
    artifact: &Artifact,
) -> bool {
    todo!()
}
/// Wipe an object clean and make it a standard object of the specified kind.
/// Rust ownership signature.
/// Port of `src/obj-make.c:object_prep:817-881`.
pub fn object_prep(
    game_data: &GameData,
    rng: &mut Rng,
    obj: &mut Object,
    k: &ObjectKind,
    lev: i32,
    rand_aspect: Aspect,
) {
    todo!()
}
/// Applying magic to an object, which includes creating ego-items, and applying
/// random bonuses,
///
/// The `good` argument forces the item to be at least `good`, and the `great`
/// argument does likewise.  Setting `allow_artifacts` to true allows artifacts
/// to be created here.
///
/// If `good` or `great` are not set, then the `lev` argument controls the
/// quality of item.
///
/// Returns 0 if a normal object, 1 if a good object, 2 if an ego item, 3 if an
/// artifact.
/// Rust ownership signature.
/// Port of `src/obj-make.c:apply_magic:926-1003`.
pub fn apply_magic(
    game_data: &GameData,
    player: &Player,
    rng: &mut Rng,
    game_state: &mut GameState,
    obj: &mut Object,
    lev: i32,
    allow_artifacts: bool,
    good: bool,
    great: bool,
    extra_roll: bool,
) -> i32 {
    todo!()
}
/// Determine if a template is "good".
///
/// Note that this test only applies to the object *kind*, so it is
/// possible to choose a kind which is "good", and then later cause
/// the actual object to be cursed.  We do explicitly forbid objects
/// which are known to be boring or which start out somewhat damaged.
/// Rust ownership signature.
/// Port of `src/obj-make.c:kind_is_good:1016-1062`.
pub fn kind_is_good(kind: &ObjectKind) -> bool {
    todo!()
}
/// Choose an object kind given a dungeon level to choose it for.
/// If tval = 0, we can choose an object of any type.
/// Otherwise we can only choose one of the given tval.
/// Rust ownership signature.
/// Port of `src/obj-make.c:get_obj_num:1114-1146`.
pub fn get_obj_num(
    game_data: &GameData,
    rng: &mut Rng,
    game_state: &GameState,
    level: i32,
    good: bool,
    tval: i32,
) -> Option<ObjectKindId> {
    todo!()
}
/// Attempt to make an object
///
/// \param c is the current dungeon level.
/// \param lev is the creation level of the object (not necessarily == depth).
/// \param good is whether the object is to be good
/// \param great is whether the object is to be great
/// \param extra_roll is whether we get an extra roll in apply_magic()
/// \param value is the value to be returned to the calling function
/// \param tval is the desired tval, or 0 if we allow any tval
///
/// \return a pointer to the newly allocated object, or NULL on failure.
/// Rust ownership signature.
/// Port of `src/obj-make.c:make_object:1162-1234`.
pub fn make_object(
    game_data: &GameData,
    player: &Player,
    rng: &mut Rng,
    game_state: &mut GameState,
    c: Option<ChunkId>,
    lev: i32,
    good: bool,
    great: bool,
    extra_roll: bool,
    value: Option<&mut i32>,
    tval: i32,
) -> Option<Object> {
    todo!()
}
/// Scatter some objects near the player
/// Rust ownership signature.
/// Port of `src/obj-make.c:acquirement:1240-1256`.
pub fn acquirement(
    game_data: &mut GameData,
    player: &mut Player,
    rng: &mut Rng,
    game_state: &mut GameState,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    grid: Loc,
    level: i32,
    num: i32,
    great: bool,
) {
    todo!()
}
/// Get a money kind by name, or level-appropriate
/// Rust ownership signature.
/// Port of `src/obj-make.c:money_kind:1264-1285`.
pub fn money_kind(
    game_data: &GameData,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    name: Option<&CStr>,
    value: i32,
) -> ObjectKindId {
    todo!()
}
/// Make a money object
///
/// \param lev the dungeon level
/// \param coin_type the name of the type of money object to make
/// \return a pointer to the newly minted cash (cannot fail)
/// Rust ownership signature.
/// Port of `src/obj-make.c:make_gold:1294-1322`.
pub fn make_gold(
    game_data: &GameData,
    player: &Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    lev: i32,
    coin_type: Option<&CStr>,
) -> Object {
    todo!()
}
// END GENERATED SIGNATURE STUBS
