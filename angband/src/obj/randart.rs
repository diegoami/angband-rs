#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]
// The generator places its signature stubs after this module's unit tests.
#![cfg_attr(test, allow(clippy::items_after_test_module))]

use crate::base::bitflag::flag_has;
use crate::base::rand::randcalc_min;
use crate::base::util::{mean, my_strcap, variance};
use crate::data::randname::{randname_make, NameSections, RandnameGenerator, RandnameType};
use crate::list::elements::{
    ELEM_ACID, ELEM_CHAOS, ELEM_COLD, ELEM_DARK, ELEM_DISEN, ELEM_ELEC, ELEM_FIRE, ELEM_LIGHT,
    ELEM_NETHER, ELEM_NEXUS, ELEM_POIS, ELEM_SHARD, ELEM_SOUND,
};
use crate::list::kind_flags::KF_QUEST_ART;
use crate::list::object_flags::{
    OF_AGGRAVATE, OF_BLESSED, OF_FEATHER, OF_FREE_ACT, OF_HOLD_LIFE, OF_PROT_BLIND, OF_PROT_CONF,
    OF_PROT_FEAR, OF_PROT_STUN, OF_REGEN, OF_SEE_INVIS, OF_SLOW_DIGEST, OF_SUST_CON, OF_SUST_DEX,
    OF_SUST_INT, OF_SUST_STR, OF_SUST_WIS, OF_TELEPATHY, OF_TRAP_IMMUNE,
};
use crate::list::object_modifiers::{
    OBJ_MOD_BLOWS, OBJ_MOD_CON, OBJ_MOD_DAM_RED, OBJ_MOD_DEX, OBJ_MOD_INFRA, OBJ_MOD_INT,
    OBJ_MOD_LIGHT, OBJ_MOD_MIGHT, OBJ_MOD_MOVES, OBJ_MOD_SEARCH, OBJ_MOD_SHOTS, OBJ_MOD_SPEED,
    OBJ_MOD_STEALTH, OBJ_MOD_STR, OBJ_MOD_TUNNEL, OBJ_MOD_WIS,
};
use crate::list::randart_properties::*;
use crate::list::tvals::{
    TV_BOOTS, TV_BOW, TV_CLOAK, TV_CROWN, TV_DIGGING, TV_DRAG_ARMOR, TV_GLOVES, TV_HAFTED,
    TV_HARD_ARMOR, TV_HELM, TV_NULL, TV_POLEARM, TV_SHIELD, TV_SOFT_ARMOR, TV_SWORD,
};
use crate::obj::make::make_fake_artifact;
use crate::obj::power::object_power;
use crate::obj::slays::{brand_count, slay_count};
use crate::obj::types::{Artifact, Object, ObjectKind, KF_SIZE, OF_SIZE, TV_MAX};
use crate::obj::util::lookup_kind;
use crate::player::types::Player;
use crate::types::misc::MyRational;
use crate::types::state::{EventBus, GameData, Messages, Rng};
use std::ffi::CString;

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

// src/obj-randart.c:artifact_power:186-213 (static).
fn artifact_power(
    game_data: &GameData,
    player: &Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    artifact: &Artifact,
) -> i32 {
    let mut obj = Object::default();
    if !make_fake_artifact(game_data, rng, messages, event_bus, &mut obj, artifact) {
        return 0;
    }
    // The pinned known copy and description serve the optional diagnostics.
    object_power(game_data, player, &obj, false, None)
}

// src/obj-randart.c:store_base_power:219-337 (static).
fn store_base_power(
    game_data: &GameData,
    player: &Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
) -> ArtifactPowerBaseline {
    let artifacts = &game_data.artifacts.records;
    let mut entries = Vec::with_capacity(artifacts.len());
    let mut samples = Vec::new();
    let mut by_type: [Vec<i32>; TV_MAX] = std::array::from_fn(|_| Vec::new());
    let mut min = INHIBIT_POWER + 1;
    let mut negative = 0;
    let mut categories = ArtifactCategories::default();
    for artifact in artifacts {
        let power = artifact_power(game_data, player, rng, messages, event_bus, artifact);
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
    ArtifactPowerBaseline {
        entries,
        overall,
        by_type: by_type.map(|samples| PowerSummary::from_samples(&samples)),
        variance,
        total: artifacts.len() as i32,
        negative,
        categories,
    }
}

const ARTIFACT_ABILITY_COUNT: usize = ART_IDX_TOTAL as usize;

// Combat bonus defaults from src/obj-randart.c:artifact_set_data_new:3009-3016.
const HIT_INCREMENT: i32 = 4;
const DAM_INCREMENT: i32 = 4;
const HIT_STARTVAL: i32 = 10;
const DAM_STARTVAL: i32 = 10;
const AC_STARTVAL: i32 = 15;
const AC_INCREMENT: i32 = 5;

fn count_weapon_hit_damage(
    artifact: &Artifact,
    kind: &ObjectKind,
    counts: &mut [i32; ARTIFACT_ABILITY_COUNT],
) {
    counts[ART_IDX_WEAPON_HIT as usize] +=
        (artifact.to_h - randcalc_min(kind.to_h) - HIT_STARTVAL) / HIT_INCREMENT;
    counts[ART_IDX_WEAPON_DAM as usize] +=
        (artifact.to_d - randcalc_min(kind.to_d) - DAM_STARTVAL) / DAM_INCREMENT;
}

// src/obj-randart.c:count_weapon_abilities:342-439 (static).
fn count_weapon_abilities(
    game_data: &GameData,
    artifact: &Artifact,
    kind: &ObjectKind,
    counts: &mut [i32; ARTIFACT_ABILITY_COUNT],
) {
    count_weapon_hit_damage(artifact, kind, counts);
    let extra_ac = (artifact.to_a - randcalc_min(kind.to_a)) / AC_INCREMENT;
    if artifact.to_a > 20 {
        counts[ART_IDX_MELEE_AC_SUPER as usize] += 1;
    } else if extra_ac > 0 {
        counts[ART_IDX_MELEE_AC as usize] += extra_ac;
    }

    if artifact.dd > kind.dd {
        if artifact.dd - kind.dd > 2 {
            counts[ART_IDX_MELEE_DICE_SUPER as usize] += 1;
        } else {
            counts[ART_IDX_MELEE_DICE as usize] += 1;
        }
    }
    counts[ART_IDX_MELEE_WEIGHT as usize] += i32::from(artifact.weight != kind.weight);

    let blows = artifact.modifiers[OBJ_MOD_BLOWS as usize];
    if blows > 2 {
        counts[ART_IDX_MELEE_BLOWS_SUPER as usize] += 1;
    } else if blows > 0 {
        counts[ART_IDX_MELEE_BLOWS as usize] += 1;
    }

    counts[ART_IDX_WEAPON_AGGR as usize] +=
        i32::from(flag_has(&artifact.flags, OF_SIZE, OF_AGGRAVATE));
    counts[ART_IDX_MELEE_BLESS as usize] +=
        i32::from(flag_has(&artifact.flags, OF_SIZE, OF_BLESSED));
    counts[ART_IDX_MELEE_SINV as usize] +=
        i32::from(flag_has(&artifact.flags, OF_SIZE, OF_SEE_INVIS));
    counts[ART_IDX_MELEE_TUNN as usize] +=
        i32::from(artifact.modifiers[OBJ_MOD_TUNNEL as usize] > 0);
    counts[ART_IDX_MELEE_SLAY as usize] += slay_count(game_data, &artifact.slays);
    counts[ART_IDX_MELEE_BRAND as usize] += brand_count(game_data, &artifact.brands);
}

// src/obj-randart.c:count_bow_abilities:444-511 (static).
fn count_bow_abilities(
    game_data: &GameData,
    artifact: &Artifact,
    kind: &ObjectKind,
    counts: &mut [i32; ARTIFACT_ABILITY_COUNT],
) {
    count_weapon_hit_damage(artifact, kind, counts);
    let extra_ac = (artifact.to_a - randcalc_min(kind.to_a) - AC_STARTVAL) / AC_INCREMENT;
    counts[ART_IDX_GEN_AC as usize] += extra_ac.max(0);
    counts[ART_IDX_WEAPON_AGGR as usize] +=
        i32::from(flag_has(&artifact.flags, OF_SIZE, OF_AGGRAVATE));

    let shots = artifact.modifiers[OBJ_MOD_SHOTS as usize];
    if shots > 10 {
        counts[ART_IDX_BOW_SHOTS_SUPER as usize] += 1;
    } else if shots > 0 {
        counts[ART_IDX_BOW_SHOTS as usize] += 1;
    }
    let might = artifact.modifiers[OBJ_MOD_MIGHT as usize];
    if might > 2 {
        counts[ART_IDX_BOW_MIGHT_SUPER as usize] += 1;
    } else if might > 0 {
        counts[ART_IDX_BOW_MIGHT as usize] += 1;
    }

    counts[ART_IDX_BOW_SLAY as usize] += slay_count(game_data, &artifact.slays);
    counts[ART_IDX_BOW_BRAND as usize] += brand_count(game_data, &artifact.brands);
}

// src/obj-randart.c:count_nonweapon_abilities:516-624 (static).
fn count_nonweapon_abilities(
    game_data: &GameData,
    artifact: &Artifact,
    kind: &ObjectKind,
    counts: &mut [i32; ARTIFACT_ABILITY_COUNT],
) {
    let extra_hit = artifact.to_h - randcalc_min(kind.to_h);
    let extra_dam = artifact.to_d - randcalc_min(kind.to_d);
    let extra_ac = (artifact.to_a - randcalc_min(kind.to_a) - AC_STARTVAL) / AC_INCREMENT;
    if extra_ac > 0 {
        if artifact.to_a > 20 {
            counts[ART_IDX_GEN_AC_SUPER as usize] += 1;
        } else {
            let category = match artifact.tval {
                TV_BOOTS => ART_IDX_BOOT_AC,
                TV_GLOVES => ART_IDX_GLOVE_AC,
                TV_HELM | TV_CROWN => ART_IDX_HELM_AC,
                TV_SHIELD => ART_IDX_SHIELD_AC,
                TV_CLOAK => ART_IDX_CLOAK_AC,
                TV_SOFT_ARMOR | TV_HARD_ARMOR | TV_DRAG_ARMOR => ART_IDX_ARMOR_AC,
                _ => ART_IDX_GEN_AC,
            };
            counts[category as usize] += extra_ac;
        }
    }

    if extra_hit > 0 && extra_dam > 0 {
        let category = if artifact.tval == TV_GLOVES {
            ART_IDX_GLOVE_HIT_DAM
        } else {
            ART_IDX_NONWEAPON_HIT_DAM
        };
        counts[category as usize] += (extra_hit + extra_dam) / (HIT_INCREMENT + DAM_INCREMENT);
    } else if extra_hit > 0 {
        counts[ART_IDX_NONWEAPON_HIT as usize] += extra_hit / HIT_INCREMENT;
    } else if extra_dam > 0 {
        counts[ART_IDX_NONWEAPON_DAM as usize] += extra_dam / DAM_INCREMENT;
    }

    counts[ART_IDX_ALLARMOR_WEIGHT as usize] += i32::from(artifact.weight != kind.weight);
    counts[ART_IDX_NONWEAPON_AGGR as usize] +=
        i32::from(flag_has(&artifact.flags, OF_SIZE, OF_AGGRAVATE));
    counts[ART_IDX_NONWEAPON_SLAY as usize] += slay_count(game_data, &artifact.slays);
    counts[ART_IDX_NONWEAPON_BRAND as usize] += brand_count(game_data, &artifact.brands);
    counts[ART_IDX_NONWEAPON_BLOWS as usize] +=
        i32::from(artifact.modifiers[OBJ_MOD_BLOWS as usize] > 0);
    counts[ART_IDX_NONWEAPON_SHOTS as usize] +=
        i32::from(artifact.modifiers[OBJ_MOD_SHOTS as usize] > 0);
    counts[ART_IDX_GEN_TUNN as usize] += i32::from(artifact.modifiers[OBJ_MOD_TUNNEL as usize] > 0);
}

// src/obj-randart.c:collect_artifact_data:1088-1096 (combat dispatch).
fn count_combat_abilities(
    game_data: &GameData,
    artifact: &Artifact,
    kind: &ObjectKind,
    counts: &mut [i32; ARTIFACT_ABILITY_COUNT],
) {
    match artifact.tval {
        TV_DIGGING | TV_HAFTED | TV_POLEARM | TV_SWORD => {
            count_weapon_abilities(game_data, artifact, kind, counts);
        }
        TV_BOW => count_bow_abilities(game_data, artifact, kind, counts),
        _ => count_nonweapon_abilities(game_data, artifact, kind, counts),
    }
}

fn artifact_is_body_armor(artifact: &Artifact) -> bool {
    matches!(artifact.tval, TV_SOFT_ARMOR | TV_HARD_ARMOR | TV_DRAG_ARMOR)
}

// src/obj-randart.c:count_modifiers:630-759 (static).
fn count_modifiers(artifact: &Artifact, counts: &mut [i32; ARTIFACT_ABILITY_COUNT]) {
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
            let wisdom = i32::from(bonus(OBJ_MOD_WIS));
            let intelligence = i32::from(bonus(OBJ_MOD_INT));
            counts[ART_IDX_HELM_WIS as usize] += wisdom;
            counts[ART_IDX_HELM_INT as usize] += intelligence;
            stats -= wisdom + intelligence;
        }
        TV_SOFT_ARMOR | TV_HARD_ARMOR | TV_DRAG_ARMOR if bonus(OBJ_MOD_CON) => {
            counts[ART_IDX_ARMOR_CON as usize] += 1;
            stats -= 1;
        }
        TV_GLOVES if bonus(OBJ_MOD_DEX) => {
            counts[ART_IDX_GLOVE_DEX as usize] += 1;
            stats -= 1;
        }
        _ => {}
    }
    counts[ART_IDX_GEN_STAT as usize] += stats;

    let stealth = match artifact.tval {
        TV_BOOTS => ART_IDX_BOOT_STEALTH,
        TV_CLOAK => ART_IDX_CLOAK_STEALTH,
        TV_SOFT_ARMOR | TV_HARD_ARMOR | TV_DRAG_ARMOR => ART_IDX_ARMOR_STEALTH,
        _ => ART_IDX_GEN_STEALTH,
    };
    counts[stealth as usize] += i32::from(bonus(OBJ_MOD_STEALTH));
    counts[ART_IDX_GEN_SEARCH as usize] += i32::from(bonus(OBJ_MOD_SEARCH));
    counts[ART_IDX_GEN_INFRA as usize] += i32::from(bonus(OBJ_MOD_INFRA));
    counts[ART_IDX_GEN_DAM_RED as usize] += i32::from(bonus(OBJ_MOD_DAM_RED));
    let moves = if artifact.tval == TV_BOOTS {
        ART_IDX_BOOT_MOVES
    } else {
        ART_IDX_GEN_MOVES
    };
    counts[moves as usize] += i32::from(bonus(OBJ_MOD_MOVES));

    let speed = artifact.modifiers[OBJ_MOD_SPEED as usize];
    if speed > 0 {
        let index = if speed > 7 {
            ART_IDX_GEN_SPEED_SUPER
        } else if artifact.tval == TV_BOOTS {
            ART_IDX_BOOT_SPEED
        } else {
            ART_IDX_GEN_SPEED
        };
        counts[index as usize] += 1;
    }
    counts[ART_IDX_GEN_LIGHT as usize] += i32::from(bonus(OBJ_MOD_LIGHT));
}

// src/obj-randart.c:count_low_resists:764-811 (static).
fn count_low_resists(artifact: &Artifact, counts: &mut [i32; ARTIFACT_ABILITY_COUNT]) {
    let levels = [ELEM_ACID, ELEM_ELEC, ELEM_FIRE, ELEM_COLD]
        .map(|element| artifact.el_info[element as usize].res_level);
    counts[ART_IDX_GEN_IMMUNE as usize] +=
        levels.iter().filter(|&&level| level == 3).count() as i32;
    let resists = levels.iter().filter(|&&level| level == 1).count() as i32;
    if artifact.tval == TV_SHIELD {
        counts[ART_IDX_SHIELD_LRES as usize] += resists;
    } else if artifact_is_body_armor(artifact) {
        if resists == 4 {
            counts[ART_IDX_ARMOR_ALLRES as usize] += 1;
        } else {
            counts[ART_IDX_ARMOR_LRES as usize] += resists;
        }
    } else {
        counts[ART_IDX_GEN_LRES as usize] += resists;
    }
}

// src/obj-randart.c:count_high_resists:816-931 (static).
fn count_high_resists(artifact: &Artifact, counts: &mut [i32; ARTIFACT_ABILITY_COUNT]) {
    let resist = |element: i32| artifact.el_info[element as usize].res_level == 1;
    let protects = |flag| flag_has(&artifact.flags, OF_SIZE, flag);
    let blindness = if matches!(artifact.tval, TV_HELM | TV_CROWN) {
        ART_IDX_HELM_RBLIND
    } else {
        ART_IDX_GEN_RBLIND
    };
    let protections = [
        (resist(ELEM_POIS), ART_IDX_GEN_RPOIS),
        (protects(OF_PROT_FEAR), ART_IDX_GEN_RFEAR),
        (resist(ELEM_LIGHT), ART_IDX_GEN_RLIGHT),
        (resist(ELEM_DARK), ART_IDX_GEN_RDARK),
        (protects(OF_PROT_BLIND), blindness),
        (protects(OF_PROT_CONF), ART_IDX_GEN_RCONF),
        (resist(ELEM_SOUND), ART_IDX_GEN_RSOUND),
        (resist(ELEM_SHARD), ART_IDX_GEN_RSHARD),
        (resist(ELEM_NEXUS), ART_IDX_GEN_RNEXUS),
        (resist(ELEM_NETHER), ART_IDX_GEN_RNETHER),
        (resist(ELEM_CHAOS), ART_IDX_GEN_RCHAOS),
        (resist(ELEM_DISEN), ART_IDX_GEN_RDISEN),
        (protects(OF_PROT_STUN), ART_IDX_GEN_PSTUN),
    ];
    if artifact_is_body_armor(artifact) {
        counts[ART_IDX_ARMOR_HRES as usize] +=
            protections.iter().filter(|&&(present, _)| present).count() as i32;
    }
    for (present, index) in protections {
        counts[index as usize] += i32::from(present);
    }
}

// src/obj-randart.c:count_abilities:943-1053 (static).
fn count_abilities(
    artifact: &Artifact,
    kind: &ObjectKind,
    counts: &mut [i32; ARTIFACT_ABILITY_COUNT],
) {
    let has_flag = |flag| flag_has(&artifact.flags, OF_SIZE, flag);
    counts[ART_IDX_GEN_SUST as usize] += [
        OF_SUST_STR,
        OF_SUST_INT,
        OF_SUST_WIS,
        OF_SUST_DEX,
        OF_SUST_CON,
    ]
    .into_iter()
    .filter(|&flag| has_flag(flag))
    .count() as i32;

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
                ART_IDX_GLOVE_FA
            } else {
                ART_IDX_GEN_FA
            },
        ),
        (
            has_flag(OF_HOLD_LIFE),
            if artifact_is_body_armor(artifact) {
                ART_IDX_ARMOR_HLIFE
            } else {
                ART_IDX_GEN_HLIFE
            },
        ),
        (
            has_flag(OF_FEATHER),
            if boots {
                ART_IDX_BOOT_FEATHER
            } else {
                ART_IDX_GEN_FEATHER
            },
        ),
        (
            !melee && has_flag(OF_SEE_INVIS),
            if headgear {
                ART_IDX_HELM_SINV
            } else {
                ART_IDX_GEN_SINV
            },
        ),
        (
            has_flag(OF_TELEPATHY),
            if headgear {
                ART_IDX_HELM_ESP
            } else {
                ART_IDX_GEN_ESP
            },
        ),
        (has_flag(OF_SLOW_DIGEST), ART_IDX_GEN_SDIG),
        (has_flag(OF_REGEN), ART_IDX_GEN_REGEN),
        (
            has_flag(OF_TRAP_IMMUNE),
            if boots {
                ART_IDX_BOOT_TRAP_IMM
            } else {
                ART_IDX_GEN_TRAP_IMM
            },
        ),
    ];
    for (present, index) in abilities {
        counts[index as usize] += i32::from(present);
    }
    counts[ART_IDX_GEN_ACTIV as usize] +=
        i32::from(artifact.activation.is_some() || kind.activation.is_some());
}

struct ArtifactObservations {
    ability_counts: [i32; ARTIFACT_ABILITY_COUNT],
    type_counts: [i32; TV_MAX],
}

// src/obj-randart.c:collect_artifact_data:1059-1103 (static).
fn collect_artifact_data(
    game_data: &GameData,
    baseline: &ArtifactPowerBaseline,
    messages: &mut Messages,
    event_bus: &mut EventBus,
) -> ArtifactObservations {
    let artifacts = &game_data.artifacts.records;
    assert_eq!(artifacts.len(), baseline.entries.len());
    let mut observations = ArtifactObservations {
        ability_counts: [0; ARTIFACT_ABILITY_COUNT],
        type_counts: [0; TV_MAX],
    };
    const SPECIAL_ARTIFACT_IDENTIFIER: &[u8] = b"The One Ring";

    for (artifact, baseline_entry) in artifacts.iter().zip(&baseline.entries) {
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
        let special = artifact.name.as_deref().is_some_and(|name| {
            name.to_bytes()
                .windows(SPECIAL_ARTIFACT_IDENTIFIER.len())
                .any(|part| part == SPECIAL_ARTIFACT_IDENTIFIER)
        });
        if special || flag_has(&kind.kind_flags, KF_SIZE, KF_QUEST_ART) {
            continue;
        }

        observations.type_counts[kind.tval as usize] += 1;
        let counts = &mut observations.ability_counts;
        count_combat_abilities(game_data, artifact, kind, counts);
        count_modifiers(artifact, counts);
        count_low_resists(artifact, counts);
        count_high_resists(artifact, counts);
        count_abilities(artifact, kind, counts);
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
) -> ArtifactFrequencies {
    for tval in [TV_POLEARM, TV_SWORD] {
        let weight = &mut type_weights[tval as usize];
        *weight = *weight * 2 / 3;
    }
    rescale_freqs(baseline, &mut ability_weights);
    adjust_freqs(&mut ability_weights);

    let mut total = 0;
    let cumulative_types = type_weights.map(|weight| {
        total += weight;
        total
    });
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
) -> ArtifactFrequencies {
    let observations = collect_artifact_data(game_data, baseline, messages, event_bus);
    normalize_artifact_frequencies(
        baseline,
        observations.ability_counts,
        observations.type_counts,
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
            let power = artifact_power(data, &player, &mut rng, &mut messages, &mut bus, artifact);
            powers.push(power);
            println!(
                "artifact-baseline {label}-draw {index} {power} {}",
                rng.rand_value
            );
        }
        let state_after_materialization = rng.rand_value;
        rng.rand_value = SEED;
        let baseline = store_base_power(data, &player, &mut rng, &mut messages, &mut bus);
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
        let normalized = normalize_artifact_frequencies(&baseline, raw_abilities, raw_types);
        assert_eq!(normalized.ability_weights, adjusted);

        // The C fixture runs parse_frequencies with no additional observations.
        let empty_collection =
            normalize_artifact_frequencies(&baseline, [0; ARTIFACT_ABILITY_COUNT], raw_types);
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
        let normalized = normalize_artifact_frequencies(&baseline(), raw, [0; TV_MAX]);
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
            count_combat_abilities(&data, &artifact, &kind, &mut counts);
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
            count_modifiers(&artifact, &mut counts);
            emit("modifiers", &counts);
            count_low_resists(&artifact, &mut counts);
            emit("low", &counts);
            count_high_resists(&artifact, &mut counts);
            emit("high", &counts);
            count_abilities(&artifact, &kind, &mut counts);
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
        let data = fixture();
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
        let baseline = store_base_power(&data, &player, &mut rng, &mut messages, &mut bus);
        for (index, entry) in baseline.entries.iter().enumerate() {
            println!("artifact-calibration baseline {index} {}", entry.power);
        }
        assert_eq!(baseline.entries[7].power, 0);
        assert!(baseline.entries[8].power < 0);
        assert!(baseline.entries[13].power > INHIBIT_POWER);

        let raw = collect_artifact_data(&data, &baseline, &mut messages, &mut bus);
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

        let normalized = parse_frequencies(&data, &baseline, &mut messages, &mut bus);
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

// BEGIN GENERATED SIGNATURE STUBS

/// ------------------------------------------------------------------------
/// Initialize random artifacts
/// This mostly uses the artifact functions
/// ------------------------------------------------------------------------
/// Port of `src/obj-init.c:run_parse_randart:3138-3140`.
pub fn run_parse_randart(
    paths: &crate::types::state::Paths,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::types::misc::Errr {
    todo!()
}
/// Port of `src/obj-init.c:finish_parse_randart:3142-3174`.
pub fn finish_parse_randart(
    game_data: &mut crate::types::state::GameData,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    p: Option<&mut crate::data::parser::Parser>,
) -> crate::types::misc::Errr {
    todo!()
}
/// Randomize the artifacts
/// Port of `src/obj-randart.c:do_randart:3154-3219`.
pub fn do_randart(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    randart_seed: u32,
    create_file: bool,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
