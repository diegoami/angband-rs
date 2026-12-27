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

use crate::obj::types::{Artifact, ArtifactUpkeep, Object, ObjectKind};
use crate::player::types::Player;
use crate::rules::effects::{effect_aim, EffectStore};
use crate::types::misc::{Bitflag, EffectId, Loc};
use crate::types::state::{EventBus, GameData, Messages};
use std::ffi::CStr;

use crate::base::bitflag::{flag_copy, flag_diff, flag_has, flag_inter, flag_union, flag_wipe};
use crate::base::color::Colors;
use crate::base::file::StdHost;
use crate::base::quark::quark_str;
use crate::base::rand::randcalc;
use crate::base::util::{my_stristr, TextHooks};
use crate::data::datafile::FileParserContext;
use crate::data::flavor::{load_flavors, FlavorTable};
use crate::data::parser::get_parser_error_limit;
use crate::data::randname::{randname_make, NameSections, RandnameGenerator, RandnameType};
use crate::list::kind_flags::KF_EASY_KNOW;
use crate::list::object_flags::{OF_STICKY, OF_THROWING};
use crate::list::options::OPT_BIRTH_RANDARTS;
use crate::list::tvals::{
    TV_AMULET, TV_MUSHROOM, TV_POTION, TV_RING, TV_ROD, TV_SCROLL, TV_STAFF, TV_WAND,
};
use crate::obj::curse::modify_weight_for_curse;
use crate::obj::tval::{tval_can_have_charges, tval_can_have_timeout, tval_is_money};
use crate::obj::types::{FlavorId, KF_SIZE, OF_SIZE};
use crate::types::misc::Aspect;
use crate::types::state::Rng;
use std::ffi::CString;

// src/obj-tval.h:SV_UNKNOWN and src/obj-util.h:MAX_TITLES.
const SV_UNKNOWN: u8 = 0;
const MAX_TITLES: usize = 50;

fn flavor_order(flavors: &FlavorTable) -> Vec<FlavorId> {
    let get = |id: &FlavorId| flavors.records.get(id.0 as usize)?.next;
    std::iter::successors(flavors.head, get).collect()
}

// src/obj-util.c:flavor_reset_fixed:121-131.
fn flavor_reset_fixed(flavors: &mut FlavorTable) {
    for flavor in &mut flavors.records {
        let keep = i32::from(flavor.tval) == TV_RING
            && flavor.text.as_deref().is_some_and(|text| {
                text.to_bytes()
                    .windows(b"Plain Gold".len())
                    .any(|part| part == b"Plain Gold")
            });
        if !keep {
            flavor.sval = SV_UNKNOWN;
        }
    }
}

// src/obj-util.c:flavor_assign_fixed:58-72.
fn flavor_assign_fixed(kinds: &mut [ObjectKind], flavors: &FlavorTable, order: &[FlavorId]) {
    for &id in order {
        let flavor = &flavors.records[id.0 as usize];
        if flavor.sval != SV_UNKNOWN {
            for kind in kinds.iter_mut().filter(|kind| {
                kind.tval == i32::from(flavor.tval) && kind.sval == i32::from(flavor.sval)
            }) {
                kind.flavor = Some(id);
            }
        }
    }
}

// src/obj-util.c:flavor_assign_random:76-113.
fn flavor_assign_random(
    kinds: &mut [ObjectKind],
    flavors: &mut FlavorTable,
    order: &[FlavorId],
    tval: i32,
    rng: &mut Rng,
    titles: &[CString],
) {
    let mut available: Vec<_> = order
        .iter()
        .copied()
        .filter(|id| {
            let flavor = &flavors.records[id.0 as usize];
            i32::from(flavor.tval) == tval && flavor.sval == SV_UNKNOWN
        })
        .collect();
    for kind in kinds
        .iter_mut()
        .filter(|kind| kind.tval == tval && kind.flavor.is_none())
    {
        assert!(!available.is_empty(), "not enough flavors for tval {tval}");
        let choice = rng.randint0(available.len() as i32) as usize;
        let id = available.remove(choice);
        let flavor = &mut flavors.records[id.0 as usize];
        kind.flavor = Some(id);
        flavor.sval = kind.sval as u8;
        if tval == TV_SCROLL {
            flavor.text = Some(titles[kind.sval as usize].clone());
        }
    }
}

fn scroll_titles(rng: &mut Rng, sections: &NameSections) -> Vec<CString> {
    let mut generator = RandnameGenerator::default();
    let mut titles = Vec::with_capacity(MAX_TITLES);
    while titles.len() < MAX_TITLES {
        let mut buffer = [0; 26];
        buffer[0] = b'"';
        let mut title_len = 0;
        loop {
            let start = 1 + title_len;
            let word_len = randname_make(
                rng,
                &mut generator,
                RandnameType::Scroll,
                2,
                8,
                &mut buffer[start..],
                24 - title_len,
                sections,
            );
            if title_len + word_len >= 15 {
                break;
            }
            buffer[start + word_len] = b' ';
            title_len += word_len + 1;
        }
        buffer[title_len] = b'"';
        let title = CString::new(&buffer[..=title_len]).expect("scroll title has no NUL");
        if !titles.contains(&title) {
            titles.push(title);
        }
    }
    titles
}

fn active_curse_indices(obj: &Object) -> impl Iterator<Item = usize> + '_ {
    obj.curses
        .iter()
        .enumerate()
        .skip(1)
        .filter_map(|(index, curse)| (curse.power != 0).then_some(index))
}

fn active_curse_templates<'a>(
    game_data: &'a GameData,
    obj: &'a Object,
) -> impl Iterator<Item = &'a Object> + 'a {
    active_curse_indices(obj).filter_map(|index| {
        let id = game_data.curses.records.get(index)?.obj?;
        game_data.curses.objects.get(usize::from(id.0))
    })
}

fn object_kind<'a>(game_data: &'a GameData, obj: &Object) -> Option<&'a ObjectKind> {
    game_data.object_kinds.records.get(obj.kind?.0 as usize)
}

fn curse_adjusted_bonus(
    game_data: &GameData,
    obj: Option<&Object>,
    bonus: fn(&Object) -> i16,
) -> i32 {
    let Some(obj) = obj else {
        return 0;
    };
    i32::from(bonus(obj))
        + active_curse_templates(game_data, obj)
            .map(|template| i32::from(bonus(template)))
            .sum::<i32>()
}

fn inscription_matches<'a>(
    game_state: &'a crate::types::state::GameState,
    obj: Option<&Object>,
    inscrip: Option<&'a CStr>,
) -> impl Iterator<Item = &'a [u8]> {
    let text = obj
        .and_then(|obj| quark_str(&game_state.quarks, obj.note))
        .map_or(&[][..], CStr::to_bytes);
    let pattern = inscrip.map_or(&[][..], CStr::to_bytes);
    (0..text.len()).filter_map(move |start| {
        (!pattern.is_empty()).then_some(())?;
        text[start..].strip_prefix(pattern)
    })
}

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
    if game_state.turn == 1 {
        let limit = std::env::var_os("PARSE_ERROR_LIMIT")
            .and_then(|value| CString::new(value.as_encoded_bytes()).ok());
        let mut context = FileParserContext {
            user_dir: &paths.user,
            gamedata_dir: &paths.gamedata,
            text: &TextHooks::default(),
            host: &mut StdHost,
            log,
            error_limit: get_parser_error_limit(limit.as_deref()),
        };
        game_data.flavors = load_flavors(
            &game_data.object_kinds.records,
            &Colors::default(),
            &mut context,
        )
        .expect("reload flavor table");
        for kind in &mut game_data.object_kinds.records {
            kind.flavor = None;
        }
    }

    rng.rand_quick = true;
    rng.rand_value = game_state.seed_flavor;
    let flavors = &mut game_data.flavors;
    if player.opts.opt[OPT_BIRTH_RANDARTS as usize] {
        flavor_reset_fixed(flavors);
    }
    let kinds = &mut game_data.object_kinds.records;
    let order = flavor_order(flavors);
    flavor_assign_fixed(kinds, flavors, &order);
    for tval in [
        TV_RING,
        TV_AMULET,
        TV_STAFF,
        TV_WAND,
        TV_ROD,
        TV_MUSHROOM,
        TV_POTION,
    ] {
        flavor_assign_random(kinds, flavors, &order, tval, rng, &[]);
    }
    let titles = scroll_titles(rng, &game_data.names);
    flavor_assign_random(kinds, flavors, &order, TV_SCROLL, rng, &titles);
    rng.rand_quick = false;

    for kind in kinds.iter_mut().filter(|kind| kind.name.is_some()) {
        if kind.flavor.is_none() && kind.kidx < u32::from(game_data.constants.ordinary_kind_max) {
            kind.aware = true;
        }
    }
}

/// Set all flavors as aware
/// Port of `src/obj-util.c:flavor_set_all_aware:252-266`.
pub fn flavor_set_all_aware(game_data: &mut crate::types::state::GameData) {
    for kind in game_data
        .object_kinds
        .records
        .iter_mut()
        .filter(|kind| kind.name.is_some() && kind.flavor.is_some())
    {
        kind.aware = true;
    }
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
    let Some(obj) = obj else {
        return 0;
    };
    active_curse_indices(obj).fold(obj.weight.max(0), |weight, index| {
        modify_weight_for_curse(game_data, index as i32, weight)
    })
}

/// Return the hit bonus for an object, including any of its curses.
/// Port of `src/obj-util.c:object_to_hit:296-310`.
pub fn object_to_hit(
    game_data: &crate::types::state::GameData,
    obj: Option<&crate::obj::types::Object>,
) -> i32 {
    curse_adjusted_bonus(game_data, obj, |obj| obj.to_h)
}

/// Return the damage bonus for an object, including any of its curses.
/// Port of `src/obj-util.c:object_to_dam:315-329`.
pub fn object_to_dam(
    game_data: &crate::types::state::GameData,
    obj: Option<&crate::obj::types::Object>,
) -> i32 {
    curse_adjusted_bonus(game_data, obj, |obj| obj.to_d)
}

/// Return the armor class bonus for an object, including any of its curses.
/// Port of `src/obj-util.c:object_to_ac:334-348`.
pub fn object_to_ac(
    game_data: &crate::types::state::GameData,
    obj: Option<&crate::obj::types::Object>,
) -> i32 {
    curse_adjusted_bonus(game_data, obj, |obj| obj.to_a)
}

/// Obtain the flags for an item
/// Port of `src/obj-util.c:object_flags:353-358`.
pub fn object_flags(
    obj: Option<&crate::obj::types::Object>,
    flags: &mut [crate::types::misc::Bitflag],
) {
    flag_wipe(flags, OF_SIZE);
    if let Some(obj) = obj {
        flag_copy(flags, &obj.flags, OF_SIZE);
    }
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
    object_flags(Some(obj), flags);
    if let Some(known) = known {
        flag_inter(flags, &known.flags, OF_SIZE);
    } else {
        flag_wipe(flags, OF_SIZE);
    }
    let Some(kind) = object_kind(game_data, obj) else {
        return;
    };
    if kind.aware {
        flag_union(flags, &kind.flags, OF_SIZE);
        if flag_has(&kind.kind_flags, KF_SIZE, KF_EASY_KNOW) {
            if let Some(ego) = obj
                .ego
                .and_then(|id| game_data.egos.records.get(id.0 as usize))
            {
                flag_union(flags, &ego.flags, OF_SIZE);
                flag_diff(flags, &ego.flags_off, OF_SIZE);
            }
        }
    }
}

/// Apply a tester function, skipping all non-objects and gold
/// Port of `src/obj-util.c:object_test:386-396`.
pub fn object_test(
    tester: Option<&dyn Fn(Option<&crate::obj::types::Object>) -> bool>,
    obj: Option<&crate::obj::types::Object>,
) -> bool {
    obj.is_some() && !tval_is_money(obj) && tester.is_none_or(|test| test(obj))
}

/// Looks if "inscrip" is present on the given object.
/// Port of `src/obj-util.c:check_for_inscrip:425-447`.
pub fn check_for_inscrip(
    game_state: &crate::types::state::GameState,
    obj: Option<&crate::obj::types::Object>,
    inscrip: Option<&std::ffi::CStr>,
) -> u32 {
    inscription_matches(game_state, obj, inscrip).count() as u32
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
    let mut matches = inscription_matches(game_state, obj, inscrip)
        .filter(|tail| tail.first().is_some_and(u8::is_ascii_digit));
    let Some(first) = matches.next() else {
        return 0;
    };
    if let Some(value) = ival {
        *value =
            first
                .iter()
                .take_while(|byte| byte.is_ascii_digit())
                .fold(0_i32, |acc, &digit| {
                    acc.saturating_mul(10)
                        .saturating_add(i32::from(digit - b'0'))
                });
    }
    1 + matches.count() as u32
}

/// Port of `src/obj-util.c:objkind_byid:508-512`.
pub fn objkind_byid(
    game_data: &mut crate::types::state::GameData,
    kidx: i32,
) -> Option<&mut crate::obj::types::ObjectKind> {
    game_data.object_kinds.records.get_mut(kidx as usize)
}

/// Return the a_idx of the artifact with the given name
/// Port of `src/obj-util.c:lookup_artifact_name:520-541`.
pub fn lookup_artifact_name<'a>(
    game_data: &'a mut crate::types::state::GameData,
    name: Option<&'a std::ffi::CStr>,
) -> Option<&'a crate::obj::types::Artifact> {
    let name = name?;
    let mut fallback = None;
    for (index, artifact) in game_data.artifacts.records.iter().enumerate() {
        let Some(candidate) = artifact.name.as_deref() else {
            continue;
        };
        if candidate == name {
            return Some(artifact);
        }
        if fallback.is_none() && name.to_bytes().len() >= 3 && my_stristr(candidate, name).is_some()
        {
            fallback = Some(index);
        }
    }
    fallback
        .filter(|&index| index > 0)
        .and_then(|index| game_data.artifacts.records.get(index))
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
    let kidx = lookup_kind(
        &game_data.object_kinds.records,
        messages,
        event_bus,
        tval,
        sval,
    )?
    .kidx;
    let name = name?;
    let possible_items = &game_data.egos.possible_items;
    game_data.egos.records.iter_mut().find(|ego| {
        if ego.name.as_deref() != Some(name) {
            return false;
        }
        let mut next = ego.poss_items;
        while let Some(item) = next.and_then(|id| possible_items.get(id.0)) {
            if item.kidx == kidx {
                return true;
            }
            next = item.next;
        }
        false
    })
}

/// Port of `src/obj-util.c:object_short_name:607-621`.
pub fn object_short_name(buf: &mut [u8], max: usize, name: Option<&std::ffi::CStr>) {
    let max = max.min(buf.len());
    if max == 0 {
        return;
    }
    let name = name.map_or(&[][..], CStr::to_bytes);
    let name = name.strip_prefix(b"& ").unwrap_or(name);
    let mut end = 0;
    for byte in name
        .iter()
        .copied()
        .filter(|&byte| byte != b'~')
        .take(max - 1)
    {
        buf[end] = byte;
        end += 1;
    }
    buf[end] = 0;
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
    depth.clamp(0, i32::from(u8::MAX)) as u8
}

/// Determine if an object has charges
/// Port of `src/obj-util.c:obj_has_charges:697-704`.
pub fn obj_has_charges(obj: Option<&crate::obj::types::Object>) -> bool {
    tval_can_have_charges(obj) && obj.is_some_and(|obj| obj.pval > 0)
}

/// Determine if an object is zappable
/// Port of `src/obj-util.c:obj_can_zap:709-716`.
pub fn obj_can_zap(
    rng: &mut crate::types::state::Rng,
    obj: Option<&crate::obj::types::Object>,
) -> bool {
    tval_can_have_timeout(obj)
        && obj.is_some_and(|obj| number_charging(rng, Some(obj)) < i32::from(obj.number))
}

/// Can only take off non-cursed items
/// Port of `src/obj-util.c:obj_can_takeoff:794-797`.
pub fn obj_can_takeoff(
    game_data: &crate::types::state::GameData,
    obj: Option<&crate::obj::types::Object>,
) -> bool {
    obj.is_some() && !obj_has_flag(game_data, obj, OF_STICKY)
}

/// Can only fire an item with the right tval
/// Port of `src/obj-util.c:obj_can_fire:816-819`.
pub fn obj_can_fire(
    player: &crate::player::types::Player,
    obj: Option<&crate::obj::types::Object>,
) -> bool {
    obj.is_some_and(|obj| i32::from(obj.tval) == player.state.ammo_tval)
}

/// Determine if an object is designed for throwing
/// Port of `src/obj-util.c:obj_is_throwing:824-827`.
pub fn obj_is_throwing(obj: Option<&crate::obj::types::Object>) -> bool {
    obj.is_some_and(|obj| flag_has(&obj.flags, OF_SIZE, OF_THROWING))
}

/// Can has inscrip pls
/// Port of `src/obj-util.c:obj_has_inscrip:841-844`.
pub fn obj_has_inscrip(obj: Option<&crate::obj::types::Object>) -> bool {
    obj.is_some_and(|obj| obj.note != 0)
}

/// Port of `src/obj-util.c:obj_has_flag:846-865`.
pub fn obj_has_flag(
    game_data: &crate::types::state::GameData,
    obj: Option<&crate::obj::types::Object>,
    flag: i32,
) -> bool {
    obj.is_some_and(|obj| {
        flag_has(&obj.flags, OF_SIZE, flag)
            || active_curse_templates(game_data, obj)
                .any(|template| flag_has(&template.flags, OF_SIZE, flag))
    })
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
    let (Some(source), Some(dest)) = (source, dest) else {
        return;
    };
    let count = i32::from(source.number);
    // Existing stacks can exchange charges in either direction.
    if count == 0 || (dest_new && amt <= 0) {
        return;
    }
    if tval_can_have_charges(Some(source)) {
        let change = (i32::from(source.pval) * amt / count) as i16;
        dest.pval = if dest_new {
            change
        } else {
            dest.pval.wrapping_add(change)
        };
        if amt < count {
            source.pval = source.pval.wrapping_sub(change);
        }
    }
    if tval_can_have_timeout(Some(source)) {
        let charge_time = randcalc(rng, source.time, 0, Aspect::AVERAGE);
        let from_source = i32::from(source.timeout).min(charge_time * amt);
        if dest_new {
            dest.timeout = from_source as i16;
            if amt < count {
                source.timeout = source.timeout.wrapping_sub(dest.timeout);
            }
        } else {
            let room = charge_time * (i32::from(dest.number) + amt) - i32::from(dest.timeout);
            if room > 0 {
                let change = room.min(from_source) as i16;
                dest.timeout = dest.timeout.wrapping_add(change);
                if amt < count {
                    source.timeout = source.timeout.wrapping_sub(change);
                }
            }
        }
    }
}

/// Number of items (usually rods) charging
/// Port of `src/obj-util.c:number_charging:1020-1039`.
pub fn number_charging(
    rng: &mut crate::types::state::Rng,
    obj: Option<&crate::obj::types::Object>,
) -> i32 {
    let Some(obj) = obj else {
        return 0;
    };
    let charge_time = randcalc(rng, obj.time, 0, Aspect::AVERAGE);
    if charge_time <= 0 || obj.timeout <= 0 {
        return 0;
    }
    let charging = 1 + (i32::from(obj.timeout) - 1) / charge_time;
    charging.min(i32::from(obj.number))
}

/// Allow a stack of charging objects to charge by one unit per charging object
/// Return true if something recharged
/// Port of `src/obj-util.c:recharge_timeout:1045-1067`.
pub fn recharge_timeout(
    rng: &mut crate::types::state::Rng,
    obj: Option<&mut crate::obj::types::Object>,
) -> bool {
    let Some(obj) = obj else {
        return false;
    };
    let before = number_charging(rng, Some(obj));
    if before == 0 {
        return false;
    }
    obj.timeout -= (before as i16).min(obj.timeout);
    number_charging(rng, Some(obj)) < before
}

use crate::base::form::strnfmt;
use crate::game::message::msgt;
use crate::list::object_flags::{OF_NO_FUEL, OF_TAKES_FUEL};
use crate::obj::tval::{
    tval_can_have_failure, tval_is_ammo, tval_is_fuel, tval_is_light, tval_is_melee_weapon,
    tval_is_rod, tval_is_useable, tval_is_wand, tval_is_wearable,
};
use crate::player::types::SKILL_DEVICE;
use crate::types::state::VariadicArg;

// src/obj-desc.h:object_desc_mode:25-51.
const ODESC_FULL: u32 = 0x03;
const ODESC_PREFIX: u32 = 0x40;

fn object_effect_id(game_data: &GameData, obj: &Object) -> Option<EffectId> {
    match obj.activation {
        Some(id) => game_data.activations.records.get(id.0 as usize)?.effect,
        None => obj.effect,
    }
}

fn append_message_bytes(buf: &mut [u8], end: &mut usize, text: &[u8]) {
    let count = text.len().min(buf.len() - 1 - *end);
    buf[*end..*end + count].copy_from_slice(&text[..count]);
    *end += count;
    buf[*end] = 0;
}

fn read_message_buffer(buf: &[u8]) -> &CStr {
    CStr::from_bytes_until_nul(buf).unwrap_or(c"")
}

fn upkeep_for_artifact<'a>(
    upkeep: &'a [ArtifactUpkeep],
    art: Option<&Artifact>,
) -> Option<&'a ArtifactUpkeep> {
    let id = art?.aidx;
    upkeep.get(id as usize).filter(|entry| entry.aidx == id)
}

fn upkeep_for_artifact_mut<'a>(
    upkeep: &'a mut [ArtifactUpkeep],
    art: Option<&Artifact>,
) -> Option<&'a mut ArtifactUpkeep> {
    let id = art?.aidx;
    upkeep.get_mut(id as usize).filter(|entry| entry.aidx == id)
}

/// Return true if the item is unknown (has yet to be seen by the player).
/// Port of `src/obj-util.c:is_unknown:402-419`.
pub fn is_unknown(obj: Option<&Object>, unseen: &mut dyn FnMut(Loc) -> bool) -> bool {
    obj.is_some_and(|obj| unseen(obj.grid))
}

/// Sort comparator for objects
/// -1 if o1 should be first
/// 1 if o2 should be first
/// 0 if it doesn't matter
///
/// The sort order is designed with the "list items" command in mind.
/// Port of `src/obj-util.c:compare_items:646-674`.
pub fn compare_items(
    game_data: &GameData,
    o1: Option<&Object>,
    o2: Option<&Object>,
    known1: Option<&Object>,
    known2: Option<&Object>,
    unseen: &mut dyn FnMut(Loc) -> bool,
) -> i32 {
    let (Some(first), Some(second)) = (o1, o2) else {
        return o1.is_none().cmp(&o2.is_none()) as i32;
    };
    let unseen1 = is_unknown(o1, unseen);
    let unseen2 = is_unknown(o2, unseen);
    if unseen1 || unseen2 {
        return unseen1.cmp(&unseen2) as i32;
    }

    let types = (first.tval, first.sval).cmp(&(second.tval, second.sval));
    let artifact1 = obj_is_known_artifact(o1, known1);
    let artifact2 = obj_is_known_artifact(o2, known2);
    if artifact1 || artifact2 {
        return artifact2.cmp(&artifact1).then(types) as i32;
    }

    let kind1 = object_kind(game_data, first);
    let kind2 = object_kind(game_data, second);
    let aware1 = kind1.is_some_and(|kind| kind.aware);
    let aware2 = kind2.is_some_and(|kind| kind.aware);
    if !aware1 || !aware2 {
        return aware1.cmp(&aware2).then(types) as i32;
    }
    let worthless1 = kind1.is_some_and(|kind| kind.cost == 0);
    let worthless2 = kind2.is_some_and(|kind| kind.cost == 0);
    worthless1.cmp(&worthless2).then(types) as i32
}

/// Determine if an object is activatable
/// Port of `src/obj-util.c:obj_is_activatable:721-725`.
pub fn obj_is_activatable(game_data: &GameData, obj: Option<&Object>) -> bool {
    tval_is_wearable(obj) && obj.is_some_and(|obj| object_effect_id(game_data, obj).is_some())
}

/// Determine if an object can be activated now
/// Port of `src/obj-util.c:obj_can_activate:730-738`.
pub fn obj_can_activate(game_data: &GameData, obj: Option<&Object>) -> bool {
    obj_is_activatable(game_data, obj) && obj.is_some_and(|obj| obj.timeout == 0)
}

/// Check if an object can be used to refuel other objects.
/// Port of `src/obj-util.c:obj_can_refill:743-760`.
pub fn obj_can_refill(light: Option<&Object>, obj: Option<&Object>) -> bool {
    let (Some(light), Some(candidate)) = (light, obj) else {
        return false;
    };
    if flag_has(&candidate.flags, OF_SIZE, OF_NO_FUEL)
        || !flag_has(&light.flags, OF_SIZE, OF_TAKES_FUEL)
    {
        return false;
    }
    tval_is_fuel(obj)
        || (tval_is_light(obj)
            && flag_has(&candidate.flags, OF_SIZE, OF_TAKES_FUEL)
            && candidate.timeout > 0)
}

/// Port of `src/obj-util.c:obj_kind_can_browse:762-773`.
pub fn obj_kind_can_browse(
    game_data: &GameData,
    player: &Player,
    kind: Option<&ObjectKind>,
) -> bool {
    let Some(kind) = kind else {
        return false;
    };
    let Some(class) = player
        .r#class
        .and_then(|id| game_data.classes.records.get(id.0 as usize))
    else {
        return false;
    };
    class
        .magic
        .books
        .iter()
        .take(class.magic.num_books.max(0) as usize)
        .any(|book| (book.tval, book.sval) == (kind.tval, kind.sval))
}

/// Port of `src/obj-util.c:obj_can_browse:775-778`.
pub fn obj_can_browse(game_data: &GameData, player: &Player, obj: Option<&Object>) -> bool {
    let kind = obj.and_then(|obj| object_kind(game_data, obj));
    obj_kind_can_browse(game_data, player, kind)
}

/// Port of `src/obj-util.c:obj_can_cast_from:780-784`.
pub fn obj_can_cast_from(
    game_data: &GameData,
    player: &Player,
    obj: Option<&Object>,
    has_castable_spell: &dyn Fn(&Object) -> bool,
) -> bool {
    obj_can_browse(game_data, player, obj) && obj.is_some_and(has_castable_spell)
}

/// Port of `src/obj-util.c:obj_can_study:786-790`.
pub fn obj_can_study(
    game_data: &GameData,
    player: &Player,
    obj: Option<&Object>,
    has_studiable_spell: &dyn Fn(&Object) -> bool,
) -> bool {
    obj_can_browse(game_data, player, obj) && obj.is_some_and(has_studiable_spell)
}

/// Can only throw an item that is not equipped or the equipped weapon if it
/// can be taken off.
/// Port of `src/obj-util.c:obj_can_throw:803-807`.
pub fn obj_can_throw(game_data: &GameData, obj: Option<&Object>, equipped: bool) -> bool {
    obj.is_some() && (!equipped || (tval_is_melee_weapon(obj) && obj_can_takeoff(game_data, obj)))
}

/// Can only put on wieldable items
/// Port of `src/obj-util.c:obj_can_wear:810-813`.
pub fn obj_can_wear(obj: Option<&Object>, wield_slot: &dyn Fn(&Object) -> Option<usize>) -> bool {
    obj.and_then(wield_slot).is_some()
}

/// Determine if an object is a known artifact
/// Port of `src/obj-util.c:obj_is_known_artifact:832-838`.
pub fn obj_is_known_artifact(obj: Option<&Object>, known: Option<&Object>) -> bool {
    obj.is_some_and(|obj| obj.artifact.is_some())
        && known.is_some_and(|known| known.artifact.is_some())
}

/// Port of `src/obj-util.c:obj_is_useable:867-879`.
pub fn obj_is_useable(game_data: &GameData, player: &Player, obj: Option<&Object>) -> bool {
    tval_is_useable(obj)
        || obj.is_some_and(|obj| object_effect_id(game_data, obj).is_some())
        || (tval_is_ammo(obj) && obj_can_fire(player, obj))
}

/// Return an object's effect.
/// Port of `src/obj-util.c:object_effect:886-894`.
pub fn object_effect<'a>(
    game_data: &'a GameData,
    effect_store: &'a EffectStore,
    obj: Option<&Object>,
) -> Option<(&'a EffectStore, EffectId)> {
    let obj = obj?;
    let id = object_effect_id(game_data, obj)?;
    let owner = if obj.activation.is_some() {
        &game_data.activations.effects
    } else {
        effect_store
    };
    Some((owner, id))
}

/// Does the given object need to be aimed?
/// Port of `src/obj-util.c:obj_needs_aim:899-908`.
pub fn obj_needs_aim(
    game_data: &GameData,
    effect_store: &EffectStore,
    obj: Option<&Object>,
) -> bool {
    object_effect(game_data, effect_store, obj)
        .is_some_and(|(owner, id)| effect_aim(owner, Some(id)))
        || tval_is_ammo(obj)
        || tval_is_wand(obj)
        || (tval_is_rod(obj)
            && obj.is_some_and(|obj| !object_kind(game_data, obj).is_some_and(|kind| kind.aware)))
}

/// Can the object fail if used?
/// Port of `src/obj-util.c:obj_can_fail:913-919`.
pub fn obj_can_fail(o: Option<&Object>, wield_slot: &dyn Fn(&Object) -> Option<usize>) -> bool {
    tval_can_have_failure(o) || obj_can_wear(o, wield_slot)
}

/// Failure rate for magic devices.
/// This has been rewritten for 4.2.3 following the discussions in the thread
/// https://angband.live/forums/forum/angband/development/9911-please-help-md-negative-value
/// It uses a scaled, shifted version of the sigmoid function x/(1+|x|), namely
/// 380 - 370(x/(5+|x|)), where x is 2 * (device skill - device level) + 1,
/// to give fail rates out of 1000.
/// Port of `src/obj-util.c:get_use_device_chance:930-948`.
pub fn get_use_device_chance(game_data: &GameData, player: &Player, obj: Option<&Object>) -> i32 {
    let Some(obj) = obj else {
        return 0;
    };
    let level = obj
        .artifact
        .and_then(|id| game_data.artifacts.records.get(id.0 as usize))
        .map(|record| record.level)
        .or_else(|| {
            obj.activation
                .and_then(|id| game_data.activations.records.get(id.0 as usize))
                .map(|record| record.level)
        })
        .or_else(|| object_kind(game_data, obj).map(|kind| kind.level))
        .unwrap_or(0);
    let x = 2 * (i64::from(player.state.skills[SKILL_DEVICE]) - i64::from(level)) + 1;
    (380 - 370 * x / (5 + x.abs())) as i32
}

/// Verify the choice of an item.
///
/// The item can be negative to mean "item on floor".
/// Port of `src/obj-util.c:verify_object:1074-1089`.
pub fn verify_object(
    prompt: Option<&CStr>,
    obj: Option<&Object>,
    p: Option<&Player>,
    describe: &mut dyn FnMut(&mut [u8], Option<&Object>, u32, Option<&Player>) -> usize,
    confirm: &mut dyn FnMut(&CStr) -> bool,
) -> bool {
    let mut name = [0; 80];
    describe(&mut name, obj, ODESC_PREFIX | ODESC_FULL, p);
    let mut output = [0; 160];
    strnfmt(
        &mut output,
        160,
        Some(c"%s %s? "),
        &[
            VariadicArg::Text(prompt.unwrap_or(c"").to_owned()),
            VariadicArg::Text(read_message_buffer(&name).to_owned()),
        ],
    );
    confirm(read_message_buffer(&output))
}

/// Print a message from a string, customised to include details about an object
/// Port of `src/obj-util.c:print_custom_message:1118-1185`.
pub fn print_custom_message(
    player: &Player,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    obj: Option<&Object>,
    string: Option<&CStr>,
    msg_type: i32,
    p: Option<&Player>,
    describe: &mut dyn FnMut(&mut [u8], Option<&Object>, u32, Option<&Player>) -> usize,
    kind_name: &mut dyn FnMut(&mut [u8], &Object),
) {
    if let Some(text) = format_custom_message(obj, string, p, describe, kind_name) {
        msgt(
            player,
            messages,
            event_bus,
            msg_type as u32,
            Some(c"%s"),
            &[VariadicArg::Text(text)],
        );
    }
}

/// Expand the object-specific substitutions in a custom message.
pub(crate) fn format_custom_message(
    obj: Option<&Object>,
    string: Option<&CStr>,
    p: Option<&Player>,
    describe: &mut dyn FnMut(&mut [u8], Option<&Object>, u32, Option<&Player>) -> usize,
    kind_name: &mut dyn FnMut(&mut [u8], &Object),
) -> Option<std::ffi::CString> {
    let mut rest = string?.to_bytes();
    let mut buf = [0; 1024];
    let mut end = 0;
    while let Some(open) = rest.iter().position(|&byte| byte == b'{') {
        append_message_bytes(&mut buf, &mut end, &rest[..open]);
        let tag = &rest[open + 1..];
        let length = tag
            .iter()
            .take_while(|byte| byte.is_ascii_alphabetic())
            .count();
        if tag.get(length) != Some(&b'}') {
            rest = tag;
            continue;
        }
        rest = &tag[length + 1..];
        let tag = &tag[..length];
        // The pinned name expansion writes from the start of the buffer.
        // Kind expansion and the other substitutions append at the cursor.
        if tag.starts_with(b"name") {
            if obj.is_some() {
                let added = describe(&mut buf, obj, ODESC_PREFIX, p);
                end = end.saturating_add(added).min(buf.len() - 1);
            } else {
                append_message_bytes(&mut buf, &mut end, b"hands");
            }
        } else if tag.starts_with(b"kind") {
            if let Some(obj) = obj {
                kind_name(&mut buf[end..], obj);
                buf[1023] = 0;
                end += read_message_buffer(&buf[end..]).to_bytes().len();
            } else {
                append_message_bytes(&mut buf, &mut end, b"hands");
            }
        } else if tag.starts_with(b"s") {
            if obj.is_some_and(|obj| obj.number == 1) {
                append_message_bytes(&mut buf, &mut end, b"s");
            }
        } else if tag.starts_with(b"is") {
            let verb = if obj.is_none_or(|obj| obj.number > 1) {
                b"are".as_slice()
            } else {
                b"is"
            };
            append_message_bytes(&mut buf, &mut end, verb);
        }
    }
    append_message_bytes(&mut buf, &mut end, rest);
    Some(read_message_buffer(&buf).to_owned())
}

/// Return if the given artifact has been created.
/// Port of `src/obj-util.c:is_artifact_created:1190-1194`.
pub fn is_artifact_created(artifact_upkeep: &[ArtifactUpkeep], art: Option<&Artifact>) -> bool {
    upkeep_for_artifact(artifact_upkeep, art).is_some_and(|entry| entry.created)
}

/// Set whether the given artifact has been created or not.
/// Port of `src/obj-util.c:mark_artifact_created:1217-1221`.
pub fn mark_artifact_created(
    artifact_upkeep: &mut [ArtifactUpkeep],
    art: Option<&Artifact>,
    created: bool,
) {
    if let Some(entry) = upkeep_for_artifact_mut(artifact_upkeep, art) {
        entry.created = created;
    }
}

/// Return if the given artifact has been seen.
/// Port of `src/obj-util.c:is_artifact_seen:1199-1203`.
pub fn is_artifact_seen(artifact_upkeep: &[ArtifactUpkeep], art: Option<&Artifact>) -> bool {
    upkeep_for_artifact(artifact_upkeep, art).is_some_and(|entry| entry.seen)
}

/// Set whether the given artifact has been created or not.
/// Port of `src/obj-util.c:mark_artifact_seen:1226-1230`.
pub fn mark_artifact_seen(
    artifact_upkeep: &mut [ArtifactUpkeep],
    art: Option<&Artifact>,
    seen: bool,
) {
    if let Some(entry) = upkeep_for_artifact_mut(artifact_upkeep, art) {
        entry.seen = seen;
    }
}

/// Return if the given artifact has ever been seen.
/// Port of `src/obj-util.c:is_artifact_everseen:1208-1212`.
pub fn is_artifact_everseen(artifact_upkeep: &[ArtifactUpkeep], art: Option<&Artifact>) -> bool {
    upkeep_for_artifact(artifact_upkeep, art).is_some_and(|entry| entry.everseen)
}

/// Set whether the given artifact has been seen or not.
/// Port of `src/obj-util.c:mark_artifact_everseen:1235-1239`.
pub fn mark_artifact_everseen(
    artifact_upkeep: &mut [ArtifactUpkeep],
    art: Option<&Artifact>,
    seen: bool,
) {
    if let Some(entry) = upkeep_for_artifact_mut(artifact_upkeep, art) {
        entry.everseen = seen;
    }
}

// BEGIN GENERATED SIGNATURE STUBS

/// Port of `src/obj-util.h:item_test:39-39`.
pub fn item_test(
    tester: Option<&dyn Fn(Option<&crate::obj::types::Object>) -> bool>,
    item: i32,
) -> bool {
    todo!()
}
// END GENERATED SIGNATURE STUBS
