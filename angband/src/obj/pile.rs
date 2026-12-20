#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Insert 'obj' into the pile 'pile'.
///
/// 'obj' must not already be in any other lists.
/// Port of `src/obj-pile.c:pile_insert:167-181`.
pub fn pile_insert(
    paths: &crate::types::state::Paths,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    pile: Option<&mut Option<&mut crate::obj::types::Object>>,
    obj: Option<&mut crate::obj::types::Object>,
) {
    todo!()
}
/// Insert 'obj' at the end of pile 'pile'.
///
/// Unlike pile_insert(), obj can be the beginning of a new list of objects.
/// Port of `src/obj-pile.c:pile_insert_end:188-204`.
pub fn pile_insert_end(
    paths: &crate::types::state::Paths,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    pile: Option<&mut Option<&mut crate::obj::types::Object>>,
    obj: Option<&mut crate::obj::types::Object>,
) {
    todo!()
}
/// Remove object 'obj' from pile 'pile'.
/// Port of `src/obj-pile.c:pile_excise:209-243`.
pub fn pile_excise(
    paths: &crate::types::state::Paths,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    pile: Option<&mut Option<&mut crate::obj::types::Object>>,
    obj: Option<&mut crate::obj::types::Object>,
) {
    todo!()
}
/// Return the last item in pile 'pile'.
/// Port of `src/obj-pile.c:pile_last_item:248-263`.
pub fn pile_last_item<'a>(
    paths: &'a crate::types::state::Paths,
    game_state: &'a mut crate::types::state::GameState,
    log: &'a mut dyn crate::types::state::Log,
    pile: Option<&'a mut crate::obj::types::Object>,
) -> Option<&'a mut crate::obj::types::Object> {
    todo!()
}
/// Check if pile 'pile' contains object 'obj'.
/// Port of `src/obj-pile.c:pile_contains:268-279`.
pub fn pile_contains(
    top: Option<&crate::obj::types::Object>,
    obj: Option<&crate::obj::types::Object>,
) -> bool {
    todo!()
}
/// Create a new object and return it
/// Rust ownership signature.
/// Port of `src/obj-pile.c:object_new:284-287`.
pub fn object_new() -> crate::obj::types::Object {
    todo!()
}
/// Free up an object
///
/// This doesn't affect any game state outside of the object itself
/// Rust ownership signature.
/// Port of `src/obj-pile.c:object_free:294-300`.
pub fn object_free(obj: crate::obj::types::Object) {
    todo!()
}
/// Delete an object and free its memory, and set its pointer to NULL
/// \param c is the chunk the object belongs to (usually)
/// \param p_c is the corresponding known chunk (eg player->cave if c is cave)
/// \param obj_address is the address of the struct object* to be deleted
/// Port of `src/obj-pile.c:object_delete:308-355`.
pub fn object_delete(
    player: &mut crate::player::types::Player,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    p_c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    obj_address: Option<&mut Option<&mut crate::obj::types::Object>>,
) {
    todo!()
}
/// Free an entire object pile
/// \param c is the chunk holding the pile; should be NULL for piles held by
/// players or stores.
/// \param p_c is the player's view of the chunk holding the pile; should be NULL
/// when excising a pile in the player's view or for piles held by players or
/// stores.
/// \param obj is the pointer to the start of the pile to excise.
/// Port of `src/obj-pile.c:object_pile_free:366-375`.
pub fn object_pile_free(
    player: &mut crate::player::types::Player,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    p_c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    obj: Option<&mut crate::obj::types::Object>,
) {
    todo!()
}
/// Determine if, ignoring any inscriptions, one item like obj1 can be stacked
/// with one item like obj2.
///
/// See "object_absorb()" for the actual "absorption" code.
///
/// If permitted, we allow weapons/armor to stack, if "known".
///
/// Missiles will combine if both stacks have the same "known" status.
/// This is done to make unidentified stacks of missiles useful.
///
/// Food, potions, scrolls, and "easy know" items always stack.
///
/// Chests, and activatable items, except rods, never stack (for various
/// reasons).
/// Port of `src/obj-pile.c:object_similar:394-493`.
pub fn object_similar(
    game_data: &crate::types::state::GameData,
    player: &crate::player::types::Player,
    obj1: Option<&crate::obj::types::Object>,
    obj2: Option<&crate::obj::types::Object>,
    mode: crate::types::state::OpaqueObjectStackT,
) -> bool {
    todo!()
}
/// Determine if one item like obj1 can be stacked with one item like obj2
/// (i.e. identical to object_similar() except for the inscription check).
/// Port of `src/obj-pile.c:object_stackable:499-507`.
pub fn object_stackable(
    game_data: &crate::types::state::GameData,
    player: &crate::player::types::Player,
    obj1: Option<&crate::obj::types::Object>,
    obj2: Option<&crate::obj::types::Object>,
    mode: crate::types::state::OpaqueObjectStackT,
) -> bool {
    todo!()
}
/// Return whether each stack of objects can be merged into one stack.
/// Port of `src/obj-pile.c:object_mergeable:512-538`.
pub fn object_mergeable(
    game_data: &crate::types::state::GameData,
    player: &crate::player::types::Player,
    obj1: Option<&crate::obj::types::Object>,
    obj2: Option<&crate::obj::types::Object>,
    mode: crate::types::state::OpaqueObjectStackT,
) -> bool {
    todo!()
}
/// Combine the origins of two objects
/// Port of `src/obj-pile.c:object_origin_combine:543-567`.
pub fn object_origin_combine(
    obj1: Option<&mut crate::obj::types::Object>,
    obj2: Option<&crate::obj::types::Object>,
) {
    todo!()
}
/// Merge a smaller stack into a larger stack, leaving two uneven stacks.
/// \param obj1 Is the first of the stacks to combine.  When the stacking
/// limits (from mode1 and mode2) are the same, this stack will be larger
/// when the function returns.
/// \param obj2 Is the second of the stacks to combine.
/// \param mode1 Describes the behavior, most notably the upper limit on size,
/// for the first stack. Can not include OSTACK_STORE, which typically has no
/// limit on the stack size.
/// \param mode2 Describes the behavior, most notable the upper limit on size,
/// for the second stack.  Can not include OSTACK_STORE, which typically has
/// no limit on the stack size.
/// Port of `src/obj-pile.c:object_absorb_partial:624-671`.
pub fn object_absorb_partial(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    obj1: Option<&mut crate::obj::types::Object>,
    obj2: Option<&mut crate::obj::types::Object>,
    mode1: crate::types::state::OpaqueObjectStackT,
    mode2: crate::types::state::OpaqueObjectStackT,
) {
    todo!()
}
/// Merge two stacks into one stack.
/// Port of `src/obj-pile.c:object_absorb:676-693`.
pub fn object_absorb(
    paths: &crate::types::state::Paths,
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    obj1: Option<&mut crate::obj::types::Object>,
    obj2: Option<&mut crate::obj::types::Object>,
) {
    todo!()
}
/// Wipe an object clean.
/// Port of `src/obj-pile.c:object_wipe:698-707`.
pub fn object_wipe(obj: Option<&mut crate::obj::types::Object>) {
    todo!()
}
/// Prepare an object based on an existing object
/// Port of `src/obj-pile.c:object_copy:713-735`.
pub fn object_copy(
    game_data: &mut crate::types::state::GameData,
    dest: Option<&mut crate::obj::types::Object>,
    src: Option<&crate::obj::types::Object>,
) {
    todo!()
}
/// Prepare an object `dst` representing `amt` objects,  based on an existing
/// object `src` representing at least `amt` objects.
///
/// Takes care of the charge redistribution concerns of stacked items.
/// Port of `src/obj-pile.c:object_copy_amt:743-769`.
pub fn object_copy_amt(
    game_data: &mut crate::types::state::GameData,
    rng: &mut crate::types::state::Rng,
    dest: Option<&mut crate::obj::types::Object>,
    src: Option<&mut crate::obj::types::Object>,
    amt: i32,
) {
    todo!()
}
/// Split off 'amt' items from 'src' and return.
///
/// Where object_copy_amt() makes `amt` new objects, this function leaves the
/// total number unchanged; otherwise the two functions are similar.
///
/// This function should only be used when amt < src->number
/// Port of `src/obj-pile.c:object_split:779-822`.
pub fn object_split<'a>(
    game_data: &'a mut crate::types::state::GameData,
    rng: &'a mut crate::types::state::Rng,
    src: Option<&'a mut crate::obj::types::Object>,
    amt: i32,
) -> Option<&'a mut crate::obj::types::Object> {
    todo!()
}
/// Remove an amount of an object from the floor, returning a detached object
/// which can be used - it is assumed that the object is being manipulated by
/// given player and is on that player's grid.
///
/// Optionally describe what remains.
/// Port of `src/obj-pile.c:floor_object_for_use:831-880`.
pub fn floor_object_for_use<'a>(
    paths: &'a crate::types::state::Paths,
    game_data: &'a mut crate::types::state::GameData,
    chunk: &'a crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &'a mut crate::types::state::Rng,
    messages: &'a mut crate::types::state::Messages,
    command_queue: &'a mut crate::types::state::CommandQueue,
    event_bus: &'a mut crate::types::state::EventBus,
    game_state: &'a mut crate::types::state::GameState,
    log: &'a mut dyn crate::types::state::Log,
    p: Option<&'a mut crate::player::types::Player>,
    obj: Option<&'a mut crate::obj::types::Object>,
    num: i32,
    message: bool,
    none_left: Option<&'a mut bool>,
) -> Option<&'a mut crate::obj::types::Object> {
    todo!()
}
/// Let the floor carry an object, deleting old ignored items if necessary.
/// The calling function must deal with the dropped object on failure.
///
/// Optionally put the object at the top or bottom of the pile
/// Port of `src/obj-pile.c:floor_carry:905-986`.
pub fn floor_carry(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
    drop: Option<&mut crate::obj::types::Object>,
    note: Option<&mut bool>,
) -> bool {
    todo!()
}
/// Let an object fall to the ground at or near a location.
///
/// The initial location is assumed to be "square_in_bounds_fully(cave, )".
///
/// This function takes a parameter "chance".  This is the percentage
/// chance that the item will "disappear" instead of drop.  If the object
/// has been thrown, then this is the chance of disappearance on contact.
///
/// This function will produce a description of a drop event under the player
/// when "verbose" is true.
///
/// If "prefer_pile" is true, the penalty for putting different types of items
/// in the same square is not applied.
///
/// The calling function needs to deal with the consequences of the dropped
/// object being destroyed or absorbed into an existing pile.
/// Port of `src/obj-pile.c:drop_near:1128-1157`.
pub fn drop_near(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    dropped: Option<&mut Option<&mut crate::obj::types::Object>>,
    chance: i32,
    grid: crate::types::misc::Loc,
    verbose: bool,
    prefer_pile: bool,
) {
    todo!()
}
/// This will push objects off a square.
///
/// The methodology is to load all objects on the square into a queue. Replace
/// the previous square with a type that does not allow for objects. Drop the
/// objects. Last, put the square back to its original type.
/// Port of `src/obj-pile.c:push_object:1166-1270`.
pub fn push_object(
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
    grid: crate::types::misc::Loc,
) {
    todo!()
}
/// Describe the charges on an item on the floor.
/// Port of `src/obj-pile.c:floor_item_charges:1275-1286`.
pub fn floor_item_charges(
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    obj: Option<&mut crate::obj::types::Object>,
) {
    todo!()
}
/// Get a list of the objects at the player's location.
///
/// Return the number of objects acquired.
/// Port of `src/obj-pile.c:scan_floor:1295-1327`.
pub fn scan_floor(
    game_data: &crate::types::state::GameData,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &mut crate::types::state::Rng,
    game_state: &mut crate::types::state::GameState,
    items: &mut [Option<&mut crate::obj::types::Object>],
    max_size: i32,
    p: Option<&mut crate::player::types::Player>,
    mode: crate::types::state::OpaqueObjectFloorT,
    tester: Option<&dyn Fn(Option<&crate::obj::types::Object>) -> bool>,
) -> i32 {
    todo!()
}
/// Get a list of the known objects at the given location.
///
/// Return the number of objects acquired.
/// Port of `src/obj-pile.c:scan_distant_floor:1334-1359`.
pub fn scan_distant_floor(
    game_data: &crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &mut crate::types::state::Rng,
    game_state: &mut crate::types::state::GameState,
    items: &mut [Option<&mut crate::obj::types::Object>],
    max_size: i32,
    p: Option<&mut crate::player::types::Player>,
    grid: crate::types::misc::Loc,
) -> i32 {
    todo!()
}
/// Get a list of "valid" objects.
///
/// Fills item_list[] with items that are "okay" as defined by the
/// provided tester function, etc.  mode determines what combination of
/// inventory, equipment, quiver and player's floor location should be used
/// when drawing up the list.
///
/// Returns the number of items placed into the list.
///
/// Maximum space that can be used is
/// z_info->pack_size + z_info->quiver_size + player->body.count +
/// z_info->floor_size,
/// though practically speaking much smaller numbers are likely.
/// Port of `src/obj-pile.c:scan_items:1376-1420`.
pub fn scan_items(
    game_data: &crate::types::state::GameData,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &mut crate::types::state::Rng,
    game_state: &mut crate::types::state::GameState,
    item_list: &mut [Option<&mut crate::obj::types::Object>],
    item_max: usize,
    p: Option<&mut crate::player::types::Player>,
    mode: i32,
    tester: Option<&dyn Fn(Option<&crate::obj::types::Object>) -> bool>,
) -> i32 {
    todo!()
}
/// Check if the given item is available for the player to use.
/// Port of `src/obj-pile.c:item_is_available:1426-1432`.
pub fn item_is_available(
    player: &crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    obj: Option<&mut crate::obj::types::Object>,
) -> bool {
    todo!()
}
// END GENERATED SIGNATURE STUBS
