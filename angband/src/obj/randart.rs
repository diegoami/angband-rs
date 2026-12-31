#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]
// The generator places its signature stubs after this module's unit tests.
#![cfg_attr(test, allow(clippy::items_after_test_module))]

use crate::base::bitflag::{flag_has, flag_off, flag_on};
use crate::base::color::{attr_to_text, Colors};
use crate::base::file::{file_put, file_putf, file_write, AngFile};
use crate::base::rand::{m_bonus, rand_sample, randcalc_min};
use crate::base::util::{mean, my_strcap, text_wcsz, text_wctomb, variance, Quit, TextHooks};
use crate::data::artifact::{
    finish_artifact_records, init_parse_artifact, ArtifactLookups, ArtifactParse, ArtifactTable,
};
use crate::data::datafile::{
    parse_file_quit_not_found, run_parser_with_contextual_finish, write_elements, write_flags,
    write_mods, FileParseError, FileParserContext,
};
use crate::data::p_race::OBJECT_FLAG_NAMES;
use crate::data::parser::{parser_destroy, parser_priv, Parser, ParserError};
use crate::data::randname::{randname_make, NameSections, RandnameGenerator, RandnameType};
use crate::list::elements::{
    ELEM_ACID, ELEM_CHAOS, ELEM_COLD, ELEM_DARK, ELEM_DISEN, ELEM_ELEC, ELEM_FIRE, ELEM_LIGHT,
    ELEM_NETHER, ELEM_NEXUS, ELEM_POIS, ELEM_SHARD, ELEM_SOUND,
};
use crate::list::kind_flags::KF_QUEST_ART;
use crate::list::object_flags::{
    OF_AGGRAVATE, OF_BLESSED, OF_BURNS_OUT, OF_DRAIN_EXP, OF_FEATHER, OF_FREE_ACT, OF_HOLD_LIFE,
    OF_NO_FUEL, OF_NO_TELEPORT, OF_PROT_BLIND, OF_PROT_CONF, OF_PROT_FEAR, OF_PROT_STUN, OF_REGEN,
    OF_SEE_INVIS, OF_SLOW_DIGEST, OF_SUST_CON, OF_SUST_DEX, OF_SUST_INT, OF_SUST_STR, OF_SUST_WIS,
    OF_TAKES_FUEL, OF_TELEPATHY, OF_TRAP_IMMUNE,
};
use crate::list::object_modifiers::{
    OBJ_MOD_BLOWS, OBJ_MOD_CON, OBJ_MOD_DAM_RED, OBJ_MOD_DEX, OBJ_MOD_INFRA, OBJ_MOD_INT,
    OBJ_MOD_LIGHT, OBJ_MOD_MIGHT, OBJ_MOD_MOVES, OBJ_MOD_SEARCH, OBJ_MOD_SHOTS, OBJ_MOD_SPEED,
    OBJ_MOD_STEALTH, OBJ_MOD_STR, OBJ_MOD_TUNNEL, OBJ_MOD_WIS,
};
use crate::list::randart_properties::*;
use crate::list::stats::STAT_MAX;
use crate::list::tvals::{
    TV_AMULET, TV_BOOTS, TV_BOW, TV_CLOAK, TV_CROWN, TV_DIGGING, TV_DRAG_ARMOR, TV_GLOVES,
    TV_HAFTED, TV_HARD_ARMOR, TV_HELM, TV_LIGHT, TV_NULL, TV_POLEARM, TV_RING, TV_SHIELD,
    TV_SOFT_ARMOR, TV_SWORD,
};
use crate::obj::curse::{append_artifact_curse, artifact_curse_conflicts, check_artifact_curses};
use crate::obj::desc::describe_spoiled_object;
use crate::obj::make::make_fake_artifact;
use crate::obj::pile::object_copy;
use crate::obj::power::object_power;
use crate::obj::slays::{
    append_brand, append_slay, brand_count, copy_brands, copy_slays, same_monsters_slain,
    slay_count,
};
use crate::obj::tval::tval_find_name;
use crate::obj::types::{
    ActivationId, Artifact, ArtifactUpkeep, Object, ObjectKind, ELEM_BASE_MIN, ELEM_HIGH_MIN,
    EL_INFO_IGNORE, KF_SIZE, OBJ_MOD_MIN_STAT, OF_SIZE, TV_MAX,
};
use crate::obj::util::{lookup_kind, object_short_name};
use crate::player::types::Player;
use crate::rules::info::{effect_summarize_properties, EffectObjectPropertyKind};
use crate::types::misc::{Errr, MyRational, RandomValue};
use crate::types::state::VariadicArg::{Pointer, Signed, Text, Unsigned};
use crate::types::state::{EventBus, GameData, GameState, Messages, Rng};
use std::ffi::{CStr, CString};

// Word length bounds from `src/obj-randart.h:31-32`.
const MIN_NAME_LEN: usize = 5;
const MAX_NAME_LEN: usize = 9;

/// Use W. Sheldon Simms' random name generator.
/// Port of `src/obj-randart.c:artifact_gen_name:2713-2726`.
pub fn artifact_gen_name(
    rng: &mut Rng,
    generator: &mut RandnameGenerator,
    a: Option<&Artifact>,
    words: &NameSections,
) -> CString {
    let mut buffer = [0; MAX_NAME_LEN + 1];
    let capacity = buffer.len();
    let length = randname_make(
        rng,
        generator,
        RandnameType::Tolkien,
        MIN_NAME_LEN,
        MAX_NAME_LEN,
        &mut buffer,
        capacity,
        words,
    );
    my_strcap(Some(&mut buffer));
    let word = &buffer[..length];
    let name = if rng.one_in_(3) {
        [b"'".as_slice(), word, b"'"].concat()
    } else {
        [b"of ".as_slice(), word].concat()
    };
    CString::new(name).expect("generated name contains only letters and format punctuation")
}

// src/obj-power.h:INHIBIT_POWER:66.
const INHIBIT_POWER: i32 = 20_000;

struct ArtifactAllocation {
    item_level: i32,
    item_weight: i32,
    artifact_weight: i32,
}

struct ArtifactPowerEntry {
    power: i32,
    allocation: Option<ArtifactAllocation>,
}

struct PowerSummary {
    min: i32,
    max: i32,
    count: i32,
    mean: i32,
}

impl PowerSummary {
    fn from_samples(samples: &[i32]) -> Self {
        let count = samples.len() as i32;
        let mut fraction = MyRational::default();
        Self {
            min: samples.iter().copied().min().unwrap_or(INHIBIT_POWER + 1),
            max: samples.iter().copied().max().unwrap_or(0),
            count,
            mean: mean(samples, count, Some(&mut fraction)),
        }
    }
}

#[derive(Default)]
struct ArtifactCategories {
    melee: i32,
    bow: i32,
    armor: i32,
    shield: i32,
    cloak: i32,
    headgear: i32,
    gloves: i32,
    boots: i32,
    other: i32,
}

struct ArtifactPowerBaseline {
    entries: Vec<ArtifactPowerEntry>,
    overall: PowerSummary,
    by_type: [PowerSummary; TV_MAX],
    variance: i32,
    total: i32,
    negative: i32,
    categories: ArtifactCategories,
}

struct ArtifactPowerLog<'a> {
    state: &'a GameState,
    file: &'a mut AngFile,
    index: usize,
    reason: &'a CStr,
}

// src/obj-randart.c:artifact_power:186-213 (static).
fn artifact_power(
    game_data: &GameData,
    player: &Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    artifact: &Artifact,
    mut log: Option<ArtifactPowerLog<'_>>,
) -> i32 {
    if let Some(log) = log.as_mut() {
        file_putf(
            Some(log.file),
            c"********** Evaluating %s ********\n",
            &[Text(log.reason.to_owned())],
        );
        file_putf(
            Some(log.file),
            c"Artifact index is %d\n",
            &[Signed(log.index as i64)],
        );
    }
    let mut obj = Object::default();
    if !make_fake_artifact(game_data, rng, messages, event_bus, &mut obj, artifact) {
        return 0;
    }
    let Some(log) = log else {
        return object_power(game_data, player, &obj, false, None);
    };
    let mut known = Object::default();
    object_copy(&mut known, &obj);
    let mut description = [0; 256];
    let length = describe_spoiled_object(
        game_data,
        log.state,
        &mut description,
        &obj,
        &known,
        artifact.name.as_deref(),
    );
    file_write(Some(log.file), &description[..length], length);
    file_put(Some(log.file), c"\n");
    object_power(game_data, player, &obj, true, Some(log.file))
}

/// Port of the summaries in `src/obj-randart.c:store_base_power:286-296`.
fn log_power_summaries(file: &mut AngFile, baseline: &ArtifactPowerBaseline) {
    let overall = &baseline.overall;
    file_putf(
        Some(file),
        c"Max power is %d, min is %d\n",
        &[
            Signed(i64::from(overall.max)),
            Signed(i64::from(overall.min)),
        ],
    );
    file_putf(
        Some(file),
        c"Mean is %d, variance is %d\n",
        &[
            Signed(i64::from(overall.mean)),
            Signed(i64::from(baseline.variance)),
        ],
    );
    for (tval, summary) in baseline.by_type.iter().enumerate() {
        if summary.mean != 0 {
            let name = tval_find_name(tval as i32).expect("rated artifact type name");
            file_putf(
                Some(file),
                c"Power for tval %s: min %d, max %d, avg %d\n",
                &[
                    Text(name.to_owned()),
                    Signed(i64::from(summary.min)),
                    Signed(i64::from(summary.max)),
                    Signed(i64::from(summary.mean)),
                ],
            );
        }
    }
}

// src/obj-randart.c:store_base_power:219-337 (static).
fn store_base_power(
    game_data: &mut GameData,
    player: &Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    mut log: Option<(&GameState, &mut AngFile)>,
) -> ArtifactPowerBaseline {
    let artifact_count = game_data.artifacts.records.len();
    let mut entries = Vec::with_capacity(artifact_count);
    let mut samples = Vec::new();
    let mut by_type: [Vec<i32>; TV_MAX] = std::array::from_fn(|_| Vec::new());
    let mut min = INHIBIT_POWER + 1;
    let mut negative = 0;
    let mut categories = ArtifactCategories::default();
    for index in 0..artifact_count {
        let artifact = &game_data.artifacts.records[index];
        let power_log = log.as_mut().map(|(state, file)| ArtifactPowerLog {
            state,
            file,
            index,
            reason: c"for original power",
        });
        let power = artifact_power(
            game_data, player, rng, messages, event_bus, artifact, power_log,
        );
        if power > 0 {
            min = min.min(power);
            if power < INHIBIT_POWER {
                samples.push(power);
                by_type[artifact.tval as usize].push(power);
            }
        } else if power < 0 {
            negative += 1;
        }
        let allocation = if power == 0 {
            None
        } else {
            let kind = lookup_kind(
                &game_data.object_kinds.records,
                messages,
                event_bus,
                artifact.tval,
                artifact.sval,
            )
            .expect("the powered artifact's base kind");
            Some(ArtifactAllocation {
                item_level: kind.level,
                item_weight: kind.alloc_prob,
                artifact_weight: artifact.alloc_prob,
            })
        };
        entries.push(ArtifactPowerEntry { power, allocation });
        match artifact.tval {
            TV_SWORD | TV_POLEARM | TV_HAFTED => categories.melee += 1,
            TV_BOW => categories.bow += 1,
            TV_SOFT_ARMOR | TV_HARD_ARMOR | TV_DRAG_ARMOR => categories.armor += 1,
            TV_SHIELD => categories.shield += 1,
            TV_CLOAK => categories.cloak += 1,
            TV_HELM | TV_CROWN => categories.headgear += 1,
            TV_GLOVES => categories.gloves += 1,
            TV_BOOTS => categories.boots += 1,
            TV_NULL => {}
            _ => categories.other += 1,
        }
    }

    let mut overall = PowerSummary::from_samples(&samples);
    // The global minimum also considers the inhibition boundary itself.
    overall.min = min;
    let variance = variance(
        &samples,
        overall.count,
        false,
        false,
        Some(&mut MyRational::default()),
    );
    let baseline = ArtifactPowerBaseline {
        entries,
        overall,
        by_type: by_type.map(|samples| PowerSummary::from_samples(&samples)),
        variance,
        total: artifact_count as i32,
        negative,
        categories,
    };
    if let Some((_, file)) = log {
        log_power_summaries(file, &baseline);
    }
    baseline
}

const ARTIFACT_ABILITY_COUNT: usize = ART_IDX_TOTAL as usize;

// Combat bonus defaults from src/obj-randart.c:artifact_set_data_new:3009-3016.
const HIT_INCREMENT: i32 = 4;
const DAM_INCREMENT: i32 = 4;
const HIT_STARTVAL: i32 = 10;
const DAM_STARTVAL: i32 = 10;
const AC_STARTVAL: i32 = 15;
const AC_INCREMENT: i32 = 5;

fn log_frequency_count(log: &mut Option<&mut AngFile>, format: &CStr, amount: i32) {
    file_putf(log.as_deref_mut(), format, &[Signed(i64::from(amount))]);
}

fn count_ability_if(
    counts: &mut [i32; ARTIFACT_ABILITY_COUNT],
    log: &mut Option<&mut AngFile>,
    present: bool,
    index: i32,
    message: &CStr,
) {
    if present {
        counts[index as usize] += 1;
        file_put(log.as_deref_mut(), message);
    }
}

fn count_weapon_hit_damage(
    artifact: &Artifact,
    kind: &ObjectKind,
    counts: &mut [i32; ARTIFACT_ABILITY_COUNT],
    log: &mut Option<&mut AngFile>,
) {
    let hit = (artifact.to_h - randcalc_min(kind.to_h) - HIT_STARTVAL) / HIT_INCREMENT;
    if hit > 0 {
        log_frequency_count(
            log,
            c"Adding %d instances of extra to-hit bonus for weapon\n",
            hit,
        );
    } else if hit < 0 {
        log_frequency_count(
            log,
            c"Subtracting %d instances of extra to-hit bonus for weapon\n",
            hit,
        );
    }
    counts[ART_IDX_WEAPON_HIT as usize] += hit;

    let damage = (artifact.to_d - randcalc_min(kind.to_d) - DAM_STARTVAL) / DAM_INCREMENT;
    let message = if damage > 0 {
        c"Adding %d instances of extra to-dam bonus for weapon\n"
    } else {
        c"Subtracting %d instances of extra to-dam bonus for weapon\n"
    };
    log_frequency_count(log, message, damage);
    counts[ART_IDX_WEAPON_DAM as usize] += damage;
}

fn count_artifact_slays_and_brands(
    game_data: &GameData,
    artifact: &Artifact,
    counts: &mut [i32; ARTIFACT_ABILITY_COUNT],
    log: &mut Option<&mut AngFile>,
    slay_index: i32,
    brand_index: i32,
) {
    if !artifact.slays.is_empty() {
        let amount = slay_count(game_data, &artifact.slays);
        counts[slay_index as usize] += amount;
        log_frequency_count(log, c"Adding %d for slays\n", amount);
    }
    if !artifact.brands.is_empty() {
        let amount = brand_count(game_data, &artifact.brands);
        counts[brand_index as usize] += amount;
        log_frequency_count(log, c"Adding %d for brands\n", amount);
    }
}

// src/obj-randart.c:count_weapon_abilities:342-439 (static).
fn count_weapon_abilities(
    game_data: &GameData,
    artifact: &Artifact,
    kind: &ObjectKind,
    counts: &mut [i32; ARTIFACT_ABILITY_COUNT],
    log: &mut Option<&mut AngFile>,
) {
    count_weapon_hit_damage(artifact, kind, counts, log);
    let extra_ac = (artifact.to_a - randcalc_min(kind.to_a)) / AC_INCREMENT;
    if artifact.to_a > 20 {
        log_frequency_count(log, c"Adding %d for supercharged AC\n", extra_ac);
        counts[ART_IDX_MELEE_AC_SUPER as usize] += 1;
    } else if extra_ac > 0 {
        log_frequency_count(
            log,
            c"Adding %d instances of extra AC bonus for weapon\n",
            extra_ac,
        );
        counts[ART_IDX_MELEE_AC as usize] += extra_ac;
    }

    if artifact.dd > kind.dd {
        if artifact.dd - kind.dd > 2 {
            file_put(
                log.as_deref_mut(),
                c"Adding 1 for super-charged damage dice!\n",
            );
            counts[ART_IDX_MELEE_DICE_SUPER as usize] += 1;
        } else {
            file_put(log.as_deref_mut(), c"Adding 1 for extra damage dice.\n");
            counts[ART_IDX_MELEE_DICE as usize] += 1;
        }
    }
    count_ability_if(
        counts,
        log,
        artifact.weight != kind.weight,
        ART_IDX_MELEE_WEIGHT,
        c"Adding 1 for unusual weight.\n",
    );

    let blows = artifact.modifiers[OBJ_MOD_BLOWS as usize];
    if blows > 2 {
        file_put(
            log.as_deref_mut(),
            c"Adding 1 for supercharged blows (3 or more!)\n",
        );
        counts[ART_IDX_MELEE_BLOWS_SUPER as usize] += 1;
    } else if blows > 0 {
        file_put(log.as_deref_mut(), c"Adding 1 for extra blows\n");
        counts[ART_IDX_MELEE_BLOWS as usize] += 1;
    }

    for (flag, index, message) in [
        (
            OF_AGGRAVATE,
            ART_IDX_WEAPON_AGGR,
            c"Adding 1 for aggravation - weapon\n",
        ),
        (
            OF_BLESSED,
            ART_IDX_MELEE_BLESS,
            c"Adding 1 for blessed weapon\n",
        ),
        (
            OF_SEE_INVIS,
            ART_IDX_MELEE_SINV,
            c"Adding 1 for see invisible (weapon case)\n",
        ),
    ] {
        count_ability_if(
            counts,
            log,
            flag_has(&artifact.flags, OF_SIZE, flag),
            index,
            message,
        );
    }
    count_ability_if(
        counts,
        log,
        artifact.modifiers[OBJ_MOD_TUNNEL as usize] > 0,
        ART_IDX_MELEE_TUNN,
        c"Adding 1 for tunnelling bonus.\n",
    );
    count_artifact_slays_and_brands(
        game_data,
        artifact,
        counts,
        log,
        ART_IDX_MELEE_SLAY,
        ART_IDX_MELEE_BRAND,
    );
}

// src/obj-randart.c:count_bow_abilities:444-511 (static).
fn count_bow_abilities(
    game_data: &GameData,
    artifact: &Artifact,
    kind: &ObjectKind,
    counts: &mut [i32; ARTIFACT_ABILITY_COUNT],
    log: &mut Option<&mut AngFile>,
) {
    count_weapon_hit_damage(artifact, kind, counts, log);
    let extra_ac = (artifact.to_a - randcalc_min(kind.to_a) - AC_STARTVAL) / AC_INCREMENT;
    if extra_ac > 0 {
        log_frequency_count(log, c"Adding %d for AC bonus - general\n", extra_ac);
        counts[ART_IDX_GEN_AC as usize] += extra_ac;
    }
    count_ability_if(
        counts,
        log,
        flag_has(&artifact.flags, OF_SIZE, OF_AGGRAVATE),
        ART_IDX_WEAPON_AGGR,
        c"Adding 1 for aggravation - weapon\n",
    );

    let shots = artifact.modifiers[OBJ_MOD_SHOTS as usize];
    if shots > 10 {
        file_put(
            log.as_deref_mut(),
            c"Adding 1 for supercharged shots (more than 1!)\n",
        );
        counts[ART_IDX_BOW_SHOTS_SUPER as usize] += 1;
    } else if shots > 0 {
        file_put(log.as_deref_mut(), c"Adding 1 for extra shots\n");
        counts[ART_IDX_BOW_SHOTS as usize] += 1;
    }
    let might = artifact.modifiers[OBJ_MOD_MIGHT as usize];
    if might > 2 {
        file_put(
            log.as_deref_mut(),
            c"Adding 1 for supercharged might (3 or more!)\n",
        );
        counts[ART_IDX_BOW_MIGHT_SUPER as usize] += 1;
    } else if might > 0 {
        file_put(log.as_deref_mut(), c"Adding 1 for extra might\n");
        counts[ART_IDX_BOW_MIGHT as usize] += 1;
    }

    count_artifact_slays_and_brands(
        game_data,
        artifact,
        counts,
        log,
        ART_IDX_BOW_SLAY,
        ART_IDX_BOW_BRAND,
    );
}

// src/obj-randart.c:count_nonweapon_abilities:516-624 (static).
fn count_nonweapon_abilities(
    game_data: &GameData,
    artifact: &Artifact,
    kind: &ObjectKind,
    counts: &mut [i32; ARTIFACT_ABILITY_COUNT],
    log: &mut Option<&mut AngFile>,
) {
    let extra_hit = artifact.to_h - randcalc_min(kind.to_h);
    let extra_dam = artifact.to_d - randcalc_min(kind.to_d);
    let extra_ac = (artifact.to_a - randcalc_min(kind.to_a) - AC_STARTVAL) / AC_INCREMENT;
    if extra_ac > 0 {
        if artifact.to_a > 20 {
            log_frequency_count(log, c"Adding %d for supercharged AC\n", extra_ac);
            counts[ART_IDX_GEN_AC_SUPER as usize] += 1;
        } else {
            let (category, message) = match artifact.tval {
                TV_BOOTS => (ART_IDX_BOOT_AC, c"Adding %d for AC bonus - boots\n"),
                TV_GLOVES => (ART_IDX_GLOVE_AC, c"Adding %d for AC bonus - gloves\n"),
                TV_HELM | TV_CROWN => (ART_IDX_HELM_AC, c"Adding %d for AC bonus - hat\n"),
                TV_SHIELD => (ART_IDX_SHIELD_AC, c"Adding %d for AC bonus - shield\n"),
                TV_CLOAK => (ART_IDX_CLOAK_AC, c"Adding %d for AC bonus - cloak\n"),
                TV_SOFT_ARMOR | TV_HARD_ARMOR | TV_DRAG_ARMOR => {
                    (ART_IDX_ARMOR_AC, c"Adding %d for AC bonus - body armor\n")
                }
                _ => (ART_IDX_GEN_AC, c"Adding %d for AC bonus - general\n"),
            };
            log_frequency_count(log, message, extra_ac);
            counts[category as usize] += extra_ac;
        }
    }

    if extra_hit > 0 && extra_dam > 0 {
        let amount = (extra_hit + extra_dam) / (HIT_INCREMENT + DAM_INCREMENT);
        if amount > 0 {
            let (category, message) = if artifact.tval == TV_GLOVES {
                (
                    ART_IDX_GLOVE_HIT_DAM,
                    c"Adding %d instances of extra to-hit and to-dam bonus for gloves\n",
                )
            } else {
                (
                    ART_IDX_NONWEAPON_HIT_DAM,
                    c"Adding %d instances of extra to-hit and to-dam bonus for non-weapon\n",
                )
            };
            log_frequency_count(log, message, amount);
            counts[category as usize] += amount;
        }
    } else if extra_hit > 0 {
        let amount = extra_hit / HIT_INCREMENT;
        if amount > 0 {
            log_frequency_count(
                log,
                c"Adding %d instances of extra to-hit bonus for non-weapon\n",
                amount,
            );
            counts[ART_IDX_NONWEAPON_HIT as usize] += amount;
        }
    } else if extra_dam > 0 {
        let amount = extra_dam / DAM_INCREMENT;
        if amount > 0 {
            log_frequency_count(
                log,
                c"Adding %d instances of extra to-dam bonus for non-weapon\n",
                amount,
            );
            counts[ART_IDX_NONWEAPON_DAM as usize] += amount;
        }
    }

    count_ability_if(
        counts,
        log,
        artifact.weight != kind.weight,
        ART_IDX_ALLARMOR_WEIGHT,
        c"Adding 1 for unusual weight.\n",
    );
    count_ability_if(
        counts,
        log,
        flag_has(&artifact.flags, OF_SIZE, OF_AGGRAVATE),
        ART_IDX_NONWEAPON_AGGR,
        c"Adding 1 for aggravation - nonweapon\n",
    );
    count_artifact_slays_and_brands(
        game_data,
        artifact,
        counts,
        log,
        ART_IDX_NONWEAPON_SLAY,
        ART_IDX_NONWEAPON_BRAND,
    );
    for (modifier, index, message) in [
        (
            OBJ_MOD_BLOWS,
            ART_IDX_NONWEAPON_BLOWS,
            c"Adding 1 for extra blows on nonweapon\n",
        ),
        (
            OBJ_MOD_SHOTS,
            ART_IDX_NONWEAPON_SHOTS,
            c"Adding 1 for extra shots on nonweapon\n",
        ),
        (
            OBJ_MOD_TUNNEL,
            ART_IDX_GEN_TUNN,
            c"Adding 1 for tunnelling bonus - general.\n",
        ),
    ] {
        count_ability_if(
            counts,
            log,
            artifact.modifiers[modifier as usize] > 0,
            index,
            message,
        );
    }
}

// src/obj-randart.c:collect_artifact_data:1088-1096 (combat dispatch).
fn count_combat_abilities(
    game_data: &GameData,
    artifact: &Artifact,
    kind: &ObjectKind,
    counts: &mut [i32; ARTIFACT_ABILITY_COUNT],
    log: &mut Option<&mut AngFile>,
) {
    match artifact.tval {
        TV_DIGGING | TV_HAFTED | TV_POLEARM | TV_SWORD => {
            count_weapon_abilities(game_data, artifact, kind, counts, log);
        }
        TV_BOW => count_bow_abilities(game_data, artifact, kind, counts, log),
        _ => count_nonweapon_abilities(game_data, artifact, kind, counts, log),
    }
}

fn artifact_is_body_armor(artifact: &Artifact) -> bool {
    matches!(artifact.tval, TV_SOFT_ARMOR | TV_HARD_ARMOR | TV_DRAG_ARMOR)
}

// src/obj-randart.c:count_modifiers:630-759 (static).
fn count_modifiers(
    artifact: &Artifact,
    counts: &mut [i32; ARTIFACT_ABILITY_COUNT],
    log: &mut Option<&mut AngFile>,
) {
    let bonus = |modifier: i32| artifact.modifiers[modifier as usize] > 0;
    let mut stats = [
        OBJ_MOD_STR,
        OBJ_MOD_INT,
        OBJ_MOD_WIS,
        OBJ_MOD_DEX,
        OBJ_MOD_CON,
    ]
    .into_iter()
    .filter(|&modifier| bonus(modifier))
    .count() as i32;
    match artifact.tval {
        TV_HELM | TV_CROWN => {
            for (modifier, index, message) in [
                (
                    OBJ_MOD_WIS,
                    ART_IDX_HELM_WIS,
                    c"Adding 1 for WIS bonus on headgear.\n",
                ),
                (
                    OBJ_MOD_INT,
                    ART_IDX_HELM_INT,
                    c"Adding 1 for INT bonus on headgear.\n",
                ),
            ] {
                let present = bonus(modifier);
                count_ability_if(counts, log, present, index, message);
                stats -= i32::from(present);
            }
        }
        TV_SOFT_ARMOR | TV_HARD_ARMOR | TV_DRAG_ARMOR if bonus(OBJ_MOD_CON) => {
            file_put(
                log.as_deref_mut(),
                c"Adding 1 for CON bonus on body armor.\n",
            );
            counts[ART_IDX_ARMOR_CON as usize] += 1;
            stats -= 1;
        }
        TV_GLOVES if bonus(OBJ_MOD_DEX) => {
            file_put(log.as_deref_mut(), c"Adding 1 for DEX bonus on gloves.\n");
            counts[ART_IDX_GLOVE_DEX as usize] += 1;
            stats -= 1;
        }
        _ => {}
    }
    if stats > 0 {
        log_frequency_count(log, c"Adding %d for stat bonuses - general.\n", stats);
        counts[ART_IDX_GEN_STAT as usize] += stats;
    }

    let (stealth, stealth_message) = match artifact.tval {
        TV_BOOTS => (
            ART_IDX_BOOT_STEALTH,
            c"Adding 1 for stealth bonus on boots.\n",
        ),
        TV_CLOAK => (
            ART_IDX_CLOAK_STEALTH,
            c"Adding 1 for stealth bonus on cloak.\n",
        ),
        TV_SOFT_ARMOR | TV_HARD_ARMOR | TV_DRAG_ARMOR => (
            ART_IDX_ARMOR_STEALTH,
            c"Adding 1 for stealth bonus on armor.\n",
        ),
        _ => (
            ART_IDX_GEN_STEALTH,
            c"Adding 1 for stealth bonus - general.\n",
        ),
    };
    let (moves, moves_message) = if artifact.tval == TV_BOOTS {
        (ART_IDX_BOOT_MOVES, c"Adding 1 for moves bonus on boots.\n")
    } else {
        (ART_IDX_GEN_MOVES, c"Adding 1 for moves bonus - general.\n")
    };
    for (modifier, index, message) in [
        (OBJ_MOD_STEALTH, stealth, stealth_message),
        (
            OBJ_MOD_SEARCH,
            ART_IDX_GEN_SEARCH,
            c"Adding 1 for search bonus - general.\n",
        ),
        (
            OBJ_MOD_INFRA,
            ART_IDX_GEN_INFRA,
            c"Adding 1 for infravision bonus - general.\n",
        ),
        (
            OBJ_MOD_DAM_RED,
            ART_IDX_GEN_DAM_RED,
            c"Adding 1 for damage reduction bonus - general.\n",
        ),
        (OBJ_MOD_MOVES, moves, moves_message),
    ] {
        count_ability_if(counts, log, bonus(modifier), index, message);
    }

    let speed = artifact.modifiers[OBJ_MOD_SPEED as usize];
    if speed > 0 {
        let (index, message) = if speed > 7 {
            (
                ART_IDX_GEN_SPEED_SUPER,
                c"Adding 1 for supercharged speed bonus!\n",
            )
        } else if artifact.tval == TV_BOOTS {
            (
                ART_IDX_BOOT_SPEED,
                c"Adding 1 for normal speed bonus on boots.\n",
            )
        } else {
            (
                ART_IDX_GEN_SPEED,
                c"Adding 1 for normal speed bonus - general.\n",
            )
        };
        file_put(log.as_deref_mut(), message);
        counts[index as usize] += 1;
    }
    count_ability_if(
        counts,
        log,
        bonus(OBJ_MOD_LIGHT),
        ART_IDX_GEN_LIGHT,
        c"Adding 1 for light radius - general.\n",
    );
}

// src/obj-randart.c:count_low_resists:764-811 (static).
fn count_low_resists(
    artifact: &Artifact,
    counts: &mut [i32; ARTIFACT_ABILITY_COUNT],
    log: &mut Option<&mut AngFile>,
) {
    let levels = [ELEM_ACID, ELEM_ELEC, ELEM_FIRE, ELEM_COLD]
        .map(|element| artifact.el_info[element as usize].res_level);
    let immunities = levels.iter().filter(|&&level| level == 3).count() as i32;
    log_frequency_count(log, c"Adding %d for immunities.\n", immunities);
    counts[ART_IDX_GEN_IMMUNE as usize] += immunities;
    let resists = levels.iter().filter(|&&level| level == 1).count() as i32;
    if resists == 0 {
        return;
    }
    if artifact_is_body_armor(artifact) && resists == 4 {
        file_put(
            log.as_deref_mut(),
            c"Adding 1 for ALL LOW RESISTS on body armor.\n",
        );
        counts[ART_IDX_ARMOR_ALLRES as usize] += 1;
        return;
    }
    let (index, message) = if artifact.tval == TV_SHIELD {
        (
            ART_IDX_SHIELD_LRES,
            c"Adding %d for low resists on shield.\n",
        )
    } else if artifact_is_body_armor(artifact) {
        (
            ART_IDX_ARMOR_LRES,
            c"Adding %d for low resists on body armor.\n",
        )
    } else {
        (ART_IDX_GEN_LRES, c"Adding %d for low resists - general.\n")
    };
    log_frequency_count(log, message, resists);
    counts[index as usize] += resists;
}

// src/obj-randart.c:count_high_resists:816-931 (static).
fn count_high_resists(
    artifact: &Artifact,
    counts: &mut [i32; ARTIFACT_ABILITY_COUNT],
    log: &mut Option<&mut AngFile>,
) {
    let resist = |element: i32| artifact.el_info[element as usize].res_level == 1;
    let protects = |flag| flag_has(&artifact.flags, OF_SIZE, flag);
    let (blindness, blindness_message) = if matches!(artifact.tval, TV_HELM | TV_CROWN) {
        (
            ART_IDX_HELM_RBLIND,
            c"Adding 1 for resist blindness - headgear.\n",
        )
    } else {
        (
            ART_IDX_GEN_RBLIND,
            c"Adding 1 for resist blindness - general.\n",
        )
    };
    let protections = [
        (
            resist(ELEM_POIS),
            ART_IDX_GEN_RPOIS,
            c"Adding 1 for resist poison - general.\n",
        ),
        (
            protects(OF_PROT_FEAR),
            ART_IDX_GEN_RFEAR,
            c"Adding 1 for resist fear - general.\n",
        ),
        (
            resist(ELEM_LIGHT),
            ART_IDX_GEN_RLIGHT,
            c"Adding 1 for resist light - general.\n",
        ),
        (
            resist(ELEM_DARK),
            ART_IDX_GEN_RDARK,
            c"Adding 1 for resist dark - general.\n",
        ),
        (protects(OF_PROT_BLIND), blindness, blindness_message),
        (
            protects(OF_PROT_CONF),
            ART_IDX_GEN_RCONF,
            c"Adding 1 for resist confusion - general.\n",
        ),
        (
            resist(ELEM_SOUND),
            ART_IDX_GEN_RSOUND,
            c"Adding 1 for resist sound - general.\n",
        ),
        (
            resist(ELEM_SHARD),
            ART_IDX_GEN_RSHARD,
            c"Adding 1 for resist shards - general.\n",
        ),
        (
            resist(ELEM_NEXUS),
            ART_IDX_GEN_RNEXUS,
            c"Adding 1 for resist nexus - general.\n",
        ),
        (
            resist(ELEM_NETHER),
            ART_IDX_GEN_RNETHER,
            c"Adding 1 for resist nether - general.\n",
        ),
        (
            resist(ELEM_CHAOS),
            ART_IDX_GEN_RCHAOS,
            c"Adding 1 for resist chaos - general.\n",
        ),
        (
            resist(ELEM_DISEN),
            ART_IDX_GEN_RDISEN,
            c"Adding 1 for resist disenchantment - general.\n",
        ),
        (
            protects(OF_PROT_STUN),
            ART_IDX_GEN_PSTUN,
            c"Adding 1 for res_stun - general.\n",
        ),
    ];
    if artifact_is_body_armor(artifact) {
        let amount = protections
            .iter()
            .filter(|(present, _, _)| *present)
            .count() as i32;
        log_frequency_count(log, c"Adding %d for high resists on body armor.\n", amount);
        counts[ART_IDX_ARMOR_HRES as usize] += amount;
    }
    for (present, index, message) in protections {
        count_ability_if(counts, log, present, index, message);
    }
}

// src/obj-randart.c:count_abilities:943-1053 (static).
fn count_abilities(
    artifact: &Artifact,
    kind: &ObjectKind,
    counts: &mut [i32; ARTIFACT_ABILITY_COUNT],
    log: &mut Option<&mut AngFile>,
) {
    let has_flag = |flag| flag_has(&artifact.flags, OF_SIZE, flag);
    let sustains = [
        OF_SUST_STR,
        OF_SUST_INT,
        OF_SUST_WIS,
        OF_SUST_DEX,
        OF_SUST_CON,
    ]
    .into_iter()
    .filter(|&flag| has_flag(flag))
    .count() as i32;
    if sustains > 0 {
        log_frequency_count(log, c"Adding %d for stat sustains.\n", sustains);
        counts[ART_IDX_GEN_SUST as usize] += sustains;
    }

    let headgear = matches!(artifact.tval, TV_HELM | TV_CROWN);
    let boots = artifact.tval == TV_BOOTS;
    let melee = matches!(
        artifact.tval,
        TV_DIGGING | TV_HAFTED | TV_POLEARM | TV_SWORD
    );
    let abilities = [
        (
            has_flag(OF_FREE_ACT),
            if artifact.tval == TV_GLOVES {
                (ART_IDX_GLOVE_FA, c"Adding 1 for free action on gloves.\n")
            } else {
                (ART_IDX_GEN_FA, c"Adding 1 for free action - general.\n")
            },
        ),
        (
            has_flag(OF_HOLD_LIFE),
            if artifact_is_body_armor(artifact) {
                (ART_IDX_ARMOR_HLIFE, c"Adding 1 for hold life on armor.\n")
            } else {
                (ART_IDX_GEN_HLIFE, c"Adding 1 for hold life - general.\n")
            },
        ),
        (
            has_flag(OF_FEATHER),
            if boots {
                (
                    ART_IDX_BOOT_FEATHER,
                    c"Adding 1 for feather fall on boots.\n",
                )
            } else {
                (
                    ART_IDX_GEN_FEATHER,
                    c"Adding 1 for feather fall - general.\n",
                )
            },
        ),
        (
            !melee && has_flag(OF_SEE_INVIS),
            if headgear {
                (
                    ART_IDX_HELM_SINV,
                    c"Adding 1 for see invisible - headgear.\n",
                )
            } else {
                (ART_IDX_GEN_SINV, c"Adding 1 for see invisible - general.\n")
            },
        ),
        (
            has_flag(OF_TELEPATHY),
            if headgear {
                (ART_IDX_HELM_ESP, c"Adding 1 for ESP on headgear.\n")
            } else {
                (ART_IDX_GEN_ESP, c"Adding 1 for ESP - general.\n")
            },
        ),
        (
            has_flag(OF_SLOW_DIGEST),
            (
                ART_IDX_GEN_SDIG,
                c"Adding 1 for slow digestion - general.\n",
            ),
        ),
        (
            has_flag(OF_REGEN),
            (ART_IDX_GEN_REGEN, c"Adding 1 for regeneration - general.\n"),
        ),
        (
            has_flag(OF_TRAP_IMMUNE),
            if boots {
                (
                    ART_IDX_BOOT_TRAP_IMM,
                    c"Adding 1 for trap immunity on boots.\n",
                )
            } else {
                (
                    ART_IDX_GEN_TRAP_IMM,
                    c"Adding 1 for trap immunity - general.\n",
                )
            },
        ),
        (
            artifact.activation.is_some() || kind.activation.is_some(),
            (ART_IDX_GEN_ACTIV, c"Adding 1 for activation.\n"),
        ),
    ];
    for (present, (index, message)) in abilities {
        count_ability_if(counts, log, present, index, message);
    }
}

struct ArtifactObservations {
    ability_counts: [i32; ARTIFACT_ABILITY_COUNT],
    type_counts: [i32; TV_MAX],
}

fn is_fixed_artifact(artifact: &Artifact) -> bool {
    const SPECIAL_ARTIFACT_IDENTIFIER: &[u8] = b"The One Ring";
    artifact.name.as_deref().is_some_and(|name| {
        name.to_bytes()
            .windows(SPECIAL_ARTIFACT_IDENTIFIER.len())
            .any(|part| part == SPECIAL_ARTIFACT_IDENTIFIER)
    })
}

// src/obj-randart.c:collect_artifact_data:1059-1103 (static).
fn collect_artifact_data(
    game_data: &GameData,
    baseline: &ArtifactPowerBaseline,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    log: &mut Option<&mut AngFile>,
) -> ArtifactObservations {
    let artifacts = &game_data.artifacts.records;
    assert_eq!(artifacts.len(), baseline.entries.len());
    let mut observations = ArtifactObservations {
        ability_counts: [0; ARTIFACT_ABILITY_COUNT],
        type_counts: [0; TV_MAX],
    };

    for (index, (artifact, baseline_entry)) in artifacts.iter().zip(&baseline.entries).enumerate() {
        file_putf(
            log.as_deref_mut(),
            c"Current artifact index is %lu\n",
            &[Unsigned(index as u64)],
        );
        if baseline_entry.power < 0 || artifact.tval == TV_NULL {
            continue;
        }
        let Some(kind) = lookup_kind(
            &game_data.object_kinds.records,
            messages,
            event_bus,
            artifact.tval,
            artifact.sval,
        ) else {
            continue;
        };
        if is_fixed_artifact(artifact) || flag_has(&kind.kind_flags, KF_SIZE, KF_QUEST_ART) {
            continue;
        }

        observations.type_counts[kind.tval as usize] += 1;
        file_putf(
            log.as_deref_mut(),
            c"Base item is %lu\n",
            &[Unsigned(u64::from(kind.kidx))],
        );
        let counts = &mut observations.ability_counts;
        count_combat_abilities(game_data, artifact, kind, counts, log);
        count_modifiers(artifact, counts, log);
        count_low_resists(artifact, counts, log);
        count_high_resists(artifact, counts, log);
        count_abilities(artifact, kind, counts, log);
    }
    observations
}

struct ArtifactFrequencies {
    ability_weights: [i32; ARTIFACT_ABILITY_COUNT],
    type_weights: [i32; TV_MAX],
    cumulative_types: [i32; TV_MAX],
}

// Item-specific ability index lists shared by scaling and selection.
// src/obj-randart.c:52-124.
const BOW_ABILITIES: &[i32] = &[
    ART_IDX_BOW_SHOTS,
    ART_IDX_BOW_MIGHT,
    ART_IDX_BOW_BRAND,
    ART_IDX_BOW_SLAY,
];
const WEAPON_ABILITIES: &[i32] = &[ART_IDX_WEAPON_HIT, ART_IDX_WEAPON_DAM, ART_IDX_WEAPON_AGGR];
const NONWEAPON_ABILITIES: &[i32] = &[
    ART_IDX_NONWEAPON_HIT,
    ART_IDX_NONWEAPON_DAM,
    ART_IDX_NONWEAPON_HIT_DAM,
    ART_IDX_NONWEAPON_AGGR,
    ART_IDX_NONWEAPON_BRAND,
    ART_IDX_NONWEAPON_SLAY,
    ART_IDX_NONWEAPON_BLOWS,
    ART_IDX_NONWEAPON_SHOTS,
];
const MELEE_ABILITIES: &[i32] = &[
    ART_IDX_MELEE_BLESS,
    ART_IDX_MELEE_SINV,
    ART_IDX_MELEE_BRAND,
    ART_IDX_MELEE_SLAY,
    ART_IDX_MELEE_BLOWS,
    ART_IDX_MELEE_AC,
    ART_IDX_MELEE_DICE,
    ART_IDX_MELEE_WEIGHT,
    ART_IDX_MELEE_TUNN,
];
const ALL_ARMOR_ABILITIES: &[i32] = &[ART_IDX_ALLARMOR_WEIGHT];
const BOOT_ABILITIES: &[i32] = &[
    ART_IDX_BOOT_AC,
    ART_IDX_BOOT_FEATHER,
    ART_IDX_BOOT_STEALTH,
    ART_IDX_BOOT_TRAP_IMM,
    ART_IDX_BOOT_SPEED,
    ART_IDX_BOOT_MOVES,
];
const GLOVE_ABILITIES: &[i32] = &[
    ART_IDX_GLOVE_AC,
    ART_IDX_GLOVE_HIT_DAM,
    ART_IDX_GLOVE_FA,
    ART_IDX_GLOVE_DEX,
];
const HEADGEAR_ABILITIES: &[i32] = &[
    ART_IDX_HELM_AC,
    ART_IDX_HELM_RBLIND,
    ART_IDX_HELM_ESP,
    ART_IDX_HELM_SINV,
    ART_IDX_HELM_WIS,
    ART_IDX_HELM_INT,
];
const SHIELD_ABILITIES: &[i32] = &[ART_IDX_SHIELD_AC, ART_IDX_SHIELD_LRES];
const CLOAK_ABILITIES: &[i32] = &[ART_IDX_CLOAK_AC, ART_IDX_CLOAK_STEALTH];
const BODY_ARMOR_ABILITIES: &[i32] = &[
    ART_IDX_ARMOR_AC,
    ART_IDX_ARMOR_STEALTH,
    ART_IDX_ARMOR_HLIFE,
    ART_IDX_ARMOR_CON,
    ART_IDX_ARMOR_LRES,
    ART_IDX_ARMOR_ALLRES,
    ART_IDX_ARMOR_HRES,
];

// src/obj-randart.c:rescale_freqs:1124-1204 (static).
fn rescale_freqs(baseline: &ArtifactPowerBaseline, weights: &mut [i32; ARTIFACT_ABILITY_COUNT]) {
    let categories = &baseline.categories;
    let nonweapons = baseline.total - categories.melee - categories.bow;
    let all_armor = categories.armor
        + categories.boots
        + categories.shield
        + categories.headgear
        + categories.cloak
        + categories.gloves;

    let groups = [
        (BOW_ABILITIES, categories.bow),
        (WEAPON_ABILITIES, categories.bow + categories.melee),
        (NONWEAPON_ABILITIES, nonweapons),
        (MELEE_ABILITIES, categories.melee),
        (ALL_ARMOR_ABILITIES, all_armor),
        (BOOT_ABILITIES, categories.boots),
        (GLOVE_ABILITIES, categories.gloves),
        (HEADGEAR_ABILITIES, categories.headgear),
        (SHIELD_ABILITIES, categories.shield),
        (CLOAK_ABILITIES, categories.cloak),
        (BODY_ARMOR_ABILITIES, categories.armor),
    ];
    for (indices, denominator) in groups {
        for &index in indices {
            let weight = &mut weights[index as usize];
            *weight = *weight * baseline.total / denominator;
        }
    }
}

// src/obj-randart.c:adjust_freqs:1214-1265 (static).
fn adjust_freqs(weights: &mut [i32; ARTIFACT_ABILITY_COUNT]) {
    for (index, minimum) in [
        (ART_IDX_GEN_RFEAR, 5),
        (ART_IDX_MELEE_DICE_SUPER, 5),
        (ART_IDX_BOW_SHOTS_SUPER, 5),
        (ART_IDX_BOW_MIGHT_SUPER, 5),
        (ART_IDX_MELEE_BLOWS_SUPER, 5),
        (ART_IDX_GEN_SPEED_SUPER, 5),
        (ART_IDX_GEN_AC, 5),
        (ART_IDX_GEN_TUNN, 5),
        (ART_IDX_NONWEAPON_BRAND, 2),
        (ART_IDX_NONWEAPON_SLAY, 1),
        (ART_IDX_BOW_BRAND, 2),
        (ART_IDX_BOW_SLAY, 2),
        (ART_IDX_NONWEAPON_BLOWS, 1),
        (ART_IDX_NONWEAPON_SHOTS, 1),
        (ART_IDX_GEN_AC_SUPER, 5),
        (ART_IDX_MELEE_AC, 5),
        (ART_IDX_GEN_PSTUN, 3),
    ] {
        let weight = &mut weights[index as usize];
        *weight = (*weight).max(minimum);
    }

    weights[ART_IDX_NONWEAPON_AGGR as usize] /= 2;
    weights[ART_IDX_WEAPON_AGGR as usize] /= 2;
}

/// Normalize raw ability and base-type observations. As in C, each category
/// used as a divisor must have at least one entry, and the arithmetic must
/// fit in a signed 32-bit integer.
// src/obj-randart.c:parse_frequencies:1286-1317 (numeric stages).
fn normalize_artifact_frequencies(
    baseline: &ArtifactPowerBaseline,
    mut ability_weights: [i32; ARTIFACT_ABILITY_COUNT],
    mut type_weights: [i32; TV_MAX],
    mut log: Option<&mut AngFile>,
) -> ArtifactFrequencies {
    for tval in [TV_POLEARM, TV_SWORD] {
        let weight = &mut type_weights[tval as usize];
        *weight = *weight * 2 / 3;
    }
    if let Some(log) = log.as_deref_mut() {
        for (index, &weight) in ability_weights.iter().enumerate() {
            file_putf(
                Some(log),
                c"Frequency of ability %lu: %d\n",
                &[Unsigned(index as u64), Signed(i64::from(weight))],
            );
        }
        for (index, &weight) in type_weights.iter().enumerate() {
            file_putf(
                Some(log),
                c"Frequency of %s: %d\n",
                &[
                    Text(tval_find_name(index as i32).unwrap_or_default().to_owned()),
                    Signed(i64::from(weight)),
                ],
            );
        }
    }
    rescale_freqs(baseline, &mut ability_weights);
    adjust_freqs(&mut ability_weights);

    if let Some(log) = log.as_deref_mut() {
        for (index, &weight) in ability_weights.iter().enumerate() {
            file_putf(
                Some(log),
                c"Rescaled frequency of ability %lu: %d\n",
                &[Unsigned(index as u64), Signed(i64::from(weight))],
            );
        }
    }

    let mut total = 0;
    let cumulative_types = type_weights.map(|weight| {
        total += weight;
        total
    });
    if let Some(log) = log {
        for (index, &weight) in cumulative_types.iter().enumerate() {
            file_putf(
                Some(log),
                c"Cumulative frequency of %s is: %d\n",
                &[
                    Text(tval_find_name(index as i32).unwrap_or_default().to_owned()),
                    Signed(i64::from(weight)),
                ],
            );
        }
    }
    ArtifactFrequencies {
        ability_weights,
        type_weights,
        cumulative_types,
    }
}

// src/obj-randart.c:parse_frequencies:1273-1323 (static).
fn parse_frequencies(
    game_data: &GameData,
    baseline: &ArtifactPowerBaseline,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    mut log: Option<&mut AngFile>,
) -> ArtifactFrequencies {
    file_put(
        log.as_deref_mut(),
        c"\n****** BEGINNING GENERATION OF FREQUENCIES\n\n",
    );
    let observations = collect_artifact_data(game_data, baseline, messages, event_bus, &mut log);
    normalize_artifact_frequencies(
        baseline,
        observations.ability_counts,
        observations.type_counts,
        log,
    )
}

/// Build cumulative ability weights for this item type from the normalized table.
/// Each signed prefix must fit an `i32`.
/// `src/obj-randart.c:build_freq_table:1505-1620` (static).
fn build_freq_table(
    tval: i32,
    data: &ArtifactFrequencies,
) -> Option<[i32; ARTIFACT_ABILITY_COUNT]> {
    let groups: [&[i32]; 3] = match tval {
        TV_BOW => [WEAPON_ABILITIES, BOW_ABILITIES, &[]],
        TV_DIGGING | TV_HAFTED | TV_POLEARM | TV_SWORD => [WEAPON_ABILITIES, MELEE_ABILITIES, &[]],
        TV_BOOTS => [NONWEAPON_ABILITIES, ALL_ARMOR_ABILITIES, BOOT_ABILITIES],
        TV_GLOVES => [NONWEAPON_ABILITIES, ALL_ARMOR_ABILITIES, GLOVE_ABILITIES],
        TV_HELM | TV_CROWN => [NONWEAPON_ABILITIES, ALL_ARMOR_ABILITIES, HEADGEAR_ABILITIES],
        TV_SHIELD => [NONWEAPON_ABILITIES, ALL_ARMOR_ABILITIES, SHIELD_ABILITIES],
        TV_CLOAK => [NONWEAPON_ABILITIES, ALL_ARMOR_ABILITIES, CLOAK_ABILITIES],
        TV_SOFT_ARMOR | TV_HARD_ARMOR | TV_DRAG_ARMOR => [
            NONWEAPON_ABILITIES,
            ALL_ARMOR_ABILITIES,
            BODY_ARMOR_ABILITIES,
        ],
        _ => [NONWEAPON_ABILITIES, &[], &[]],
    };

    let mut cumulative = [0; ARTIFACT_ABILITY_COUNT];
    for &index in groups.into_iter().flatten() {
        cumulative[index as usize] = data.ability_weights[index as usize];
    }
    // The pinned art_idx_gen list contains every index in this range.
    let general = ART_IDX_GEN_STAT as usize..=ART_IDX_GEN_TRAP_IMM as usize;
    cumulative[general.clone()].copy_from_slice(&data.ability_weights[general]);

    let mut prefix = 0i32;
    for weight in &mut cumulative {
        prefix = prefix.checked_add(*weight)?;
        *weight = prefix;
    }
    Some(cumulative)
}

/// Select the first qualifying prefix from the caller's RNG draw.
/// `src/obj-randart.c:choose_ability:2121-2139` (static).
fn choose_ability(rng: &mut Rng, freq_table: &[i32; ARTIFACT_ABILITY_COUNT]) -> Option<usize> {
    let total = freq_table[ARTIFACT_ABILITY_COUNT - 1];
    // Rand_div accepts bounds through 2^28. A zero bound returns zero without
    // advancing the RNG, so randint1(0) can still match an earlier positive prefix.
    if !(0..=0x1000_0000).contains(&total) {
        return None;
    }
    let roll = rng.randint1(total);
    freq_table.iter().position(|&prefix| prefix >= roll)
}

// Generation limits from src/obj-randart.h:27-45 and src/obj-power.h:67-76.
const MAX_TRIES: usize = 200;
const AGGR_POWER: i32 = 300;
const INHIBIT_BLOWS: i32 = 3;
const INHIBIT_MIGHT: i32 = 4;
const INHIBIT_SHOTS: i32 = 21;

fn artifact_is_melee(tval: i32) -> bool {
    matches!(tval, TV_DIGGING | TV_HAFTED | TV_POLEARM | TV_SWORD)
}

// src/obj-randart.c:artifact_prep:1383-1489 (static).
fn artifact_prep(
    game_data: &GameData,
    rng: &mut Rng,
    artifact: &mut Artifact,
    kind: &ObjectKind,
    log: Option<&mut AngFile>,
) {
    artifact.tval = kind.tval;
    artifact.sval = kind.sval;
    artifact.to_h = randcalc_min(kind.to_h);
    artifact.to_d = randcalc_min(kind.to_d);
    artifact.to_a = randcalc_min(kind.to_a);
    artifact.ac = kind.ac;
    artifact.dd = kind.dd;
    artifact.ds = kind.ds;
    artifact.weight = kind.weight;
    artifact.flags = kind.flags;
    artifact.slays.clear();
    copy_slays(
        game_data,
        &mut artifact.slays,
        (!kind.slays.is_empty()).then_some(&kind.slays),
    );
    artifact.brands.clear();
    copy_brands(
        game_data,
        &mut artifact.brands,
        (!kind.brands.is_empty()).then_some(&kind.brands),
    );
    artifact.curses.clone_from(&kind.curses);
    artifact.activation = None;
    artifact.alt_msg = None;
    artifact.level = if let Some(activation) = kind.activation {
        game_data.activations.records[activation.0 as usize].level
    } else if kind.effect.is_some() {
        kind.level
    } else {
        0
    };
    artifact.time = RandomValue::default();
    artifact.modifiers = kind.modifiers.map(randcalc_min);
    artifact.el_info = kind.el_info;
    for element in &mut artifact.el_info[ELEM_BASE_MIN as usize..ELEM_HIGH_MIN as usize] {
        element.flags |= EL_INFO_IGNORE as u8;
    }

    match kind.tval {
        TV_BOW | TV_DIGGING | TV_HAFTED | TV_SWORD | TV_POLEARM => {
            artifact.to_h += HIT_STARTVAL / 2 + rng.randint0(HIT_STARTVAL);
            artifact.to_d += DAM_STARTVAL / 2 + rng.randint0(DAM_STARTVAL);
            file_putf(
                log,
                c"Assigned basic stats, to_hit: %d, to_dam: %d\n",
                &[
                    Signed(i64::from(artifact.to_h)),
                    Signed(i64::from(artifact.to_d)),
                ],
            );
        }
        TV_BOOTS | TV_GLOVES | TV_HELM | TV_CROWN | TV_SHIELD | TV_CLOAK | TV_SOFT_ARMOR
        | TV_HARD_ARMOR | TV_DRAG_ARMOR => {
            artifact.to_a += AC_STARTVAL / 2 + rng.randint0(AC_STARTVAL);
            file_putf(
                log,
                c"Assigned basic stats, AC bonus: %d\n",
                &[Signed(i64::from(artifact.to_a))],
            );
        }
        TV_LIGHT => {
            flag_off(&mut artifact.flags, OF_SIZE, OF_TAKES_FUEL);
            flag_off(&mut artifact.flags, OF_SIZE, OF_BURNS_OUT);
            flag_on(&mut artifact.flags, OF_SIZE, OF_NO_FUEL);
            if kind.kidx >= u32::from(game_data.constants.ordinary_kind_max) {
                artifact.modifiers[OBJ_MOD_LIGHT as usize] = 3;
            }
        }
        _ => (),
    }
}

// src/obj-randart.c:try_supercharge:1627-1714 (static).
fn try_supercharge(
    rng: &mut Rng,
    artifact: &mut Artifact,
    target: i32,
    data: &ArtifactFrequencies,
    count: i32,
    mut log: Option<&mut AngFile>,
) {
    let melee = artifact_is_melee(artifact.tval);
    let bow = artifact.tval == TV_BOW;
    let trial =
        |index: i32, rng: &mut Rng| rng.randint0(count) < data.ability_weights[index as usize];
    if melee {
        if trial(ART_IDX_MELEE_DICE_SUPER, rng) {
            artifact.dd += 3 + rng.randint0(4);
            file_putf(
                log.as_deref_mut(),
                c"Supercharging damage dice!  (Now %d dice)\n",
                &[Signed(i64::from(artifact.dd))],
            );
        } else if trial(ART_IDX_MELEE_BLOWS_SUPER, rng) {
            artifact.modifiers[OBJ_MOD_BLOWS as usize] = INHIBIT_BLOWS - 1;
            file_putf(
                log.as_deref_mut(),
                c"Supercharging melee blows! (%+d blows)\n",
                &[Signed(i64::from(INHIBIT_BLOWS - 1))],
            );
        }
    }
    if bow {
        if trial(ART_IDX_BOW_SHOTS_SUPER, rng) {
            artifact.modifiers[OBJ_MOD_SHOTS as usize] = INHIBIT_SHOTS - 1;
            file_putf(
                log.as_deref_mut(),
                c"Supercharging shots! (%+d extra shots)\n",
                &[Signed(i64::from(INHIBIT_SHOTS - 1))],
            );
        } else if trial(ART_IDX_BOW_MIGHT_SUPER, rng) {
            artifact.modifiers[OBJ_MOD_MIGHT as usize] = INHIBIT_MIGHT - 1;
            file_putf(
                log.as_deref_mut(),
                c"Supercharging might! (%+d extra might)\n",
                &[Signed(i64::from(INHIBIT_MIGHT - 1))],
            );
        }
    }
    if trial(ART_IDX_GEN_SPEED_SUPER, rng)
        || (artifact.tval == TV_BOOTS && trial(ART_IDX_BOOT_SPEED, rng))
    {
        let speed = &mut artifact.modifiers[OBJ_MOD_SPEED as usize];
        *speed = 5 + rng.randint0(6);
        if rng.one_in_(2) {
            *speed += rng.randint1(3);
        }
        if rng.one_in_(6) {
            *speed += 1 + rng.randint1(6);
        }
        file_putf(
            log.as_deref_mut(),
            c"Supercharging speed for this item!  (New speed bonus is %d)\n",
            &[Signed(i64::from(*speed))],
        );
    }
    if !bow
        && trial(
            if melee {
                ART_IDX_MELEE_AC_SUPER
            } else {
                ART_IDX_GEN_AC_SUPER
            },
            rng,
        )
    {
        artifact.to_a += 19 + rng.randint1(11);
        if rng.one_in_(2) {
            artifact.to_a += rng.randint1(10);
        }
        if rng.one_in_(6) {
            artifact.to_a += rng.randint1(20);
        }
        file_putf(
            log.as_deref_mut(),
            c"Supercharging AC! New AC bonus is %d\n",
            &[Signed(i64::from(artifact.to_a))],
        );
    }
    let aggravation = if melee || bow {
        ART_IDX_WEAPON_AGGR
    } else {
        ART_IDX_NONWEAPON_AGGR
    };
    if trial(aggravation, rng) && target > AGGR_POWER {
        flag_on(&mut artifact.flags, OF_SIZE, OF_AGGRAVATE);
        file_put(log, c"Adding aggravation\n");
    }
}

#[test]
fn supercharge_diagnostics_match_pinned_c_decisions_and_rng() {
    use crate::base::file::{file_close, file_open, FileMode, FileType, StdHost};
    use std::time::{SystemTime, UNIX_EPOCH};

    const COUNT: i32 = 16;
    let mut rows = include_str!("../../../parity/tests/fixtures/randart-supercharge-direct.tsv")
        .lines()
        .peekable();
    assert_eq!(
        rows.next(),
        Some("case\ttval\tseed\ttarget\tdice\tarmor\tblows\tshots\tmight\tspeed\taggravate\tquick\tnext")
    );
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!("angband-randart-supercharge-{nonce}"));
    let filename = CString::new(path.as_os_str().as_encoded_bytes()).unwrap();
    let mut cases = 0;
    while let Some(row) = rows.next() {
        let fields: Vec<_> = row.split('\t').collect();
        let [case, tval, seed, target, dice, armor, blows, shots, might, speed, aggravate, quick, next] =
            fields.as_slice()
        else {
            panic!("invalid supercharge fixture row: {row}");
        };
        let mut expected_log = String::new();
        while let Some(line) = rows.next_if(|line| line.starts_with("log\t")) {
            expected_log.push_str(line.strip_prefix("log\t").unwrap());
            expected_log.push('\n');
        }
        let enabled: &[i32] = match *case {
            "quiet-no-ability" => &[],
            "dice-before-blows" => &[ART_IDX_MELEE_DICE_SUPER, ART_IDX_MELEE_BLOWS_SUPER],
            "blows-after-failed-dice" => &[ART_IDX_MELEE_BLOWS_SUPER],
            "shots-before-might" => &[
                ART_IDX_BOW_SHOTS_SUPER,
                ART_IDX_BOW_MIGHT_SUPER,
                ART_IDX_GEN_AC_SUPER,
            ],
            "might-after-failed-shots" => &[ART_IDX_BOW_MIGHT_SUPER],
            "general-speed-before-boot-speed" => &[ART_IDX_GEN_SPEED_SUPER, ART_IDX_BOOT_SPEED],
            "boot-speed-after-failed-general" => &[ART_IDX_BOOT_SPEED],
            "ordinary-armor-and-speed" => &[ART_IDX_GEN_AC_SUPER, ART_IDX_GEN_SPEED_SUPER],
            "melee-armor-and-aggravation" => &[ART_IDX_MELEE_AC_SUPER, ART_IDX_WEAPON_AGGR],
            "nonweapon-aggravation" | "aggravation-target-boundary" => &[ART_IDX_NONWEAPON_AGGR],
            _ => panic!("unknown supercharge fixture case: {case}"),
        };
        let mut data = ArtifactFrequencies {
            ability_weights: [0; ARTIFACT_ABILITY_COUNT],
            type_weights: [0; TV_MAX],
            cumulative_types: [0; TV_MAX],
        };
        for &ability in enabled {
            data.ability_weights[ability as usize] = COUNT;
        }
        let mut artifact = Artifact {
            tval: tval.parse().unwrap(),
            dd: 1,
            to_a: 3,
            ..Artifact::default()
        };
        let mut rng = Rng::default();
        rng.rand_value = seed.parse().unwrap();
        let mut quiet_artifact = artifact.clone();
        let mut quiet_rng = rng.clone();
        let target = target.parse().unwrap();

        let mut file = file_open(&mut StdHost, &filename, FileMode::Write, FileType::Text).unwrap();
        try_supercharge(
            &mut rng,
            &mut artifact,
            target,
            &data,
            COUNT,
            Some(&mut file),
        );
        assert!(file_close(file), "{case}");
        let observed_log = std::fs::read_to_string(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        assert_eq!(observed_log, expected_log, "{case}");
        try_supercharge(
            &mut quiet_rng,
            &mut quiet_artifact,
            target,
            &data,
            COUNT,
            None,
        );
        assert_eq!(artifact, quiet_artifact, "{case}");
        assert_eq!(rng, quiet_rng, "{case}");
        for (observed, expected) in [
            (artifact.dd, dice),
            (artifact.to_a, armor),
            (artifact.modifiers[OBJ_MOD_BLOWS as usize], blows),
            (artifact.modifiers[OBJ_MOD_SHOTS as usize], shots),
            (artifact.modifiers[OBJ_MOD_MIGHT as usize], might),
            (artifact.modifiers[OBJ_MOD_SPEED as usize], speed),
        ] {
            assert_eq!(observed, expected.parse::<i32>().unwrap(), "{case}");
        }
        assert_eq!(
            flag_has(&artifact.flags, OF_SIZE, OF_AGGRAVATE),
            *aggravate == "1",
            "{case}"
        );
        assert_eq!(rng.rand_value, quick.parse::<u32>().unwrap(), "{case}");
        assert_eq!(rng.randint0(65536), next.parse::<i32>().unwrap(), "{case}");
        cases += 1;
    }
    assert_eq!(cases, 11);
}

// src/obj-randart.c:add_flag:1721-1731 (static).
fn add_flag(
    game_data: &GameData,
    artifact: &mut Artifact,
    flag: i32,
    log: &mut Option<&mut AngFile>,
) -> bool {
    use crate::obj::properties::lookup_obj_property;
    use crate::obj::types::OBJ_PROPERTY_FLAG;
    use crate::types::state::VariadicArg::Text;

    if !flag_on(&mut artifact.flags, OF_SIZE, flag) {
        return false;
    }
    let name = lookup_obj_property(game_data, OBJ_PROPERTY_FLAG as i32, flag)
        .and_then(|prop| prop.name.as_deref())
        .unwrap_or(c"");
    file_putf(
        log.as_deref_mut(),
        c"Adding ability: %s\n",
        &[Text(name.into())],
    );
    true
}

// src/obj-randart.c:add_resist:1736-1745 (static).
fn add_resist(
    game_data: &GameData,
    artifact: &mut Artifact,
    element: i32,
    log: &mut Option<&mut AngFile>,
) -> bool {
    use crate::types::state::VariadicArg::Text;

    let level = &mut artifact.el_info[element as usize].res_level;
    if *level > 0 {
        return false;
    }
    *level = 1;
    let name = game_data
        .projections
        .get(element as usize)
        .and_then(|proj| proj.name.as_deref())
        .unwrap_or(c"");
    file_putf(
        log.as_deref_mut(),
        c"Adding resistance to %s\n",
        &[Text(name.into())],
    );
    true
}

// src/obj-randart.c:add_mod:1761-1818 (static).
fn add_mod(
    game_data: &GameData,
    rng: &mut Rng,
    artifact: &mut Artifact,
    modifier: i32,
    log: &mut Option<&mut AngFile>,
) {
    use crate::obj::properties::lookup_obj_property;
    use crate::obj::types::OBJ_PROPERTY_MOD;
    use crate::types::state::VariadicArg::Text;

    let name = lookup_obj_property(game_data, OBJ_PROPERTY_MOD as i32, modifier)
        .and_then(|prop| prop.name.as_deref())
        .unwrap_or(c"");
    let value = &mut artifact.modifiers[modifier as usize];
    if *value < 0 {
        if rng.one_in_(2) {
            *value -= 1;
            file_putf(
                log.as_deref_mut(),
                c"Decreasing %s by 1, new value is: %d\n",
                &[Text(name.into()), Signed(i64::from(*value))],
            );
        }
    } else if matches!(modifier, OBJ_MOD_BLOWS | OBJ_MOD_MIGHT | OBJ_MOD_MOVES) {
        if *value == 0 {
            *value = rng.randint1(2);
            file_putf(
                log.as_deref_mut(),
                c"Adding ability: %s (%+d)\n",
                &[Text(name.into()), Signed(i64::from(*value))],
            );
        } else if rng.one_in_(20 * *value) {
            *value += 1;
            file_putf(
                log.as_deref_mut(),
                c"Increasing %s by 1, new value is: %d\n",
                &[Text(name.into()), Signed(i64::from(*value))],
            );
        }
    } else if modifier == OBJ_MOD_SPEED || *value < 6 {
        if *value == 0 {
            let bonus = rng.randint0(3);
            *value = bonus + rng.randint1(3);
            file_putf(
                log.as_deref_mut(),
                c"Adding ability: %s (%+d)\n",
                &[Text(name.into()), Signed(i64::from(*value))],
            );
        } else {
            *value += rng.randint1(2);
            file_putf(
                log.as_deref_mut(),
                c"Increasing %s by 2, new value is: %d\n",
                &[Text(name.into()), Signed(i64::from(*value))],
            );
        }
        if modifier != OBJ_MOD_SPEED {
            *value = (*value).min(6);
        }
    }
}

// src/obj-randart.c:add_sustain:1831-1849 (static).
fn add_sustain(
    game_data: &GameData,
    rng: &mut Rng,
    artifact: &mut Artifact,
    log: &mut Option<&mut AngFile>,
) {
    const SUSTAINS: [i32; 5] = [
        OF_SUST_STR,
        OF_SUST_INT,
        OF_SUST_WIS,
        OF_SUST_DEX,
        OF_SUST_CON,
    ];
    if SUSTAINS
        .iter()
        .all(|&flag| flag_has(&artifact.flags, OF_SIZE, flag))
    {
        return;
    }
    while !add_flag(game_data, artifact, SUSTAINS[rng.randint0(5) as usize], log) {}
}

// src/obj-randart.c:add_low_resist:1854-1873 (static).
fn add_low_resist(
    game_data: &GameData,
    rng: &mut Rng,
    artifact: &mut Artifact,
    log: &mut Option<&mut AngFile>,
) {
    let mut available = (ELEM_BASE_MIN..ELEM_HIGH_MIN)
        .filter(|&element| artifact.el_info[element as usize].res_level <= 0);
    let count = available.clone().count();
    if count != 0 {
        let element = available.nth(rng.randint0(count as i32) as usize).unwrap();
        add_resist(game_data, artifact, element, log);
    }
}

fn add_high_property(
    game_data: &GameData,
    artifact: &mut Artifact,
    ability: i32,
    log: &mut Option<&mut AngFile>,
) -> bool {
    match ability {
        ART_IDX_GEN_RPOIS => add_resist(game_data, artifact, ELEM_POIS, log),
        ART_IDX_GEN_RFEAR => add_flag(game_data, artifact, OF_PROT_FEAR, log),
        ART_IDX_GEN_RLIGHT => add_resist(game_data, artifact, ELEM_LIGHT, log),
        ART_IDX_GEN_RDARK => add_resist(game_data, artifact, ELEM_DARK, log),
        ART_IDX_HELM_RBLIND | ART_IDX_GEN_RBLIND => {
            add_flag(game_data, artifact, OF_PROT_BLIND, log)
        }
        ART_IDX_GEN_RCONF => add_flag(game_data, artifact, OF_PROT_CONF, log),
        ART_IDX_GEN_RSOUND => add_resist(game_data, artifact, ELEM_SOUND, log),
        ART_IDX_GEN_RSHARD => add_resist(game_data, artifact, ELEM_SHARD, log),
        ART_IDX_GEN_RNEXUS => add_resist(game_data, artifact, ELEM_NEXUS, log),
        ART_IDX_GEN_RNETHER => add_resist(game_data, artifact, ELEM_NETHER, log),
        ART_IDX_GEN_RCHAOS => add_resist(game_data, artifact, ELEM_CHAOS, log),
        ART_IDX_GEN_RDISEN => add_resist(game_data, artifact, ELEM_DISEN, log),
        ART_IDX_GEN_PSTUN => add_flag(game_data, artifact, OF_PROT_STUN, log),
        _ => false,
    }
}

// src/obj-randart.c:add_high_resist:1879-1923 (static).
fn add_high_resist(
    game_data: &GameData,
    rng: &mut Rng,
    artifact: &mut Artifact,
    data: &ArtifactFrequencies,
    log: &mut Option<&mut AngFile>,
) {
    const ABILITIES: [i32; 13] = [
        ART_IDX_GEN_RPOIS,
        ART_IDX_GEN_RFEAR,
        ART_IDX_GEN_RLIGHT,
        ART_IDX_GEN_RDARK,
        ART_IDX_GEN_RBLIND,
        ART_IDX_GEN_RCONF,
        ART_IDX_GEN_RSOUND,
        ART_IDX_GEN_RSHARD,
        ART_IDX_GEN_RNEXUS,
        ART_IDX_GEN_RNETHER,
        ART_IDX_GEN_RCHAOS,
        ART_IDX_GEN_RDISEN,
        ART_IDX_GEN_PSTUN,
    ];
    let weights = ABILITIES.map(|ability| data.ability_weights[ability as usize]);
    let mut total = weights.iter().sum();
    for _ in 0..MAX_TRIES {
        let roll = rng.randint1(total);
        total = weights[0];
        let mut index = 0;
        // The first weight is included twice if the roll exceeds it. Retries
        // draw from the last prefix, as in the pinned loop.
        while roll > total && index < weights.len() {
            total += weights[index];
            index += 1;
        }
        if ABILITIES
            .get(index)
            .is_some_and(|&ability| add_high_property(game_data, artifact, ability, log))
        {
            return;
        }
    }
}

// src/obj-randart.c:add_brand:1928-1957 (static).
fn add_brand(
    game_data: &GameData,
    rng: &mut Rng,
    artifact: &mut Artifact,
    log: &mut Option<&mut AngFile>,
) {
    use crate::types::state::VariadicArg::Text;

    if !artifact.brands.is_empty() && rng.randint0(4) != 0 {
        return;
    }
    for _ in 0..MAX_TRIES {
        let pick = rng.randint1(i32::from(game_data.constants.brand_max) - 1);
        if append_brand(game_data, &mut artifact.brands, pick) {
            let brand = &game_data.brands[pick as usize];
            let name = brand.name.as_deref().unwrap_or(c"");
            file_putf(
                log.as_deref_mut(),
                c"Adding brand: %sx%d\n",
                &[Text(name.into()), Signed(i64::from(brand.multiplier))],
            );
            if rng.randint0(4) != 0 {
                for element in ELEM_BASE_MIN..ELEM_HIGH_MIN {
                    if brand.name == game_data.projections[element as usize].name {
                        add_resist(game_data, artifact, element, log);
                    }
                }
            }
            return;
        }
    }
}

// src/obj-randart.c:add_slay:1962-1981 (static).
fn add_slay(
    game_data: &GameData,
    rng: &mut Rng,
    artifact: &mut Artifact,
    log: &mut Option<&mut AngFile>,
) {
    use crate::types::state::VariadicArg::Text;

    loop {
        let selected = (0..MAX_TRIES).find_map(|_| {
            let pick = rng.randint1(i32::from(game_data.constants.slay_max) - 1);
            if append_slay(game_data, &mut artifact.slays, pick) {
                let slay = &game_data.slays[pick as usize];
                let name = slay.name.as_deref().unwrap_or(c"");
                file_putf(
                    log.as_deref_mut(),
                    c"Adding slay: %sx%d\n",
                    &[Text(name.into()), Signed(i64::from(slay.multiplier))],
                );
                Some(pick as usize)
            } else {
                None
            }
        });
        if !selected.is_some_and(|pick| rng.randint0(4) != 0 && game_data.slays[pick].power < 105) {
            return;
        }
    }
}

// src/obj-randart.c:add_to_hit:1997-2015, add_to_dam:2020-2039,
// and add_to_AC:2044-2063 (static).
fn may_increase_bonus(rng: &mut Rng, bonus: i32, to_hit: i32, high: i32, very_high: i32) -> bool {
    if bonus > very_high {
        rng.one_in_(6)
    } else if to_hit > high {
        rng.one_in_(2)
    } else {
        true
    }
}

fn add_to_hit(rng: &mut Rng, artifact: &mut Artifact, log: &mut Option<&mut AngFile>) {
    if may_increase_bonus(rng, artifact.to_h, artifact.to_h, 16, 26) {
        artifact.to_h += 1 + rng.randint0(2 * HIT_INCREMENT);
        file_putf(
            log.as_deref_mut(),
            c"Adding ability: extra to_h (now %+d)\n",
            &[Signed(i64::from(artifact.to_h))],
        );
    } else {
        file_putf(
            log.as_deref_mut(),
            c"Failed to add to-hit, value %d is too high\n",
            &[Signed(i64::from(artifact.to_h))],
        );
    }
}

fn add_to_dam(rng: &mut Rng, artifact: &mut Artifact, log: &mut Option<&mut AngFile>) {
    if may_increase_bonus(rng, artifact.to_d, artifact.to_h, 16, 26) {
        artifact.to_d += 1 + rng.randint0(2 * DAM_INCREMENT);
        file_putf(
            log.as_deref_mut(),
            c"Adding ability: extra to_dam (now %+d)\n",
            &[Signed(i64::from(artifact.to_d))],
        );
    } else {
        file_putf(
            log.as_deref_mut(),
            c"Failed to add to-dam, value %d is too high\n",
            &[Signed(i64::from(artifact.to_d))],
        );
    }
}

fn add_to_ac(rng: &mut Rng, artifact: &mut Artifact, log: &mut Option<&mut AngFile>) {
    if may_increase_bonus(rng, artifact.to_a, artifact.to_h, 26, 36) {
        artifact.to_a += 1 + rng.randint0(2 * AC_INCREMENT);
        file_putf(
            log.as_deref_mut(),
            c"Adding ability: AC bonus (new bonus is %+d)\n",
            &[Signed(i64::from(artifact.to_a))],
        );
    } else {
        file_putf(
            log.as_deref_mut(),
            c"Failed to add to-AC, value %d is too high\n",
            &[Signed(i64::from(artifact.to_a))],
        );
    }
}

// src/obj-randart.c:add_activation:2078-2109 (static).
fn add_activation(
    game_data: &GameData,
    rng: &mut Rng,
    artifact: &mut Artifact,
    target: i32,
    max_power: i32,
    log: &mut Option<&mut AngFile>,
) {
    let max_effect = game_data
        .activations
        .records
        .iter()
        .map(|activation| activation.power)
        .filter(|&power| power < INHIBIT_POWER)
        .max()
        .unwrap_or(0);
    if max_effect <= 0 || max_power <= 0 {
        return;
    }
    for _ in 0..MAX_TRIES {
        let index = rng.randint0(i32::from(game_data.constants.act_max)) as usize;
        let activation = &game_data.activations.records[index];
        let power = activation.power;
        if power < INHIBIT_POWER
            && 100 * power / max_effect > 50 * target / max_power
            && 100 * power / max_effect < 200 * target / max_power
        {
            file_putf(
                log.as_deref_mut(),
                c"Adding activation effect %d\n",
                &[Signed(index as i64)],
            );
            artifact.activation = Some(ActivationId(index as i32));
            artifact.level = activation.level;
            artifact.time.base = power * 8;
            artifact.time.dice = if power > 5 { power / 5 } else { 1 };
            artifact.time.sides = power;
            return;
        }
    }
}

// src/obj-randart.c:add_ability_aux:2150-2413 (static).
fn add_ability_property(
    game_data: &GameData,
    rng: &mut Rng,
    artifact: &mut Artifact,
    kind: &ObjectKind,
    ability: i32,
    target: i32,
    baseline: &ArtifactPowerBaseline,
    frequencies: &ArtifactFrequencies,
    log: &mut Option<&mut AngFile>,
) {
    use crate::types::state::VariadicArg::Text;

    match ability {
        ART_IDX_BOW_SHOTS | ART_IDX_NONWEAPON_SHOTS => {
            add_mod(game_data, rng, artifact, OBJ_MOD_SHOTS, log)
        }
        ART_IDX_BOW_MIGHT => add_mod(game_data, rng, artifact, OBJ_MOD_MIGHT, log),
        ART_IDX_WEAPON_HIT | ART_IDX_NONWEAPON_HIT => add_to_hit(rng, artifact, log),
        ART_IDX_WEAPON_DAM | ART_IDX_NONWEAPON_DAM => add_to_dam(rng, artifact, log),
        ART_IDX_NONWEAPON_HIT_DAM | ART_IDX_GLOVE_HIT_DAM => {
            add_to_hit(rng, artifact, log);
            add_to_dam(rng, artifact, log);
        }
        ART_IDX_WEAPON_AGGR | ART_IDX_NONWEAPON_AGGR => {
            if target > AGGR_POWER {
                add_flag(game_data, artifact, OF_AGGRAVATE, log);
            }
        }
        ART_IDX_MELEE_BLESS => {
            add_flag(game_data, artifact, OF_BLESSED, log);
        }
        ART_IDX_BOW_BRAND | ART_IDX_MELEE_BRAND | ART_IDX_NONWEAPON_BRAND => {
            add_brand(game_data, rng, artifact, log);
        }
        ART_IDX_BOW_SLAY | ART_IDX_MELEE_SLAY | ART_IDX_NONWEAPON_SLAY => {
            add_slay(game_data, rng, artifact, log);
        }
        ART_IDX_MELEE_SINV | ART_IDX_HELM_SINV | ART_IDX_GEN_SINV => {
            add_flag(game_data, artifact, OF_SEE_INVIS, log);
        }
        ART_IDX_MELEE_BLOWS | ART_IDX_NONWEAPON_BLOWS => {
            add_mod(game_data, rng, artifact, OBJ_MOD_BLOWS, log)
        }
        ART_IDX_MELEE_AC | ART_IDX_BOOT_AC | ART_IDX_GLOVE_AC | ART_IDX_HELM_AC
        | ART_IDX_SHIELD_AC | ART_IDX_CLOAK_AC | ART_IDX_ARMOR_AC | ART_IDX_GEN_AC => {
            add_to_ac(rng, artifact, log)
        }
        ART_IDX_MELEE_DICE => {
            artifact.dd += rng.randint1(2);
            file_putf(
                log.as_deref_mut(),
                c"Adding ability: extra damage dice (now %d dice)\n",
                &[Signed(i64::from(artifact.dd))],
            );
        }
        ART_IDX_MELEE_WEIGHT | ART_IDX_ALLARMOR_WEIGHT => {
            artifact.weight = artifact.weight * 9 / 10;
            file_putf(
                log.as_deref_mut(),
                c"Adding ability: lower weight (new weight is %d)\n",
                &[Signed(i64::from(artifact.weight))],
            );
        }
        ART_IDX_MELEE_TUNN | ART_IDX_GEN_TUNN => {
            add_mod(game_data, rng, artifact, OBJ_MOD_TUNNEL, log)
        }
        ART_IDX_BOOT_FEATHER | ART_IDX_GEN_FEATHER => {
            add_flag(game_data, artifact, OF_FEATHER, log);
        }
        ART_IDX_BOOT_STEALTH
        | ART_IDX_CLOAK_STEALTH
        | ART_IDX_ARMOR_STEALTH
        | ART_IDX_GEN_STEALTH => {
            add_mod(game_data, rng, artifact, OBJ_MOD_STEALTH, log);
        }
        ART_IDX_BOOT_SPEED | ART_IDX_GEN_SPEED => {
            add_mod(game_data, rng, artifact, OBJ_MOD_SPEED, log)
        }
        ART_IDX_GLOVE_FA | ART_IDX_GEN_FA => {
            add_flag(game_data, artifact, OF_FREE_ACT, log);
        }
        ART_IDX_GLOVE_DEX => add_mod(game_data, rng, artifact, OBJ_MOD_DEX, log),
        ART_IDX_HELM_ESP | ART_IDX_GEN_ESP => {
            add_flag(game_data, artifact, OF_TELEPATHY, log);
        }
        ART_IDX_HELM_WIS => add_mod(game_data, rng, artifact, OBJ_MOD_WIS, log),
        ART_IDX_HELM_INT => add_mod(game_data, rng, artifact, OBJ_MOD_INT, log),
        ART_IDX_SHIELD_LRES | ART_IDX_ARMOR_LRES | ART_IDX_GEN_LRES => {
            add_low_resist(game_data, rng, artifact, log)
        }
        ART_IDX_ARMOR_HLIFE | ART_IDX_GEN_HLIFE => {
            add_flag(game_data, artifact, OF_HOLD_LIFE, log);
        }
        ART_IDX_ARMOR_CON => add_mod(game_data, rng, artifact, OBJ_MOD_CON, log),
        ART_IDX_ARMOR_ALLRES => {
            for element in ELEM_BASE_MIN..ELEM_HIGH_MIN {
                add_resist(game_data, artifact, element, log);
            }
        }
        ART_IDX_ARMOR_HRES => add_high_resist(game_data, rng, artifact, frequencies, log),
        ART_IDX_GEN_STAT => {
            let modifier = OBJ_MOD_MIN_STAT + rng.randint0(STAT_MAX);
            add_mod(game_data, rng, artifact, modifier, log);
        }
        ART_IDX_GEN_SUST => add_sustain(game_data, rng, artifact, log),
        ART_IDX_GEN_SEARCH => add_mod(game_data, rng, artifact, OBJ_MOD_SEARCH, log),
        ART_IDX_GEN_INFRA => add_mod(game_data, rng, artifact, OBJ_MOD_INFRA, log),
        ART_IDX_GEN_IMMUNE => {
            let element = rng.randint0(4) as usize;
            artifact.el_info[element].res_level = 3;
            let name = game_data
                .projections
                .get(element)
                .and_then(|proj| proj.name.as_deref())
                .unwrap_or(c"");
            file_putf(
                log.as_deref_mut(),
                c"Adding immunity to %s\n",
                &[Text(name.into())],
            );
        }
        ART_IDX_GEN_LIGHT => {
            if artifact.tval != TV_LIGHT {
                artifact.modifiers[OBJ_MOD_LIGHT as usize] = 1;
            }
        }
        ART_IDX_GEN_SDIG => {
            add_flag(game_data, artifact, OF_SLOW_DIGEST, log);
        }
        ART_IDX_GEN_REGEN => {
            add_flag(game_data, artifact, OF_REGEN, log);
        }
        ART_IDX_BOOT_TRAP_IMM | ART_IDX_GEN_TRAP_IMM => {
            add_flag(game_data, artifact, OF_TRAP_IMMUNE, log);
        }
        ART_IDX_GEN_DAM_RED => add_mod(game_data, rng, artifact, OBJ_MOD_DAM_RED, log),
        ART_IDX_GEN_MOVES | ART_IDX_BOOT_MOVES => {
            add_mod(game_data, rng, artifact, OBJ_MOD_MOVES, log)
        }
        ART_IDX_GEN_ACTIV => {
            if artifact.activation.is_none() && kind.activation.is_none() {
                add_activation(game_data, rng, artifact, target, baseline.overall.max, log);
            }
        }
        _ => {
            add_high_property(game_data, artifact, ability, log);
        }
    }
}

// src/obj-randart.c:remove_contradictory_activation:2420-2525 (static).
fn remove_contradictory_activation(game_data: &GameData, rng: &mut Rng, artifact: &mut Artifact) {
    use EffectObjectPropertyKind::*;

    let Some(activation) = artifact.activation else {
        return;
    };
    let acts = &game_data.activations;
    let mut unsummarized = 0;
    let properties = effect_summarize_properties(
        game_data,
        rng,
        &acts.effects,
        acts.records[activation.0 as usize].effect,
        Some(&mut unsummarized),
    );
    let redundant = unsummarized == 0
        && properties.iter().all(|property| {
            let index = property.idx as usize;
            match property.kind {
                Brand => {
                    let requested = &game_data.brands[index];
                    let strongest = artifact
                        .brands
                        .iter()
                        .enumerate()
                        .skip(1)
                        .filter(|&(_, &present)| present)
                        .map(|(i, _)| &game_data.brands[i])
                        .filter(|brand| brand.resist_flag == requested.resist_flag)
                        .map(|brand| brand.multiplier)
                        .fold(1, i32::max);
                    strongest >= requested.multiplier
                }
                Slay => {
                    let strongest = artifact
                        .slays
                        .iter()
                        .enumerate()
                        .skip(1)
                        .filter(|&(i, &present)| {
                            present && same_monsters_slain(game_data, i as i32, property.idx)
                        })
                        .map(|(i, _)| game_data.slays[i].multiplier)
                        .fold(1, i32::max);
                    strongest >= game_data.slays[index].multiplier
                }
                Resist | ConflictResist | ConflictVuln => {
                    let level = i32::from(artifact.el_info[index].res_level);
                    !(property.reslevel_min..=property.reslevel_max).contains(&level)
                }
                ObjectFlagExact | CureFlag | ConflictFlag => {
                    flag_has(&artifact.flags, OF_SIZE, property.idx)
                }
                ObjectFlag | CureResist => false,
            }
        });
    if redundant {
        artifact.activation = None;
    }
}

// src/obj-randart.c:remove_contradictory:2530-2562 (static).
fn remove_contradictory(game_data: &GameData, rng: &mut Rng, artifact: &mut Artifact) {
    if flag_has(&artifact.flags, OF_SIZE, OF_AGGRAVATE) {
        artifact.modifiers[OBJ_MOD_STEALTH as usize] = 0;
    }
    for (modifier, sustain) in [
        (OBJ_MOD_STR, OF_SUST_STR),
        (OBJ_MOD_INT, OF_SUST_INT),
        (OBJ_MOD_WIS, OF_SUST_WIS),
        (OBJ_MOD_DEX, OF_SUST_DEX),
        (OBJ_MOD_CON, OF_SUST_CON),
    ] {
        if artifact.modifiers[modifier as usize] < 0 {
            flag_off(&mut artifact.flags, OF_SIZE, sustain);
        }
    }
    if flag_has(&artifact.flags, OF_SIZE, OF_DRAIN_EXP) {
        flag_off(&mut artifact.flags, OF_SIZE, OF_HOLD_LIFE);
    }
    for index in 1..artifact.curses.len() {
        if artifact_curse_conflicts(game_data, Some(artifact), index as i32) {
            if let Some(power) = artifact.curses.get_mut(index) {
                *power = 0;
            }
            check_artifact_curses(game_data, Some(artifact));
        }
        if artifact.curses.is_empty() {
            break;
        }
    }
    remove_contradictory_activation(game_data, rng, artifact);
}

// src/obj-randart.c:add_curse:2591-2607 (static).
fn add_curse(game_data: &GameData, rng: &mut Rng, artifact: &mut Artifact, level: i32) -> bool {
    if flag_has(&artifact.flags, OF_SIZE, OF_BLESSED) {
        return false;
    }
    for _ in 0..5 {
        let pick = rng.randint1(i32::from(game_data.constants.curse_max) - 1);
        let base_power = rng.randint1(9);
        let power = base_power + 10 * i32::from(m_bonus(rng, 9, level));
        if game_data
            .curses
            .records
            .get(pick as usize)
            .and_then(|curse| curse.poss.get(artifact.tval as usize))
            == Some(&true)
        {
            return append_artifact_curse(game_data, Some(artifact), pick, power);
        }
    }
    false
}

// src/obj-randart.c:make_bad:2613-2670 (static).
fn make_bad(
    game_data: &GameData,
    rng: &mut Rng,
    artifact: &mut Artifact,
    level: i32,
    mut log: Option<&mut AngFile>,
) {
    let count = rng.randint1(2);
    file_put(log.as_deref_mut(), c"Make it bad:\n");
    file_put(log.as_deref_mut(), c"   ");

    for (flag, rarity, label) in [
        (OF_AGGRAVATE, 7, c" aggravate,"),
        (OF_DRAIN_EXP, 4, c" drain xp,"),
        (OF_NO_TELEPORT, 7, c" no tele,"),
    ] {
        if rng.one_in_(rarity) {
            flag_on(&mut artifact.flags, OF_SIZE, flag);
            file_put(log.as_deref_mut(), label);
        }
    }

    let mut count1 = 0i32;
    let mut count2 = 0i32;
    for (index, modifier) in artifact.modifiers.iter_mut().enumerate() {
        if *modifier > 0 {
            count1 += 1;
            if rng.one_in_(2) && index != OBJ_MOD_MIGHT as usize {
                *modifier = -*modifier;
                count2 += 1;
            }
        }
    }
    file_putf(
        log.as_deref_mut(),
        c" flip %d of %d modifiers,",
        &[Signed(i64::from(count2)), Signed(i64::from(count1))],
    );

    for (bonus, rarity, label) in [
        (&mut artifact.to_a, 2, c" flip ac,"),
        (&mut artifact.to_h, 2, c" flip to-hit,"),
        (&mut artifact.to_d, 4, c" flip to-dam,"),
    ] {
        if *bonus > 0 && rng.one_in_(rarity) {
            *bonus = -*bonus;
            file_put(log.as_deref_mut(), label);
        }
    }

    let total_curses = count;
    let mut applied = 0i32;
    for _ in 0..count {
        if add_curse(game_data, rng, artifact, level) {
            applied += 1;
        }
    }
    file_putf(
        log,
        c" %d of %d curses applied\n",
        &[Signed(i64::from(applied)), Signed(i64::from(total_curses))],
    );
}

// src/obj-randart.c:copy_artifact:2676-2704 (static).
fn rollback_snapshot(artifact: &Artifact) -> Artifact {
    Artifact {
        next: None,
        activation: None,
        alt_msg: None,
        ..artifact.clone()
    }
}

struct ArtifactDesigner<'a> {
    data: &'a GameData,
    log_state: Option<&'a GameState>,
    player: &'a Player,
    rng: &'a mut Rng,
    messages: &'a mut Messages,
    bus: &'a mut EventBus,
    baseline: &'a ArtifactPowerBaseline,
    frequencies: &'a ArtifactFrequencies,
    names: RandnameGenerator,
    log: Option<&'a mut AngFile>,
}

impl<'a> ArtifactDesigner<'a> {
    fn lookup_kind(&mut self, tval: i32, sval: i32) -> Option<&'a ObjectKind> {
        lookup_kind(
            &self.data.object_kinds.records,
            self.messages,
            self.bus,
            tval,
            sval,
        )
    }

    fn power(&mut self, artifact: &Artifact, index: usize, reason: &CStr) -> i32 {
        let log = self
            .log_state
            .zip(self.log.as_deref_mut())
            .map(|(state, file)| ArtifactPowerLog {
                state,
                file,
                index,
                reason,
            });
        artifact_power(
            self.data,
            self.player,
            self.rng,
            self.messages,
            self.bus,
            artifact,
            log,
        )
    }

    // src/obj-randart.c:get_base_item_tval:1332-1343 (static).
    fn choose_type(&mut self) -> Option<i32> {
        let weights = &self.frequencies.cumulative_types;
        let roll = self.rng.randint1(weights[TV_MAX - 1]);
        weights
            .iter()
            .position(|&weight| weight >= roll)
            .map(|index| index as i32)
    }

    // src/obj-randart.c:get_base_item:1348-1378 (static).
    fn choose_kind(&mut self, tval: i32) -> Option<&'a ObjectKind> {
        let last = self.data.object_bases.get(tval as usize)?.num_svals;
        let mut start = 1;
        if matches!(tval, TV_RING | TV_AMULET) {
            while self.lookup_kind(tval, start)?.kidx
                < u32::from(self.data.constants.ordinary_kind_max)
            {
                start += 1;
            }
        }
        let eligible = |kind: &ObjectKind| {
            !flag_has(&kind.kind_flags, KF_SIZE, KF_QUEST_ART)
                && !kind
                    .name
                    .as_deref()
                    .is_some_and(|name| name.to_bytes().windows(7).any(|part| part == b"Ring of"))
        };
        if !self
            .data
            .object_kinds
            .records
            .iter()
            .any(|kind| kind.tval == tval && (start..=last).contains(&kind.sval) && eligible(kind))
        {
            return None;
        }
        loop {
            let pick = start + self.rng.randint0(last - start + 1);
            let kind = self.lookup_kind(tval, pick)?;
            if eligible(kind) {
                if let Some(log) = self.log.as_deref_mut() {
                    let mut short_name = [0; 120];
                    object_short_name(&mut short_name, 120, kind.name.as_deref());
                    let short_name = CStr::from_bytes_until_nul(&short_name)
                        .expect("object short name is terminated");
                    file_putf(Some(log), c"Creating %s\n", &[Text(short_name.to_owned())]);
                }
                return Some(kind);
            }
        }
    }

    // src/obj-randart.c:add_ability:2567-2585 (static).
    fn add_ability(
        &mut self,
        artifact: &mut Artifact,
        kind: &ObjectKind,
        target: i32,
        weights: &[i32; ARTIFACT_ABILITY_COUNT],
    ) -> Option<()> {
        let ability = choose_ability(self.rng, weights)?;
        file_putf(
            self.log.as_deref_mut(),
            c"Ability chosen was number: %d\n",
            &[Signed(ability as i64)],
        );
        add_ability_property(
            self.data,
            self.rng,
            artifact,
            kind,
            ability as i32,
            target,
            self.baseline,
            self.frequencies,
            &mut self.log,
        );
        remove_contradictory(self.data, self.rng, artifact);
        if artifact.modifiers[OBJ_MOD_WIS as usize] != 0
            && matches!(artifact.tval, TV_SWORD | TV_POLEARM)
        {
            flag_on(&mut artifact.flags, OF_SIZE, OF_BLESSED);
        }
        Some(())
    }

    // src/obj-randart.c:design_artifact:2751-2945 (static).
    fn design_artifact(
        &mut self,
        tval: i32,
        index: &mut usize,
        replacements: &mut Vec<(usize, Artifact)>,
    ) -> Option<()> {
        let artifacts = &self.data.artifacts.records;
        let Some(initial) = artifacts.get(*index) else {
            return Some(());
        };
        let quest_kind = flag_has(
            &self.lookup_kind(initial.tval, initial.sval)?.kind_flags,
            KF_SIZE,
            KF_QUEST_ART,
        );
        let tval = if tval == TV_NULL {
            self.choose_type()?
        } else {
            tval
        };
        let summary = &self.baseline.by_type[tval as usize];
        let sampled = rand_sample(self.rng, summary.mean, summary.max, summary.min, 20, 20);
        let new_name =
            artifact_gen_name(self.rng, &mut self.names, Some(initial), &self.data.names);

        // The fixed-kind check keeps the kind found at the start of the call.
        while artifacts
            .get(*index)
            .is_some_and(|artifact| is_fixed_artifact(artifact) || quest_kind)
        {
            *index += 1;
        }
        let Some(template) = artifacts.get(*index) else {
            return Some(());
        };
        let level = template.level;
        let mut artifact = Artifact {
            name: Some(new_name),
            aidx: template.aidx,
            next: template.next,
            cost: template.cost,
            ..Artifact::default()
        };
        file_put(
            self.log.as_deref_mut(),
            c">>>>>>>>>>>>>>>>>>>>>>>>>> CREATING NEW ARTIFACT\n",
        );
        file_putf(
            self.log.as_deref_mut(),
            c"Artifact %d: power = %d\n",
            &[Signed(*index as i64), Signed(i64::from(sampled))],
        );
        let target = sampled.abs();
        let mut hurt = sampled < 0;

        let mut kind = None;
        let mut tries = 0;
        while tries < MAX_TRIES {
            let chosen = self.choose_kind(tval)?;
            artifact_prep(
                self.data,
                self.rng,
                &mut artifact,
                chosen,
                self.log.as_deref_mut(),
            );
            kind = Some(chosen);
            let base_power = self.power(&artifact, *index, c"for base item power");
            file_putf(
                self.log.as_deref_mut(),
                c"Base item power %d\n",
                &[Signed(i64::from(base_power))],
            );
            if base_power <= target * 6 / 10 + 1 || target - base_power >= 20 {
                break;
            }
            file_put(self.log.as_deref_mut(), c"Power too high!\n");
            tries += 1;
        }
        if tries == MAX_TRIES {
            file_put(
                self.log.as_deref_mut(),
                c"Warning! Couldn't get appropriate power level on base item.\n",
            );
        }
        let kind = kind.expect("the base selection loop ran");
        let weights = build_freq_table(tval, self.frequencies)?;
        if let Some(log) = self.log.as_deref_mut() {
            for (index, &weight) in weights.iter().enumerate() {
                file_putf(
                    Some(log),
                    c"Cumulative frequency of ability %d is: %d\n",
                    &[Signed(index as i64), Signed(i64::from(weight))],
                );
            }
        }
        let backup = rollback_snapshot(&artifact);
        try_supercharge(
            self.rng,
            &mut artifact,
            target,
            self.frequencies,
            self.baseline.total,
            self.log.as_deref_mut(),
        );
        let limit = target * 23 / 20 + 1;
        if self.power(&artifact, *index, c"result of supercharge") > limit {
            artifact = backup;
            file_put(
                self.log.as_deref_mut(),
                c"--- Supercharge is too powerful! Rolling back.\n",
            );
        }
        if self
            .rng
            .one_in_(self.baseline.total / self.baseline.negative.max(2))
        {
            hurt = true;
        }

        let mut power = 0;
        tries = 0;
        while tries < MAX_TRIES {
            let backup = rollback_snapshot(&artifact);
            self.add_ability(&mut artifact, kind, target, &weights)?;
            remove_contradictory(self.data, self.rng, &mut artifact);
            power = self.power(&artifact, *index, c"artifact attempt");
            if power < 0 {
                power = -power;
                break;
            }
            if hurt {
                make_bad(
                    self.data,
                    self.rng,
                    &mut artifact,
                    level,
                    self.log.as_deref_mut(),
                );
                if self.rng.one_in_(3) {
                    hurt = false;
                }
            }
            if power > limit {
                artifact = backup;
                file_put(
                    self.log.as_deref_mut(),
                    c"--- Too powerful!  Rolling back.\n",
                );
            } else if power >= target * 19 / 20 {
                break;
            }
            tries += 1;
        }
        if tries == MAX_TRIES {
            file_put(
                self.log.as_deref_mut(),
                c"Warning!  Couldn't get appropriate power level on artifact.\n",
            );
        }

        let kind_rarity = if kind.alloc_prob == 0 {
            20
        } else {
            kind.alloc_prob
        };
        artifact.alloc_prob =
            (4_000_000_i32.checked_div(power.checked_mul(power)?)? / kind_rarity).clamp(1, 99);
        artifact.alloc_max = (power * 3 / 5).min(127);
        artifact.alloc_min = ((power + 100) * 100 / self.baseline.overall.max).min(100);
        let rarity_or_depth = 5 + target / 20;
        if self.rng.one_in_(rarity_or_depth) {
            artifact.alloc_prob = (artifact.alloc_prob + self.rng.randint1(20)).min(99);
        } else if self.rng.one_in_(rarity_or_depth) {
            artifact.alloc_min = (artifact.alloc_min / 2).max(1);
        }
        artifact.alloc_max = artifact.alloc_max.max((artifact.alloc_min * 2).min(127));
        if artifact.activation.is_none() && kind.activation.is_none() && kind.effect.is_none() {
            artifact.level = artifact.alloc_min;
        }
        if let Some(log) = self.log.as_deref_mut() {
            file_putf(
                Some(log),
                c"New depths are min %d, max %d\n",
                &[
                    Signed(i64::from(artifact.alloc_min)),
                    Signed(i64::from(artifact.alloc_max)),
                ],
            );
            file_putf(
                Some(log),
                c"Power-based alloc_prob is %d\n",
                &[Signed(i64::from(artifact.alloc_prob))],
            );
            file_put(
                Some(log),
                c"<<<<<<<<<<<<<<<<<<<<<<<<<< ARTIFACT COMPLETED\n",
            );
            file_putf(
                Some(log),
                c"Number of tries for artifact %d was: %d\n",
                &[Signed(*index as i64), Signed(tries as i64)],
            );
        }
        // src/obj-randart.c:describe_artifact:2731-2739.
        let category = tval_find_name(artifact.tval)
            .unwrap_or(c"unknown")
            .to_string_lossy();
        artifact.text = Some(
            CString::new(format!("Random {category} of power {power}"))
                .expect("generated description contains no NUL"),
        );
        replacements.push((*index, artifact));
        Some(())
    }

    // src/obj-randart.c:create_artifact_set:2954-2987 (static).
    fn create_set(&mut self) -> Option<Vec<(usize, Artifact)>> {
        let artifact_count = self.data.artifacts.records.len();
        let mut replacements = Vec::new();
        let mut index = 1;
        let mut minimum = self
            .baseline
            .by_type
            .each_ref()
            .map(|summary| 4 * (summary.count + 1) / 5);
        while minimum.iter().any(|&count| count > 0) {
            for (tval, count) in minimum.iter_mut().enumerate() {
                if *count > 0 {
                    self.design_artifact(tval as i32, &mut index, &mut replacements)?;
                    *count -= 1;
                    index += 1;
                }
            }
        }
        while index < artifact_count.saturating_sub(1) {
            self.design_artifact(TV_NULL, &mut index, &mut replacements)?;
            index += 1;
        }
        Some(replacements)
    }
}

/// Generate artifact records from the loaded templates, using the supplied
/// section of words for names and the final category and power for descriptions.
/// The complex RNG resumes after the generation attempt.
/// Returns `None` without replacing templates if generation cannot complete.
/// `src/obj-randart.c:do_randart:3154-3219` (in-memory generation and scoring).
pub fn generate_random_artifacts(
    game_data: &mut GameData,
    player: &Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    seed: u32,
) -> Option<()> {
    generate_random_artifacts_with_log(game_data, player, rng, messages, event_bus, seed, None)
}

fn has_frequency_categories(categories: &ArtifactCategories) -> bool {
    ![
        categories.bow,
        categories.melee,
        categories.boots,
        categories.gloves,
        categories.headgear,
        categories.shield,
        categories.cloak,
        categories.armor,
    ]
    .contains(&0)
}

/// Generate artifacts and optionally log the original power and both frequency analyses.
/// Port of the analysis passes in `src/obj-randart.c:do_randart:3173-3184`.
pub fn generate_random_artifacts_with_log(
    game_data: &mut GameData,
    player: &Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    seed: u32,
    log: Option<(&GameState, &mut AngFile)>,
) -> Option<()> {
    if game_data.names[RandnameType::Tolkien as usize].is_empty() {
        return None;
    }
    rng.rand_value = seed;
    rng.rand_quick = true;
    let (state, mut file) = match log {
        Some((state, file)) => (Some(state), Some(file)),
        None => (None, None),
    };
    let result = (|| {
        let baseline = store_base_power(
            game_data,
            player,
            rng,
            messages,
            event_bus,
            state.zip(file.as_deref_mut()),
        );
        if baseline.overall.max <= 0 || !has_frequency_categories(&baseline.categories) {
            return None;
        }
        let frequencies = parse_frequencies(
            game_data,
            &baseline,
            messages,
            event_bus,
            file.as_deref_mut(),
        );
        let mut designer = ArtifactDesigner {
            data: game_data,
            log_state: state,
            player,
            rng,
            messages,
            bus: event_bus,
            baseline: &baseline,
            frequencies: &frequencies,
            names: RandnameGenerator::default(),
            log: file.as_deref_mut(),
        };
        for (index, artifact) in designer.create_set()? {
            game_data.artifacts.records[index] = artifact;
        }
        // The post-generation power pass evaluates the installed records and
        // still materializes curse timeouts, in both logged and quiet modes.
        // Its frequency-only pass adds no draws and is only used for logging.
        let generated = store_base_power(
            game_data,
            player,
            rng,
            messages,
            event_bus,
            state.zip(file.as_deref_mut()),
        );
        // Frequency scaling needs each equipment category as a divisor.
        if file.is_some() && has_frequency_categories(&generated.categories) {
            parse_frequencies(game_data, &generated, messages, event_bus, file);
        }
        Some(())
    })();
    rng.rand_quick = false;
    result
}

/// Write the seed header and generated artifact records to an open file.
/// Port of the data file output in `src/obj-randart.c:do_randart:3196-3215`.
/// The caller opens and closes the file. Returns `None` for a missing lookup.
pub fn write_randart_file(
    file: &mut AngFile,
    data: &GameData,
    messages: &mut Messages,
    events: &mut EventBus,
    colors: &Colors,
    hooks: &TextHooks,
    seed: u32,
) -> Option<()> {
    file_putf(
        Some(file),
        c"# Artifact file for random artifacts with seed %08lx\n\n\n",
        &[Unsigned(u64::from(seed))],
    );
    for artifact in data.artifacts.records.iter().skip(1) {
        write_randart_entry(file, data, messages, events, colors, hooks, artifact)?;
    }
    Some(())
}

/// Port of `src/obj-randart.c:write_randart_entry:3043-3149`.
fn write_randart_entry(
    file: &mut AngFile,
    data: &GameData,
    messages: &mut Messages,
    events: &mut EventBus,
    colors: &Colors,
    hooks: &TextHooks,
    artifact: &Artifact,
) -> Option<()> {
    let kind = lookup_kind(
        &data.object_kinds.records,
        messages,
        events,
        artifact.tval,
        artifact.sval,
    );
    let Some(name) = artifact.name.as_deref() else {
        return Some(());
    };
    let kind = kind?;
    let text_arg = |text: Option<&CStr>| text.map_or(Pointer(0), |text| Text(text.to_owned()));
    let description = text_arg(artifact.text.as_deref());
    file_putf(Some(file), c"# %s\n", std::slice::from_ref(&description));
    file_putf(Some(file), c"name:%s\n", &[Text(name.to_owned())]);

    let mut short_name = [0; 120];
    object_short_name(&mut short_name, 120, kind.name.as_deref());
    let short_name =
        CStr::from_bytes_until_nul(&short_name).expect("object short name is terminated");
    file_putf(
        Some(file),
        c"base-object:%s:%s\n",
        &[
            text_arg(tval_find_name(artifact.tval)),
            Text(short_name.to_owned()),
        ],
    );

    if kind.kidx >= u32::from(data.constants.ordinary_kind_max) {
        let mut glyph = vec![0; text_wcsz(hooks) as usize + 1];
        let len = text_wctomb(hooks, &mut glyph, kind.d_char);
        if len > 0 {
            glyph[len as usize] = 0;
            let glyph = CStr::from_bytes_until_nul(&glyph).expect("object glyph is terminated");
            let color = CString::new(attr_to_text(colors, kind.d_attr)).expect("valid color name");
            file_putf(
                Some(file),
                c"graphics:%s:%s\n",
                &[Text(glyph.to_owned()), Text(color)],
            );
        }
    }

    file_putf(
        Some(file),
        c"level:%d\nweight:%d\ncost:%d\n",
        &[artifact.level, artifact.weight, artifact.cost].map(|value| Signed(i64::from(value))),
    );
    file_putf(
        Some(file),
        c"alloc:%d:%d to %d\n",
        &[artifact.alloc_prob, artifact.alloc_min, artifact.alloc_max]
            .map(|value| Signed(i64::from(value))),
    );
    file_putf(
        Some(file),
        c"attack:%dd%d:%d:%d\n",
        &[artifact.dd, artifact.ds, artifact.to_h, artifact.to_d]
            .map(|value| Signed(i64::from(value))),
    );
    file_putf(
        Some(file),
        c"armor:%d:%d\n",
        &[artifact.ac, artifact.to_a].map(|value| Signed(i64::from(value))),
    );

    let mut object_flag_names = OBJECT_FLAG_NAMES;
    write_flags(
        Some(file),
        Some(c"flags:"),
        &artifact.flags,
        OF_SIZE as i32,
        &mut object_flag_names,
    );
    write_mods(Some(file), &artifact.modifiers);
    write_elements(Some(file), &artifact.el_info);

    for (&present, slay) in artifact.slays.iter().zip(&data.slays).skip(1) {
        if present {
            file_putf(Some(file), c"slay:%s\n", &[text_arg(slay.code.as_deref())]);
        }
    }
    for (&present, brand) in artifact.brands.iter().zip(&data.brands).skip(1) {
        if present {
            file_putf(
                Some(file),
                c"brand:%s\n",
                &[text_arg(brand.code.as_deref())],
            );
        }
    }
    for (&power, curse) in artifact.curses.iter().zip(&data.curses.records).skip(1) {
        if power != 0 {
            file_putf(
                Some(file),
                c"curse:%s:%d\n",
                &[text_arg(curse.name.as_deref()), Signed(i64::from(power))],
            );
        }
    }

    let activation = artifact
        .activation
        .map(|id| (id, artifact.time))
        .or_else(|| kind.activation.map(|id| (id, kind.time)));
    if let Some((id, time)) = activation {
        let activation = data.activations.records.get(id.0 as usize)?;
        file_putf(
            Some(file),
            c"act:%s\n",
            &[text_arg(activation.name.as_deref())],
        );
        file_putf(
            Some(file),
            c"time:%d+%dd%d\n",
            &[time.base, time.dice, time.sides].map(|value| Signed(i64::from(value))),
        );
    }
    file_putf(Some(file), c"desc:%s\n", std::slice::from_ref(&description));
    file_put(Some(file), c"\n");
    Some(())
}

#[cfg(test)]
mod baseline_tests {
    use super::{artifact_power, store_base_power, ArtifactPowerBaseline, INHIBIT_POWER};
    use crate::base::rand::Rng;
    use crate::list::equip_slots::EQUIP_BOW;
    use crate::list::tvals::{
        TV_BOOTS, TV_BOW, TV_CLOAK, TV_DIGGING, TV_GLOVES, TV_HELM, TV_POTION, TV_SHIELD,
        TV_SOFT_ARMOR, TV_SWORD,
    };
    use crate::obj::types::{
        Artifact, Curse, ObjProperty, Object, ObjectBase, ObjectBaseId, ObjectKind, OBJ_MOD_MAX,
        OBJ_PROPERTY_MOD, TV_MAX,
    };
    use crate::player::types::{EquipSlot, EquipSlotId, Player, PlayerBody};
    use crate::types::misc::{AngbandConstants, ObjectId, ObjectKindId, RandomValue};
    use crate::types::state::{EventBus, GameData, Messages};

    const SEED: u32 = 0x1523_9d79;

    fn fixture() -> GameData {
        let mut data = GameData {
            constants: AngbandConstants {
                k_max: 13,
                curse_max: 2,
                property_max: OBJ_MOD_MAX as u16,
                ..AngbandConstants::default()
            },
            object_bases: vec![ObjectBase::default()],
            ..GameData::default()
        };
        data.object_kinds.records = [
            (0, 0, 0),
            (TV_POTION, 1, 0),
            (TV_POTION, 2, INHIBIT_POWER),
            (TV_POTION, 3, INHIBIT_POWER + 7),
            (TV_SWORD, 1, 0),
            (TV_BOW, 1, 0),
            (TV_SOFT_ARMOR, 1, 0),
            (TV_SHIELD, 1, 0),
            (TV_CLOAK, 1, 0),
            (TV_HELM, 1, 0),
            (TV_GLOVES, 1, 0),
            (TV_BOOTS, 1, 0),
            (TV_DIGGING, 1, 0),
        ]
        .into_iter()
        .enumerate()
        .map(|(index, (tval, sval, power))| ObjectKind {
            kidx: index as u32,
            name: Some(c"sample".to_owned()),
            base: Some(ObjectBaseId(0)),
            tval,
            sval,
            power,
            level: 10 + index as i32,
            alloc_prob: 30 + index as i32,
            ..ObjectKind::default()
        })
        .collect();
        data.object_properties.records = (0..OBJ_MOD_MAX)
            .map(|index| ObjProperty {
                next: None,
                r#type: OBJ_PROPERTY_MOD as i32,
                subtype: 0,
                id_type: 0,
                index: index as i32,
                power: 0,
                mult: 0,
                type_mult: [0; TV_MAX],
                name: None,
                adjective: None,
                neg_adj: None,
                msg: None,
                desc: None,
            })
            .collect();
        data.bodies.slots.push(EquipSlot {
            r#type: EQUIP_BOW as u16,
            name: Some(c"shooting".to_owned()),
            ..EquipSlot::default()
        });
        data.curses.records = vec![
            Curse::default(),
            Curse {
                name: Some(c"test condition".to_owned()),
                obj: Some(ObjectId(0)),
                ..Curse::default()
            },
        ];
        data.curses.objects.push(Object {
            kind: Some(ObjectKindId(1)),
            tval: TV_POTION as u8,
            sval: 1,
            to_h: -2,
            time: RandomValue {
                base: 2,
                dice: 2,
                sides: 9,
                ..RandomValue::default()
            },
            ..Object::default()
        });
        data
    }

    fn artifact(tval: i32, sval: i32, to_h: i32, curse: i32) -> Artifact {
        Artifact {
            tval,
            sval,
            to_h,
            name: Some(c"fixture".to_owned()),
            curses: if curse == 0 {
                Vec::new()
            } else {
                vec![0, curse]
            },
            ..Artifact::default()
        }
    }

    fn run_case(
        label: &str,
        data: &mut GameData,
        artifacts: Vec<Artifact>,
    ) -> ArtifactPowerBaseline {
        data.artifacts.records = artifacts;
        data.constants.a_max = data.artifacts.records.len() as u16;
        for (index, artifact) in data.artifacts.records.iter_mut().enumerate() {
            artifact.aidx = index as u32;
            artifact.alloc_prob = 20 + index as i32;
        }
        let player = Player {
            body: PlayerBody {
                count: 1,
                slots: Some(EquipSlotId(0)),
                ..PlayerBody::default()
            },
            ..Player::default()
        };
        let mut messages = Messages::default();
        let mut bus = EventBus::default();
        let mut rng = Rng::default();
        rng.rand_value = SEED;
        let mut powers = Vec::new();
        for (index, artifact) in data.artifacts.records.iter().enumerate() {
            let power = artifact_power(
                data,
                &player,
                &mut rng,
                &mut messages,
                &mut bus,
                artifact,
                None,
            );
            powers.push(power);
            println!(
                "artifact-baseline {label}-draw {index} {power} {}",
                rng.rand_value
            );
        }
        let state_after_materialization = rng.rand_value;
        rng.rand_value = SEED;
        let baseline = store_base_power(data, &player, &mut rng, &mut messages, &mut bus, None);
        assert_eq!(rng.rand_value, state_after_materialization);
        assert!(baseline.entries.iter().map(|entry| entry.power).eq(powers));
        let overall = &baseline.overall;
        let categories = &baseline.categories;
        println!(
            "artifact-baseline {label}-summary {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}",
            overall.min,
            overall.max,
            overall.count,
            overall.mean,
            baseline.variance,
            baseline.total,
            baseline.negative,
            categories.melee,
            categories.bow,
            categories.armor,
            categories.shield,
            categories.cloak,
            categories.headgear,
            categories.gloves,
            categories.boots,
            categories.other,
            rng.rand_value,
        );
        for (index, entry) in baseline.entries.iter().enumerate() {
            let (level, item, art) = entry.allocation.as_ref().map_or((0, 0, 0), |allocation| {
                (
                    allocation.item_level,
                    allocation.item_weight,
                    allocation.artifact_weight,
                )
            });
            println!(
                "artifact-baseline {label}-entry {index} {} {level} {item} {art}",
                entry.power
            );
        }
        for (index, summary) in baseline.by_type.iter().enumerate() {
            println!(
                "artifact-baseline {label}-type {index} {} {} {} {}",
                summary.min, summary.max, summary.count, summary.mean
            );
        }
        baseline
    }

    #[test]
    fn synthetic_baselines_match_the_c_fixture_cases() {
        let mut data = fixture();
        let mixed = run_case(
            "mixed",
            &mut data,
            vec![
                Artifact::default(),
                artifact(TV_POTION, 1, 1, 0),
                artifact(TV_SWORD, 1, 3, 0),
                artifact(TV_POTION, 1, 0, 20),
                artifact(TV_BOW, 99, 0, 0),
                artifact(TV_POTION, 1, 3, 0),
                artifact(TV_SWORD, 1, 6, 20),
                artifact(TV_POTION, 1, 4, 30),
                artifact(TV_POTION, 2, 0, 0),
                artifact(TV_POTION, 3, 0, 0),
                artifact(TV_BOW, 1, 0, 0),
                artifact(TV_SOFT_ARMOR, 1, 0, 0),
                artifact(TV_SHIELD, 1, 0, 0),
                artifact(TV_CLOAK, 1, 0, 0),
                artifact(TV_HELM, 1, 0, 0),
                artifact(TV_GLOVES, 1, 0, 0),
                artifact(TV_BOOTS, 1, 0, 0),
                artifact(TV_DIGGING, 1, 0, 0),
            ],
        );
        assert_eq!((mixed.total, mixed.negative, mixed.variance), (18, 1, 1));
        assert_eq!(
            (
                mixed.overall.min,
                mixed.overall.max,
                mixed.overall.count,
                mixed.overall.mean
            ),
            (1, 4, 4, 3)
        );
        assert_eq!(mixed.by_type[TV_POTION as usize].mean, 2);
        assert_eq!(mixed.categories.bow, 2);
        assert_eq!(mixed.categories.other, 7);
        assert!(mixed.entries[3].allocation.is_some());
        assert!(mixed.entries[7].allocation.is_none());
        let threshold = run_case(
            "threshold",
            &mut data,
            vec![
                Artifact::default(),
                artifact(TV_POTION, 2, 0, 0),
                artifact(TV_POTION, 3, 0, 0),
            ],
        );
        assert_eq!(
            (
                threshold.overall.min,
                threshold.overall.max,
                threshold.overall.count
            ),
            (INHIBIT_POWER, 0, 0)
        );
        assert_eq!(threshold.by_type[TV_POTION as usize].min, INHIBIT_POWER + 1);
        let above = run_case("above", &mut data, vec![artifact(TV_POTION, 3, 0, 0)]);
        assert_eq!(
            (above.overall.min, above.overall.count),
            (INHIBIT_POWER + 1, 0)
        );
        let empty = run_case("empty", &mut data, Vec::new());
        assert_eq!(
            (
                empty.total,
                empty.variance,
                empty.overall.min,
                empty.overall.mean
            ),
            (0, 0, INHIBIT_POWER + 1, 0)
        );
    }
}

#[cfg(test)]
mod frequency_tests {
    use super::{
        adjust_freqs, build_freq_table, choose_ability, normalize_artifact_frequencies,
        rescale_freqs, ArtifactCategories, ArtifactFrequencies, ArtifactPowerBaseline,
        PowerSummary, ARTIFACT_ABILITY_COUNT,
    };
    use crate::base::rand::{rand_fix, rand_state_init, Rng};
    use crate::list::randart_properties::*;
    use crate::list::tvals::{TV_HAFTED, TV_NULL, TV_POLEARM, TV_SWORD};
    use crate::obj::types::TV_MAX;

    fn baseline() -> ArtifactPowerBaseline {
        ArtifactPowerBaseline {
            entries: Vec::new(),
            overall: PowerSummary::from_samples(&[]),
            by_type: std::array::from_fn(|_| PowerSummary::from_samples(&[])),
            variance: 0,
            total: 73,
            negative: 0,
            categories: ArtifactCategories {
                bow: 3,
                melee: 10,
                armor: 11,
                shield: 7,
                cloak: 5,
                headgear: 6,
                gloves: 4,
                boots: 2,
                other: 24,
            },
        }
    }

    fn print_abilities(label: &str, stage: &str, weights: &[i32; ARTIFACT_ABILITY_COUNT]) {
        for (index, weight) in weights.iter().enumerate() {
            println!("artifact-frequency {label}-{stage} {index} {weight}");
        }
    }

    fn report_selection(
        label: &str,
        category: i32,
        step: usize,
        table: &[i32; ARTIFACT_ABILITY_COUNT],
        rng: &mut Rng,
    ) -> usize {
        let selected = choose_ability(rng, table).expect("the sample table is selectable");
        print!(
            "artifact-ability-choice {label} {category} {step} {selected} {} {} {}",
            u8::from(rng.rand_quick),
            rng.rand_value,
            rng.state_i,
        );
        for word in &rng.state {
            print!(" {word}");
        }
        println!();
        selected
    }

    fn run_case(
        label: &str,
        raw_abilities: [i32; ARTIFACT_ABILITY_COUNT],
        raw_types: [i32; TV_MAX],
    ) -> ArtifactFrequencies {
        let baseline = baseline();
        let mut scaled = raw_abilities;
        rescale_freqs(&baseline, &mut scaled);
        print_abilities(label, "scaled", &scaled);

        let mut adjusted = scaled;
        adjust_freqs(&mut adjusted);
        print_abilities(label, "adjusted", &adjusted);
        let normalized = normalize_artifact_frequencies(&baseline, raw_abilities, raw_types, None);
        assert_eq!(normalized.ability_weights, adjusted);

        // The C fixture runs parse_frequencies with no additional observations.
        let empty_collection =
            normalize_artifact_frequencies(&baseline, [0; ARTIFACT_ABILITY_COUNT], raw_types, None);
        print_abilities(label, "parsed", &empty_collection.ability_weights);
        assert_eq!(normalized.type_weights, empty_collection.type_weights);
        assert_eq!(
            normalized.cumulative_types,
            empty_collection.cumulative_types
        );
        for (index, (weight, cumulative)) in empty_collection
            .type_weights
            .iter()
            .zip(empty_collection.cumulative_types)
            .enumerate()
        {
            println!("artifact-frequency {label}-type {index} {weight} {cumulative}");
        }
        normalized
    }

    #[test]
    fn synthetic_frequency_cases_match_the_pinned_fixture() {
        let mut raw_abilities = std::array::from_fn(|index| (index as i32 * 13 + 5) % 31 - 15);
        for (index, weight) in [
            (ART_IDX_WEAPON_AGGR, 1),
            (ART_IDX_NONWEAPON_AGGR, -3),
            (ART_IDX_BOW_BRAND, 0),
            (ART_IDX_NONWEAPON_BRAND, -1),
            (ART_IDX_NONWEAPON_SLAY, 1),
            (ART_IDX_GEN_RFEAR, 4),
            (ART_IDX_GEN_SPEED_SUPER, 5),
            (ART_IDX_GEN_PSTUN, 4),
            (ART_IDX_MELEE_AC, 0),
        ] {
            raw_abilities[index as usize] = weight;
        }
        let mut raw_types = std::array::from_fn(|index| (index as i32 * 3) % 7 - 2);
        raw_types[TV_SWORD as usize] = 5;
        raw_types[TV_POLEARM as usize] = -5;
        raw_types[TV_HAFTED as usize] = 7;

        let mixed = run_case("mixed", raw_abilities, raw_types);
        for (index, expected) in [
            (ART_IDX_WEAPON_AGGR, 2),
            (ART_IDX_NONWEAPON_AGGR, -1),
            (ART_IDX_BOW_BRAND, 2),
            (ART_IDX_NONWEAPON_BRAND, 2),
            (ART_IDX_NONWEAPON_SLAY, 1),
            (ART_IDX_GEN_RFEAR, 5),
            (ART_IDX_GEN_SPEED_SUPER, 5),
            (ART_IDX_GEN_PSTUN, 4),
            (ART_IDX_MELEE_AC, 5),
        ] {
            assert_eq!(mixed.ability_weights[index as usize], expected);
        }
        assert_eq!(mixed.type_weights[TV_SWORD as usize], 3);
        assert_eq!(mixed.type_weights[TV_POLEARM as usize], -3);
        assert_eq!(mixed.type_weights[TV_HAFTED as usize], 7);

        let mut zero_types = [0; TV_MAX];
        zero_types[TV_SWORD as usize] = 1;
        zero_types[TV_POLEARM as usize] = -1;
        let zero = run_case("zero", [0; ARTIFACT_ABILITY_COUNT], zero_types);
        assert_eq!(zero.type_weights, [0; TV_MAX]);
        assert_eq!(zero.cumulative_types, [0; TV_MAX]);
        assert_eq!(zero.ability_weights[ART_IDX_MELEE_AC_SUPER as usize], 0);
    }

    #[test]
    fn synthetic_selection_matches_the_pinned_fixture() {
        let mut raw = std::array::from_fn(|index| (index as i32 * 11 + 3) % 19 - 4);
        raw[ART_IDX_WEAPON_HIT as usize] = -12;
        let normalized = normalize_artifact_frequencies(&baseline(), raw, [0; TV_MAX], None);
        let mut rng = Rng::default();
        rng.rand_quick = false;
        rng.rand_value = 17;
        rand_state_init(&mut rng, 23063);
        for tval in 0..TV_MAX as i32 {
            let table = build_freq_table(tval, &normalized).expect("a finite category table");
            print!("artifact-ability-table normalized {tval}");
            for weight in table {
                print!(" {weight}");
            }
            println!();
            for step in 0..2 {
                report_selection("well", tval, step, &table, &mut rng);
            }
        }

        let mut limits = [0; ARTIFACT_ABILITY_COUNT];
        limits[ARTIFACT_ABILITY_COUNT - 1] = 0x1000_0000;
        report_selection("maximum", -1, 0, &limits, &mut rng);
        limits[ARTIFACT_ABILITY_COUNT - 1] = 0x0800_0001;
        let mut rejected_a_draw = false;
        for step in 0..5 {
            let previous = rng.state_i;
            report_selection("rejection", -1, step, &limits, &mut rng);
            let steps = previous.wrapping_sub(rng.state_i) % rng.state.len() as u32;
            rejected_a_draw |= steps > 1;
        }
        assert!(rejected_a_draw);

        let checkpoint = rng.clone();
        limits[ARTIFACT_ABILITY_COUNT - 1] = 1;
        assert_eq!(
            report_selection("unit", -1, 0, &limits, &mut rng),
            ARTIFACT_ABILITY_COUNT - 1
        );
        limits[ARTIFACT_ABILITY_COUNT - 1] = 0;
        limits[2] = 2;
        assert_eq!(report_selection("zero", -1, 0, &limits, &mut rng), 2);
        assert_eq!(rng, checkpoint);

        let mut table = [3; ARTIFACT_ABILITY_COUNT];
        let signed_prefix = [0, 1, 1, -1, 2, 2, 1, 3];
        table[..signed_prefix.len()].copy_from_slice(&signed_prefix);
        rng.rand_quick = true;
        rng.rand_value = 99;
        for step in 0..8 {
            report_selection("quick", -1, step, &table, &mut rng);
        }
        for (step, expected) in [1, 4, 7].into_iter().enumerate() {
            rand_fix(&mut rng, 50 * step as u32);
            assert_eq!(
                report_selection("exact", -1, step, &table, &mut rng),
                expected
            );
        }
    }

    #[test]
    fn invalid_ability_tables_are_rejected_without_advancing_rng() {
        let mut rng = Rng::default();
        let checkpoint = rng.clone();
        let mut table = [0; ARTIFACT_ABILITY_COUNT];
        for invalid in [0, -1, 0x1000_0001] {
            table[ARTIFACT_ABILITY_COUNT - 1] = invalid;
            assert_eq!(choose_ability(&mut rng, &table), None);
            assert_eq!(rng, checkpoint);
        }

        let mut frequencies = ArtifactFrequencies {
            ability_weights: [0; ARTIFACT_ABILITY_COUNT],
            type_weights: [0; TV_MAX],
            cumulative_types: [0; TV_MAX],
        };
        for (prefix, increment) in [(i32::MAX, 1), (i32::MIN, -1)] {
            frequencies.ability_weights[ART_IDX_GEN_STAT as usize] = prefix;
            frequencies.ability_weights[ART_IDX_GEN_SUST as usize] = increment;
            assert_eq!(build_freq_table(TV_NULL, &frequencies), None);
        }
    }
}

#[cfg(test)]
mod combat_ability_tests {
    use super::{count_combat_abilities, ARTIFACT_ABILITY_COUNT};
    use crate::base::bitflag::flag_on;
    use crate::list::object_flags::{OF_AGGRAVATE, OF_BLESSED, OF_SEE_INVIS};
    use crate::list::object_modifiers::{
        OBJ_MOD_BLOWS, OBJ_MOD_MIGHT, OBJ_MOD_SHOTS, OBJ_MOD_TUNNEL,
    };
    use crate::list::randart_properties::*;
    use crate::list::tvals::{
        TV_BOOTS, TV_BOW, TV_CLOAK, TV_CROWN, TV_DIGGING, TV_DRAG_ARMOR, TV_GLOVES, TV_HAFTED,
        TV_HARD_ARMOR, TV_HELM, TV_POLEARM, TV_RING, TV_SHIELD, TV_SOFT_ARMOR, TV_SWORD,
    };
    use crate::obj::types::{Artifact, Brand, ObjectKind, Slay, OF_SIZE};
    use crate::types::misc::{AngbandConstants, RandomValue};
    use crate::types::state::GameData;

    #[test]
    fn synthetic_combat_counts_match_the_pinned_fixture() {
        let data = GameData {
            constants: AngbandConstants {
                brand_max: 5,
                slay_max: 4,
                ..AngbandConstants::default()
            },
            brands: vec![Brand::default(); 5],
            slays: vec![Slay::default(); 4],
            ..GameData::default()
        };
        // Bonuses, base minimum AC, dice count, weight, modifiers, and combat traits.
        let cases = [
            (
                "digging-edge",
                TV_DIGGING,
                [18, 9, 20],
                -1,
                5,
                48,
                [2, 0, 0, 1],
                true,
            ),
            (
                "polearm-super",
                TV_POLEARM,
                [9, 3, 21],
                30,
                6,
                50,
                [3, 0, 0, -1],
                false,
            ),
            (
                "hafted-quiet",
                TV_HAFTED,
                [11, 5, 14],
                17,
                2,
                50,
                [-1, 0, 0, 0],
                false,
            ),
            (
                "sword-damage",
                TV_SWORD,
                [23, 15, 19],
                18,
                4,
                50,
                [0; 4],
                false,
            ),
            (
                "bow-edge",
                TV_BOW,
                [17, 3, 20],
                -1,
                3,
                50,
                [0, 10, 2, 0],
                true,
            ),
            (
                "bow-super",
                TV_BOW,
                [10, 16, 34],
                2,
                3,
                50,
                [0, 11, 3, 0],
                false,
            ),
            (
                "bow-quiet",
                TV_BOW,
                [14, 8, 19],
                0,
                3,
                50,
                [0, -1, 0, 0],
                false,
            ),
            (
                "gloves",
                TV_GLOVES,
                [9, 3, 20],
                -1,
                3,
                45,
                [3, 11, 0, 1],
                true,
            ),
            ("boots", TV_BOOTS, [13, -4, 20], -4, 3, 50, [0; 4], false),
            ("shield", TV_SHIELD, [0, 8, 20], 0, 3, 50, [0; 4], false),
            ("helm", TV_HELM, [5, -1, 20], -1, 3, 50, [0; 4], false),
            ("crown", TV_CROWN, [4, -2, 20], -2, 3, 50, [0; 4], false),
            ("cloak", TV_CLOAK, [10, 5, 20], -8, 3, 50, [0; 4], false),
            (
                "soft-armor",
                TV_SOFT_ARMOR,
                [4, -2, 20],
                0,
                3,
                50,
                [0; 4],
                false,
            ),
            (
                "hard-armor",
                TV_HARD_ARMOR,
                [4, -2, 20],
                -10,
                3,
                50,
                [0; 4],
                false,
            ),
            (
                "dragon-armor",
                TV_DRAG_ARMOR,
                [4, -2, 20],
                1,
                3,
                50,
                [0; 4],
                false,
            ),
            (
                "armor-super",
                TV_HARD_ARMOR,
                [4, -2, 21],
                -5,
                3,
                50,
                [0; 4],
                false,
            ),
            (
                "armor-no-super",
                TV_HARD_ARMOR,
                [4, -2, 21],
                7,
                3,
                50,
                [0; 4],
                false,
            ),
            (
                "generic-ring",
                TV_RING,
                [15, 11, 20],
                -7,
                3,
                49,
                [-1; 4],
                false,
            ),
        ];
        let mut counts = [0; ARTIFACT_ABILITY_COUNT];
        for (
            label,
            tval,
            [to_h, to_d, to_a],
            min_ac,
            dd,
            weight,
            [blows, shots, might, tunnel],
            marked,
        ) in cases
        {
            let kind = ObjectKind {
                tval,
                sval: 1,
                to_h: RandomValue {
                    base: 2,
                    dice: 2,
                    sides: 9,
                    m_bonus: 7,
                },
                to_d: RandomValue {
                    base: -5,
                    dice: 3,
                    sides: 8,
                    m_bonus: 12,
                },
                to_a: RandomValue {
                    base: min_ac - 1,
                    dice: 1,
                    sides: 7,
                    m_bonus: 11,
                },
                dd: 3,
                weight: 50,
                ..ObjectKind::default()
            };
            let mut artifact = Artifact {
                tval,
                sval: 1,
                to_h,
                to_d,
                to_a,
                dd,
                weight,
                ..Artifact::default()
            };
            artifact.modifiers[OBJ_MOD_BLOWS as usize] = blows;
            artifact.modifiers[OBJ_MOD_SHOTS as usize] = shots;
            artifact.modifiers[OBJ_MOD_MIGHT as usize] = might;
            artifact.modifiers[OBJ_MOD_TUNNEL as usize] = tunnel;
            if marked {
                for flag in [OF_AGGRAVATE, OF_BLESSED, OF_SEE_INVIS] {
                    flag_on(&mut artifact.flags, OF_SIZE, flag);
                }
                artifact.brands = vec![false, true, true, false, true];
                artifact.slays = vec![false, true, false, true];
            }

            let before = counts;
            count_combat_abilities(&data, &artifact, &kind, &mut counts, &mut None);
            for (index, (&count, old)) in counts.iter().zip(before).enumerate() {
                println!("artifact-combat {label} {index} {}", count - old);
            }
            let added = |index: i32| counts[index as usize] - before[index as usize];
            match label {
                "digging-edge" => {
                    assert_eq!(added(ART_IDX_MELEE_AC), 4);
                    assert_eq!(added(ART_IDX_MELEE_DICE), 1);
                    assert_eq!(added(ART_IDX_MELEE_BRAND), 3);
                    assert_eq!(added(ART_IDX_MELEE_SLAY), 2);
                }
                "polearm-super" => {
                    assert_eq!(added(ART_IDX_WEAPON_HIT), -1);
                    assert_eq!(added(ART_IDX_WEAPON_DAM), -1);
                    assert_eq!(added(ART_IDX_MELEE_AC_SUPER), 1);
                    assert_eq!(added(ART_IDX_MELEE_DICE_SUPER), 1);
                }
                "bow-edge" => {
                    assert_eq!(added(ART_IDX_BOW_SHOTS), 1);
                    assert_eq!(added(ART_IDX_BOW_MIGHT), 1);
                }
                "bow-super" => {
                    assert_eq!(added(ART_IDX_BOW_SHOTS_SUPER), 1);
                    assert_eq!(added(ART_IDX_BOW_MIGHT_SUPER), 1);
                    assert_eq!(added(ART_IDX_GEN_AC), 3);
                    assert_eq!(added(ART_IDX_GEN_AC_SUPER), 0);
                }
                "gloves" => {
                    assert_eq!(added(ART_IDX_GLOVE_AC), 1);
                    assert_eq!(added(ART_IDX_GLOVE_HIT_DAM), 1);
                    assert_eq!(added(ART_IDX_NONWEAPON_SHOTS), 1);
                }
                "armor-super" => assert_eq!(added(ART_IDX_GEN_AC_SUPER), 1),
                "hafted-quiet" | "bow-quiet" | "armor-no-super" => assert_eq!(counts, before),
                _ => {}
            }
        }
        for (index, count) in counts.iter().enumerate() {
            println!("artifact-combat total {index} {count}");
        }
    }
}

#[cfg(test)]
mod defensive_ability_tests {
    use super::{
        count_abilities, count_high_resists, count_low_resists, count_modifiers,
        ARTIFACT_ABILITY_COUNT,
    };
    use crate::base::bitflag::flag_on;
    use crate::list::elements::{
        ELEM_ACID, ELEM_CHAOS, ELEM_COLD, ELEM_DARK, ELEM_DISEN, ELEM_ELEC, ELEM_FIRE, ELEM_LIGHT,
        ELEM_NETHER, ELEM_NEXUS, ELEM_POIS, ELEM_SHARD, ELEM_SOUND,
    };
    use crate::list::object_flags::{
        OF_FEATHER, OF_FREE_ACT, OF_HOLD_LIFE, OF_PROT_BLIND, OF_PROT_CONF, OF_PROT_FEAR,
        OF_PROT_STUN, OF_REGEN, OF_SEE_INVIS, OF_SLOW_DIGEST, OF_SUST_CON, OF_SUST_DEX,
        OF_SUST_INT, OF_SUST_STR, OF_SUST_WIS, OF_TELEPATHY, OF_TRAP_IMMUNE,
    };
    use crate::list::object_modifiers::{
        OBJ_MOD_CON, OBJ_MOD_DAM_RED, OBJ_MOD_DEX, OBJ_MOD_INFRA, OBJ_MOD_INT, OBJ_MOD_LIGHT,
        OBJ_MOD_MOVES, OBJ_MOD_SEARCH, OBJ_MOD_SPEED, OBJ_MOD_STEALTH, OBJ_MOD_STR, OBJ_MOD_WIS,
    };
    use crate::list::randart_properties::*;
    use crate::list::tvals::{
        TV_BOOTS, TV_BOW, TV_CLOAK, TV_CROWN, TV_DIGGING, TV_DRAG_ARMOR, TV_GLOVES, TV_HARD_ARMOR,
        TV_HELM, TV_RING, TV_SHIELD, TV_SOFT_ARMOR,
    };
    use crate::obj::types::{ActivationId, Artifact, ObjectKind, OF_SIZE};
    use crate::types::misc::EffectId;

    #[test]
    fn synthetic_defensive_counts_match_the_pinned_fixture() {
        // Speed, low levels, high-resistance mask, modifier profile, flag mask, activation mask.
        let cases = [
            (
                "headgear-helm",
                TV_HELM,
                4,
                [1, 3, -1, 2],
                0x155,
                1,
                0x1ffff,
                1,
            ),
            ("headgear-crown", TV_CROWN, 0, [0; 4], 0x066, 2, 0x5420, 0),
            (
                "boots-normal",
                TV_BOOTS,
                7,
                [1, -1, 2, 3],
                0x078,
                1,
                0x1ffff,
                2,
            ),
            ("boots-super", TV_BOOTS, 8, [0; 4], 0x180, 2, 0x10000, 3),
            ("cloak", TV_CLOAK, 3, [1, 1, 0, 0], 0x1ff, 1, 0x1fffe, 0),
            ("gloves", TV_GLOVES, 0, [3, 0, 1, -1], 0x155, 1, 0x1ffff, 0),
            ("shield-all", TV_SHIELD, 1, [1; 4], 0x066, 2, 0x4484, 1),
            ("soft-all", TV_SOFT_ARMOR, 0, [1; 4], 0x1ff, 1, 0x1ffff, 3),
            (
                "hard-mixed",
                TV_HARD_ARMOR,
                0,
                [3, 1, 1, 2],
                0x078,
                1,
                0x18000,
                2,
            ),
            (
                "dragon-mixed",
                TV_DRAG_ARMOR,
                2,
                [3, 3, 1, -1],
                0x180,
                2,
                0x2222,
                1,
            ),
            ("generic-ring", TV_RING, 8, [3; 4], 0x1ff, 1, 0x1ffff, 0),
            ("digging", TV_DIGGING, 0, [0; 4], 0, 0, 0x100, 0),
            ("bow", TV_BOW, 0, [0; 4], 0, 0, 0x100, 0),
            ("empty-artifact", TV_CLOAK, -8, [0; 4], 0, 0, 0, 0),
        ];
        let modifiers = [
            OBJ_MOD_STR,
            OBJ_MOD_INT,
            OBJ_MOD_WIS,
            OBJ_MOD_DEX,
            OBJ_MOD_CON,
            OBJ_MOD_STEALTH,
            OBJ_MOD_SEARCH,
            OBJ_MOD_INFRA,
            OBJ_MOD_DAM_RED,
            OBJ_MOD_MOVES,
            OBJ_MOD_LIGHT,
        ];
        let flags = [
            OF_SUST_STR,
            OF_SUST_INT,
            OF_SUST_WIS,
            OF_SUST_DEX,
            OF_SUST_CON,
            OF_FREE_ACT,
            OF_HOLD_LIFE,
            OF_FEATHER,
            OF_SEE_INVIS,
            OF_TELEPATHY,
            OF_SLOW_DIGEST,
            OF_REGEN,
            OF_TRAP_IMMUNE,
            OF_PROT_FEAR,
            OF_PROT_BLIND,
            OF_PROT_CONF,
            OF_PROT_STUN,
        ];
        let high_elements = [
            ELEM_POIS,
            ELEM_LIGHT,
            ELEM_DARK,
            ELEM_SOUND,
            ELEM_SHARD,
            ELEM_NEXUS,
            ELEM_NETHER,
            ELEM_CHAOS,
            ELEM_DISEN,
        ];
        let mut counts = [0; ARTIFACT_ABILITY_COUNT];
        for (label, tval, speed, low, high, profile, selected_flags, activations) in cases {
            let mut artifact = Artifact {
                tval,
                sval: 1,
                activation: (activations & 1 != 0).then_some(ActivationId(1)),
                ..Artifact::default()
            };
            let mut kind = ObjectKind {
                tval,
                sval: 1,
                activation: (activations & 2 != 0).then_some(ActivationId(2)),
                effect: Some(EffectId(1)),
                ..ObjectKind::default()
            };
            for (position, modifier) in modifiers.into_iter().enumerate() {
                artifact.modifiers[modifier as usize] = match profile {
                    1 => position as i32 + 1,
                    2 => position as i32 % 3 - 1,
                    _ => position as i32 % 2 - 1,
                };
            }
            artifact.modifiers[OBJ_MOD_SPEED as usize] = speed;
            for (position, flag) in flags.into_iter().enumerate() {
                flag_on(&mut kind.flags, OF_SIZE, flag);
                if selected_flags & (1 << position) != 0 {
                    flag_on(&mut artifact.flags, OF_SIZE, flag);
                }
            }
            for (element, level) in [ELEM_ACID, ELEM_ELEC, ELEM_FIRE, ELEM_COLD]
                .into_iter()
                .zip(low)
            {
                artifact.el_info[element as usize].res_level = level;
            }
            for (position, element) in high_elements.into_iter().enumerate() {
                artifact.el_info[element as usize].res_level = if high & (1 << position) != 0 {
                    1
                } else {
                    [0, -1, 2, 3][position % 4]
                };
            }

            let before = counts;
            let mut previous = counts;
            let mut emit = |stage: &str, counts: &[i32; ARTIFACT_ABILITY_COUNT]| {
                for (index, (&count, old)) in counts.iter().zip(previous).enumerate() {
                    println!("artifact-defense {label}-{stage} {index} {}", count - old);
                }
                previous = *counts;
            };
            count_modifiers(&artifact, &mut counts, &mut None);
            emit("modifiers", &counts);
            count_low_resists(&artifact, &mut counts, &mut None);
            emit("low", &counts);
            count_high_resists(&artifact, &mut counts, &mut None);
            emit("high", &counts);
            count_abilities(&artifact, &kind, &mut counts, &mut None);
            emit("flags", &counts);

            let added = |index: i32| counts[index as usize] - before[index as usize];
            match label {
                "headgear-helm" => {
                    assert_eq!(added(ART_IDX_HELM_INT), 1);
                    assert_eq!(added(ART_IDX_HELM_WIS), 1);
                    assert_eq!(added(ART_IDX_GEN_STAT), 3);
                    assert_eq!(added(ART_IDX_HELM_RBLIND), 1);
                    assert_eq!(added(ART_IDX_HELM_ESP), 1);
                    assert_eq!(added(ART_IDX_HELM_SINV), 1);
                }
                "boots-normal" => {
                    assert_eq!(added(ART_IDX_BOOT_SPEED), 1);
                    assert_eq!(added(ART_IDX_BOOT_MOVES), 1);
                    assert_eq!(added(ART_IDX_BOOT_TRAP_IMM), 1);
                    assert_eq!(added(ART_IDX_GEN_IMMUNE), 1);
                    assert_eq!(added(ART_IDX_GEN_LRES), 1);
                    assert_eq!(added(ART_IDX_GEN_ACTIV), 1);
                }
                "boots-super" => {
                    assert_eq!(added(ART_IDX_BOOT_SPEED), 0);
                    assert_eq!(added(ART_IDX_GEN_SPEED_SUPER), 1);
                    assert_eq!(added(ART_IDX_GEN_ACTIV), 1);
                }
                "gloves" => {
                    assert_eq!(added(ART_IDX_GLOVE_DEX), 1);
                    assert_eq!(added(ART_IDX_GLOVE_FA), 1);
                    assert_eq!(added(ART_IDX_GEN_STAT), 4);
                }
                "shield-all" => assert_eq!(added(ART_IDX_SHIELD_LRES), 4),
                "soft-all" => {
                    assert_eq!(added(ART_IDX_ARMOR_ALLRES), 1);
                    assert_eq!(added(ART_IDX_ARMOR_LRES), 0);
                    assert_eq!(added(ART_IDX_ARMOR_HRES), 13);
                    assert_eq!(added(ART_IDX_GEN_RPOIS), 1);
                    assert_eq!(added(ART_IDX_GEN_PSTUN), 1);
                    assert_eq!(added(ART_IDX_ARMOR_HLIFE), 1);
                    assert_eq!(added(ART_IDX_GEN_ACTIV), 1);
                }
                "hard-mixed" => {
                    assert_eq!(added(ART_IDX_GEN_IMMUNE), 1);
                    assert_eq!(added(ART_IDX_ARMOR_LRES), 2);
                    assert_eq!(added(ART_IDX_ARMOR_HRES), 6);
                }
                "bow" => assert_eq!(added(ART_IDX_GEN_SINV), 1),
                "digging" | "empty-artifact" => assert_eq!(counts, before),
                _ => {}
            }
        }
        for (index, count) in counts.iter().enumerate() {
            println!("artifact-defense total {index} {count}");
        }
    }
}

#[cfg(test)]
mod calibration_tests {
    use super::{collect_artifact_data, parse_frequencies, store_base_power, INHIBIT_POWER};
    use crate::base::bitflag::flag_on;
    use crate::list::elements::{ELEM_ACID, ELEM_COLD, ELEM_ELEC, ELEM_FIRE};
    use crate::list::equip_slots::EQUIP_BOW;
    use crate::list::kind_flags::KF_QUEST_ART;
    use crate::list::object_flags::{OF_FREE_ACT, OF_TELEPATHY};
    use crate::list::object_modifiers::{
        OBJ_MOD_CON, OBJ_MOD_DEX, OBJ_MOD_LIGHT, OBJ_MOD_SEARCH, OBJ_MOD_SHOTS, OBJ_MOD_SPEED,
        OBJ_MOD_STEALTH, OBJ_MOD_TUNNEL, OBJ_MOD_WIS,
    };
    use crate::list::randart_properties::*;
    use crate::list::tvals::{
        TV_BOOTS, TV_BOW, TV_CLOAK, TV_DIGGING, TV_GLOVES, TV_HELM, TV_POLEARM, TV_POTION, TV_RING,
        TV_SHIELD, TV_SOFT_ARMOR, TV_SWORD,
    };
    use crate::obj::types::{
        Artifact, ObjProperty, ObjectBase, ObjectBaseId, ObjectKind, KF_SIZE, OBJ_MOD_MAX,
        OBJ_PROPERTY_FLAG, OBJ_PROPERTY_MOD, OF_SIZE, TV_MAX,
    };
    use crate::player::types::{EquipSlot, EquipSlotId, Player, PlayerBody};
    use crate::types::misc::AngbandConstants;
    use crate::types::state::{EventBus, GameData, Messages, Rng};

    fn template(tval: i32, sval: i32, to_h: i32, to_d: i32) -> Artifact {
        Artifact {
            name: Some(c"sample".to_owned()),
            tval,
            sval,
            to_h,
            to_d,
            ..Artifact::default()
        }
    }

    fn fixture() -> GameData {
        let property = |r#type, index| ObjProperty {
            next: None,
            r#type,
            subtype: 0,
            id_type: 0,
            index,
            power: 0,
            mult: 0,
            type_mult: [0; TV_MAX],
            name: None,
            adjective: None,
            neg_adj: None,
            msg: None,
            desc: None,
        };
        let mut data = GameData {
            constants: AngbandConstants {
                k_max: 15,
                a_max: 20,
                property_max: (OBJ_MOD_MAX + 2) as u16,
                ..AngbandConstants::default()
            },
            object_bases: vec![ObjectBase::default()],
            ..GameData::default()
        };
        data.object_properties.records = (0..OBJ_MOD_MAX)
            .map(|index| property(OBJ_PROPERTY_MOD as i32, index as i32))
            .chain([OF_FREE_ACT, OF_TELEPATHY].map(|flag| property(OBJ_PROPERTY_FLAG as i32, flag)))
            .collect();
        data.bodies.slots.push(EquipSlot {
            r#type: EQUIP_BOW as u16,
            name: Some(c"shooting".to_owned()),
            ..EquipSlot::default()
        });
        data.object_kinds.records = [
            (0, 0, 0),
            (TV_SWORD, 1, 0),
            (TV_POLEARM, 1, 0),
            (TV_BOW, 1, 0),
            (TV_SOFT_ARMOR, 1, 0),
            (TV_SHIELD, 1, 0),
            (TV_CLOAK, 1, 0),
            (TV_HELM, 1, 0),
            (TV_GLOVES, 1, 0),
            (TV_BOOTS, 1, 0),
            (TV_POTION, 1, 0),
            (TV_POTION, 2, INHIBIT_POWER + 7),
            (TV_RING, 1, 0),
            (TV_RING, 2, 0),
            (TV_DIGGING, 1, 0),
        ]
        .into_iter()
        .enumerate()
        .map(|(index, (tval, sval, power))| ObjectKind {
            kidx: index as u32,
            name: Some(c"kind".to_owned()),
            base: Some(ObjectBaseId(0)),
            tval,
            sval,
            power,
            ..ObjectKind::default()
        })
        .collect();
        flag_on(
            &mut data.object_kinds.records[13].kind_flags,
            KF_SIZE,
            KF_QUEST_ART,
        );

        let mut artifacts = vec![
            Artifact::default(),
            template(TV_SWORD, 1, 18, 3),
            template(TV_SHIELD, 1, 0, 0),
            template(TV_POLEARM, 1, 0, 16),
            template(TV_RING, 1, 6, 0),
            template(TV_SOFT_ARMOR, 1, 0, 0),
            template(TV_BOW, 1, 16, 0),
            template(TV_POTION, 1, 0, 0),
            template(TV_SWORD, 1, -7, 0),
            template(TV_CLOAK, 1, 0, 0),
            template(TV_HELM, 1, 0, 0),
            template(TV_GLOVES, 1, 0, 0),
            template(TV_BOOTS, 1, 0, 0),
            template(TV_POTION, 2, 0, 0),
            template(TV_RING, 2, 4, 0),
            template(TV_RING, 1, 0, 0),
            template(TV_SWORD, 1, 10, 0),
            template(TV_SWORD, 1, 4, 0),
            template(TV_POLEARM, 1, 5, 0),
            template(TV_DIGGING, 1, 2, 6),
        ];
        artifacts[4].name = Some(c"sample The One Ring reference".to_owned());
        artifacts[15].name = Some(c"sample the one ring reference".to_owned());
        for (index, modifier, value) in [
            (0, OBJ_MOD_SEARCH, 9),
            (4, OBJ_MOD_SEARCH, 5),
            (5, OBJ_MOD_CON, 1),
            (6, OBJ_MOD_SHOTS, 1),
            (7, OBJ_MOD_SEARCH, 1),
            (9, OBJ_MOD_STEALTH, 3),
            (10, OBJ_MOD_WIS, 3),
            (11, OBJ_MOD_DEX, 1),
            (12, OBJ_MOD_SPEED, 7),
            (13, OBJ_MOD_LIGHT, 2),
            (14, OBJ_MOD_SEARCH, 3),
            (15, OBJ_MOD_SEARCH, 1),
            (19, OBJ_MOD_TUNNEL, 1),
        ] {
            artifacts[index].modifiers[modifier as usize] = value;
        }
        for element in [ELEM_ACID, ELEM_ELEC, ELEM_FIRE, ELEM_COLD] {
            artifacts[5].el_info[element as usize].res_level = 1;
        }
        flag_on(&mut artifacts[10].flags, OF_SIZE, OF_TELEPATHY);
        flag_on(&mut artifacts[11].flags, OF_SIZE, OF_FREE_ACT);
        for (index, artifact) in artifacts.iter_mut().enumerate() {
            artifact.aidx = index as u32;
        }
        data.artifacts.records = artifacts;
        data
    }

    #[test]
    fn loaded_calibration_population_and_weights_match_the_pinned_fixture() {
        let mut data = fixture();
        let player = Player {
            body: PlayerBody {
                count: 1,
                slots: Some(EquipSlotId(0)),
                ..PlayerBody::default()
            },
            ..Player::default()
        };
        let mut rng = Rng::default();
        let mut messages = Messages::default();
        let mut bus = EventBus::default();
        let baseline =
            store_base_power(&mut data, &player, &mut rng, &mut messages, &mut bus, None);
        for (index, entry) in baseline.entries.iter().enumerate() {
            println!("artifact-calibration baseline {index} {}", entry.power);
        }
        assert_eq!(baseline.entries[7].power, 0);
        assert!(baseline.entries[8].power < 0);
        assert!(baseline.entries[13].power > INHIBIT_POWER);

        let raw = collect_artifact_data(&data, &baseline, &mut messages, &mut bus, &mut None);
        for (index, count) in raw.ability_counts.iter().enumerate() {
            println!("artifact-calibration raw-ability {index} {count}");
        }
        for (index, count) in raw.type_counts.iter().enumerate() {
            println!("artifact-calibration raw-type {index} {count}");
        }
        assert_eq!(raw.type_counts.iter().sum::<i32>(), 16);
        assert_eq!(raw.type_counts[TV_RING as usize], 1);
        assert_eq!(raw.type_counts[TV_SWORD as usize], 3);
        assert_eq!(raw.type_counts[TV_POTION as usize], 2);
        for (index, count) in [
            (ART_IDX_GEN_SEARCH, 2),
            (ART_IDX_GEN_LIGHT, 1),
            (ART_IDX_ARMOR_ALLRES, 1),
            (ART_IDX_GLOVE_FA, 1),
            (ART_IDX_BOOT_SPEED, 1),
            (ART_IDX_HELM_ESP, 1),
            (ART_IDX_MELEE_TUNN, 1),
            (ART_IDX_WEAPON_HIT, -3),
        ] {
            assert_eq!(raw.ability_counts[index as usize], count);
        }

        let normalized = parse_frequencies(&data, &baseline, &mut messages, &mut bus, None);
        for (index, weight) in normalized.ability_weights.iter().enumerate() {
            println!("artifact-calibration weight-ability {index} {weight}");
        }
        for (index, (&weight, cumulative)) in normalized
            .type_weights
            .iter()
            .zip(normalized.cumulative_types)
            .enumerate()
        {
            println!("artifact-calibration weight-type {index} {weight} {cumulative}");
        }
        assert_eq!(
            normalized.ability_weights[ART_IDX_ARMOR_ALLRES as usize],
            20
        );
        assert_eq!(normalized.ability_weights[ART_IDX_WEAPON_HIT as usize], -8);
        assert_eq!(normalized.type_weights[TV_SWORD as usize], 2);
        assert_eq!(normalized.type_weights[TV_POLEARM as usize], 1);
        assert_eq!(normalized.cumulative_types[TV_MAX - 1], 14);
    }
}

/// Read the active randart file through the normal datafile parser.
/// Port of `src/obj-init.c:run_parse_randart:3138-3140`.
pub fn run_parse_randart(
    p: &mut Parser<ArtifactParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    parse_file_quit_not_found(p, context, c"randart")
}

/// Finish the records and upkeep for an archived set of random artifacts.
/// Port of `src/obj-init.c:finish_parse_randart:3142-3174`.
pub fn finish_parse_randart(mut p: Parser<ArtifactParse<'_>>) -> Result<ArtifactTable, Errr> {
    let parse = parser_priv(&mut p).expect("artifact parser state");
    let table = finish_artifact_records(parse);
    parser_destroy(p);
    Ok(table)
}

/// Install the parsed artifact records while retaining the existing generic kinds and curses.
pub fn load_archived_randarts(
    table: &mut ArtifactTable,
    upkeep: &mut Vec<ArtifactUpkeep>,
    lookups: ArtifactLookups<'_>,
    context: &mut FileParserContext<'_>,
) -> Result<(), FileParseError> {
    let loaded = run_parser_with_contextual_finish(
        c"randart",
        || init_parse_artifact(lookups),
        run_parse_randart,
        context,
        |parser, _| finish_parse_randart(parser),
    )?;
    table.records = loaded.records;
    // Once installed, the game state owns artifact upkeep.
    table.upkeep.clear();
    *upkeep = loaded.upkeep;
    Ok(())
}

/// Randomize the artifacts
/// Port of `src/obj-randart.c:do_randart:3154-3219`.
pub fn do_randart(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &crate::player::types::Player,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &crate::types::state::GameState,
    host: &mut dyn crate::base::file::Host,
    colors: &Colors,
    hooks: &TextHooks,
    log: &mut dyn crate::types::state::Log,
    randart_seed: u32,
    create_file: bool,
) -> Result<(), crate::base::util::Quit> {
    use crate::base::file::{file_close, file_open, path_build, FileMode, FileType};
    use crate::base::form::{format as format_buf, FormatBuffer};
    use crate::base::util::quit;
    use crate::game::message::msg;
    use crate::types::state::VariadicArg::{Text, Unsigned};

    /* Prepare to use the Angband "simple" RNG. */
    rng.rand_value = randart_seed;
    rng.rand_quick = true;

    /* Open the log file for writing */
    let mut fname_buf = [0u8; 1024];
    path_build(
        host,
        &mut fname_buf,
        1024,
        Some(paths.user.as_c_str()),
        Some(c"randart.log"),
    );
    let fname = CStr::from_bytes_until_nul(&fname_buf)
        .unwrap_or(c"")
        .to_owned();
    let Some(mut log_file) = file_open(host, &fname, FileMode::Write, FileType::Text) else {
        let message = c"Error - can't open randart.log for writing.";
        msg(messages, event_bus, Some(message), &[]);
        return Err(Quit::Fatal(message.to_owned()));
    };

    /* Store original powers, frequencies, generate randarts, and analyze finished set */
    generate_random_artifacts_with_log(
        game_data,
        player,
        rng,
        messages,
        event_bus,
        randart_seed,
        Some((game_state, &mut log_file)),
    );

    /* Close the log file */
    if !file_close(log_file) {
        let message = c"Error - can't close randart.log file.";
        msg(messages, event_bus, Some(message), &[]);
        return Err(Quit::Fatal(message.to_owned()));
    }

    /* Write a data file if required */
    if create_file {
        path_build(
            host,
            &mut fname_buf,
            1024,
            Some(paths.user.as_c_str()),
            Some(c"randart.txt"),
        );
        let fname = CStr::from_bytes_until_nul(&fname_buf)
            .unwrap_or(c"")
            .to_owned();
        // Rule 27 / Defect 10 (#1548): upstream passes a NULL handle to
        // file_putf/file_close and segfaults; return a fatal quit error until
        // the owner records the final disposition.
        let Some(mut data_file) = file_open(host, &fname, FileMode::Write, FileType::Text) else {
            let mut fmt_buf = FormatBuffer::default();
            let err = format_buf(
                &mut fmt_buf,
                Some(c"Error - can't open %s."),
                &[Text(fname)],
            )
            .to_owned();
            return Err(quit(log, Some(err.as_c_str())));
        };
        file_putf(
            Some(&mut data_file),
            c"# Artifact file for random artifacts with seed %08lx\n\n\n",
            &[Unsigned(u64::from(randart_seed))],
        );

        /* Write individual entries */
        let a_max = usize::from(game_data.constants.a_max);
        for i in 1..a_max {
            let Some(artifact) = game_data.artifacts.records.get(i).cloned() else {
                continue;
            };
            write_randart_entry(
                &mut data_file,
                game_data,
                messages,
                event_bus,
                colors,
                hooks,
                &artifact,
            );
        }

        /* Close the file */
        if !file_close(data_file) {
            let mut fmt_buf = FormatBuffer::default();
            let err = format_buf(
                &mut fmt_buf,
                Some(c"Error - can't close %s."),
                &[Text(fname)],
            )
            .to_owned();
            return Err(quit(log, Some(err.as_c_str())));
        }
    }

    /* When done, resume use of the Angband "complex" RNG. */
    rng.rand_quick = false;
    Ok(())
}

// BEGIN GENERATED SIGNATURE STUBS
// END GENERATED SIGNATURE STUBS
