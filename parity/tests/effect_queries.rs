//! Checks from the initialized data capture and the isolated C query fixture.

mod common;

use std::ffi::{CStr, CString};

use angband::base::dice::{dice_new, dice_parse_string};
use angband::base::rand::{rand_state_init, Rng};
use angband::base::textblock::{textblock_attrs, textblock_text, Textblock};
use angband::data::gamedata::{GameData, GameSeeds};
use angband::data::player_timed::TimedTable;
use angband::list::effects::{
    EF_BALL, EF_BREATH, EF_CLEAR_VALUE, EF_DAMAGE, EF_HEAL_HP, EF_MAX, EF_NONE, EF_RANDOM,
    EF_SELECT, EF_SET_VALUE, EF_TELEPORT, EF_TIMED_DEC, EF_TIMED_SET,
};
use angband::list::object_flags::{OF_FREE_ACT, OF_NO_TELEPORT, OF_SEE_INVIS};
use angband::list::player_timed::TMD_FAST;
use angband::mon::summon::summon_desc;
use angband::obj::types::Effect;
use angband::player::types::{Player, TimedEffectData, TimedFailure, TimedFailureId};
use angband::rules::effects::{effect_aim, effect_desc, effect_valid, EffectStore};
use angband::rules::info::{
    effect_describe, effect_summarize_properties, EffectObjectPropertyKind, EffectPropertySummary,
};
use angband::types::misc::EffectId;
use angband::types::projection::Projection;
use angband::types::state::Paths;
use angband_parity::json::JsonValue;
use angband_parity::reference::{DataFile, DataKind};

fn index(record: &JsonValue) -> usize {
    let Some(JsonValue::Number(index)) = record.get("index") else {
        panic!("capture entry has no numeric index");
    };
    index.parse().unwrap()
}

#[test]
fn loaded_activation_aim_and_summon_descriptions_match_the_capture() {
    let root = common::repository_root();
    let user = common::TempDir::new("effect-queries");
    let paths = Paths {
        gamedata: CString::new(
            root.join("engine/angband/lib/gamedata")
                .as_os_str()
                .as_encoded_bytes(),
        )
        .unwrap(),
        user: CString::new(user.path().as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let (data, _) = GameData::load(
        &paths,
        GameSeeds {
            flavor: 1,
            randart: 0,
        },
    )
    .expect("pinned data");
    let dump = DataFile::load(
        DataKind::AfterInit,
        &root.join("parity/reference/data/data-after-init.jsonl"),
    )
    .unwrap();

    let (mut activations, mut summons) = (0, 0);
    let player = Player {
        lev: 12,
        ..Player::default()
    };
    let mut rng = Rng::default();
    rand_state_init(&mut rng, 7);
    for record in dump.records {
        if record.get("record").and_then(JsonValue::as_str) != Some("entry") {
            continue;
        }
        let fields = record.get("fields").unwrap();
        match record.get("table").and_then(JsonValue::as_str) {
            Some("activations") => {
                let id = index(&record);
                let activation = &data.activations.records[id];
                let aimed = effect_aim(&data.activations.effects, activation.effect);
                assert_eq!(
                    fields.get("aim"),
                    Some(&JsonValue::Bool(aimed)),
                    "activation {id}"
                );
                let description = effect_describe(
                    &data,
                    &player,
                    &mut rng,
                    &data.activations.effects,
                    activation.effect,
                    None,
                    0,
                    false,
                );
                if id == 23 {
                    let description = description.expect("player-level activation");
                    let rendered: String = textblock_text(&description)
                        .iter()
                        .take_while(|&&ch| ch != 0)
                        .map(|&ch| char::from_u32(ch as u32).unwrap())
                        .collect();
                    assert!(rendered.contains("36+1d25"), "{rendered}");
                }
                effect_summarize_properties(
                    &data,
                    &mut rng,
                    &data.activations.effects,
                    activation.effect,
                    None,
                );
                activations += 1;
            }
            Some("summons") => {
                let id = index(&record);
                let description = summon_desc(&data, id as i32);
                assert_eq!(
                    description.map(|text| text.to_str().unwrap()),
                    fields.get("desc").and_then(JsonValue::as_str),
                    "summon {id}",
                );
                summons += 1;
            }
            _ => (),
        }
    }

    assert_eq!((activations, summons), (164, 17));
    assert_eq!(summon_desc(&data, -1), None);
    assert_eq!(summon_desc(&data, summons), None);
}

fn node(
    store: &mut EffectStore,
    index: i32,
    roll: Option<&CStr>,
    subtype: i32,
    radius: i32,
    other: i32,
    next: Option<EffectId>,
) -> EffectId {
    let dice = roll.map(|roll| {
        let mut dice = dice_new();
        assert!(dice_parse_string(Some(&mut dice), Some(roll)));
        store.insert_dice(dice)
    });
    store
        .insert_effect(Effect {
            index: index as u16,
            dice,
            subtype,
            radius,
            other,
            next,
            ..Effect::default()
        })
        .unwrap()
}

fn chain(
    store: &mut EffectStore,
    nodes: &[(i32, Option<&CStr>, i32, i32, i32)],
) -> Option<EffectId> {
    nodes
        .iter()
        .rev()
        .fold(None, |next, &(index, dice, subtype, radius, other)| {
            Some(node(store, index, dice, subtype, radius, other, next))
        })
}

// Fingerprint both the wide characters and their colors without copying the
// description templates into the fixture.
fn fingerprint(block: &Textblock) -> (usize, u64) {
    let text = textblock_text(block);
    let len = text.iter().position(|&ch| ch == 0).unwrap();
    let hash = text[..len].iter().zip(textblock_attrs(block)).fold(
        0xcbf29ce484222325_u64,
        |hash, (&ch, &attr)| {
            let hash = (hash ^ ch as u64).wrapping_mul(0x100000001b3);
            (hash ^ u64::from(attr)).wrapping_mul(0x100000001b3)
        },
    );
    (len, hash)
}

#[test]
fn effect_descriptions_match_seeded_c_fingerprints_and_rng() {
    let data = GameData {
        projections: [c"ochre", c"silver"]
            .into_iter()
            .map(|name| Projection {
                player_desc: Some(name.to_owned()),
                desc: Some(name.to_owned()),
                ..Projection::default()
            })
            .collect(),
        ..GameData::default()
    };
    let mut store = EffectStore::default();
    let shared = chain(
        &mut store,
        &[
            (EF_SET_VALUE, Some(c"2d6"), 0, 0, 0),
            (EF_DAMAGE, Some(c"9"), 0, 0, 0),
            (EF_HEAL_HP, Some(c"3"), 0, 0, 0),
            (EF_CLEAR_VALUE, None, 0, 0, 0),
            (EF_TELEPORT, Some(c"19"), 0, 0, 0),
        ],
    );
    let breath = chain(
        &mut store,
        &[
            (EF_RANDOM, Some(c"2"), 0, 0, 0),
            (EF_BREATH, Some(c"1d4"), 0, 0, 30),
            (EF_BREATH, Some(c"1d4"), 1, 0, 30),
            (EF_DAMAGE, Some(c"3d4"), 0, 0, 0),
        ],
    );
    let mixed = chain(
        &mut store,
        &[
            (EF_SELECT, Some(c"3"), 0, 0, 0),
            (EF_NONE, None, 0, 0, 0),
            (EF_BALL, Some(c"2d3"), 1, 2, 0),
            (EF_HEAL_HP, Some(c"5"), 0, 0, 0),
            (EF_DAMAGE, Some(c"3d4"), 0, 0, 0),
        ],
    );
    assert!(!effect_aim(&store, None));
    assert!(!effect_aim(&store, shared));
    assert!(effect_aim(&store, mixed));

    let player = Player::default();
    let cases = [
        ("shared first", shared, true, (36, 0x55c854061366710c), 30),
        ("shared full", shared, false, (93, 0x28e5f604297841c5), 30),
        ("breath first", breath, true, (135, 0x2c6dce6d4216a4d0), 0),
        ("breath full", breath, false, (169, 0x47d2d96190ed3f03), 29),
        ("mixed first", mixed, true, (169, 0xcf55fd03fa54a976), 30),
        ("mixed full", mixed, false, (203, 0x1bb8d090618ca1ed), 27),
    ];
    for (name, head, only_first, expected, state_index) in cases {
        let mut rng = Rng::default();
        rng.rand_quick = false;
        rand_state_init(&mut rng, 7);
        let block = effect_describe(
            &data,
            &player,
            &mut rng,
            &store,
            head,
            Some(c"sample "),
            25,
            only_first,
        )
        .unwrap();
        assert_eq!(
            (fingerprint(&block), rng.state_i),
            (expected, state_index),
            "{name}"
        );
    }
}

#[test]
fn property_summaries_match_c_list_order_and_bounds() {
    use EffectObjectPropertyKind::*;

    // Timed failure codes from player-timed.h. The synthetic rows mirror the
    // isolated C fixture, including a failure with no object-property mapping.
    let mut timed = TimedTable {
        failures: [(2, 2), (3, 2), (1, OF_SEE_INVIS), (2, 4), (3, 5), (4, 1)]
            .into_iter()
            .enumerate()
            .map(|(index, (code, idx))| TimedFailure {
                code,
                idx,
                next: (index < 5).then_some(TimedFailureId(index + 1)),
            })
            .collect(),
        ..TimedTable::default()
    };
    timed
        .records
        .resize_with(TMD_FAST as usize + 1, TimedEffectData::default);
    timed.records[TMD_FAST as usize] = TimedEffectData {
        fail: Some(TimedFailureId(0)),
        oflag_dup: OF_FREE_ACT,
        oflag_syn: true,
        temp_resist: 2,
        temp_brand: 3,
        temp_slay: 4,
        ..TimedEffectData::default()
    };
    let data = GameData {
        timed_effects: timed,
        ..GameData::default()
    };
    let mut store = EffectStore::default();
    let head = chain(
        &mut store,
        &[
            (EF_SELECT, None, 0, 0, 0),
            (EF_SET_VALUE, Some(c"2"), 0, 0, 0),
            (EF_TIMED_SET, Some(c"0"), TMD_FAST, 0, 0),
            (EF_CLEAR_VALUE, None, 0, 0, 0),
            (EF_TIMED_DEC, Some(c"2"), TMD_FAST, 0, 0),
            (EF_TELEPORT, None, 0, 0, 0),
            (EF_DAMAGE, None, 0, 0, 0),
        ],
    );

    let mut rng = Rng::default();
    let before = rng.clone();
    let mut unsummarized = -1;
    let summaries =
        effect_summarize_properties(&data, &mut rng, &store, head, Some(&mut unsummarized));
    let expected = [
        (ConflictFlag, OF_NO_TELEPORT, 0, 0),
        (CureResist, 4, -1, 0),
        (CureFlag, OF_SEE_INVIS, 0, 0),
        (CureResist, 2, -1, 0),
        (Slay, 4, 0, 0),
        (Brand, 3, 0, 0),
        (ConflictVuln, 5, 0, 3),
        (ConflictResist, 4, -1, 0),
        (ConflictFlag, OF_SEE_INVIS, 0, 0),
        (Resist, 2, 0, 0),
        (ObjectFlagExact, OF_FREE_ACT, 0, 0),
    ]
    .map(
        |(kind, idx, reslevel_min, reslevel_max)| EffectPropertySummary {
            kind,
            idx,
            reslevel_min,
            reslevel_max,
        },
    );
    assert_eq!(summaries, expected);
    assert_eq!(unsummarized, 4);
    assert_eq!(rng, before);
}

#[test]
fn rejects_invalid_leading_effects() {
    assert!(!effect_valid(None));
    assert_eq!(effect_desc(None), None);
    let mut store = EffectStore::default();
    let aimed = node(&mut store, EF_BALL, None, 0, 0, 0, None);
    for index in [EF_NONE, EF_MAX, i32::from(u16::MAX)] {
        let invalid = node(&mut store, index, None, 0, 0, 0, Some(aimed));
        let effect = store.effect(invalid);
        assert!(!effect_valid(effect));
        assert_eq!(effect_desc(effect), None);
        assert!(!effect_aim(&store, Some(invalid)));
    }
}
