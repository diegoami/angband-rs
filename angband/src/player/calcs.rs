#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::bitflag::{flag_has, flag_on, flag_union};
use crate::cave::view::update_view;
use crate::game::event::{event_signal, event_signal_point};
use crate::game::message::msg;
use crate::game::world::is_daytime;
use crate::list::elements::{ELEM_DARK, ELEM_HOLY_ORB, ELEM_NETHER};
use crate::list::equip_slots::{EQUIP_AMULET, EQUIP_BOW, EQUIP_LIGHT, EQUIP_RING, EQUIP_WEAPON};
use crate::list::kind_flags::{KF_SHOOTS_ARROWS, KF_SHOOTS_BOLTS, KF_SHOOTS_SHOTS};
use crate::list::object_flags::{
    OF_AFRAID, OF_BLESSED, OF_DIG_1, OF_DIG_2, OF_DIG_3, OF_LIGHT_2, OF_LIGHT_3, OF_NO_FUEL,
    OF_SEE_INVIS, OF_TELEPATHY,
};
use crate::list::object_modifiers::{
    OBJ_MOD_BLOWS, OBJ_MOD_DAM_RED, OBJ_MOD_INFRA, OBJ_MOD_LIGHT, OBJ_MOD_MIGHT, OBJ_MOD_MOVES,
    OBJ_MOD_SEARCH, OBJ_MOD_SHOTS, OBJ_MOD_SPEED, OBJ_MOD_STEALTH, OBJ_MOD_TUNNEL,
};
use crate::list::options::OPT_BIRTH_PERCENT_DAMAGE;
use crate::list::player_flags::{PF_BLESS_WEAPON, PF_EVIL, PF_FAST_SHOT, PF_NO_MANA, PF_UNLIGHT};
use crate::list::player_timed::{
    TMD_AMNESIA, TMD_ATT_VAMP, TMD_BLESSED, TMD_BLIND, TMD_BLOODLUST, TMD_CONFUSED, TMD_COUNT,
    TMD_FAST, TMD_FASTCAST, TMD_FOOD, TMD_HERO, TMD_IMAGE, TMD_INVULN, TMD_POISONED, TMD_SHERO,
    TMD_SHIELD, TMD_SINFRA, TMD_SLOW, TMD_SPRINT, TMD_STEALTH, TMD_STONESKIN, TMD_STUN, TMD_TERROR,
};
use crate::list::stats::{STAT_CON, STAT_DEX, STAT_INT, STAT_STR, STAT_WIS};
use crate::list::tvals::{TV_ARROW, TV_BOLT, TV_HAFTED, TV_SHOT};
use crate::mon::msg::{show_monster_messages, PN_MON_MESSAGE};
use crate::mon::util::update_monsters;
use crate::obj::gear::{
    combine_pack, equipped_item_by_slot_name, gear_insert_end, object_is_equipped, object_slot,
    pack_slots_used, preferred_quiver_slot, slot_by_name, slot_object, slot_type_is,
};
use crate::obj::ignore::{ignore_drop, ConfirmDrop, PN_IGNORE};
use crate::obj::knowledge::object_flavor_is_aware;
use crate::obj::pile::object_split;
use crate::obj::power::object_value;
use crate::obj::tval::{tval_is_ammo, tval_is_digger, tval_is_light};
use crate::obj::types::{ElementInfo, Object, ELEM_MAX, KF_SIZE, OF_SIZE};
use crate::obj::util::{obj_can_browse, object_flags, object_flags_known, object_weight_one};
use crate::player::spell::class_magic_realms;
use crate::player::timed::player_timed_grade_eq;
use crate::player::types::{
    ClassSpell, EquipSlot, Player, PlayerBody, PlayerClass, PlayerShape, PlayerState, PlayerUpkeep,
    PF_SIZE, SKILL_DEVICE, SKILL_DIGGING, SKILL_DISARM_MAGIC, SKILL_DISARM_PHYS, SKILL_SAVE,
    SKILL_SEARCH, SKILL_STEALTH, SKILL_TO_HIT_MELEE,
};
use crate::player::util::{modify_stat_value, player_resting_count};
use crate::player::{player_flags, player_flags_timed};
use crate::types::event::{GameEventType, EVENT_END, EVENT_MAP, EVENT_PLAYERMOVED};
use crate::types::misc::{MonsterId, MonsterRaceId, ObjectId, ObjectKindId, ObjectRef};
use crate::types::slots;
use crate::types::state::{
    CommandQueue, EventBus, GameData, GameState, Messages, Rng, VariadicArg,
};

/// Write the five digging chances out of 1600 in terrain order.
/// Port of `src/player-calcs.c:calc_digging_chances:1651-1665`.
pub fn calc_digging_chances(state: &PlayerState, chances: &mut [i32]) {
    let skill = state.skills[SKILL_DIGGING];
    // Rubble, magma, quartz, granite, and doors (player.h:106-112).
    let values = [
        skill * 8,
        (skill - 10) * 4,
        (skill - 20) * 2,
        skill - 40,
        (skill * 4 - 119) / 3,
    ];
    chances[..values.len()].copy_from_slice(&values.map(|value| value.max(0)));
}

/// Calculate the unlocking chance before the caller rolls a percentage.
/// Port of `src/player-calcs.c:calc_unlocking_chance:1676-1690`.
pub fn calc_unlocking_chance(p: Option<&Player>, lock_power: i32, lock_unseen: bool) -> i32 {
    let player = p.expect("unlocking requires a player");
    let timed = |effect: i32| {
        player
            .timed
            .get(effect as usize)
            .is_some_and(|&duration| duration != 0)
    };
    let mut skill = i64::from(player.state.skills[SKILL_DISARM_PHYS]);
    if lock_unseen || timed(TMD_BLIND) {
        skill /= 10;
    }
    if timed(TMD_CONFUSED) || timed(TMD_IMAGE) {
        skill /= 10;
    }
    (skill - 4 * i64::from(lock_power)).clamp(2, i64::from(i32::MAX)) as i32
}

#[test]
fn unlocking_chance_matches_the_pinned_visibility_and_status_penalties() {
    let mut player = Player::default();
    player.timed.resize(TMD_COUNT, 0);

    // From the pinned C routine. Each pair of conditions applies one penalty.
    for (skill, power, unseen, blind, confused, image, expected) in [
        (71, 7, false, false, false, false, 43),
        (183, 1, true, false, false, false, 14),
        (183, 1, true, true, false, false, 14),
        (183, 1, false, false, true, true, 14),
        (183, 1, false, false, true, false, 14),
        (183, 1, false, false, false, true, 14),
        (491, 0, false, true, true, false, 4),
        (491, 1, true, false, false, true, 2),
        (4, 9, false, false, false, false, 2),
        (435, 0, false, false, false, false, 435),
        (-15, 0, false, true, true, true, 2),
    ] {
        player.state.skills[SKILL_DISARM_PHYS] = skill;
        player.timed[TMD_BLIND as usize] = i16::from(blind);
        player.timed[TMD_CONFUSED as usize] = i16::from(confused);
        player.timed[TMD_IMAGE as usize] = i16::from(image);
        assert_eq!(
            calc_unlocking_chance(Some(&player), power, unseen),
            expected
        );
    }
}

// Strength and dexterity adjustments by stat index (player-calcs.c:548-634).
const ADJ_STR_BLOW: [i32; 38] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 20, 30, 40, 50, 60, 70, 80, 90, 100, 110,
    120, 130, 140, 150, 160, 170, 180, 190, 200, 210, 220, 230, 240,
];
const ADJ_DEX_BLOW: [usize; 38] = [
    0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 8, 9, 9,
    9, 10, 10, 11, 11, 11,
];

// Energy per blow at each adjusted strength and dexterity (player-calcs.c:889-932).
const BLOWS_TABLE: [[i32; 12]; 12] = [
    [100, 100, 95, 85, 75, 60, 50, 42, 35, 30, 25, 23],
    [100, 95, 85, 75, 60, 50, 42, 35, 30, 25, 23, 21],
    [95, 85, 75, 60, 50, 42, 35, 30, 26, 23, 21, 20],
    [85, 75, 60, 50, 42, 36, 32, 28, 25, 22, 20, 19],
    [75, 60, 50, 42, 36, 33, 28, 25, 23, 21, 19, 18],
    [60, 50, 42, 36, 33, 30, 27, 24, 22, 21, 19, 17],
    [50, 42, 36, 33, 30, 27, 25, 23, 21, 20, 18, 17],
    [42, 36, 33, 30, 28, 26, 24, 22, 20, 19, 18, 17],
    [36, 33, 30, 28, 26, 24, 22, 21, 20, 19, 17, 16],
    [35, 32, 29, 26, 24, 22, 21, 20, 19, 18, 17, 16],
    [34, 30, 27, 25, 23, 22, 21, 20, 19, 18, 17, 16],
    [33, 29, 26, 24, 22, 21, 20, 19, 18, 17, 16, 15],
];

/// Calculate hundredths of an attack per turn for a weapon and player state.
/// Port of `src/player-calcs.c:calc_blows:1703-1735`.
pub fn calc_blows(
    game_data: &GameData,
    p: &Player,
    obj: Option<&Object>,
    state: &PlayerState,
    extra_blows: i32,
) -> i32 {
    let class_id = p.r#class.expect("attack rate requires a player class");
    let class = &game_data.classes.records[class_id.0 as usize];
    let weight = i32::from(object_weight_one(game_data, obj)).max(class.min_weight);
    let strength = ADJ_STR_BLOW[state.stat_ind[STAT_STR as usize] as usize];
    let str_index = (strength * class.att_multiply / weight).min(11) as usize;
    let dex_index = ADJ_DEX_BLOW[state.stat_ind[STAT_DEX as usize] as usize].min(11);
    let blow_energy = BLOWS_TABLE[str_index][dex_index];
    let blows = (10_000 / blow_energy).min(100 * class.max_attacks);
    let minimum = if p.opts.opt[OPT_BIRTH_PERCENT_DAMAGE as usize] {
        200
    } else {
        100
    };
    (blows + 100 * extra_blows).max(minimum)
}

// src/player-calcs.c:adj_int_dev:45-85.
const ADJ_INT_DEV: [i32; 38] = [
    0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 3, 3, 3, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9,
    10, 10, 11, 11, 12, 13,
];

// src/player-calcs.c:adj_wis_sav:90-130.
const ADJ_WIS_SAV: [i32; 38] = [
    0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 3, 3, 3, 3, 3, 4, 4, 5, 5, 6, 7, 8, 9, 10, 11, 12,
    13, 14, 15, 16, 17, 18, 19,
];

// src/player-calcs.c:adj_dex_dis:136-176.
const ADJ_DEX_DIS: [i32; 38] = [
    0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 3, 3, 3, 4, 4, 5, 6, 7, 8, 9, 10, 10, 11, 12, 13,
    14, 15, 16, 17, 18, 19, 19, 19,
];

// src/player-calcs.c:adj_int_dis:182-222.
const ADJ_INT_DIS: [i32; 38] = [
    0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 3, 3, 3, 4, 4, 5, 6, 7, 8, 9, 10, 10, 11, 12, 13,
    14, 15, 16, 17, 18, 19, 19, 19,
];

// src/player-calcs.c:adj_dex_ta:227-267.
const ADJ_DEX_TA: [i32; 38] = [
    -4, -3, -2, -1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 2, 2, 2, 2, 2, 3, 3, 3, 4, 5, 6, 7, 8, 9, 9,
    10, 11, 12, 13, 14, 15, 15, 15,
];

// Dexterity protection from theft and falling (src/player-calcs.c:640-680).
pub(crate) const ADJ_DEX_SAFE: [i32; 38] = [
    0, 1, 2, 3, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 15, 15, 20, 25, 30, 35, 40, 45, 50, 60,
    70, 80, 90, 100, 100, 100, 100, 100, 100, 100, 100,
];

#[test]
fn dexterity_protection_matches_the_pinned_table() {
    let rows = include_str!("../../../parity/tests/fixtures/dexterity-safety.tsv")
        .lines()
        .skip(1);
    assert_eq!(rows.clone().count(), ADJ_DEX_SAFE.len());
    for (index, row) in rows.enumerate() {
        let (expected_index, value) = row.split_once('\t').unwrap();
        assert_eq!(index, expected_index.parse().unwrap());
        assert_eq!(
            ADJ_DEX_SAFE[index],
            value.parse().unwrap(),
            "dexterity index {index}"
        );
    }
}

// src/player-calcs.c:adj_str_td:272-312.
pub(super) const ADJ_STR_TD: [i32; 38] = [
    -2, -2, -1, -1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 2, 2, 3, 3, 3, 3, 3, 4, 5, 5, 6, 7, 8, 9, 10,
    11, 12, 13, 14, 15, 16, 18, 20,
];

// src/player-calcs.c:adj_dex_th:318-358.
pub(crate) const ADJ_DEX_TH: [i32; 38] = [
    -3, -2, -2, -1, -1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 3, 3, 3, 3, 3, 4, 4, 4, 4, 5, 6, 7, 8, 9, 9,
    10, 11, 12, 13, 14, 15, 15, 15,
];

// src/player-calcs.c:adj_str_th:364-404.
const ADJ_STR_TH: [i32; 38] = [
    -3, -2, -1, -1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 2, 3, 4, 5, 6, 7, 8, 9,
    10, 11, 12, 13, 14, 15, 15, 15,
];

// src/player-calcs.c:adj_str_wgt:410-450.
const ADJ_STR_WGT: [i32; 38] = [
    5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 22, 24, 26, 28, 30, 30, 30, 30, 30,
    30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30,
];

// src/player-calcs.c:adj_str_hold:456-496.
const ADJ_STR_HOLD: [i32; 38] = [
    4, 5, 6, 7, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30, 30, 35, 40, 45, 50, 55, 60, 65, 70,
    80, 80, 80, 80, 80, 90, 90, 90, 90, 90, 100, 100, 100,
];

// src/player-calcs.c:adj_str_dig:502-542.
const ADJ_STR_DIG: [i32; 38] = [
    0, 0, 1, 2, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 10, 12, 15, 20, 25, 30, 35, 40, 45, 50, 55, 60,
    65, 70, 75, 80, 85, 90, 95, 100, 100, 100,
];

// src/player-calcs.c:adj_mag_mana:819-859.
const ADJ_MAG_MANA: [i32; 38] = [
    0, 10, 20, 30, 40, 50, 60, 70, 80, 90, 100, 110, 120, 130, 140, 150, 160, 170, 180, 190, 200,
    225, 250, 300, 350, 400, 450, 500, 550, 600, 650, 700, 750, 800, 800, 800, 800, 800,
];

// Pinned src/player-calcs.c:adj_con_mhp.
const ADJ_CON_MHP: [i32; 38] = [
    -250, -150, -100, -75, -50, -25, -10, -5, 0, 5, 10, 25, 50, 75, 100, 150, 175, 200, 225, 250,
    275, 300, 350, 400, 450, 500, 550, 600, 650, 700, 750, 800, 900, 1000, 1100, 1250, 1250, 1250,
];

// Pinned src/player-calcs.c:adj_mag_study.
const ADJ_MAG_STUDY: [i32; 38] = [
    0, 0, 10, 20, 30, 40, 50, 60, 70, 80, 85, 90, 95, 100, 105, 110, 115, 120, 130, 140, 150, 160,
    170, 180, 190, 200, 210, 220, 230, 240, 250, 250, 250, 250, 250, 250, 250, 250,
];

// Upkeep masks from src/player-calcs.h.
pub(crate) const PN_COMBINE: u32 = 0x0000_0001;
pub(crate) const PU_BONUS: u32 = 0x00000001;
const PU_TORCH: u32 = 0x00000002;
pub(crate) const PU_HP: u32 = 0x00000004;
const PU_MANA: u32 = 0x00000008;
pub(crate) const PU_SPELLS: u32 = 0x00000010;
const PU_UPDATE_VIEW: u32 = 0x00000020;
const PU_MONSTERS: u32 = 0x00000040;
const PU_DISTANCE: u32 = 0x00000080;
const PU_PANEL: u32 = 0x00000100;
pub(crate) const PU_INVEN: u32 = 0x00000200;
const PR_MISC: u32 = 0x00000001;
const PR_TITLE: u32 = 0x00000002;
const PR_LEV: u32 = 0x00000004;
const PR_EXP: u32 = 0x00000008;
const PR_STATS: u32 = 0x00000010;
const PR_ARMOR: u32 = 0x00000020;
const PR_HP: u32 = 0x00000040;
const PR_MANA: u32 = 0x00000080;
const PR_GOLD: u32 = 0x00000100;
const PR_HEALTH: u32 = 0x00000200;
const PR_SPEED: u32 = 0x00000400;
const PR_STUDY: u32 = 0x00000800;
const PR_DEPTH: u32 = 0x00001000;
const PR_STATUS: u32 = 0x00002000;
const PR_DTRAP: u32 = 0x00004000;
pub const PR_STATE: u32 = 0x00008000;
pub const PR_MAP: u32 = 0x00010000;
/// A map update has queued changes for the frontend to refresh.
pub const PR_REFRESH_MAP: u32 = 0x0002_0000;
const PR_INVEN: u32 = 0x00040000;
const PR_EQUIP: u32 = 0x00080000;
const PR_MESSAGE: u32 = 0x00100000;
const PR_MONSTER: u32 = 0x00200000;
const PR_OBJECT: u32 = 0x00400000;
pub const PR_MONLIST: u32 = 0x00800000;
pub const PR_ITEMLIST: u32 = 0x01000000;
const PR_FEELING: u32 = 0x02000000;
const PR_LIGHT: u32 = 0x04000000;
const PR_SUBWINDOW: u32 = PR_MONSTER | PR_OBJECT | PR_MONLIST | PR_ITEMLIST;

type EquippedObject<'a> = (&'a Object, Option<&'a Object>);
type WeaponAtSlot<'a> = (i32, EquippedObject<'a>);

#[derive(Default)]
struct ExtraAttacks {
    blows: i32,
    shots: i32,
    might: i32,
    moves: i32,
}

fn equipped_object<'a>(
    game_data: &GameData,
    p: &'a Player,
    slot: i32,
    weapon: Option<WeaponAtSlot<'a>>,
) -> Option<EquippedObject<'a>> {
    if let Some((_, object)) = weapon.filter(|(weapon_slot, _)| *weapon_slot == slot) {
        return Some(object);
    }
    let id = slot_object(&game_data.bodies.slots, p, slot)?;
    let obj = p.gear_object(id)?;
    let known = obj
        .known
        .and_then(|id| slots::get(&p.known_gear_slots, usize::from(id.0)));
    Some((obj, known))
}

fn slot_is(game_data: &GameData, p: &Player, slot: i32, slot_type: i32) -> bool {
    slot_type_is(game_data, &game_data.bodies.slots, Some(p), slot, slot_type)
}

fn apply_modifiers(
    state: &mut PlayerState,
    extra: &mut ExtraAttacks,
    modifier: impl Fn(i32) -> i32,
) {
    // The modifier table starts with the stats in stat order.
    for (index, bonus) in state.stat_add.iter_mut().enumerate() {
        *bonus += modifier(index as i32);
    }
    state.skills[SKILL_STEALTH] += modifier(OBJ_MOD_STEALTH);
    state.skills[SKILL_SEARCH] += modifier(OBJ_MOD_SEARCH) * 5;
    state.see_infra += modifier(OBJ_MOD_INFRA);
    state.skills[SKILL_DIGGING] += modifier(OBJ_MOD_TUNNEL) * 20;
    state.speed += modifier(OBJ_MOD_SPEED);
    state.dam_red += modifier(OBJ_MOD_DAM_RED);
    extra.blows += modifier(OBJ_MOD_BLOWS);
    extra.shots += modifier(OBJ_MOD_SHOTS);
    extra.might += modifier(OBJ_MOD_MIGHT);
    extra.moves += modifier(OBJ_MOD_MOVES);
}

fn apply_elements(
    state: &mut PlayerState,
    vulnerable: &mut [bool; ELEM_MAX],
    elements: &[ElementInfo; ELEM_MAX],
    include: impl Fn(usize) -> bool,
) {
    for (index, (element, vulnerability)) in elements.iter().zip(vulnerable).enumerate() {
        if include(index) {
            if element.res_level == -1 {
                *vulnerability = true;
            } else {
                let current = &mut state.el_info[index].res_level;
                *current = (*current).max(element.res_level);
            }
        }
    }
}

/// `src/player-calcs.c:calc_shapechange:1798-1850` (static).
fn calc_shapechange(
    state: &mut PlayerState,
    vulnerable: &mut [bool; ELEM_MAX],
    shape: &PlayerShape,
    extra: &mut ExtraAttacks,
) {
    state.to_a += shape.to_a;
    state.to_h += shape.to_h;
    state.to_d += shape.to_d;
    for (skill, bonus) in state.skills.iter_mut().zip(shape.skills) {
        *skill += bonus;
    }
    flag_union(&mut state.flags, &shape.flags, OF_SIZE);
    flag_union(&mut state.pflags, &shape.pflags, PF_SIZE);
    apply_modifiers(state, extra, |index| shape.modifiers[index as usize]);
    apply_elements(state, vulnerable, &shape.el_info, |_| true);
}

fn apply_equipment(
    game_data: &GameData,
    p: &Player,
    state: &mut PlayerState,
    vulnerable: &mut [bool; ELEM_MAX],
    extra: &mut ExtraAttacks,
    weapon: Option<WeaponAtSlot<'_>>,
    known_only: bool,
) {
    let mut flags = [0; OF_SIZE];
    let mut collected = [0; OF_SIZE];
    player_flags(game_data, p, &mut collected);
    for slot in 0..i32::from(p.body.count) {
        let Some((obj, known)) = equipped_object(game_data, p, slot, weapon) else {
            continue;
        };
        let runes = p
            .obj_k
            .as_deref()
            .expect("equipment bonuses require rune knowledge");
        let off_weapon =
            !slot_is(game_data, p, slot, EQUIP_WEAPON) && !slot_is(game_data, p, slot, EQUIP_BOW);
        let curses = obj
            .curses
            .iter()
            .take(usize::from(game_data.constants.curse_max))
            .enumerate()
            .skip(1)
            .filter(|(_, instance)| instance.power != 0)
            .map(|(index, _)| {
                let curse = &game_data.curses.records[index];
                let objects = &game_data.curses.objects;
                let id = curse.obj.expect("an active curse has a template");
                let template = &objects[usize::from(id.0)];
                let known = template.known.and_then(|id| objects.get(usize::from(id.0)));
                (template, known)
            });
        for (obj, known) in std::iter::once((obj, known)).chain(curses) {
            if known_only {
                object_flags_known(game_data, obj, known, &mut flags);
            } else {
                object_flags(Some(obj), &mut flags);
            }
            flag_union(&mut collected, &flags, OF_SIZE);
            apply_modifiers(state, extra, |index| {
                let index = index as usize;
                i32::from(obj.modifiers[index]) * i32::from(runes.modifiers[index])
            });
            if tval_is_digger(Some(obj)) {
                let innate = [OF_DIG_1, OF_DIG_2, OF_DIG_3]
                    .iter()
                    .position(|&flag| flag_has(&obj.flags, OF_SIZE, flag));
                if let Some(index) = innate {
                    state.skills[SKILL_DIGGING] += (index as i32 + 1) * 20;
                }
            }

            apply_elements(state, vulnerable, &obj.el_info, |index| {
                !known_only || known.is_some_and(|known| known.el_info[index].res_level != 0)
            });
            state.ac += i32::from(obj.ac);
            if !known_only || known.is_some_and(|known| known.to_a != 0) {
                state.to_a += i32::from(obj.to_a);
            }
            if off_weapon {
                if !known_only || known.is_some_and(|known| known.to_h != 0) {
                    state.to_h += i32::from(obj.to_h);
                }
                if !known_only || known.is_some_and(|known| known.to_d != 0) {
                    state.to_d += i32::from(obj.to_d);
                }
            }
        }
    }
    flag_union(&mut state.flags, &collected, OF_SIZE);
}

/// `src/player-calcs.c:calc_light:1598-1645` (static).
fn calc_light(
    game_data: &GameData,
    game_state: &GameState,
    p: &mut Player,
    state: &mut PlayerState,
    weapon: Option<WeaponAtSlot<'_>>,
    update: bool,
) {
    state.cur_light = 0;
    if update && p.depth == 0 && is_daytime(game_data, game_state) {
        if p.state.cur_light != 0 {
            p.upkeep.update |= PU_UPDATE_VIEW | PU_MONSTERS;
        }
        return;
    }
    for slot in 0..i32::from(p.body.count) {
        let Some((obj, _)) = equipped_object(game_data, p, slot, weapon) else {
            continue;
        };
        if tval_is_light(Some(obj))
            && !flag_has(&obj.flags, OF_SIZE, OF_NO_FUEL)
            && obj.timeout == 0
        {
            continue;
        }
        let innate = if flag_has(&obj.flags, OF_SIZE, OF_LIGHT_2) {
            2
        } else if flag_has(&obj.flags, OF_SIZE, OF_LIGHT_3) {
            3
        } else {
            0
        };
        let modifier = i32::from(obj.modifiers[OBJ_MOD_LIGHT as usize]);
        let unlight = modifier > 0 && flag_has(&state.pflags, PF_SIZE, PF_UNLIGHT);
        state.cur_light += innate + modifier - i32::from(unlight);
    }
}

/// `src/player-calcs.c:average_spell_stat:1247-1260` (static).
fn average_spell_stat(game_data: &GameData, class: &PlayerClass, state: &PlayerState) -> usize {
    let realms = class_magic_realms(game_data, class, None);
    let count = realms.len();
    let sum: usize = realms
        .iter()
        .map(|realm| {
            let stat = game_data.realms[realm.0].stat as usize;
            state.stat_ind[stat] as usize
        })
        .sum();
    sum.div_ceil(count)
}

/// `src/player-calcs.c:calc_mana:1480-1554` (static).
fn calc_mana(
    game_data: &GameData,
    p: &mut Player,
    class: &PlayerClass,
    state: &mut PlayerState,
    weapon: Option<WeaponAtSlot<'_>>,
    update: bool,
) {
    if class.magic.total_spells == 0 {
        p.msp = 0;
        p.csp = 0;
        p.csp_frac = 0;
        return;
    }
    let levels = i32::from(p.lev) - class.magic.spell_first + 1;
    let base_mana = if levels > 0 {
        1 + ADJ_MAG_MANA[average_spell_stat(game_data, class, state)] * levels / 100
    } else {
        0
    };
    let mut armor_weight = 0;
    for slot in 0..i32::from(p.body.count) {
        if [
            EQUIP_WEAPON,
            EQUIP_BOW,
            EQUIP_RING,
            EQUIP_AMULET,
            EQUIP_LIGHT,
        ]
        .iter()
        .any(|&category| slot_is(game_data, p, slot, category))
        {
            continue;
        }
        if let Some((obj, _)) = equipped_object(game_data, p, slot, weapon) {
            armor_weight += i32::from(object_weight_one(game_data, Some(obj)));
        }
    }
    let penalty = ((armor_weight - class.magic.spell_weight) / 10).max(0);
    state.cumber_armor = penalty > 0;
    let msp = (base_mana - penalty).max(0);
    if update && i32::from(p.msp) != msp {
        p.msp = msp as i16;
        if i32::from(p.csp) >= msp {
            p.csp = msp as i16;
            p.csp_frac = 0;
        }
        p.upkeep.redraw |= PR_MANA;
    }
}

/// `src/player-calcs.c:weight_limit:1741-1750` (static).
fn weight_limit(state: &PlayerState) -> i32 {
    ADJ_STR_WGT[state.stat_ind[STAT_STR as usize] as usize] * 100
}

/// `src/player-calcs.c:adjust_skill_scale:1781-1793` (static).
fn adjust_skill_scale(value: &mut i32, numerator: i32, denominator: i32, minimum: i32) {
    let magnitude = value.abs().max(minimum);
    if numerator >= 0 {
        *value += magnitude * numerator / denominator;
    } else {
        *value -= (magnitude * -numerator + denominator - 1) / denominator;
    }
}

fn duration(p: &Player, effect: i32) -> i32 {
    i32::from(p.timed.get(effect as usize).copied().unwrap_or_default())
}

fn apply_food(game_data: &GameData, p: &Player, state: &mut PlayerState) {
    let food = duration(p, TMD_FOOD);
    let table = &game_data.timed_effects;
    if food != 0 && player_timed_grade_eq(table, p, TMD_FOOD, Some(c"Fed")) {
        return;
    }
    let excess = food - table.food.full;
    let lack = table.food.hungry - food;
    if excess > 0 && duration(p, TMD_ATT_VAMP) == 0 {
        state.speed -= excess * 10 / (table.food.max - table.food.full);
    } else if lack > 0 {
        let lack = lack * 20 / table.food.hungry;
        state.to_h -= lack;
        state.to_d -= lack;
        if lack > 18 {
            adjust_skill_scale(&mut state.skills[SKILL_DEVICE], -3, 10, 0);
            state.skills[SKILL_DISARM_PHYS] = state.skills[SKILL_DISARM_PHYS] * 8 / 10;
            state.skills[SKILL_DISARM_MAGIC] = state.skills[SKILL_DISARM_MAGIC] * 8 / 10;
            state.skills[SKILL_SAVE] = state.skills[SKILL_SAVE] * 9 / 10;
            state.skills[SKILL_SEARCH] = state.skills[SKILL_SEARCH] * 9 / 10;
        } else if lack > 15 {
            adjust_skill_scale(&mut state.skills[SKILL_DEVICE], -1, 5, 0);
            state.skills[SKILL_DISARM_PHYS] = state.skills[SKILL_DISARM_PHYS] * 9 / 10;
            state.skills[SKILL_DISARM_MAGIC] = state.skills[SKILL_DISARM_MAGIC] * 9 / 10;
        } else if lack > 10 {
            adjust_skill_scale(&mut state.skills[SKILL_DEVICE], -1, 10, 0);
        }
    }
}

fn apply_timed_effects(
    game_data: &GameData,
    p: &mut Player,
    state: &mut PlayerState,
    extra: &mut ExtraAttacks,
    update: bool,
) {
    let table = &game_data.timed_effects;
    player_flags_timed(game_data, p, &mut state.flags);
    if duration(p, TMD_STUN) != 0 {
        let stun = if player_timed_grade_eq(table, p, TMD_STUN, Some(c"Heavy Stun")) {
            Some((20, 5))
        } else if player_timed_grade_eq(table, p, TMD_STUN, Some(c"Stun")) {
            Some((5, 10))
        } else {
            None
        };
        if let Some((penalty, denominator)) = stun {
            state.to_h -= penalty;
            state.to_d -= penalty;
            adjust_skill_scale(&mut state.skills[SKILL_DEVICE], -1, denominator, 0);
            if update {
                if let Some(fastcast) = p.timed.get_mut(TMD_FASTCAST as usize) {
                    *fastcast = 0;
                }
            }
        }
    }
    if duration(p, TMD_INVULN) != 0 {
        state.to_a += 100;
    }
    if duration(p, TMD_BLESSED) != 0 {
        state.to_a += 5;
        state.to_h += 10;
        adjust_skill_scale(&mut state.skills[SKILL_DEVICE], 1, 20, 0);
    }
    if duration(p, TMD_SHIELD) != 0 {
        state.to_a += 50;
    }
    if duration(p, TMD_STONESKIN) != 0 {
        state.to_a += 40;
        state.speed -= 5;
    }
    if duration(p, TMD_HERO) != 0 {
        state.to_h += 12;
        adjust_skill_scale(&mut state.skills[SKILL_DEVICE], 1, 20, 0);
    }
    if duration(p, TMD_SHERO) != 0 {
        state.skills[SKILL_TO_HIT_MELEE] += 75;
        state.to_a -= 10;
        adjust_skill_scale(&mut state.skills[SKILL_DEVICE], -1, 10, 0);
    }
    if duration(p, TMD_FAST) != 0 || duration(p, TMD_SPRINT) != 0 {
        state.speed += 10;
    }
    if duration(p, TMD_SLOW) != 0 {
        state.speed -= 10;
    }
    if duration(p, TMD_SINFRA) != 0 {
        state.see_infra += 5;
    }
    if duration(p, TMD_TERROR) != 0 {
        state.speed += 10;
    }
    for (&duration, effect) in p.timed.iter().zip(&table.records).take(TMD_COUNT) {
        if duration != 0 && effect.temp_resist >= 0 {
            let resistance = &mut state.el_info[effect.temp_resist as usize].res_level;
            if *resistance < 2 {
                *resistance += 1;
            }
        }
    }
    for (effect, denominator) in [
        (TMD_CONFUSED, 4),
        (TMD_AMNESIA, 5),
        (TMD_POISONED, 20),
        (TMD_IMAGE, 5),
    ] {
        if duration(p, effect) != 0 {
            adjust_skill_scale(&mut state.skills[SKILL_DEVICE], -1, denominator, 0);
        }
    }
    let bloodlust = duration(p, TMD_BLOODLUST);
    state.to_d += bloodlust / 2;
    extra.blows += bloodlust / 20;
    if duration(p, TMD_STEALTH) != 0 {
        state.skills[SKILL_STEALTH] += 10;
    }
    if flag_has(&state.flags, OF_SIZE, OF_AFRAID) {
        state.to_h -= 20;
        state.to_a += 8;
        adjust_skill_scale(&mut state.skills[SKILL_DEVICE], -1, 20, 0);
    }
}

fn adjust_combat_skills(p: &Player, state: &mut PlayerState, class: &PlayerClass) {
    let limit = weight_limit(state);
    let excess = p.upkeep.total_weight - limit / 2;
    if excess > 0 {
        state.speed -= excess / (limit / 10);
    }
    state.speed = state.speed.clamp(0, 199);

    let strength = state.stat_ind[STAT_STR as usize] as usize;
    let dexterity = state.stat_ind[STAT_DEX as usize] as usize;
    let intelligence = state.stat_ind[STAT_INT as usize] as usize;
    let wisdom = state.stat_ind[STAT_WIS as usize] as usize;
    state.to_a += ADJ_DEX_TA[dexterity];
    state.to_d += ADJ_STR_TD[strength];
    state.to_h += ADJ_DEX_TH[dexterity] + ADJ_STR_TH[strength];
    state.skills[SKILL_DISARM_PHYS] += ADJ_DEX_DIS[dexterity];
    state.skills[SKILL_DISARM_MAGIC] += ADJ_INT_DIS[intelligence];
    state.skills[SKILL_DEVICE] += ADJ_INT_DEV[intelligence];
    state.skills[SKILL_SAVE] += ADJ_WIS_SAV[wisdom];
    state.skills[SKILL_DIGGING] += ADJ_STR_DIG[strength];
    for (skill, growth) in state.skills.iter_mut().zip(class.x_skills) {
        *skill += growth * i32::from(p.lev) / 10;
    }
    state.skills[SKILL_DIGGING] = state.skills[SKILL_DIGGING].max(1);
    state.skills[SKILL_STEALTH] = state.skills[SKILL_STEALTH].clamp(0, 30);
}

fn analyze_launcher(
    game_data: &GameData,
    p: &Player,
    state: &mut PlayerState,
    extra: &ExtraAttacks,
    hold: i32,
) {
    let Some(launcher) = equipped_item_by_slot_name(&game_data.bodies.slots, p, c"shooting")
        .and_then(|id| p.gear_object(id))
    else {
        return;
    };
    let weight = i32::from(object_weight_one(game_data, Some(launcher))) / 10;
    if hold < weight {
        state.to_h += 2 * (hold - weight);
        state.heavy_shoot = true;
    }
    let kind_id = launcher.kind.expect("a launcher has an object kind");
    let kind = &game_data.object_kinds.records[kind_id.0 as usize];
    for (flag, tval) in [
        (KF_SHOOTS_SHOTS, TV_SHOT),
        (KF_SHOOTS_ARROWS, TV_ARROW),
        (KF_SHOOTS_BOLTS, TV_BOLT),
    ] {
        if flag_has(&kind.kind_flags, KF_SIZE, flag) {
            state.ammo_tval = tval;
            break;
        }
    }
    state.ammo_mult = i32::from(launcher.pval);
    state.num_shots = 10;
    if !state.heavy_shoot {
        state.num_shots += extra.shots;
        state.ammo_mult += extra.might;
        if flag_has(&state.pflags, PF_SIZE, PF_FAST_SHOT) {
            state.num_shots += i32::from(p.lev) / 3;
        }
    }
    state.num_shots = state.num_shots.max(10);
}

fn analyze_weapon(
    game_data: &GameData,
    p: &Player,
    state: &mut PlayerState,
    weapon: Option<&Object>,
    extra: &ExtraAttacks,
    hold: i32,
) {
    let Some(weapon) = weapon else {
        state.num_blows = calc_blows(game_data, p, None, state, extra.blows);
        return;
    };
    let weight = i32::from(object_weight_one(game_data, Some(weapon))) / 10;
    if hold < weight {
        state.to_h += 2 * (hold - weight);
        state.heavy_wield = true;
    } else {
        state.num_blows = calc_blows(game_data, p, Some(weapon), state, extra.blows);
        state.skills[SKILL_DIGGING] += weight;
    }
    if flag_has(&state.pflags, PF_SIZE, PF_BLESS_WEAPON)
        && (i32::from(weapon.tval) == TV_HAFTED || flag_has(&state.flags, OF_SIZE, OF_BLESSED))
    {
        state.to_d += 2;
        state.bless_wield = true;
    }
}

/// Recalculate bonuses from the player's race, class, equipment, shape and timed effects.
/// The weapon override acts as a temporary replacement in the named weapon slot.
/// Port of `src/player-calcs.c:calc_bonuses:1877-2331`.
pub fn calc_bonuses(
    game_data: &GameData,
    game_state: &crate::types::state::GameState,
    weapon_override: Option<(&Object, Option<&Object>)>,
    p: &mut Player,
    state: &mut PlayerState,
    known_only: bool,
    update: bool,
) {
    let weapon_slot = p
        .body
        .slots
        .map(|_| slot_by_name(&game_data.bodies.slots, p, c"weapon"));
    let weapon_override = weapon_slot.zip(weapon_override);
    let race = &game_data.player_races[p.race.expect("player race").0 as usize];
    let class = &game_data.classes.records[p.r#class.expect("player class").0 as usize];
    let previous_indices = state.stat_ind;
    *state = PlayerState {
        speed: 110,
        num_blows: 100,
        see_infra: race.infra,
        pflags: race.pflags,
        skills: std::array::from_fn(|index| race.r_skills[index] + class.c_skills[index]),
        ..PlayerState::default()
    };
    let mut extra = ExtraAttacks::default();
    let mut vulnerable = [false; ELEM_MAX];
    for (index, element) in race.el_info.iter().enumerate() {
        if element.res_level == -1 {
            vulnerable[index] = true;
        } else {
            state.el_info[index].res_level = element.res_level;
        }
    }
    flag_union(&mut state.pflags, &class.pflags, PF_SIZE);
    apply_equipment(
        game_data,
        p,
        state,
        &mut vulnerable,
        &mut extra,
        weapon_override,
        known_only,
    );
    if let Some(shape) = p.shape {
        calc_shapechange(
            state,
            &mut vulnerable,
            &game_data.shapes.records[shape.0 as usize],
            &mut extra,
        );
    }
    for (element, vulnerable) in state.el_info.iter_mut().zip(vulnerable) {
        if vulnerable && element.res_level < 3 {
            element.res_level -= 1;
        }
    }
    calc_light(game_data, game_state, p, state, weapon_override, update);
    if game_state.character_dungeon {
        if flag_has(&state.pflags, PF_SIZE, PF_UNLIGHT) {
            state.el_info[ELEM_DARK as usize].res_level = 1;
        }
        if flag_has(&state.pflags, PF_SIZE, PF_EVIL) {
            state.el_info[ELEM_NETHER as usize].res_level = 1;
            state.el_info[ELEM_HOLY_ORB as usize].res_level = -1;
        }
    }
    for (index, previous) in previous_indices.into_iter().enumerate() {
        let add = state.stat_add[index] + race.r_adj[index] + class.c_adj[index];
        state.stat_top[index] = i32::from(modify_stat_value(i32::from(p.stat_max[index]), add));
        let current = i32::from(modify_stat_value(i32::from(p.stat_cur[index]), add));
        state.stat_use[index] = current;
        let mut stat_index = match current {
            ..=3 => 0,
            4..=18 => current - 3,
            19..=237 => 15 + (current - 18) / 10,
            _ => 37,
        };
        if !update && (index == STAT_STR as usize || index == STAT_DEX as usize) {
            stat_index = (stat_index + previous).clamp(3, 37);
        }
        state.stat_ind[index] = stat_index;
    }
    apply_food(game_data, p, state);
    apply_timed_effects(game_data, p, state, &mut extra, update);
    adjust_combat_skills(p, state, class);
    let hold = ADJ_STR_HOLD[state.stat_ind[STAT_STR as usize] as usize];
    analyze_launcher(game_data, p, state, &extra, hold);
    let weapon = weapon_slot
        .and_then(|slot| equipped_object(game_data, p, slot, weapon_override))
        .map(|(weapon, _)| weapon);
    analyze_weapon(game_data, p, state, weapon, &extra, hold);
    calc_mana(game_data, p, class, state, weapon_override, update);
    if p.msp == 0 {
        flag_on(&mut state.pflags, PF_SIZE, PF_NO_MANA);
    }
    state.num_moves = extra.moves;
}

/// Track the given object
/// Rust ownership signature.
/// Port of `src/player-calcs.c:track_object:2491-2496`.
pub fn track_object(upkeep: &mut PlayerUpkeep, obj: Option<ObjectRef>) {
    upkeep.object = obj;
    upkeep.object_kind = None;
    upkeep.redraw |= PR_OBJECT;
}

/// Is the given item tracked?
/// Rust ownership signature.
/// Port of `src/player-calcs.c:tracked_object_is:2521-2524`.
pub fn tracked_object_is(upkeep: &PlayerUpkeep, obj: ObjectRef) -> bool {
    upkeep.object == Some(obj)
}

/// Decide which object comes earlier in the standard inventory listing,
/// defaulting to the first if nothing separates them.
///
/// \return whether to replace the original object with the new one
/// Port of `src/player-calcs.c:earlier_object:939-1003`.
pub fn earlier_object(
    game_data: &GameData,
    player: &Player,
    orig: Option<(&Object, Option<&Object>)>,
    new: Option<(&Object, Option<&Object>)>,
    store: bool,
) -> bool {
    let Some((new, new_known)) = new else {
        return false;
    };
    let Some((orig, orig_known)) = orig else {
        return true;
    };

    if !store {
        let orig_browsable = obj_can_browse(game_data, player, Some(orig));
        let new_browsable = obj_can_browse(game_data, player, Some(new));
        if orig_browsable != new_browsable {
            return new_browsable;
        }
    }

    let ammo = tval_is_ammo(Some(orig));
    if ammo && tval_is_ammo(Some(new)) {
        let orig_usable = player.state.ammo_tval == i32::from(orig.tval);
        let new_usable = player.state.ammo_tval == i32::from(new.tval);
        if orig_usable != new_usable {
            return new_usable;
        }
    }
    if orig.tval != new.tval {
        return new.tval > orig.tval;
    }

    if !store {
        if !object_flavor_is_aware(game_data, new) {
            return false;
        }
        if !object_flavor_is_aware(game_data, orig) {
            return true;
        }
    }
    if orig.sval != new.sval {
        return new.sval < orig.sval;
    }

    // The pinned second awareness check is satisfied by the earlier gate.
    if !store && tval_is_light(Some(orig)) && orig.pval != new.pval {
        return new.pval > orig.pval;
    }

    let orig_value = object_value(game_data, player, orig, orig_known, 1);
    let new_value = object_value(game_data, player, new, new_known, 1);
    if ammo {
        new_value < orig_value
    } else {
        new_value > orig_value
    }
}
// Preserve gear order as the tie-breaker, even when arena IDs are reused.
fn first_inventory_item(
    game_data: &GameData,
    player: &Player,
    assigned: &[bool],
    eligible: impl Fn(&Object, Option<&Object>) -> bool,
) -> Option<ObjectId> {
    let mut first = None;
    let mut gear = slots::LinkCursor::new(player.gear);
    while let Some(Ok((id, obj))) = gear.advance(|id| player.gear_object(id), |obj| obj.next) {
        if assigned[usize::from(id.0)] {
            continue;
        }
        let known = obj
            .known
            .and_then(|id| slots::get(&player.known_gear_slots, usize::from(id.0)));
        let candidate = (obj, known);
        if eligible(obj, known)
            && earlier_object(
                game_data,
                player,
                first.map(|(_, pair)| pair),
                Some(candidate),
                false,
            )
        {
            first = Some((id, candidate));
        }
    }
    first.map(|(id, _)| id)
}

fn split_inventory_stack(game_data: &GameData, p: &mut Player, id: ObjectId, excess: i32) -> bool {
    let Some((real, Some(known))) = p.gear_object_and_known_mut(id) else {
        return false;
    };
    let real_stack = (real.number, real.pval, real.timeout);
    let known_stack = (known.number, known.pval, known.timeout);
    let mut rest = Some(object_split(game_data, real, Some(known), excess));
    if gear_insert_end(p, &mut rest).is_some() {
        return true;
    }

    // Insertion reserves both slots before taking the pair. Restore the source
    // quantity and charges or timeout if that reservation failed.
    let (real, known) = p
        .gear_object_and_known_mut(id)
        .expect("unchanged gear link");
    let known = known.expect("unchanged remembered gear link");
    (real.number, real.pval, real.timeout) = real_stack;
    (known.number, known.pval, known.timeout) = known_stack;
    false
}

/// Put the player's inventory and quiver into easily accessible arrays.  The
/// pack may be overfull by one item
/// Port of `src/player-calcs.c:calc_inventory:1023-1238`.
pub fn calc_inventory(
    game_data: &GameData,
    game_state: &GameState,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    p: &mut Player,
) {
    let pack_size = usize::from(game_data.constants.pack_size);
    let quiver_size = usize::from(game_data.constants.quiver_size);
    let quiver_capacity = i32::from(game_data.constants.quiver_slot_size);
    let pack_remaining = pack_size as i32 - pack_slots_used(game_data, Some(p));
    let old_inven_count = p.upkeep.inven_cnt;
    let mut preferred_splits = 0;
    let mut can_append = true;

    let mut assigned = vec![false; p.gear_slots.len() + quiver_size];
    let mut gear = slots::LinkCursor::new(p.gear);
    while let Some(Ok((id, _))) = gear.advance(|id| p.gear_object(id), |obj| obj.next) {
        assigned[usize::from(id.0)] = object_is_equipped(&game_data.bodies.slots, &p.body, id);
    }
    let old_quiver = std::mem::replace(&mut p.upkeep.quiver, vec![None; quiver_size]);
    p.upkeep.quiver_cnt = 0;

    // Follow live links here so a split from the tail appends to this walk.
    let mut next = p.gear;
    while let Some(id) = next {
        let obj = p.gear_object(id).expect("a listed gear item");
        if !assigned[usize::from(id.0)] {
            let slot = preferred_quiver_slot(p, &game_state.quarks, obj);
            if let Some(slot) = usize::try_from(slot)
                .ok()
                .filter(|&slot| slot < quiver_size)
            {
                if p.upkeep.quiver[slot].is_none() {
                    let mult = if tval_is_ammo(Some(obj)) {
                        1
                    } else {
                        i32::from(game_data.constants.thrown_quiver_mult)
                    };
                    let number = i32::from(obj.number);
                    let mut to_quiver = number * mult <= quiver_capacity;
                    if !to_quiver && can_append && preferred_splits <= pack_remaining {
                        let keep = quiver_capacity / mult;
                        let has_known = obj
                            .known
                            .and_then(|id| slots::get(&p.known_gear_slots, usize::from(id.0)))
                            .is_some();
                        if keep > 0 && has_known {
                            to_quiver = split_inventory_stack(game_data, p, id, number - keep);
                            if to_quiver {
                                preferred_splits += 1;
                            } else {
                                can_append = false;
                            }
                        }
                    }
                    if to_quiver {
                        p.upkeep.quiver[slot] = Some(id);
                        p.upkeep.quiver_cnt +=
                            i32::from(p.gear_object(id).expect("a quivered item").number) * mult;
                        assigned[usize::from(id.0)] = true;
                    }
                }
            }
        }
        next = p.gear_object(id).expect("a listed gear item").next;
    }

    for slot in 0..quiver_size {
        if p.upkeep.quiver[slot].is_some() {
            continue;
        }
        let choose = |player: &Player, allow_split| {
            first_inventory_item(game_data, player, &assigned, |obj, known| {
                tval_is_ammo(Some(obj))
                    && (i32::from(obj.number) <= quiver_capacity
                        || (allow_split && known.is_some()))
            })
        };
        let allow_split = can_append && quiver_capacity > 0 && preferred_splits <= pack_remaining;
        let Some(mut id) = choose(p, allow_split) else {
            break;
        };
        let excess =
            i32::from(p.gear_object(id).expect("a quiver candidate").number) - quiver_capacity;
        if excess > 0 && !split_inventory_stack(game_data, p, id, excess) {
            can_append = false;
            let Some(replacement) = choose(p, false) else {
                break;
            };
            id = replacement;
        }
        // The pinned natural-ammo pass does not increment the preferred split count.
        p.upkeep.quiver[slot] = Some(id);
        p.upkeep.quiver_cnt += i32::from(p.gear_object(id).expect("a quivered item").number);
        assigned[usize::from(id.0)] = true;
    }

    if game_state.character_dungeon
        && old_quiver
            .iter()
            .zip(&p.upkeep.quiver)
            .any(|(old, new)| old.is_some() && old != new)
    {
        msg(
            messages,
            event_bus,
            Some(c"You re-arrange your quiver."),
            &[],
        );
    }

    let old_pack = std::mem::replace(&mut p.upkeep.inven, vec![None; pack_size + 1]);
    p.upkeep.inven_cnt = 0;
    for slot in 0..=pack_size {
        let Some(id) = first_inventory_item(game_data, p, &assigned, |_, _| true) else {
            break;
        };
        p.upkeep.inven[slot] = Some(id);
        p.upkeep.inven_cnt += 1;
        assigned[usize::from(id.0)] = true;
    }

    if game_state.character_dungeon
        && p.upkeep.inven_cnt == old_inven_count
        && old_pack
            .iter()
            .zip(&p.upkeep.inven)
            .take(pack_size)
            .any(|(&old, &new)| {
                old.is_some_and(|id| {
                    old != new && !object_is_equipped(&game_data.bodies.slots, &p.body, id)
                })
            })
    {
        msg(messages, event_bus, Some(c"You re-arrange your pack."), &[]);
    }
}

/// Return an item's equipment index or the body slot count.
/// Rust ownership signature.
/// Port of `src/player-calcs.c:equipped_item_slot:1005-1017`.
pub fn equipped_item_slot(slots: &[EquipSlot], body: &PlayerBody, item: Option<ObjectId>) -> i32 {
    item.map_or(i32::from(body.count), |id| object_slot(slots, body, id))
}

/// Host display checks used by the C upkeep handlers.
pub struct PlayerDisplay<'a> {
    pub character_generated: bool,
    pub map_is_visible: &'a dyn Fn() -> bool,
}

/// `src/player-calcs.c:calc_hitpoints:1562-1591` (static).
fn calc_hitpoints(p: &mut Player) {
    let level = i32::from(p.lev);
    let Some(&base) = p.player_hp.get((level - 1) as usize) else {
        return;
    };
    let bonus = ADJ_CON_MHP[p.state.stat_ind[STAT_CON as usize] as usize];
    let maximum = (i32::from(base) + bonus * level / 100).max(level + 1);
    if i32::from(p.mhp) != maximum {
        p.mhp = maximum as i16;
        if i32::from(p.chp) >= maximum {
            p.chp = p.mhp;
            p.chp_frac = 0;
        }
        p.upkeep.redraw |= PR_HP;
    }
}

fn report_spell_change(
    game_data: &GameData,
    messages: &mut Messages,
    events: &mut EventBus,
    format: &std::ffi::CStr,
    spell: &ClassSpell,
) {
    let realm = spell.realm.expect("spell realm");
    msg(
        messages,
        events,
        Some(format),
        &[
            VariadicArg::Text(
                game_data.realms[realm.0]
                    .spell_noun
                    .clone()
                    .expect("spell noun"),
            ),
            VariadicArg::Text(spell.name.clone().expect("spell name")),
        ],
    );
}

/// `src/player-calcs.c:calc_spells:1268-1470` (static).
fn calc_spells(
    game_data: &GameData,
    messages: &mut Messages,
    events: &mut EventBus,
    p: &mut Player,
    class: &PlayerClass,
    character_generated: bool,
) {
    const LEARNED: u8 = 0x01;
    const FORGOTTEN: u8 = 0x04;
    const UNUSED: usize = 99;
    if class.magic.total_spells == 0 || !character_generated || p.upkeep.only_partial {
        return;
    }

    let total = class.magic.total_spells as usize;
    let spells: Vec<_> = class
        .magic
        .books
        .iter()
        .take(class.magic.num_books as usize)
        .flat_map(|book| book.spells.iter().take(book.num_spells as usize))
        .take(total)
        .collect();
    let level = i32::from(p.lev);
    let levels = (level - class.magic.spell_first + 1).max(0);
    let percent = ADJ_MAG_STUDY[average_spell_stat(game_data, class, &p.state)];
    let known = p
        .spell_flags
        .iter()
        .take(total)
        .filter(|&&flags| flags & LEARNED != 0)
        .count();
    let old_count = p.upkeep.new_spells;
    p.upkeep.new_spells = (percent * levels + 50) / 100 - known as i32;

    // Forget above-level spells first, then any excess in reverse learning order.
    for above_level in [true, false] {
        for &index in p.spell_order.iter().take(total).rev() {
            if !above_level && p.upkeep.new_spells >= 0 {
                break;
            }
            let index = usize::from(index);
            if index >= UNUSED {
                continue;
            }
            let Some(&spell) = spells.get(index) else {
                continue;
            };
            let Some(flags) = p.spell_flags.get_mut(index) else {
                continue;
            };
            if (above_level && spell.slevel <= level) || *flags & LEARNED == 0 {
                continue;
            }
            *flags = (*flags | FORGOTTEN) & !LEARNED;
            report_spell_change(
                game_data,
                messages,
                events,
                c"You have forgotten the %s of %s.",
                spell,
            );
            p.upkeep.new_spells += 1;
        }
    }

    for &index in p.spell_order.iter().take(total) {
        let index = usize::from(index);
        if p.upkeep.new_spells <= 0 || index >= UNUSED {
            break;
        }
        let Some(&spell) = spells.get(index) else {
            continue;
        };
        let Some(flags) = p.spell_flags.get_mut(index) else {
            continue;
        };
        if spell.slevel <= level && *flags & FORGOTTEN != 0 {
            *flags = (*flags | LEARNED) & !FORGOTTEN;
            report_spell_change(
                game_data,
                messages,
                events,
                c"You have remembered the %s of %s.",
                spell,
            );
            p.upkeep.new_spells -= 1;
        }
    }

    let available = spells
        .iter()
        .zip(&p.spell_flags)
        .filter(|(spell, flags)| {
            spell.slevel != 0 && spell.slevel <= level && **flags & LEARNED == 0
        })
        .count();
    p.upkeep.new_spells = p.upkeep.new_spells.min(available as i32);
    if p.upkeep.new_spells != old_count {
        if p.upkeep.new_spells != 0 {
            let mut nouns = Vec::new();
            let realms = class_magic_realms(game_data, class, None);
            for (index, realm) in realms.iter().enumerate() {
                if index > 0 {
                    let separator = if index + 1 == realms.len() {
                        b" or ".as_slice()
                    } else {
                        b", "
                    };
                    nouns.extend_from_slice(separator);
                }
                let noun = game_data.realms[realm.0]
                    .spell_noun
                    .as_ref()
                    .expect("spell noun");
                nouns.extend_from_slice(noun.to_bytes());
                if p.upkeep.new_spells > 1 {
                    nouns.push(b's');
                }
            }
            nouns.truncate(119); // The pinned routine uses a 120-byte C string.
            msg(
                messages,
                events,
                Some(c"You can learn %d more %s."),
                &[
                    VariadicArg::Signed(i64::from(p.upkeep.new_spells)),
                    VariadicArg::Text(std::ffi::CString::new(nouns).expect("spell nouns")),
                ],
            );
        }
        p.upkeep.redraw |= PR_STUDY | PR_OBJECT;
    }
}

/// `src/player-calcs.c:update_bonuses:2336-2459` (static).
fn update_bonuses(
    game_data: &GameData,
    game_state: &GameState,
    messages: &mut Messages,
    events: &mut EventBus,
    p: &mut Player,
) {
    let mut state = p.state.clone();
    let mut known = p.known_state.clone();
    calc_bonuses(game_data, game_state, None, p, &mut state, false, true);
    calc_bonuses(game_data, game_state, None, p, &mut known, true, true);

    if state.stat_top != p.state.stat_top || state.stat_use != p.state.stat_use {
        p.upkeep.redraw |= PR_STATS;
    }
    if state.stat_ind[STAT_CON as usize] != p.state.stat_ind[STAT_CON as usize] {
        p.upkeep.update |= PU_HP;
    }
    if state.stat_ind != p.state.stat_ind {
        p.upkeep.update |= PU_MANA | PU_SPELLS;
    }
    if [OF_TELEPATHY, OF_SEE_INVIS].into_iter().any(|flag| {
        flag_has(&state.flags, OF_SIZE, flag) != flag_has(&p.state.flags, OF_SIZE, flag)
    }) {
        p.upkeep.update |= PU_MONSTERS;
    }
    if state.speed != p.state.speed {
        p.upkeep.redraw |= PR_SPEED;
    }
    if (known.ac, known.to_a) != (p.known_state.ac, p.known_state.to_a) {
        p.upkeep.redraw |= PR_ARMOR;
    }
    if state.cur_light != p.state.cur_light {
        p.upkeep.update |= PU_UPDATE_VIEW | PU_MONSTERS;
    }
    if weight_limit(&p.state) != weight_limit(&state) {
        p.upkeep.redraw |= PR_INVEN;
    }

    if !p.upkeep.only_partial {
        let equipped =
            |slot| equipped_item_by_slot_name(&game_data.bodies.slots, p, slot).is_some();
        if p.state.heavy_shoot != state.heavy_shoot {
            let message = if state.heavy_shoot {
                c"You have trouble wielding such a heavy bow."
            } else if equipped(c"shooting") {
                c"You have no trouble wielding your bow."
            } else {
                c"You feel relieved to put down your heavy bow."
            };
            msg(messages, events, Some(message), &[]);
        }
        if p.state.heavy_wield != state.heavy_wield {
            let message = if state.heavy_wield {
                c"You have trouble wielding such a heavy weapon."
            } else if equipped(c"weapon") {
                c"You have no trouble wielding your weapon."
            } else {
                c"You feel relieved to put down your heavy weapon."
            };
            msg(messages, events, Some(message), &[]);
        }
        if p.state.bless_wield != state.bless_wield {
            if state.bless_wield {
                msg(
                    messages,
                    events,
                    Some(c"You feel attuned to your weapon."),
                    &[],
                );
            } else if equipped(c"weapon") {
                msg(
                    messages,
                    events,
                    Some(c"You feel less attuned to your weapon."),
                    &[],
                );
            }
        }
        if p.state.cumber_armor != state.cumber_armor {
            let message = if state.cumber_armor {
                c"The weight of your armor reduces your maximum SP."
            } else {
                c"Your maximum SP is no longer reduced by armor weight."
            };
            msg(messages, events, Some(message), &[]);
        }
    }
    p.state = state;
    p.known_state = known;
}

const REDRAW_EVENTS: &[(u32, GameEventType)] = {
    use GameEventType::*;
    &[
        (PR_MISC, EVENT_RACE_CLASS),
        (PR_TITLE, EVENT_PLAYERTITLE),
        (PR_LEV, EVENT_PLAYERLEVEL),
        (PR_EXP, EVENT_EXPERIENCE),
        (PR_STATS, EVENT_STATS),
        (PR_ARMOR, EVENT_AC),
        (PR_HP, EVENT_HP),
        (PR_MANA, EVENT_MANA),
        (PR_GOLD, EVENT_GOLD),
        (PR_HEALTH, EVENT_MONSTERHEALTH),
        (PR_DEPTH, EVENT_DUNGEONLEVEL),
        (PR_SPEED, EVENT_PLAYERSPEED),
        (PR_STATE, EVENT_STATE),
        (PR_STATUS, EVENT_STATUS),
        (PR_STUDY, EVENT_STUDYSTATUS),
        (PR_DTRAP, EVENT_DETECTIONSTATUS),
        (PR_FEELING, EVENT_FEELING),
        (PR_LIGHT, EVENT_LIGHT),
        (PR_INVEN, EVENT_INVENTORY),
        (PR_EQUIP, EVENT_EQUIPMENT),
        (PR_MONLIST, EVENT_MONSTERLIST),
        (PR_ITEMLIST, EVENT_ITEMLIST),
        (PR_MONSTER, EVENT_MONSTERTARGET),
        (PR_OBJECT, EVENT_OBJECTTARGET),
        (PR_MESSAGE, EVENT_MESSAGE),
    ]
};

/// Computes weight remaining before burdened.
/// Rust ownership signature.
/// Port of `src/player-calcs.c:weight_remaining:1756-1766`.
pub fn weight_remaining(p: &Player) -> i32 {
    60 * ADJ_STR_WGT[p.state.stat_ind[STAT_STR as usize] as usize] - p.upkeep.total_weight - 1
}

/// Track the given monster
/// Rust ownership signature.
/// Port of `src/player-calcs.c:health_track:2470-2474`.
pub fn health_track(upkeep: &mut PlayerUpkeep, monster: Option<MonsterId>) {
    upkeep.health_who = monster;
    upkeep.redraw |= PR_HEALTH;
}

/// Track the given monster race
/// Rust ownership signature.
/// Port of `src/player-calcs.c:monster_race_track:2479-2486`.
pub fn monster_race_track(upkeep: &mut PlayerUpkeep, race: Option<MonsterRaceId>) {
    upkeep.monster_race = race;
    upkeep.redraw |= PR_MONSTER;
}

/// Track the given object kind
/// Rust ownership signature.
/// Port of `src/player-calcs.c:track_object_kind:2501-2506`.
pub fn track_object_kind(upkeep: &mut PlayerUpkeep, kind: Option<ObjectKindId>) {
    track_object(upkeep, None);
    upkeep.object_kind = kind;
}

/// Cancel all object tracking
/// Rust ownership signature.
/// Port of `src/player-calcs.c:track_object_cancel:2511-2516`.
pub fn track_object_cancel(upkeep: &mut PlayerUpkeep) {
    track_object(upkeep, None);
}

/// Process inventory, pack, and monster-message notices in order.
/// Rust ownership signature.
/// Port of `src/player-calcs.c:notice_stuff:2536-2560`.
pub fn notice_stuff(
    game_data: &mut GameData,
    game_state: &mut GameState,
    messages: &mut Messages,
    command_queue: &mut CommandQueue,
    event_bus: &mut EventBus,
    p: &mut Player,
    confirm: &mut ConfirmDrop<'_>,
) {
    if p.upkeep.notice & PN_IGNORE != 0 {
        p.upkeep.notice &= !PN_IGNORE;
        ignore_drop(game_data, game_state, command_queue, p, confirm);
    }
    if p.upkeep.notice & PN_COMBINE != 0 {
        p.upkeep.notice &= !PN_COMBINE;
        combine_pack(game_data, game_state, messages, command_queue, event_bus, p);
    }
    if p.upkeep.notice & PN_MON_MESSAGE != 0 {
        p.upkeep.notice &= !PN_MON_MESSAGE;
        show_monster_messages(
            game_data,
            p,
            messages,
            event_bus,
            &mut game_state.monster_messages,
        );
    }
}

/// Handle "player->upkeep->update"
/// Rust ownership signature.
/// Port of `src/player-calcs.c:update_stuff:2565-2630`.
pub fn update_stuff(
    game_data: &mut GameData,
    game_state: &mut GameState,
    rng: &mut Rng,
    messages: &mut Messages,
    command_queue: &mut CommandQueue,
    event_bus: &mut EventBus,
    display: &PlayerDisplay<'_>,
    p: &mut Player,
) {
    if p.upkeep.update == 0 {
        return;
    }
    if p.upkeep.update & PU_INVEN != 0 {
        p.upkeep.update &= !PU_INVEN;
        calc_inventory(game_data, game_state, messages, event_bus, p);
    }
    if p.upkeep.update & PU_BONUS != 0 {
        p.upkeep.update &= !PU_BONUS;
        update_bonuses(game_data, game_state, messages, event_bus, p);
    }
    if p.upkeep.update & PU_TORCH != 0 {
        p.upkeep.update &= !PU_TORCH;
        let mut state = std::mem::take(&mut p.state);
        calc_light(game_data, game_state, p, &mut state, None, true);
        p.state = state;
    }
    if p.upkeep.update & PU_HP != 0 {
        p.upkeep.update &= !PU_HP;
        calc_hitpoints(p);
    }
    if p.upkeep.update & PU_MANA != 0 {
        p.upkeep.update &= !PU_MANA;
        if let Some(class) = p
            .r#class
            .and_then(|id| game_data.classes.records.get(id.0 as usize))
        {
            let mut state = std::mem::take(&mut p.state);
            calc_mana(game_data, p, class, &mut state, None, true);
            p.state = state;
        }
    }
    if p.upkeep.update & PU_SPELLS != 0 {
        p.upkeep.update &= !PU_SPELLS;
        if let Some(class) = p
            .r#class
            .and_then(|id| game_data.classes.records.get(id.0 as usize))
        {
            calc_spells(
                game_data,
                messages,
                event_bus,
                p,
                class,
                display.character_generated,
            );
        }
    }

    if !display.character_generated || !(display.map_is_visible)() {
        return;
    }
    if p.upkeep.update & PU_UPDATE_VIEW != 0 {
        if let Some(cave) = game_state.cave {
            p.upkeep.update &= !PU_UPDATE_VIEW;
            update_view(game_data, game_state, rng, messages, event_bus, cave, p);
        }
    }
    if p.upkeep.update & PU_DISTANCE != 0 {
        p.upkeep.update &= !(PU_DISTANCE | PU_MONSTERS);
        update_monsters(game_data, p, command_queue, event_bus, game_state, true);
    }
    if p.upkeep.update & PU_MONSTERS != 0 {
        p.upkeep.update &= !PU_MONSTERS;
        update_monsters(game_data, p, command_queue, event_bus, game_state, false);
    }
    if p.upkeep.update & PU_PANEL != 0 {
        p.upkeep.update &= !PU_PANEL;
        event_signal(event_bus, EVENT_PLAYERMOVED);
    }
}

/// Handle "player->upkeep->redraw"
/// Rust ownership signature.
/// Port of `src/player-calcs.c:redraw_stuff:2678-2723`.
pub fn redraw_stuff(event_bus: &mut EventBus, display: &PlayerDisplay<'_>, p: &mut Player) {
    redraw_stuff_with_map_update(event_bus, display, p, |_| {});
}

/// Run redraw upkeep with a host that can update a whole map for the live player.
/// The callback runs during the map event, before the original redraw flags are cleared.
pub fn redraw_stuff_with_map_update(
    event_bus: &mut EventBus,
    display: &PlayerDisplay<'_>,
    p: &mut Player,
    update_map: impl FnOnce(&mut Player),
) {
    let mut redraw = p.upkeep.redraw;
    if redraw == 0 || !display.character_generated {
        return;
    }
    if !(display.map_is_visible)() {
        redraw &= PR_SUBWINDOW;
    }
    if (player_resting_count(Some(p)) % 100 != 0 || p.upkeep.running % 100 != 0)
        && redraw & (PR_MESSAGE | PR_MAP) == 0
    {
        return;
    }
    for &(flag, event) in REDRAW_EVENTS {
        if redraw & flag != 0 {
            event_signal(event_bus, event);
        }
    }
    if redraw & PR_MAP != 0 {
        event_signal_point(event_bus, EVENT_MAP, -1, -1);
        update_map(p);
    }
    p.upkeep.redraw &= !redraw;
    if (display.map_is_visible)() {
        event_signal(event_bus, EVENT_END);
    }
}

/// Handle "player->upkeep->update" and "player->upkeep->redraw"
/// Rust ownership signature.
/// Port of `src/player-calcs.c:handle_stuff:2729-2733`.
pub fn handle_stuff(
    game_data: &mut GameData,
    game_state: &mut GameState,
    rng: &mut Rng,
    messages: &mut Messages,
    command_queue: &mut CommandQueue,
    event_bus: &mut EventBus,
    display: &PlayerDisplay<'_>,
    p: &mut Player,
) {
    if p.upkeep.update != 0 {
        update_stuff(
            game_data,
            game_state,
            rng,
            messages,
            command_queue,
            event_bus,
            display,
            p,
        );
    }
    if p.upkeep.redraw != 0 {
        redraw_stuff(event_bus, display, p);
    }
}

#[cfg(test)]
mod upkeep_tests {
    use std::cell::{Cell, RefCell};
    use std::ffi::CStr;

    use super::*;
    use crate::game::event::event_add_handler;
    use crate::game::message::{message_str, messages_init, messages_num};
    use crate::player::types::{ClassBook, ClassMagic, MagicRealm, MagicRealmId};
    use crate::types::event::{
        GameEventData, EVENT_HP, EVENT_MESSAGE, EVENT_MONSTERLIST, EVENT_OBJECTTARGET, EVENT_STATUS,
    };
    use crate::types::misc::{HostDataId, Loc};

    thread_local! {
        static EVENTS: RefCell<Vec<(GameEventType, Option<Loc>)>> =
            const { RefCell::new(Vec::new()) };
    }

    fn record(event: GameEventType, data: Option<&mut GameEventData>, _: Option<HostDataId>) {
        let grid = match data {
            Some(GameEventData::Point(grid)) => Some(*grid),
            _ => None,
        };
        EVENTS.with_borrow_mut(|events| events.push((event, grid)));
    }

    fn recording_bus() -> EventBus {
        EVENTS.with_borrow_mut(Vec::clear);
        let mut bus = EventBus::default();
        for event in [
            EVENT_HP,
            EVENT_STATUS,
            EVENT_MONSTERLIST,
            EVENT_OBJECTTARGET,
            EVENT_MESSAGE,
            EVENT_MAP,
            EVENT_END,
            EVENT_PLAYERMOVED,
        ] {
            event_add_handler(&mut bus, event, record, None);
        }
        bus
    }

    #[test]
    fn notice_dispatches_ignore_then_new_combine_then_monster_messages() {
        use crate::base::quark::{quark_str, quarks_init};
        use crate::game::cmd::core::cmdq_peek;
        use crate::list::mon_message::MON_MSG_FLEE_IN_TERROR;
        use crate::list::mon_temp_flags::MFLAG_VISIBLE;
        use crate::mon::msg::add_monster_message;
        use crate::mon::types::{Monster, MonsterRace, MFLAG_SIZE};
        use crate::obj::types::{DetachedObject, OBJ_NOTICE_IGNORE};
        use crate::player::types::{ChunkId, EquipSlotId};
        use crate::types::cmd::CmdCode;
        use crate::types::event::{EVENT_EQUIPMENT, EVENT_INVENTORY};

        let mut bus = recording_bus();
        for event in [EVENT_INVENTORY, EVENT_EQUIPMENT] {
            event_add_handler(&mut bus, event, record, None);
        }
        let mut data = GameData::default();
        data.monsters.records.push(MonsterRace {
            name: Some(c"mole".into()),
            ..MonsterRace::default()
        });

        const OTHER_NOTICE: u32 = 1 << 31;
        let mut state = GameState::default();
        quarks_init(&mut state.quarks);
        let mut player = Player::default();
        player.upkeep.notice = PN_IGNORE | OTHER_NOTICE;
        let mut obj = Some(DetachedObject {
            real: Object {
                kind: Some(ObjectKindId(0)),
                number: 1,
                ..Object::default()
            },
            known: Some(Object {
                kind: Some(ObjectKindId(0)),
                number: 1,
                notice: OBJ_NOTICE_IGNORE as _,
                ..Object::default()
            }),
        });
        let item = gear_insert_end(&mut player, &mut obj).unwrap();
        player.body.count = 1;
        player.body.slots = Some(EquipSlotId(0));
        data.bodies.slots.push(EquipSlot {
            obj: Some(item),
            ..EquipSlot::default()
        });

        let mut monster = Monster {
            race: Some(MonsterRaceId(0)),
            midx: 1,
            ..Monster::default()
        };
        flag_on(&mut monster.mflag, MFLAG_SIZE, MFLAG_VISIBLE);
        assert!(add_monster_message(
            &mut player.upkeep,
            &mut state.monster_messages,
            ChunkId(0),
            &monster,
            true,
            MON_MSG_FLEE_IN_TERROR,
            true,
        ));
        let mut messages = Messages::default();
        messages_init(&mut messages);
        let mut queue = CommandQueue::default();
        notice_stuff(
            &mut data,
            &mut state,
            &mut messages,
            &mut queue,
            &mut bus,
            &mut player,
            &mut |_, _, player, id, prompt| {
                EVENTS.with_borrow(|events| assert!(events.is_empty()));
                assert_eq!(player.upkeep.notice, PN_MON_MESSAGE | OTHER_NOTICE);
                assert_eq!((id, prompt), (item, c"Really take off and drop"));
                false
            },
        );
        let object = player.gear_object(item).unwrap();
        assert_eq!(quark_str(&state.quarks, object.note), Some(c"!d"));
        assert_eq!(player.upkeep.notice, OTHER_NOTICE);
        assert_eq!(player.upkeep.update, PU_INVEN);
        assert_eq!(cmdq_peek(&mut queue).code, CmdCode::CMD_NULL);
        assert_eq!(messages_num(&messages), 1);
        assert_eq!(message_str(&messages, 0), c"The mole flees in terror!");
        EVENTS.with_borrow_mut(|events| {
            assert_eq!(
                events.as_slice(),
                &[
                    (EVENT_INVENTORY, None),
                    (EVENT_EQUIPMENT, None),
                    (EVENT_MESSAGE, None)
                ]
            );
            events.clear();
        });

        notice_stuff(
            &mut data,
            &mut state,
            &mut messages,
            &mut queue,
            &mut bus,
            &mut player,
            &mut |_, _, _, _, _| panic!("the ignore flag has been cleared"),
        );
        assert_eq!(messages_num(&messages), 1);
        EVENTS.with_borrow(|events| assert!(events.is_empty()));
    }

    #[test]
    fn redraw_matches_the_pinned_display_and_throttling_cases() {
        let mut bus = recording_bus();
        let base = PR_HP | PR_MONLIST | PR_OBJECT | PR_STATUS;
        let subwindow = [EVENT_MONSTERLIST, EVENT_OBJECTTARGET];
        let normal = [
            EVENT_HP,
            EVENT_STATUS,
            EVENT_MONSTERLIST,
            EVENT_OBJECTTARGET,
            EVENT_END,
        ];
        let forced = [
            EVENT_HP,
            EVENT_STATUS,
            EVENT_MONSTERLIST,
            EVENT_OBJECTTARGET,
            EVENT_MESSAGE,
            EVENT_MAP,
            EVENT_END,
        ];
        for (generated, visible, rest, run, extra, pending, queries, trace) in [
            (false, true, 0, 0, 0, base, 0, [].as_slice()),
            (
                true,
                false,
                0,
                0,
                0,
                PR_HP | PR_STATUS,
                2,
                subwindow.as_slice(),
            ),
            (true, true, 1, 0, 0, base, 1, [].as_slice()),
            (true, true, 100, 0, 0, 0, 2, normal.as_slice()),
            (
                true,
                true,
                0,
                1,
                PR_MAP | PR_MESSAGE,
                0,
                2,
                forced.as_slice(),
            ),
        ] {
            let count = Cell::new(0);
            let display = PlayerDisplay {
                character_generated: generated,
                map_is_visible: &|| {
                    count.set(count.get() + 1);
                    visible
                },
            };
            let mut player = Player::default();
            player.upkeep.redraw = base | extra;
            player.upkeep.resting = rest;
            player.upkeep.running = run;
            redraw_stuff(&mut bus, &display, &mut player);
            let expected: Vec<_> = trace
                .iter()
                .map(|&event| (event, (event == EVENT_MAP).then_some(Loc { x: -1, y: -1 })))
                .collect();
            assert_eq!(EVENTS.with_borrow_mut(std::mem::take), expected);
            assert_eq!(player.upkeep.redraw, pending);
            assert_eq!(count.get(), queries);
        }
    }

    #[test]
    fn upkeep_clamps_hit_points_and_defers_panel_and_redraw_until_visible() {
        let mut bus = recording_bus();
        let visible = Cell::new(false);
        let display = PlayerDisplay {
            character_generated: true,
            map_is_visible: &|| visible.get(),
        };
        let mut state = GameState::default();
        let mut data = GameData::default();
        let mut messages = Messages::default();
        let mut commands = CommandQueue::default();
        let mut rng = Rng::default();
        let mut player = Player {
            lev: 5,
            mhp: 100,
            chp: 99,
            chp_frac: 71,
            ..Player::default()
        };
        player.player_hp[4] = 27;
        player.state.stat_ind[STAT_CON as usize] = 15;
        player.upkeep.update = PU_HP | PU_PANEL;
        handle_stuff(
            &mut data,
            &mut state,
            &mut rng,
            &mut messages,
            &mut commands,
            &mut bus,
            &display,
            &mut player,
        );
        assert_eq!((player.chp, player.mhp, player.chp_frac), (34, 34, 0));
        assert_eq!(player.upkeep.update, PU_PANEL);
        assert_eq!(player.upkeep.redraw, PR_HP);
        assert!(EVENTS.with_borrow_mut(std::mem::take).is_empty());

        visible.set(true);
        handle_stuff(
            &mut data,
            &mut state,
            &mut rng,
            &mut messages,
            &mut commands,
            &mut bus,
            &display,
            &mut player,
        );
        assert_eq!((player.upkeep.update, player.upkeep.redraw), (0, 0));
        assert_eq!(
            EVENTS.with_borrow_mut(std::mem::take),
            [
                (EVENT_PLAYERMOVED, None),
                (EVENT_HP, None),
                (EVENT_END, None)
            ]
        );
    }

    #[test]
    fn distance_update_consumes_monster_refresh_and_uses_the_active_arena() {
        use crate::cave::cave_new;
        use crate::mon::types::{Monster, MonsterRace};

        let mut data = GameData::default();
        data.constants.level_monster_max = 2;
        data.monsters.records.push(MonsterRace::default());
        let mut state = GameState {
            character_dungeon: true,
            ..GameState::default()
        };
        let cave = cave_new(&data, &mut state, 7, 7).unwrap();
        state.cave = Some(cave);
        let arena = state.chunk_mut(cave).unwrap();
        arena.mon_max = 2;
        arena.monsters[1] = Some(Monster {
            midx: 1,
            race: Some(MonsterRaceId(0)),
            grid: Loc { x: 4, y: 4 },
            ..Monster::default()
        });
        let mut player = Player {
            grid: Loc { x: 2, y: 2 },
            ..Player::default()
        };
        let display = PlayerDisplay {
            character_generated: true,
            map_is_visible: &|| true,
        };
        player.upkeep.update = PU_DISTANCE | PU_MONSTERS;
        update_stuff(
            &mut data,
            &mut state,
            &mut Rng::default(),
            &mut Messages::default(),
            &mut CommandQueue::default(),
            &mut EventBus::default(),
            &display,
            &mut player,
        );
        assert_eq!(player.upkeep.update, 0);
        assert_eq!(
            state.chunk(cave).unwrap().monsters[1]
                .as_ref()
                .unwrap()
                .cdis,
            3
        );
    }

    #[test]
    fn study_replays_the_pinned_forget_and_remember_order() {
        let realm = MagicRealmId(0);
        let mut data = GameData::default();
        data.realms.push(MagicRealm {
            name: Some(c"arcane".to_owned()),
            spell_noun: Some(c"spell".to_owned()),
            stat: STAT_INT,
            ..MagicRealm::default()
        });
        let spells = [(c"First", 1), (c"Second", 2), (c"Third", 9), (c"Fourth", 4)]
            .map(|(name, slevel)| ClassSpell {
                name: Some(name.to_owned()),
                realm: Some(realm),
                slevel,
                ..ClassSpell::default()
            })
            .into();
        let class = PlayerClass {
            magic: ClassMagic {
                spell_first: 1,
                num_books: 1,
                total_spells: 4,
                books: vec![ClassBook {
                    realm: Some(realm),
                    num_spells: 4,
                    spells,
                    ..ClassBook::default()
                }],
                ..ClassMagic::default()
            },
            ..PlayerClass::default()
        };
        let mut player = Player {
            spell_flags: vec![1, 4, 1, 0],
            spell_order: vec![0, 1, 2, 99],
            ..Player::default()
        };
        let cases: [(bool, i16, i32, i32, u32, [u8; 4], &[&CStr]); 5] = [
            (false, 3, 15, 0, 0, [1, 4, 1, 0], &[]),
            (
                true,
                3,
                15,
                0,
                0,
                [1, 1, 4, 0],
                &[
                    c"You have forgotten the spell of Third.",
                    c"You have remembered the spell of Second.",
                ],
            ),
            (
                true,
                1,
                15,
                0,
                0,
                [1, 4, 4, 0],
                &[c"You have forgotten the spell of Second."],
            ),
            (
                true,
                6,
                15,
                1,
                PR_STUDY | PR_OBJECT,
                [1, 1, 4, 0],
                &[
                    c"You have remembered the spell of Second.",
                    c"You can learn 1 more spell.",
                ],
            ),
            (
                true,
                2,
                0,
                0,
                PR_STUDY | PR_OBJECT,
                [4, 4, 4, 0],
                &[
                    c"You have forgotten the spell of Second.",
                    c"You have forgotten the spell of First.",
                ],
            ),
        ];
        for (ready, level, stat, study, redraw, flags, expected) in cases {
            let mut messages = Messages::default();
            messages_init(&mut messages);
            player.lev = level;
            player.state.stat_ind[STAT_INT as usize] = stat;
            player.upkeep.redraw = 0;
            calc_spells(
                &data,
                &mut messages,
                &mut EventBus::default(),
                &mut player,
                &class,
                ready,
            );
            assert_eq!(player.upkeep.new_spells, study);
            assert_eq!(player.upkeep.redraw, redraw);
            assert_eq!(player.spell_flags, flags);
            let actual: Vec<_> = (0..messages_num(&messages))
                .rev()
                .map(|age| message_str(&messages, age))
                .collect();
            assert_eq!(actual, expected);
        }
    }

    #[test]
    fn study_message_uses_or_before_the_final_realm() {
        let mut data = GameData::default();
        let mut class = PlayerClass::default();
        class.magic.spell_first = 1;
        class.magic.num_books = 3;
        class.magic.total_spells = 3;
        for (index, noun) in [c"spell", c"prayer", c"chant"].into_iter().enumerate() {
            let realm = MagicRealmId(index);
            data.realms.push(MagicRealm {
                name: Some(noun.to_owned()),
                spell_noun: Some(noun.to_owned()),
                stat: STAT_INT,
                ..MagicRealm::default()
            });
            class.magic.books.push(ClassBook {
                realm: Some(realm),
                num_spells: 1,
                spells: vec![ClassSpell {
                    realm: Some(realm),
                    slevel: 1,
                    ..ClassSpell::default()
                }],
                ..ClassBook::default()
            });
        }
        let mut player = Player {
            lev: 6,
            spell_flags: vec![0; 3],
            spell_order: vec![99; 3],
            ..Player::default()
        };
        player.state.stat_ind[STAT_INT as usize] = 15;
        let mut messages = Messages::default();
        messages_init(&mut messages);
        calc_spells(
            &data,
            &mut messages,
            &mut EventBus::default(),
            &mut player,
            &class,
            true,
        );
        assert_eq!(
            message_str(&messages, 0),
            c"You can learn 3 more chants, prayers or spells."
        );
    }

    #[test]
    fn tracking_and_encumbrance_preserve_the_upkeep_masks_and_ids() {
        let mut player = Player::default();
        player.state.stat_ind[STAT_STR as usize] = 15;
        player.upkeep.total_weight = 999;
        assert_eq!(weight_remaining(&player), 200);

        health_track(&mut player.upkeep, Some(MonsterId(5)));
        monster_race_track(&mut player.upkeep, Some(MonsterRaceId(2)));
        track_object_kind(&mut player.upkeep, Some(ObjectKindId(7)));
        assert_eq!(player.upkeep.health_who, Some(MonsterId(5)));
        assert_eq!(player.upkeep.monster_race, Some(MonsterRaceId(2)));
        assert_eq!(player.upkeep.object_kind, Some(ObjectKindId(7)));
        assert_eq!(player.upkeep.redraw, PR_HEALTH | PR_MONSTER | PR_OBJECT);
        track_object_cancel(&mut player.upkeep);
        assert_eq!(
            (player.upkeep.object_kind, player.upkeep.object),
            (None, None)
        );
    }
}
