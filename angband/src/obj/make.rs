#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Apply generation magic to an ego-item.
/// Port of `src/obj-make.c:ego_apply_magic:391-458`.
pub fn ego_apply_magic(
    game_data: &mut crate::types::state::GameData,
    rng: &mut crate::types::state::Rng,
    game_state: &mut crate::types::state::GameState,
    obj: Option<&mut crate::obj::types::Object>,
    level: i32,
) {
    todo!()
}
/// Copy artifact data to a normal object.
/// Port of `src/obj-make.c:copy_artifact_data:520-565`.
pub fn copy_artifact_data(
    game_data: &mut crate::types::state::GameData,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    obj: Option<&mut crate::obj::types::Object>,
    art: Option<&crate::obj::types::Artifact>,
) {
    todo!()
}
/// Create a fake artifact directly from a blank object
///
/// This function is used for describing artifacts, and for creating them for
/// debugging.
///
/// Since this is now in no way marked as fake, we must make sure this function
/// is never used to create an actual game object
/// Port of `src/obj-make.c:make_fake_artifact:728-745`.
pub fn make_fake_artifact(
    game_data: &mut crate::types::state::GameData,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    obj: Option<&mut crate::obj::types::Object>,
    artifact: Option<&crate::obj::types::Artifact>,
) -> bool {
    todo!()
}
/// Wipe an object clean and make it a standard object of the specified kind.
/// Port of `src/obj-make.c:object_prep:817-881`.
pub fn object_prep(
    game_data: &mut crate::types::state::GameData,
    rng: &mut crate::types::state::Rng,
    obj: Option<&mut crate::obj::types::Object>,
    k: Option<&mut crate::obj::types::ObjectKind>,
    lev: i32,
    rand_aspect: crate::types::state::OpaqueAspect,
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
/// Port of `src/obj-make.c:apply_magic:926-1003`.
pub fn apply_magic(
    game_data: &mut crate::types::state::GameData,
    player: &crate::player::types::Player,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    obj: Option<&mut crate::obj::types::Object>,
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
/// Port of `src/obj-make.c:kind_is_good:1016-1062`.
pub fn kind_is_good(
    rng: &mut crate::types::state::Rng,
    kind: Option<&crate::obj::types::ObjectKind>,
) -> bool {
    todo!()
}
/// Choose an object kind given a dungeon level to choose it for.
/// If tval = 0, we can choose an object of any type.
/// Otherwise we can only choose one of the given tval.
/// Port of `src/obj-make.c:get_obj_num:1114-1146`.
pub fn get_obj_num<'a>(
    game_data: &'a mut crate::types::state::GameData,
    rng: &'a mut crate::types::state::Rng,
    game_state: &'a crate::types::state::GameState,
    level: i32,
    good: bool,
    tval: i32,
) -> Option<&'a mut crate::obj::types::ObjectKind> {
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
/// Port of `src/obj-make.c:make_object:1162-1234`.
pub fn make_object<'a>(
    game_data: &'a mut crate::types::state::GameData,
    player: &'a crate::player::types::Player,
    artifact_upkeep: &'a mut crate::types::state::ArtifactUpkeep,
    rng: &'a mut crate::types::state::Rng,
    messages: &'a mut crate::types::state::Messages,
    event_bus: &'a mut crate::types::state::EventBus,
    game_state: &'a mut crate::types::state::GameState,
    c: Option<
        &'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    lev: i32,
    good: bool,
    great: bool,
    extra_roll: bool,
    value: Option<&'a mut i32>,
    tval: i32,
) -> Option<&'a mut crate::obj::types::Object> {
    todo!()
}
/// Scatter some objects near the player
/// Port of `src/obj-make.c:acquirement:1240-1256`.
pub fn acquirement(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    grid: crate::types::misc::Loc,
    level: i32,
    num: i32,
    great: bool,
) {
    todo!()
}
/// Get a money kind by name, or level-appropriate
/// Port of `src/obj-make.c:money_kind:1264-1285`.
pub fn money_kind<'a>(
    game_data: &'a mut crate::types::state::GameData,
    messages: &'a mut crate::types::state::Messages,
    event_bus: &'a mut crate::types::state::EventBus,
    game_state: &'a crate::types::state::GameState,
    name: Option<&'a std::ffi::CStr>,
    value: i32,
) -> Option<&'a mut crate::obj::types::ObjectKind> {
    todo!()
}
/// Make a money object
///
/// \param lev the dungeon level
/// \param coin_type the name of the type of money object to make
/// \return a pointer to the newly minted cash (cannot fail)
/// Port of `src/obj-make.c:make_gold:1294-1322`.
pub fn make_gold<'a>(
    game_data: &'a mut crate::types::state::GameData,
    player: &'a mut crate::player::types::Player,
    rng: &'a mut crate::types::state::Rng,
    messages: &'a mut crate::types::state::Messages,
    event_bus: &'a mut crate::types::state::EventBus,
    game_state: &'a crate::types::state::GameState,
    lev: i32,
    coin_type: Option<&'a std::ffi::CStr>,
) -> Option<&'a mut crate::obj::types::Object> {
    todo!()
}
// END GENERATED SIGNATURE STUBS
