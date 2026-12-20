#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

/// ------------------------------------------------------------------------
/// Other init stuff
/// ------------------------------------------------------------------------
/// Port of `src/store.c:store_init:334-338`.
pub fn store_init(
    constants: &crate::types::misc::AngbandConstants,
    lookups: crate::data::store::StoreLookups<'_>,
    context: &mut crate::data::datafile::FileParserContext<'_>,
) -> Result<Vec<crate::types::store::Store>, crate::base::util::Quit> {
    use crate::base::util::quit;
    use crate::data::datafile::FileParseError;
    use crate::data::store::load_stores;
    use crate::game::event::event_signal_message;
    use crate::types::event::GameEventType;
    event_signal_message(
        lookups.event_bus,
        GameEventType::EVENT_INITSTATUS,
        0,
        Some("Initializing stores..."),
    );
    match load_stores(constants, lookups, context) {
        Ok(data) => Ok(data),
        Err(FileParseError::Parse(_)) => Err(quit(context.log, Some(c"Can't initialize stores"))),
        Err(FileParseError::Quit(request)) => Err(request),
    }
}

// BEGIN GENERATED SIGNATURE STUBS

/// Return the store instance at the given location
/// Port of `src/store.c:store_at:77-83`.
pub fn store_at<'a>(
    game_data: &'a crate::types::state::GameData,
    stores: &'a mut crate::types::state::Stores,
    c: Option<
        &'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> Option<&'a mut crate::types::store::Store> {
    todo!()
}
/// Get rid of stores at cleanup. Gets rid of everything.
/// Port of `src/store.c:cleanup_stores:89-121`.
pub fn cleanup_stores(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    stores: &mut crate::types::state::Stores,
) {
    todo!()
}
/// Port of `src/store.c:store_reset:340-357`.
pub fn store_reset(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
) {
    todo!()
}
/// Check if an object is such that selling it should reduce the stock.
/// Port of `src/store.c:store_sale_should_reduce_stock:405-413`.
pub fn store_sale_should_reduce_stock(
    store: Option<&mut crate::types::store::Store>,
    obj: Option<&mut crate::obj::types::Object>,
) -> bool {
    todo!()
}
/// Determine the price of an object (qty one) in a store.
///
/// store_buying == true  means the shop is buying, player selling
/// == false means the shop is selling, player buying
///
/// This function never lets a shop-keeper lose money in a transaction.
///
/// The "greed" value should exceed 100 when the player is "buying" the
/// object, and should be less than 100 when the player is "selling" it.
///
/// The black market always charges twice as much as it should.
/// Port of `src/store.c:price_item:579-674`.
pub fn price_item(
    game_data: &mut crate::types::state::GameData,
    player: &crate::player::types::Player,
    game_state: &mut crate::types::state::GameState,
    store: Option<&mut crate::types::store::Store>,
    obj: Option<&crate::obj::types::Object>,
    store_buying: bool,
    qty: i32,
) -> i32 {
    todo!()
}
/// Sort the store inventory into an ordered array.
/// Port of `src/store.c:store_stock_list:779-808`.
pub fn store_stock_list(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    game_state: &mut crate::types::state::GameState,
    store: Option<&mut crate::types::store::Store>,
    list: &mut [Option<&mut crate::obj::types::Object>],
    n: i32,
) {
    todo!()
}
/// Check to see if the shop will be carrying too many objects
///
/// Note that the shop, just like a player, will not accept things
/// it cannot hold.  Before, one could "nuke" objects this way, by
/// adding them to a pile which was already full.
/// Port of `src/store.c:store_check_num:836-861`.
pub fn store_check_num(
    game_data: &crate::types::state::GameData,
    player: &crate::player::types::Player,
    store: Option<&mut crate::types::store::Store>,
    obj: Option<&crate::obj::types::Object>,
) -> bool {
    todo!()
}
/// Add an object to the inventory of the Home.
///
/// Also note that it may not correctly "adapt" to "knowledge" becoming
/// known: the player may have to pick stuff up and drop it again.
/// Port of `src/store.c:home_carry:870-894`.
pub fn home_carry(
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
    obj: Option<&mut crate::obj::types::Object>,
) {
    todo!()
}
/// Add an object to a real, not the home, store's inventory.
///
/// \param store points to the store of interest.  It must not be the home.
/// \param obj points to the object to be added.
/// \param maintain causes, if true, the full suite of maintenance actions to
/// be performed when adding the object.  When false, maintenance actions that
/// should not be repeated are skipped.  It should normally be true, unless
/// the maintenance actions have already been done (reloading a store's
/// inventory from a save file, for instance).
/// \return a pointer to the stack added to.  If the store rejects the object,
/// that will be NULL.  In that case, the caller must handle cleanup for the
/// object it tried to add.  Otherwise, the store assumes the responsibility
/// for cleaning up the added object.
/// Port of `src/store.c:store_carry:912-986`.
pub fn store_carry<'a>(
    paths: &'a crate::types::state::Paths,
    game_data: &'a mut crate::types::state::GameData,
    player: &'a mut crate::player::types::Player,
    rng: &'a mut crate::types::state::Rng,
    game_state: &'a mut crate::types::state::GameState,
    log: &'a mut dyn crate::types::state::Log,
    store: Option<&'a mut crate::types::store::Store>,
    obj: Option<&'a mut crate::obj::types::Object>,
    maintain: bool,
) -> Option<&'a mut crate::obj::types::Object> {
    todo!()
}
/// Update the stores on the return to town.
/// Port of `src/store.c:store_update:1422-1463`.
pub fn store_update(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
) {
    todo!()
}
/// Owner stuff *
/// Port of `src/store.c:store_ownerbyidx:1467-1476`.
pub fn store_ownerbyidx<'a>(
    game_state: &'a mut crate::types::state::GameState,
    log: &'a mut dyn crate::types::state::Log,
    s: Option<&'a mut crate::types::store::Store>,
    idx: u32,
) -> Option<&'a mut crate::types::store::Owner> {
    todo!()
}
/// Shuffle one of the stores.
/// Port of `src/store.c:store_shuffle:1493-1501`.
pub fn store_shuffle(
    rng: &mut crate::types::state::Rng,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    store: Option<&mut crate::types::store::Store>,
) {
    todo!()
}
/// Return the quantity of a given item in the pack (include quiver).
/// Port of `src/store.c:find_inven:1515-1644`.
pub fn find_inven(
    player: &crate::player::types::Player,
    obj: Option<&crate::obj::types::Object>,
) -> i32 {
    todo!()
}
/// Buy the item with the given index from the current store's inventory.
/// Port of `src/store.c:do_cmd_buy:1650-1778`.
pub fn do_cmd_buy(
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
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Retrieve the item with the given index from the home's inventory.
/// Port of `src/store.c:do_cmd_retrieve:1783-1852`.
pub fn do_cmd_retrieve(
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
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Determine if the current store will purchase the given object
/// Port of `src/store.c:store_will_buy_tester:1858-1864`.
pub fn store_will_buy_tester(
    game_data: &mut crate::types::state::GameData,
    player: &crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    game_state: &mut crate::types::state::GameState,
    obj: Option<&crate::obj::types::Object>,
) -> bool {
    todo!()
}
/// Sell an item to the current store.
/// Port of `src/store.c:do_cmd_sell:1869-2004`.
pub fn do_cmd_sell(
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
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Stash an item in the home.
/// Port of `src/store.c:do_cmd_stash:2009-2075`.
pub fn do_cmd_stash(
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
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Port of `src/store.h:free_stores:91-91`.
pub fn free_stores() {
    todo!()
}
// END GENERATED SIGNATURE STUBS
