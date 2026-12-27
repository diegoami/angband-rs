#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::bitflag::{flag_has, flag_on, flag_union};
use crate::game::message::msg;
use crate::game::world::is_daytime;
use crate::list::elements::{ELEM_DARK, ELEM_HOLY_ORB, ELEM_NETHER};
use crate::list::equip_slots::{EQUIP_AMULET, EQUIP_BOW, EQUIP_LIGHT, EQUIP_RING, EQUIP_WEAPON};
use crate::list::kind_flags::{KF_SHOOTS_ARROWS, KF_SHOOTS_BOLTS, KF_SHOOTS_SHOTS};
use crate::list::object_flags::{
    OF_AFRAID, OF_BLESSED, OF_DIG_1, OF_DIG_2, OF_DIG_3, OF_LIGHT_2, OF_LIGHT_3, OF_NO_FUEL,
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
use crate::list::stats::{STAT_DEX, STAT_INT, STAT_STR, STAT_WIS};
use crate::list::tvals::{TV_ARROW, TV_BOLT, TV_HAFTED, TV_SHOT};
use crate::obj::gear::{
    equipped_item_by_slot_name, gear_insert_end, object_is_equipped, object_slot, pack_slots_used,
    preferred_quiver_slot, slot_by_name, slot_object, slot_type_is,
};
use crate::obj::knowledge::object_flavor_is_aware;
use crate::obj::pile::object_split;
use crate::obj::power::object_value;
use crate::obj::tval::{tval_is_ammo, tval_is_digger, tval_is_light};
use crate::obj::types::{ElementInfo, Object, ELEM_MAX, KF_SIZE, OF_SIZE};
use crate::obj::util::{obj_can_browse, object_flags, object_flags_known, object_weight_one};
use crate::player::spell::class_magic_realms;
use crate::player::timed::player_timed_grade_eq;
use crate::player::types::{
    EquipSlot, Player, PlayerBody, PlayerClass, PlayerShape, PlayerState, PlayerUpkeep, PF_SIZE,
    SKILL_DEVICE, SKILL_DIGGING, SKILL_DISARM_MAGIC, SKILL_DISARM_PHYS, SKILL_SAVE, SKILL_SEARCH,
    SKILL_STEALTH, SKILL_TO_HIT_MELEE,
};
use crate::player::util::modify_stat_value;
use crate::player::{player_flags, player_flags_timed};
use crate::types::misc::{ObjectId, ObjectRef};
use crate::types::slots;
use crate::types::state::{EventBus, GameData, GameState, Messages};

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

// src/player-calcs.c:adj_str_td:272-312.
const ADJ_STR_TD: [i32; 38] = [
    -2, -2, -1, -1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 2, 2, 3, 3, 3, 3, 3, 4, 5, 5, 6, 7, 8, 9, 10,
    11, 12, 13, 14, 15, 16, 18, 20,
];

// src/player-calcs.c:adj_dex_th:318-358.
const ADJ_DEX_TH: [i32; 38] = [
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

// Upkeep masks from src/player-calcs.h:41-42,58,73.
const PU_UPDATE_VIEW: u32 = 0x20;
const PU_MONSTERS: u32 = 0x40;
const PR_MANA: u32 = 0x80;
const PR_OBJECT: u32 = 0x0040_0000;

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

// BEGIN GENERATED SIGNATURE STUBS

/// Computes weight remaining before burdened.
/// Port of `src/player-calcs.c:weight_remaining:1756-1766`.
pub fn weight_remaining(p: Option<&mut crate::player::types::Player>) -> i32 {
    todo!()
}
/// Track the given monster
/// Port of `src/player-calcs.c:health_track:2470-2474`.
pub fn health_track(
    upkeep: Option<&mut crate::player::types::PlayerUpkeep>,
    mon: Option<&mut crate::mon::types::Monster>,
) {
    todo!()
}
/// Track the given monster race
/// Port of `src/player-calcs.c:monster_race_track:2479-2486`.
pub fn monster_race_track(
    upkeep: Option<&mut crate::player::types::PlayerUpkeep>,
    race: Option<&mut crate::mon::types::MonsterRace>,
) {
    todo!()
}
/// Track the given object kind
/// Port of `src/player-calcs.c:track_object_kind:2501-2506`.
pub fn track_object_kind(
    upkeep: Option<&mut crate::player::types::PlayerUpkeep>,
    kind: Option<&mut crate::obj::types::ObjectKind>,
) {
    todo!()
}
/// Cancel all object tracking
/// Port of `src/player-calcs.c:track_object_cancel:2511-2516`.
pub fn track_object_cancel(upkeep: Option<&mut crate::player::types::PlayerUpkeep>) {
    todo!()
}
/// Handle "player->upkeep->notice"
/// Port of `src/player-calcs.c:notice_stuff:2536-2560`.
pub fn notice_stuff(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::player::types::Player>,
) {
    todo!()
}
/// Handle "player->upkeep->update"
/// Port of `src/player-calcs.c:update_stuff:2565-2630`.
pub fn update_stuff(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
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
    p: Option<&mut crate::player::types::Player>,
) {
    todo!()
}
/// Handle "player->upkeep->redraw"
/// Port of `src/player-calcs.c:redraw_stuff:2678-2723`.
pub fn redraw_stuff(
    event_bus: &mut crate::types::state::EventBus,
    game_state: &crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    p: Option<&mut crate::player::types::Player>,
) {
    todo!()
}
/// Handle "player->upkeep->update" and "player->upkeep->redraw"
/// Port of `src/player-calcs.c:handle_stuff:2729-2733`.
pub fn handle_stuff(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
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
    p: Option<&mut crate::player::types::Player>,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
