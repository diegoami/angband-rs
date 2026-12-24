#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

/// Return the object kind with the given `tval` and `sval`, or NULL.
/// Port of `src/obj-util.c:lookup_kind:492-506`.
pub fn lookup_kind<'a>(
    kinds: &'a [crate::obj::types::ObjectKind],
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    tval: i32,
    sval: i32,
) -> Option<&'a crate::obj::types::ObjectKind> {
    use crate::game::message::msg;
    use crate::obj::tval::tval_find_name;
    use crate::types::state::VariadicArg;
    if let Some(kind) = kinds
        .iter()
        .find(|kind| kind.tval == tval && kind.sval == sval)
    {
        return Some(kind);
    }
    let type_name = tval_find_name(tval).map_or(VariadicArg::Pointer(0), |name| {
        VariadicArg::Text(name.to_owned())
    });
    msg(
        messages,
        event_bus,
        Some(c"No object: %d:%d (%s)"),
        &[
            VariadicArg::Signed(i64::from(tval)),
            VariadicArg::Signed(i64::from(sval)),
            type_name,
        ],
    );
    None
}

/// Return the numeric sval of the object kind with the given `tval` and
/// name `name`.
/// Port of `src/obj-util.c:lookup_sval:580-605`.
pub fn lookup_sval(
    kinds: &[crate::obj::types::ObjectKind],
    tval: i32,
    name: Option<&std::ffi::CStr>,
) -> i32 {
    use crate::base::util::{contains_only_spaces, my_stricmp};
    use crate::data::parser::parse_ulong;
    use crate::obj::desc::obj_desc_name_format;
    use std::ffi::CStr;
    let Some(name) = name else {
        return -1;
    };
    if let Some((number, remaining)) = parse_ulong(name.to_bytes(), 10) {
        let remaining = CStr::from_bytes_with_nul(
            &name.to_bytes_with_nul()[name.to_bytes().len() - remaining.len()..],
        )
        .expect("numeric tail in a C string");
        return if contains_only_spaces(remaining) && number < i32::MAX as u64 {
            number as i32
        } else {
            -1
        };
    }
    for kind in kinds.iter().filter(|kind| kind.tval == tval) {
        let Some(candidate) = kind.name.as_deref() else {
            continue;
        };
        let mut buffer = [0; 1024];
        let end = obj_desc_name_format(&mut buffer, 1024, 0, Some(candidate), None, false);
        let candidate = CStr::from_bytes_with_nul(&buffer[..=end]).expect("formatted kind name");
        if my_stricmp(candidate, name) == 0 {
            return kind.sval;
        }
    }
    -1
}

#[test]
fn subtype_lookup_uses_unsigned_c_numbers_and_formatted_names() {
    use crate::obj::types::ObjectKind;
    let kinds = [ObjectKind {
        name: Some(c"& Kni|fe|ves|\xff".to_owned()),
        tval: 4,
        sval: 12,
        ..ObjectKind::default()
    }];
    assert_eq!(lookup_sval(&kinds, 4, Some(c"knife\xff")), 12);
    assert_eq!(lookup_sval(&kinds, 8, Some(c"knife\xff")), -1);
    assert_eq!(lookup_sval(&kinds, 8, Some(c"+12 \t")), 12);
    assert_eq!(lookup_sval(&kinds, 8, Some(c"-0")), 0);
    assert_eq!(lookup_sval(&kinds, 8, Some(c"12x")), -1);
    assert_eq!(lookup_sval(&kinds, 8, Some(c"2147483647")), -1);
}

use crate::obj::types::Object;
use crate::types::misc::Bitflag;
use crate::types::state::GameData;

// BEGIN GENERATED SIGNATURE STUBS

/// Prepare the "variable" part of the "k_info" array.
///
/// The "color"/"metal"/"type" of an item is its "flavor".
/// For the most part, flavors are assigned randomly each game.
///
/// Initialize descriptions for the "colored" objects, including:
/// Rings, Amulets, Staffs, Wands, Rods, Mushrooms, Potions, Scrolls.
///
/// Scroll titles are always between 6 and 14 letters long.  This is
/// ensured because every title is composed of whole words, where every
/// word is from 2 to 8 letters long, and that no scroll is finished
/// until it attempts to grow beyond 15 letters.  The first time this
/// can happen is when the current title has 6 letters and the new word
/// has 8 letters, which would result in a 6 letter scroll title.
///
/// Make sure everything stays the same for each saved game
/// This is accomplished by the use of a saved "random seed", as in
/// "town_gen()".  Since no other functions are called while the special
/// seed is in effect, so this function is pretty "safe".
/// Port of `src/obj-util.c:flavor_init:154-247`.
pub fn flavor_init(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &crate::player::types::Player,
    rng: &mut crate::types::state::Rng,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
) {
    todo!()
}
/// Set all flavors as aware
/// Port of `src/obj-util.c:flavor_set_all_aware:252-266`.
pub fn flavor_set_all_aware(game_data: &mut crate::types::state::GameData) {
    todo!()
}
/// Return the weight, in 1/10ths of pounds and including curses, of one object
/// from a stack.
///
/// obj->weight is only the base weight and does not include curses.
/// Modifications to the weight from curses will not cause the weight to
/// fall outside of the range of [0, 32767].
/// Port of `src/obj-util.c:object_weight_one:276-291`.
pub fn object_weight_one(
    game_data: &crate::types::state::GameData,
    obj: Option<&crate::obj::types::Object>,
) -> i16 {
    todo!()
}
/// Return the hit bonus for an object, including any of its curses.
/// Port of `src/obj-util.c:object_to_hit:296-310`.
pub fn object_to_hit(
    game_data: &crate::types::state::GameData,
    obj: Option<&crate::obj::types::Object>,
) -> i32 {
    todo!()
}
/// Return the damage bonus for an object, including any of its curses.
/// Port of `src/obj-util.c:object_to_dam:315-329`.
pub fn object_to_dam(
    game_data: &crate::types::state::GameData,
    obj: Option<&crate::obj::types::Object>,
) -> i32 {
    todo!()
}
/// Return the armor class bonus for an object, including any of its curses.
/// Port of `src/obj-util.c:object_to_ac:334-348`.
pub fn object_to_ac(
    game_data: &crate::types::state::GameData,
    obj: Option<&crate::obj::types::Object>,
) -> i32 {
    todo!()
}
/// Obtain the flags for an item
/// Port of `src/obj-util.c:object_flags:353-358`.
pub fn object_flags(
    obj: Option<&crate::obj::types::Object>,
    flags: &mut [crate::types::misc::Bitflag],
) {
    todo!()
}
/// Obtain the flags for an item which are known to the player
/// Rust ownership signature.
/// Port of `src/obj-util.c:object_flags_known:364-381`.
pub fn object_flags_known(
    game_data: &GameData,
    obj: &Object,
    known: Option<&Object>,
    flags: &mut [Bitflag],
) {
    todo!()
}
/// Apply a tester function, skipping all non-objects and gold
/// Port of `src/obj-util.c:object_test:386-396`.
pub fn object_test(
    tester: Option<&dyn Fn(Option<&crate::obj::types::Object>) -> bool>,
    obj: Option<&crate::obj::types::Object>,
) -> bool {
    todo!()
}
/// Return true if the item is unknown (has yet to be seen by the player).
/// Port of `src/obj-util.c:is_unknown:402-419`.
pub fn is_unknown(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &mut crate::types::state::Rng,
    game_state: &mut crate::types::state::GameState,
    obj: Option<&crate::obj::types::Object>,
) -> bool {
    todo!()
}
/// Looks if "inscrip" is present on the given object.
/// Port of `src/obj-util.c:check_for_inscrip:425-447`.
pub fn check_for_inscrip(
    game_state: &crate::types::state::GameState,
    obj: Option<&crate::obj::types::Object>,
    inscrip: Option<&std::ffi::CStr>,
) -> u32 {
    todo!()
}
/// Looks if "inscrip" immediately followed by a decimal integer without a
/// leading sign character is present on the given object.  Returns the number
/// of times such an inscription occurs and, if that value is at least one,
/// sets *ival to the value of the integer that followed the first such
/// inscription.
/// Port of `src/obj-util.c:check_for_inscrip_with_int:456-485`.
pub fn check_for_inscrip_with_int(
    game_state: &crate::types::state::GameState,
    obj: Option<&crate::obj::types::Object>,
    inscrip: Option<&std::ffi::CStr>,
    ival: Option<&mut i32>,
) -> u32 {
    todo!()
}
/// Port of `src/obj-util.c:objkind_byid:508-512`.
pub fn objkind_byid(
    game_data: &mut crate::types::state::GameData,
    kidx: i32,
) -> Option<&mut crate::obj::types::ObjectKind> {
    todo!()
}
/// Return the a_idx of the artifact with the given name
/// Port of `src/obj-util.c:lookup_artifact_name:520-541`.
pub fn lookup_artifact_name<'a>(
    game_data: &'a mut crate::types::state::GameData,
    name: Option<&'a std::ffi::CStr>,
) -> Option<&'a crate::obj::types::Artifact> {
    todo!()
}
/// \param name ego type name
/// \param tval object tval
/// \param sval object sval
/// \return eidx of the ego item type
/// Port of `src/obj-util.c:lookup_ego_item:549-574`.
pub fn lookup_ego_item<'a>(
    game_data: &'a mut crate::types::state::GameData,
    messages: &'a mut crate::types::state::Messages,
    event_bus: &'a mut crate::types::state::EventBus,
    name: Option<&'a std::ffi::CStr>,
    tval: i32,
    sval: i32,
) -> Option<&'a mut crate::obj::types::EgoItem> {
    todo!()
}
/// Port of `src/obj-util.c:object_short_name:607-621`.
pub fn object_short_name(buf: &mut [u8], max: usize, name: Option<&std::ffi::CStr>) {
    todo!()
}
/// Sort comparator for objects
/// -1 if o1 should be first
/// 1 if o2 should be first
/// 0 if it doesn't matter
///
/// The sort order is designed with the "list items" command in mind.
/// Port of `src/obj-util.c:compare_items:646-674`.
pub fn compare_items(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &mut crate::types::state::Rng,
    game_state: &mut crate::types::state::GameState,
    o1: Option<&crate::obj::types::Object>,
    o2: Option<&crate::obj::types::Object>,
) -> i32 {
    todo!()
}
/// Convert a depth from a chunk or player to a value appropriate for an
/// object's origin.
///
/// \param depth is the value to convert.
///
/// Necessary since savefiles use 16-bit type to record the depth of a player
/// or chunk and uint8_t to record the origin depth.
/// Port of `src/obj-util.c:convert_depth_to_origin:686-691`.
pub fn convert_depth_to_origin(depth: i32) -> u8 {
    todo!()
}
/// Determine if an object has charges
/// Port of `src/obj-util.c:obj_has_charges:697-704`.
pub fn obj_has_charges(obj: Option<&crate::obj::types::Object>) -> bool {
    todo!()
}
/// Determine if an object is zappable
/// Port of `src/obj-util.c:obj_can_zap:709-716`.
pub fn obj_can_zap(
    rng: &mut crate::types::state::Rng,
    obj: Option<&crate::obj::types::Object>,
) -> bool {
    todo!()
}
/// Determine if an object is activatable
/// Port of `src/obj-util.c:obj_is_activatable:721-725`.
pub fn obj_is_activatable(obj: Option<&crate::obj::types::Object>) -> bool {
    todo!()
}
/// Determine if an object can be activated now
/// Port of `src/obj-util.c:obj_can_activate:730-738`.
pub fn obj_can_activate(obj: Option<&crate::obj::types::Object>) -> bool {
    todo!()
}
/// Check if an object can be used to refuel other objects.
/// Port of `src/obj-util.c:obj_can_refill:743-760`.
pub fn obj_can_refill(
    player: &crate::player::types::Player,
    obj: Option<&crate::obj::types::Object>,
) -> bool {
    todo!()
}
/// Port of `src/obj-util.c:obj_kind_can_browse:762-773`.
pub fn obj_kind_can_browse(
    player: &crate::player::types::Player,
    kind: Option<&crate::obj::types::ObjectKind>,
) -> bool {
    todo!()
}
/// Port of `src/obj-util.c:obj_can_browse:775-778`.
pub fn obj_can_browse(
    player: &crate::player::types::Player,
    obj: Option<&crate::obj::types::Object>,
) -> bool {
    todo!()
}
/// Port of `src/obj-util.c:obj_can_cast_from:780-784`.
pub fn obj_can_cast_from(
    player: &crate::player::types::Player,
    obj: Option<&crate::obj::types::Object>,
) -> bool {
    todo!()
}
/// Port of `src/obj-util.c:obj_can_study:786-790`.
pub fn obj_can_study(
    player: &crate::player::types::Player,
    obj: Option<&crate::obj::types::Object>,
) -> bool {
    todo!()
}
/// Can only take off non-cursed items
/// Port of `src/obj-util.c:obj_can_takeoff:794-797`.
pub fn obj_can_takeoff(
    game_data: &crate::types::state::GameData,
    obj: Option<&crate::obj::types::Object>,
) -> bool {
    todo!()
}
/// Can only throw an item that is not equipped or the equipped weapon if it
/// can be taken off.
/// Port of `src/obj-util.c:obj_can_throw:803-807`.
pub fn obj_can_throw(
    game_data: &crate::types::state::GameData,
    player: &crate::player::types::Player,
    obj: Option<&crate::obj::types::Object>,
) -> bool {
    todo!()
}
/// Can only put on wieldable items
/// Port of `src/obj-util.c:obj_can_wear:810-813`.
pub fn obj_can_wear(
    player: &crate::player::types::Player,
    obj: Option<&crate::obj::types::Object>,
) -> bool {
    todo!()
}
/// Can only fire an item with the right tval
/// Port of `src/obj-util.c:obj_can_fire:816-819`.
pub fn obj_can_fire(
    player: &crate::player::types::Player,
    obj: Option<&crate::obj::types::Object>,
) -> bool {
    todo!()
}
/// Determine if an object is designed for throwing
/// Port of `src/obj-util.c:obj_is_throwing:824-827`.
pub fn obj_is_throwing(obj: Option<&crate::obj::types::Object>) -> bool {
    todo!()
}
/// Determine if an object is a known artifact
/// Port of `src/obj-util.c:obj_is_known_artifact:832-838`.
pub fn obj_is_known_artifact(obj: Option<&crate::obj::types::Object>) -> bool {
    todo!()
}
/// Can has inscrip pls
/// Port of `src/obj-util.c:obj_has_inscrip:841-844`.
pub fn obj_has_inscrip(obj: Option<&crate::obj::types::Object>) -> bool {
    todo!()
}
/// Port of `src/obj-util.c:obj_has_flag:846-865`.
pub fn obj_has_flag(
    game_data: &crate::types::state::GameData,
    obj: Option<&crate::obj::types::Object>,
    flag: i32,
) -> bool {
    todo!()
}
/// Port of `src/obj-util.c:obj_is_useable:867-879`.
pub fn obj_is_useable(
    player: &crate::player::types::Player,
    obj: Option<&crate::obj::types::Object>,
) -> bool {
    todo!()
}
/// Return an object's effect.
/// Port of `src/obj-util.c:object_effect:886-894`.
pub fn object_effect(
    obj: Option<&crate::obj::types::Object>,
) -> Option<&mut crate::obj::types::Effect> {
    todo!()
}
/// Does the given object need to be aimed?
/// Port of `src/obj-util.c:obj_needs_aim:899-908`.
pub fn obj_needs_aim(obj: Option<&crate::obj::types::Object>) -> bool {
    todo!()
}
/// Can the object fail if used?
/// Port of `src/obj-util.c:obj_can_fail:913-919`.
pub fn obj_can_fail(
    player: &crate::player::types::Player,
    o: Option<&crate::obj::types::Object>,
) -> bool {
    todo!()
}
/// Failure rate for magic devices.
/// This has been rewritten for 4.2.3 following the discussions in the thread
/// https://angband.live/forums/forum/angband/development/9911-please-help-md-negative-value
/// It uses a scaled, shifted version of the sigmoid function x/(1+|x|), namely
/// 380 - 370(x/(5+|x|)), where x is 2 * (device skill - device level) + 1,
/// to give fail rates out of 1000.
/// Port of `src/obj-util.c:get_use_device_chance:930-948`.
pub fn get_use_device_chance(
    player: &crate::player::types::Player,
    obj: Option<&crate::obj::types::Object>,
) -> i32 {
    todo!()
}
/// Distribute charges of rods, staves, or wands.
///
/// \param source is the source item
/// \param dest is the target item, must be of the same type as source
/// \param amt is the number of items that are transfered
/// \param dest_new will, if true, ignore whatever charges or timeout, dest
/// has (i.e. treat it as a new stack).
/// Port of `src/obj-util.c:distribute_charges:960-1014`.
pub fn distribute_charges(
    rng: &mut crate::types::state::Rng,
    source: Option<&mut crate::obj::types::Object>,
    dest: Option<&mut crate::obj::types::Object>,
    amt: i32,
    dest_new: bool,
) {
    todo!()
}
/// Number of items (usually rods) charging
/// Port of `src/obj-util.c:number_charging:1020-1039`.
pub fn number_charging(
    rng: &mut crate::types::state::Rng,
    obj: Option<&crate::obj::types::Object>,
) -> i32 {
    todo!()
}
/// Allow a stack of charging objects to charge by one unit per charging object
/// Return true if something recharged
/// Port of `src/obj-util.c:recharge_timeout:1045-1067`.
pub fn recharge_timeout(
    rng: &mut crate::types::state::Rng,
    obj: Option<&mut crate::obj::types::Object>,
) -> bool {
    todo!()
}
/// Verify the choice of an item.
///
/// The item can be negative to mean "item on floor".
/// Port of `src/obj-util.c:verify_object:1074-1089`.
pub fn verify_object(
    game_data: &crate::types::state::GameData,
    rng: &mut crate::types::state::Rng,
    game_state: &mut crate::types::state::GameState,
    prompt: Option<&std::ffi::CStr>,
    obj: Option<&crate::obj::types::Object>,
    p: Option<&crate::player::types::Player>,
) -> bool {
    todo!()
}
/// Print a message from a string, customised to include details about an object
/// Port of `src/obj-util.c:print_custom_message:1118-1185`.
pub fn print_custom_message(
    game_data: &crate::types::state::GameData,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    obj: Option<&crate::obj::types::Object>,
    string: Option<&std::ffi::CStr>,
    msg_type: i32,
    p: Option<&crate::player::types::Player>,
) {
    todo!()
}
/// Return if the given artifact has been created.
/// Port of `src/obj-util.c:is_artifact_created:1190-1194`.
pub fn is_artifact_created(
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    art: Option<&crate::obj::types::Artifact>,
) -> bool {
    todo!()
}
/// Return if the given artifact has been seen.
/// Port of `src/obj-util.c:is_artifact_seen:1199-1203`.
pub fn is_artifact_seen(
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    art: Option<&crate::obj::types::Artifact>,
) -> bool {
    todo!()
}
/// Return if the given artifact has ever been seen.
/// Port of `src/obj-util.c:is_artifact_everseen:1208-1212`.
pub fn is_artifact_everseen(
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    art: Option<&crate::obj::types::Artifact>,
) -> bool {
    todo!()
}
/// Set whether the given artifact has been created or not.
/// Port of `src/obj-util.c:mark_artifact_created:1217-1221`.
pub fn mark_artifact_created(
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    art: Option<&crate::obj::types::Artifact>,
    created: bool,
) {
    todo!()
}
/// Set whether the given artifact has been created or not.
/// Port of `src/obj-util.c:mark_artifact_seen:1226-1230`.
pub fn mark_artifact_seen(
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    art: Option<&crate::obj::types::Artifact>,
    seen: bool,
) {
    todo!()
}
/// Set whether the given artifact has been seen or not.
/// Port of `src/obj-util.c:mark_artifact_everseen:1235-1239`.
pub fn mark_artifact_everseen(
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    art: Option<&crate::obj::types::Artifact>,
    seen: bool,
) {
    todo!()
}
/// Port of `src/obj-util.h:item_test:39-39`.
pub fn item_test(
    tester: Option<&dyn Fn(Option<&crate::obj::types::Object>) -> bool>,
    item: i32,
) -> bool {
    todo!()
}
// END GENERATED SIGNATURE STUBS
