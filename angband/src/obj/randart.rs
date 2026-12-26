#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]
// The generator places its signature stubs after this module's unit tests.
#![cfg_attr(test, allow(clippy::items_after_test_module))]

use crate::base::util::{mean, my_strcap, variance};
use crate::data::randname::{randname_make, NameSections, RandnameGenerator, RandnameType};
use crate::list::tvals::{
    TV_BOOTS, TV_BOW, TV_CLOAK, TV_CROWN, TV_DRAG_ARMOR, TV_GLOVES, TV_HAFTED, TV_HARD_ARMOR,
    TV_HELM, TV_NULL, TV_POLEARM, TV_SHIELD, TV_SOFT_ARMOR, TV_SWORD,
};
use crate::obj::make::make_fake_artifact;
use crate::obj::power::object_power;
use crate::obj::types::{Artifact, Object, TV_MAX};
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
