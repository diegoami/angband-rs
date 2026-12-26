#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::bitflag::{flag_has, flag_next, FLAG_END, FLAG_START};
use crate::base::file::{file_write, AngFile};
use crate::list::kind_flags::{KF_SHOOTS_ARROWS, KF_SHOOTS_BOLTS, KF_SHOOTS_SHOTS};
use crate::list::object_flags::{OF_BURNS_OUT, OF_MULTIPLY_WEIGHT, OF_THROWING};
use crate::list::object_modifiers::{OBJ_MOD_BLOWS, OBJ_MOD_MIGHT, OBJ_MOD_SHOTS};
use crate::list::tvals::{
    TV_AMULET, TV_BOW, TV_FOOD, TV_MUSHROOM, TV_POTION, TV_RING, TV_ROD, TV_SCROLL, TV_SHOT,
    TV_STAFF, TV_WAND,
};
use crate::obj::curse::apply_curse_attributes;
use crate::obj::gear::{slot_by_name, wield_slot};
use crate::obj::knowledge::object_flavor_is_aware;
use crate::obj::pile::object_copy;
use crate::obj::properties::lookup_obj_property;
use crate::obj::tval::{
    tval_can_have_charges, tval_can_have_flavor_k, tval_has_variable_power, tval_is_ammo,
    tval_is_jewelry, tval_is_light, tval_is_melee_weapon,
};
use crate::obj::types::{
    Object, ObjectKind, ELEM_BASE_MAX, ELEM_HIGH_MAX, EL_INFO_IGNORE, KF_SIZE, OBJ_PROPERTY_FLAG,
    OBJ_PROPERTY_MOD, OFT_MISC, OFT_PROT, OFT_SUST, OF_SIZE,
};
use crate::obj::util::{object_flags, object_weight_one};
use crate::player::types::Player;
use crate::types::state::GameData;
use std::borrow::Cow;
use std::ffi::CStr;
use std::fmt;

// Power coefficients and inhibition thresholds (src/obj-power.h:43-82).
const NONWEAP_DAMAGE: i32 = 15;
const WEAP_DAMAGE: i32 = 12;
const BASE_JEWELRY_POWER: i32 = 4;
const BASE_ARMOUR_POWER: i32 = 1;
const DAMAGE_POWER: i32 = 5;
const TO_HIT_POWER: i32 = 3;
const BASE_AC_POWER: i32 = 2;
const TO_AC_POWER: i32 = 2;
const MAX_BLOWS: i32 = 5;
const INHIBIT_POWER: i32 = 20_000;
const INHIBIT_BLOWS: i32 = 3;
const INHIBIT_MIGHT: i32 = 4;
const INHIBIT_SHOTS: i32 = 21;
const HIGH_TO_AC: i32 = 26;
const VERYHIGH_TO_AC: i32 = 36;
const INHIBIT_AC: i32 = 56;
const WEIGHT_PER_POWER_WITHOUT_AC: i32 = 50;
const WEIGHT_PER_THROWING_STEP: i32 = 12;
const POWER_PER_THROWING_STEP: i32 = 15;
const AMMO_RESCALER: i32 = 20;

// Average ammo damage, launcher bonus and twice the multiplier (src/obj-power.c:49-58).
const ARCHERY: [(i32, i32, i32); 3] = [(10, 9, 4), (12, 9, 5), (14, 9, 7)];

// Ignore, vulnerability, resistance and immunity coefficients (src/obj-power.c:108-122).
const ELEMENT_POWER: [[i32; 4]; ELEM_HIGH_MAX as usize] = [
    [3, -6, 5, 38],
    [1, -6, 6, 35],
    [3, -6, 6, 40],
    [1, -6, 6, 37],
    [0, 0, 28, 0],
    [0, 0, 6, 0],
    [0, 0, 16, 0],
    [0, 0, 14, 0],
    [0, 0, 8, 0],
    [0, 0, 15, 0],
    [0, 0, 20, 0],
    [0, 0, 20, 0],
    [0, 0, 20, 0],
];

const ELEMENT_NAMES: [&str; ELEMENT_POWER.len()] = [
    "acid",
    "electricity",
    "fire",
    "cold",
    "poison",
    "light",
    "dark",
    "sound",
    "shards",
    "nexus",
    "nether",
    "chaos",
    "disenchantment",
];

// Bonuses for combinations of modifiers (src/obj-power.c:131-134).
const ABILITY_POWER: [i32; 25] = [
    0, 0, 0, 0, 0, 0, 0, 2, 4, 6, 8, 12, 16, 20, 24, 30, 36, 42, 48, 56, 64, 74, 84, 96, 110,
];

// Flag groups for combination bonuses (src/obj-power.c:66-76).
const FLAG_SETS: [(i32, i32, i32, i32, &str); 3] = [
    (OFT_SUST as i32, 1, 10, 5, "sustains"),
    (OFT_PROT as i32, 3, 15, 4, "protections"),
    (OFT_MISC as i32, 1, 25, 8, "misc abilities"),
];

// Element groups for combination bonuses (src/obj-power.c:88-101).
const ELEMENT_SETS: [(i32, i32, i32, &str); 3] = [
    (6, INHIBIT_POWER, 4, "immunities"),
    (1, 10, 4, "low resists"),
    (2, 10, 9, "high resists"),
];

fn diagnostic_name(name: Option<&CStr>) -> Cow<'_, str> {
    name.map_or_else(Default::default, CStr::to_string_lossy)
}

fn kind_for_object<'a>(data: &'a GameData, obj: &Object) -> &'a ObjectKind {
    let kind = obj
        .kind
        .expect("power and valuation require an object kind");
    &data.object_kinds.records[kind.0 as usize]
}

fn active_curses<'a>(
    data: &'a GameData,
    obj: &'a Object,
) -> impl Iterator<Item = (usize, i32, &'a Object)> {
    obj.curses
        .iter()
        .take(usize::from(data.constants.curse_max))
        .enumerate()
        .skip(1)
        .filter(|(_, instance)| instance.power != 0)
        .map(move |(index, instance)| {
            let curse = &data.curses.records[index];
            let id = curse.obj.expect("an active curse has a template");
            (
                index,
                instance.power,
                &data.curses.objects[usize::from(id.0)],
            )
        })
}

fn curse_affects_weight(template: &Object) -> bool {
    let unchanged = if flag_has(&template.flags, OF_SIZE, OF_MULTIPLY_WEIGHT) {
        100
    } else {
        0
    };
    template.weight != unchanged
}

struct PowerCalculation<'a> {
    data: &'a GameData,
    player: &'a Player,
    verbose: bool,
    log: Option<&'a mut AngFile>,
}

impl PowerCalculation<'_> {
    /// `src/obj-power.c:log_obj:142-152` (static).
    fn log(&mut self, message: fmt::Arguments<'_>) {
        if let Some(file) = self.log.as_deref_mut() {
            let message = message.to_string();
            file_write(Some(file), message.as_bytes(), message.len());
        }
    }

    fn add_power(&mut self, power: &mut i32, amount: i32, reason: &str) {
        if amount != 0 {
            *power += amount;
            self.log(format_args!(
                "Add {amount} power for {reason}, total is {power}\n"
            ));
        }
    }

    fn add_set_power(
        &mut self,
        power: &mut i32,
        count: i32,
        factor: i32,
        bonus: i32,
        size: i32,
        label: &str,
    ) {
        if count > 1 {
            let amount = factor * count * count;
            *power += amount;
            self.log(format_args!(
                "Add {amount} power for multiple {label}, total is {power}\n"
            ));
        }
        if count == size {
            *power += bonus;
            self.log(format_args!(
                "Add {bonus} power for full set of {label}, total is {power}\n"
            ));
        }
    }

    /// Base attack power and multiplier from `src/obj-power.c:161-263`.
    fn attack_base(&mut self, obj: &Object, shooting: bool) -> (i32, i32, i32) {
        let ammo = tval_is_ammo(Some(obj));
        let melee = tval_is_melee_weapon(Some(obj));
        let damage = i32::from(obj.to_d) * DAMAGE_POWER;
        let mut power = damage / 2;
        if power != 0 {
            self.log(format_args!("{power} power from to_dam\n"));
        }
        if !shooting && !melee && !ammo {
            power += damage;
            if damage != 0 {
                self.log(format_args!(
                    "Add {damage} from non-weapon to_dam, total {power}\n"
                ));
            }
        }
        let dice_power = if melee || ammo {
            let dice = i32::from(obj.dd) * (i32::from(obj.ds) + 1) * DAMAGE_POWER / 4;
            self.log(format_args!("Add {dice} power for damage dice, "));
            dice
        } else if !shooting
            && (!obj.brands.is_empty()
                || !obj.slays.is_empty()
                || obj.modifiers[OBJ_MOD_BLOWS as usize] > 0
                || obj.modifiers[OBJ_MOD_SHOTS as usize] > 0
                || obj.modifiers[OBJ_MOD_MIGHT as usize] > 0)
        {
            let dice = WEAP_DAMAGE * DAMAGE_POWER;
            self.log(format_args!(
                "Add {dice} power for non-weapon combat bonuses, "
            ));
            dice
        } else {
            0
        };
        power += dice_power;
        if dice_power != 0 {
            self.log(format_args!("total is {power}\n"));
        }

        if shooting {
            let kind = kind_for_object(self.data, obj);
            if let Some(launcher) = [KF_SHOOTS_SHOTS, KF_SHOOTS_ARROWS, KF_SHOOTS_BOLTS]
                .iter()
                .position(|&flag| flag_has(&kind.kind_flags, KF_SIZE, flag))
            {
                let amount = ARCHERY[launcher].0 * DAMAGE_POWER / 2;
                power += amount;
                self.log(format_args!(
                    "Adding {amount} power from ammo, total is {power}\n"
                ));
            }
        }
        let multiplier = if i32::from(obj.tval) == TV_BOW {
            let multiplier = i32::from(obj.pval);
            self.log(format_args!("Base mult for this weapon is {multiplier}\n"));
            multiplier
        } else {
            1
        };
        if ammo {
            let (_, launcher_bonus, launcher_multiplier) =
                ARCHERY[(i32::from(obj.tval) - TV_SHOT) as usize];
            if obj.ego.is_some() {
                power += launcher_bonus * DAMAGE_POWER / 2;
            }
            power = power * launcher_multiplier / (2 * MAX_BLOWS);
            self.log(format_args!(
                "After multiplying ammo and rescaling, power is {power}\n"
            ));
        }
        (power, dice_power, multiplier)
    }

    /// `src/obj-power.c:extra_blows_power:268-288` (static).
    fn extra_blows_power(&mut self, mut power: i32, blows: i32) -> i32 {
        if blows >= INHIBIT_BLOWS {
            self.log(format_args!(
                "INHIBITING - too many extra blows - quitting\n"
            ));
            return power + INHIBIT_POWER;
        }
        if blows != 0 {
            let original = power;
            power = power * (MAX_BLOWS + blows) / MAX_BLOWS;
            power += NONWEAP_DAMAGE * blows * DAMAGE_POWER / 2;
            self.log(format_args!(
                "Add {} power for extra blows, total is {power}\n",
                power - original
            ));
        }
        power
    }

    /// `src/obj-power.c:extra_shots_power:293-311` (static).
    fn extra_shots_power(&mut self, mut power: i32, shots: i32) -> i32 {
        if shots >= INHIBIT_SHOTS {
            self.log(format_args!(
                "INHIBITING - too many extra shots - quitting\n"
            ));
            return power + INHIBIT_POWER;
        }
        if shots > 0 {
            power = power * (10 + shots) / 10;
            self.log(format_args!(
                "Adding {}% power for extra shots, total is {power}\n",
                10 * shots
            ));
        }
        power
    }

    /// `src/obj-power.c:extra_might_power:317-330` (static).
    fn extra_might_power(&mut self, power: i32, might: i32, multiplier: i32) -> i32 {
        if might >= INHIBIT_MIGHT {
            self.log(format_args!(
                "INHIBITING - too much extra might - quitting\n"
            ));
            return power + INHIBIT_POWER;
        }
        let multiplier = multiplier + might;
        self.log(format_args!("Mult after extra might is {multiplier}\n"));
        let power = power * multiplier;
        self.log(format_args!(
            "After multiplying power for might, total is {power}\n"
        ));
        power
    }

    /// `src/obj-power.c:slay_power:335-436` (static).
    fn slay_power(&mut self, obj: &Object, mut power: i32, dice_power: i32) -> i32 {
        let data = self.data;
        let (mut brands, mut slays, mut kills) = (0, 0, 0);
        let mut best = 1;
        for (index, &present) in obj
            .brands
            .iter()
            .take(usize::from(data.constants.brand_max))
            .enumerate()
            .skip(1)
        {
            if present {
                let brand = &data.brands[index];
                brands += 1;
                best = best.max(brand.power);
                if self.verbose && self.log.is_some() {
                    if brands == 1 {
                        self.log(format_args!("Slay and brands: "));
                    }
                    let name = diagnostic_name(brand.name.as_deref());
                    self.log(format_args!("{name}x{} ", brand.multiplier));
                }
            }
        }
        for (index, &present) in obj
            .slays
            .iter()
            .take(usize::from(data.constants.slay_max))
            .enumerate()
            .skip(1)
        {
            if present {
                let slay = &data.slays[index];
                if slay.multiplier <= 3 {
                    slays += 1;
                } else {
                    kills += 1;
                }
                best = best.max(slay.power);
                if self.verbose && self.log.is_some() {
                    if brands == 0 && slays + kills == 1 {
                        self.log(format_args!("Slay and brands: "));
                    }
                    let name = diagnostic_name(slay.name.as_deref());
                    self.log(format_args!("{name}x{} ", slay.multiplier));
                }
            }
        }
        if slays + brands + kills == 0 {
            return power;
        }
        if self.verbose {
            self.log(format_args!("\nbest power is : {best}\n"));
        }
        let slay_power = dice_power * dice_power * (best - 100) / 2500;
        power += slay_power;
        self.log(format_args!(
            "Add {slay_power} for slay power, total is {power}\n"
        ));
        for (multiple, amount, label) in [
            (slays > 1, slays * slays, "multiple slays"),
            (brands > 1, 2 * brands * brands, "multiple brands"),
            (slays != 0 && brands != 0, slays * brands, "slay and brand"),
            (kills > 1, 3 * kills * kills, "multiple kills"),
        ] {
            if multiple {
                let amount = amount * dice_power / (DAMAGE_POWER * 5);
                power += amount;
                self.log(format_args!(
                    "Add {amount} power for {label}, total is {power}\n"
                ));
            }
        }
        for (count, size, bonus, label) in [
            (slays, 8, 10, "full set of slays"),
            (brands, 5, 20, "full set of brands"),
            (kills, 3, 20, "full set of kills"),
        ] {
            if count == size {
                self.add_power(&mut power, bonus, label);
            }
        }
        power
    }

    /// Base armor and armor bonuses from `src/obj-power.c:466-525`.
    fn armor_power(&mut self, obj: &Object, mut power: i32) -> i32 {
        let (ac, bonus) = (i32::from(obj.ac), i32::from(obj.to_a));
        if ac != 0 {
            power += BASE_ARMOUR_POWER;
            let weight = i32::from(object_weight_one(self.data, Some(obj)));
            let base_power = ac * BASE_AC_POWER / 2;
            self.log(format_args!(
                "Adding {base_power} power for base AC value\n"
            ));
            let adjusted = if weight > 0 {
                base_power * (750 * (ac + bonus) / weight).min(450) / 100
            } else {
                base_power * 5
            };
            power += adjusted;
            self.log(format_args!(
                "Add {adjusted} power for AC per unit weight, now {power}\n"
            ));
        }
        if bonus == 0 {
            return power;
        }
        let adjustment = bonus * TO_AC_POWER / 2;
        power += adjustment;
        self.log(format_args!(
            "Add {adjustment} power for to_ac of {bonus}, total is {power}\n"
        ));
        if bonus > HIGH_TO_AC {
            self.add_power(
                &mut power,
                (bonus - (HIGH_TO_AC - 1)) * TO_AC_POWER,
                "high to_ac",
            );
        }
        if bonus > VERYHIGH_TO_AC {
            self.add_power(
                &mut power,
                (bonus - (VERYHIGH_TO_AC - 1)) * TO_AC_POWER * 2,
                "very high to_ac",
            );
        }
        if bonus >= INHIBIT_AC {
            power += INHIBIT_POWER;
            self.log(format_args!("INHIBITING: AC bonus too high\n"));
        }
        power
    }

    /// `src/obj-power.c:modifier_power:543-575` (static).
    fn modifier_power(&mut self, obj: &Object, mut power: i32) -> i32 {
        let data = self.data;
        let mut total_bonus = 0;
        for (index, &modifier) in obj.modifiers.iter().enumerate() {
            let property = lookup_obj_property(data, OBJ_PROPERTY_MOD as i32, index as i32)
                .expect("an object modifier has a property definition");
            let modifier = i32::from(modifier);
            total_bonus += modifier * property.mult;
            let amount = modifier * property.power * property.type_mult[usize::from(obj.tval)];
            if amount != 0 {
                power += amount;
                if self.log.is_some() {
                    let name = diagnostic_name(property.name.as_deref());
                    self.log(format_args!(
                        "Add {amount} power for {modifier} {name}, total is {power}\n"
                    ));
                }
            }
        }
        if total_bonus > 249 {
            self.log(format_args!(
                "Inhibiting - Total ability bonus of {total_bonus} is too high\n"
            ));
            power += INHIBIT_POWER;
        } else if total_bonus > 0 {
            let amount = ABILITY_POWER[(total_bonus / 10) as usize];
            if amount != 0 {
                power += amount;
                self.log(format_args!(
                    "Add {amount} power for modifier total of {total_bonus}, total is {power}\n"
                ));
            }
        }
        power
    }

    /// `src/obj-power.c:flags_power:581-633` (static).
    fn flags_power(&mut self, obj: &Object, mut power: i32) -> i32 {
        let data = self.data;
        let mut flags = [0; OF_SIZE];
        object_flags(Some(obj), &mut flags);
        let mut counts = [0; FLAG_SETS.len()];
        let mut flag = flag_next(&flags, OF_SIZE, FLAG_START);
        while flag != FLAG_END {
            let property = lookup_obj_property(data, OBJ_PROPERTY_FLAG as i32, flag)
                .expect("an object flag has a property definition");
            if property.power != 0 {
                let amount = property.power * property.type_mult[usize::from(obj.tval)];
                power += amount;
                if self.log.is_some() {
                    let name = diagnostic_name(property.name.as_deref());
                    self.log(format_args!(
                        "Add {amount} power for {name}, total is {power}\n"
                    ));
                }
            }
            for (count, &(subtype, _, _, _, _)) in counts.iter_mut().zip(&FLAG_SETS) {
                if property.subtype == subtype {
                    *count += 1;
                }
            }
            flag = flag_next(&flags, OF_SIZE, flag + 1);
        }
        for (count, (_, factor, bonus, size, label)) in counts.into_iter().zip(FLAG_SETS) {
            self.add_set_power(&mut power, count, factor, bonus, size, label);
        }
        power
    }

    /// `src/obj-power.c:element_power:638-710` (static).
    fn element_power(&mut self, obj: &Object, mut power: i32) -> i32 {
        let mut counts = [0; ELEMENT_SETS.len()];
        for (index, (element, [ignore, vuln, resist, immunity])) in
            obj.el_info.iter().zip(ELEMENT_POWER).enumerate()
        {
            let name = ELEMENT_NAMES[index];
            if element.flags & EL_INFO_IGNORE as u8 != 0 && ignore != 0 {
                power += ignore;
                self.log(format_args!(
                    "Add {ignore} power for ignoring {name}, total is {power}\n"
                ));
            }
            let (amount, label) = match element.res_level {
                -1 => (vuln, "vulnerability"),
                1 => (resist, "resistance"),
                3 if immunity != 0 => (immunity + resist, "immunity"),
                _ => (0, ""),
            };
            if amount != 0 {
                power += amount;
                self.log(format_args!(
                    "Add {amount} power for {label} to {name}, total is {power}\n"
                ));
            }
            if index < ELEM_BASE_MAX as usize {
                counts[0] += i32::from(element.res_level >= 3);
                counts[1] += i32::from(element.res_level >= 1);
            } else {
                counts[2] += i32::from(element.res_level >= 1);
            }
        }
        for (count, (factor, bonus, size, label)) in counts.into_iter().zip(ELEMENT_SETS) {
            self.add_set_power(&mut power, count, factor, bonus, size, label);
        }
        power
    }

    fn combined_curse_power(&mut self, obj: &Object, excluded: i32) -> i32 {
        let mut combined = Object::default();
        object_copy(&mut combined, obj);
        apply_curse_attributes(self.data, excluded, Some(&mut combined));
        combined.curses.clear();
        self.rating(&combined)
    }

    /// `src/obj-power.c:curse_power:736-888` (static).
    fn curse_power(&mut self, obj: &Object, mut power: i32) -> i32 {
        let data = self.data;
        let mut adjustment: i32 = 0;
        let mut weight_affecting = false;
        for (index, strength, template) in active_curses(data, obj) {
            if curse_affects_weight(template) {
                weight_affecting = true;
            } else {
                let name = diagnostic_name(data.curses.records[index].name.as_deref());
                self.log(format_args!("Calculating {name} curse power...\n"));
                let amount = self.rating(template) - strength / 10;
                self.log(format_args!(
                    "Adjust for strength of curse, {amount} for {name} curse power\n"
                ));
                adjustment += amount;
            }
        }
        if weight_affecting {
            let all = self.combined_curse_power(obj, -1);
            self.log(format_args!("Power is {all} with all curses applied\n"));
            for (index, strength, template) in active_curses(data, obj) {
                if !curse_affects_weight(template) {
                    continue;
                }
                let without = self.combined_curse_power(obj, index as i32);
                let name = diagnostic_name(data.curses.records[index].name.as_deref());
                self.log(format_args!(
                    "Power is {without} with all but {name} curse applied\n"
                ));
                let mut amount = all.saturating_sub(without);
                if amount < 0 {
                    amount = amount.saturating_mul(strength.clamp(20, 100)) / 100;
                }
                self.log(format_args!(
                    "Adjusted power is {amount} for {name} curse\n"
                ));
                adjustment = adjustment.saturating_add(amount);
            }
        }
        if adjustment != 0 {
            power += adjustment;
            self.log(format_args!(
                "Total of {adjustment} power added for curses, total is {power}\n"
            ));
        }
        power
    }

    /// `src/obj-power.c:nonstandard_weight_power:906-999` (static).
    fn nonstandard_weight_power(&mut self, obj: &Object, power: i32) -> i32 {
        let standard = i32::from(obj.weight.max(0));
        let actual = i32::from(object_weight_one(self.data, Some(obj)));
        if standard == actual {
            return power;
        }
        let mut adjustment: i32 = 0;
        if obj.ac == 0 {
            adjustment = (standard - actual) / WEIGHT_PER_POWER_WITHOUT_AC;
            self.log(format_args!(
                "Add {adjustment} power for non-standard weight of object not affecting base armor.\n"
            ));
        }
        if flag_has(&obj.flags, OF_SIZE, OF_THROWING)
            || active_curses(self.data, obj)
                .any(|(_, _, template)| flag_has(&template.flags, OF_SIZE, OF_THROWING))
        {
            let thrown = (actual / WEIGHT_PER_THROWING_STEP - standard / WEIGHT_PER_THROWING_STEP)
                * POWER_PER_THROWING_STEP;
            self.log(format_args!(
                "Add {thrown} power for non-standard weight of object good for throwing.\n"
            ));
            adjustment = adjustment.saturating_add(thrown);
        }
        let power = power.saturating_add(adjustment);
        if adjustment != 0 {
            // The pinned format uses %p for this integer total (obj-power.c:994-995).
            self.log(format_args!(
                "Add {adjustment} power combined for non-standard weight; total is {power}\n"
            ));
        }
        power
    }

    fn rating(&mut self, obj: &Object) -> i32 {
        // Before birth the Release oracle's named lookup returns the empty
        // body's count. Keep strict named lookup for an initialized body.
        let shooting_slot = if self.player.body.count == 0 {
            0
        } else {
            slot_by_name(&self.data.bodies.slots, self.player, c"shooting")
        };
        let shooting = wield_slot(self.data, self.player, Some(obj)) == shooting_slot;
        let (mut power, dice_power, multiplier) = self.attack_base(obj, shooting);
        power = self.extra_blows_power(power, i32::from(obj.modifiers[OBJ_MOD_BLOWS as usize]));
        if power > INHIBIT_POWER {
            return power;
        }
        power = self.extra_shots_power(power, i32::from(obj.modifiers[OBJ_MOD_SHOTS as usize]));
        if power > INHIBIT_POWER {
            return power;
        }
        power = self.extra_might_power(
            power,
            i32::from(obj.modifiers[OBJ_MOD_MIGHT as usize]),
            multiplier,
        );
        if power > INHIBIT_POWER {
            return power;
        }
        power = self.slay_power(obj, power, dice_power);
        if shooting {
            power /= MAX_BLOWS;
            self.log(format_args!("Rescaling bow power, total is {power}\n"));
        }
        let to_hit = i32::from(obj.to_h) * TO_HIT_POWER / 2;
        power += to_hit;
        if power != 0 {
            self.log(format_args!(
                "Add {to_hit} power for to hit, total is {power}\n"
            ));
        }
        power = self.armor_power(obj, power);
        if tval_is_jewelry(Some(obj)) {
            power += BASE_JEWELRY_POWER;
            self.log(format_args!(
                "Adding {BASE_JEWELRY_POWER} power for jewelry, total is {power}\n"
            ));
        }
        power = self.modifier_power(obj, power);
        power = self.flags_power(obj, power);
        power = self.element_power(obj, power);
        let effect_power = obj.activation.map_or_else(
            || kind_for_object(self.data, obj).power,
            |id| self.data.activations.records[id.0 as usize].power,
        );
        if effect_power != 0 {
            power += effect_power;
            self.log(format_args!(
                "Add {effect_power} power for item activation, total is {power}\n"
            ));
        }
        power = self.curse_power(obj, power);
        power = self.nonstandard_weight_power(obj, power);
        self.log(format_args!("FINAL POWER IS {power}\n"));
        power
    }
}

/// Evaluate the object's overall power level.
/// Port of `src/obj-power.c:object_power:1005-1049`.
pub fn object_power(
    game_data: &GameData,
    player: &Player,
    obj: &Object,
    verbose: bool,
    log_file: Option<&mut AngFile>,
) -> i32 {
    PowerCalculation {
        data: game_data,
        player,
        verbose,
        log: log_file,
    }
    .rating(obj)
}

/// `src/obj-power.c:object_value_base:1060-1088` (static).
fn object_value_base(game_data: &GameData, obj: &Object) -> i32 {
    if object_flavor_is_aware(game_data, obj) {
        return kind_for_object(game_data, obj).cost;
    }
    match i32::from(obj.tval) {
        TV_FOOD | TV_MUSHROOM => 5,
        TV_POTION | TV_SCROLL => 20,
        TV_RING | TV_AMULET => 45,
        TV_WAND => 50,
        TV_STAFF => 70,
        TV_ROD => 90,
        _ => 0,
    }
}

/// Price a known or partly known item using its power or kind cost.
/// Port of `src/obj-power.c:object_value_real:1099-1247`.
pub fn object_value_real(game_data: &GameData, player: &Player, obj: &Object, qty: i32) -> i32 {
    if tval_has_variable_power(Some(obj)) {
        let power = i64::from(object_power(game_data, player, obj, false, None));
        // Widen the signed quadratic before applying the C overflow caps.
        let mut value =
            (power * (power.abs() + 5)).clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
        if tval_is_ammo(Some(obj))
            || (tval_is_light(Some(obj))
                && flag_has(&obj.flags, OF_SIZE, OF_BURNS_OUT)
                && obj.ego.is_none())
        {
            value /= AMMO_RESCALER;
        }
        if value == 0 {
            value = 1;
        }
        return (value * qty).max(0);
    }

    let value = kind_for_object(game_data, obj).cost;
    if value == 0 {
        return 0;
    }
    let mut total = value * qty;
    if tval_can_have_charges(Some(obj)) {
        let total_charges = i32::from(obj.pval) * qty;
        let count = i32::from(obj.number);
        let charges = total_charges / count + i32::from(total_charges % count != 0);
        total += value * charges / 20;
    }
    total.max(0)
}

/// Price an item using the properties available to the player.
/// Port of `src/obj-power.c:object_value:1258-1275`.
pub fn object_value(
    game_data: &GameData,
    player: &Player,
    obj: &Object,
    known: Option<&Object>,
    qty: i32,
) -> i32 {
    if tval_has_variable_power(Some(obj)) {
        if let Some(known) = known {
            return object_value_real(game_data, player, known, qty);
        }
    }
    if tval_can_have_flavor_k(Some(kind_for_object(game_data, obj)))
        && object_flavor_is_aware(game_data, obj)
    {
        return object_value_real(game_data, player, obj, qty);
    }
    object_value_base(game_data, obj) * qty
}
