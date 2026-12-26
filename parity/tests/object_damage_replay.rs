//! Replay the numeric comparisons in pinned `src/tests/object/info.c`.

mod common;

use angband::base::rand::{rand_state_init, Rng};
use angband::data::gamedata::{GameData, GameSeeds, GameState};
use angband::list::options::OPT_BIRTH_PERCENT_DAMAGE;
use angband::list::player_timed::TMD_COUNT;
use angband::obj::gear::{gear_insert_end, slot_by_name};
use angband::obj::info::{o_obj_known_damage, obj_known_damage};
use angband::obj::types::{
    ArtifactId, CurseData, DetachedObject, EgoItemId, ElementInfo, Object, ObjectLocation,
};
use angband::player::types::{Player, PlayerClassId, PlayerRaceId, PlayerShapeId, PlayerState};
use angband::types::misc::{MyRational, ObjectContainer, ObjectKindId, ObjectRef};
use angband::types::state::Paths;
use angband_parity::json::JsonValue;
use angband_parity::reference::{load_artifact, ReferenceArtifact};
use common::{repository_root, TempDir};
use std::ffi::CString;
use std::fmt::Debug;
use std::str::FromStr;

const CASES: usize = 142;
const UNWRITTEN: i32 = i32::MIN;

fn field<'a>(row: &'a JsonValue, name: &str) -> &'a JsonValue {
    row.get(name).unwrap_or_else(|| panic!("missing {name}"))
}

fn numeric<T: FromStr<Err: Debug>>(value: &JsonValue) -> T {
    let JsonValue::Number(number) = value else {
        panic!("expected numeric value, got {value:?}");
    };
    number.parse().unwrap()
}

fn boolean(value: &JsonValue) -> bool {
    let JsonValue::Bool(value) = value else {
        panic!("expected boolean, got {value:?}");
    };
    *value
}

fn array(value: &JsonValue) -> &[JsonValue] {
    value.as_array().unwrap()
}

fn numbers<T: FromStr<Err: Debug>, const N: usize>(value: &JsonValue) -> [T; N] {
    let values = array(value);
    assert_eq!(values.len(), N);
    std::array::from_fn(|index| numeric(&values[index]))
}

fn optional_number<T: FromStr<Err: Debug>>(value: &JsonValue) -> Option<T> {
    (value != &JsonValue::Null).then(|| numeric(value))
}

fn selected_properties(value: &JsonValue, count: u8) -> Vec<bool> {
    if value == &JsonValue::Null {
        return Vec::new();
    }
    let mut selected = vec![false; usize::from(count)];
    for index in array(value) {
        selected[numeric::<usize>(index)] = true;
    }
    selected
}

fn snapshot_object(data: &mut GameData, row: &JsonValue) -> Object {
    let kind = optional_number(field(row, "kind")).map(ObjectKindId);
    if let Some(id) = kind {
        let kind = &mut data.object_kinds.records[id.0 as usize];
        assert_eq!(kind.kidx, id.0);
        kind.aware = boolean(field(row, "aware"));
    }
    let mut object = Object {
        kind,
        ego: optional_number(field(row, "ego")).map(EgoItemId),
        artifact: optional_number(field(row, "artifact")).map(ArtifactId),
        tval: numeric(field(row, "tval")),
        sval: numeric(field(row, "sval")),
        number: numeric(field(row, "number")),
        dd: numeric(field(row, "dd")),
        ds: numeric(field(row, "ds")),
        pval: numeric(field(row, "pval")),
        weight: numeric(field(row, "weight")),
        ac: numeric(field(row, "ac")),
        to_a: numeric(field(row, "to_a")),
        to_h: numeric(field(row, "to_h")),
        to_d: numeric(field(row, "to_d")),
        timeout: numeric(field(row, "timeout")),
        notice: numeric(field(row, "notice")),
        flags: numbers(field(row, "flags")),
        modifiers: numbers(field(row, "modifiers")),
        brands: selected_properties(field(row, "brands"), data.constants.brand_max),
        slays: selected_properties(field(row, "slays"), data.constants.slay_max),
        ..Object::default()
    };
    for entry in array(field(row, "elements")) {
        let [index, level, flags] = array(entry) else {
            panic!("expected element index, level and flags");
        };
        object.el_info[numeric::<usize>(index)] = ElementInfo {
            res_level: numeric(level),
            flags: numeric(flags),
        };
    }
    let curses = field(row, "curses");
    if curses != &JsonValue::Null {
        object.curses = vec![CurseData::default(); usize::from(data.constants.curse_max)];
        for entry in array(curses) {
            let [index, power, timeout] = array(entry) else {
                panic!("expected curse index, power and timeout");
            };
            object.curses[numeric::<usize>(index)] = CurseData {
                power: numeric(power),
                timeout: numeric(timeout),
            };
        }
    }
    object
}

fn snapshot_pair(data: &mut GameData, objects: &[JsonValue], pair: &JsonValue) -> DetachedObject {
    let [real, known] = numbers::<usize, 2>(pair);
    DetachedObject {
        real: snapshot_object(data, &objects[real]),
        known: Some(snapshot_object(data, &objects[known])),
    }
}

fn snapshot_player(
    data: &mut GameData,
    state: &mut GameState,
    row: &JsonValue,
    equipment: &JsonValue,
    objects: &[JsonValue],
) -> Player {
    // The pinned records carry C IDs. The Rust player references parser slots.
    let race_index = data
        .player_races
        .iter()
        .position(|race| race.ridx == numeric(field(row, "race")))
        .expect("pinned player race");
    let race = &data.player_races[race_index];
    let class_index = data
        .classes
        .records
        .iter()
        .position(|class| class.cidx == numeric(field(row, "class")))
        .expect("pinned player class");
    let shape = optional_number(field(row, "shape")).map(|id| {
        let index = data
            .shapes
            .records
            .iter()
            .position(|shape| shape.sidx == id)
            .expect("pinned player shape");
        PlayerShapeId(index as i32)
    });
    let body = data.bodies.bodies[race.body as usize].clone();
    let body_start = body.slots.unwrap().0;
    let computed = field(row, "state");
    let [msp, csp, fraction] = array(field(row, "mana")) else {
        panic!("expected maximum mana, current mana and fraction");
    };
    let mut player = Player {
        race: Some(PlayerRaceId(race_index as u32)),
        r#class: Some(PlayerClassId(class_index as u32)),
        shape,
        body,
        lev: numeric(field(row, "level")),
        depth: numeric(field(row, "depth")),
        msp: numeric(msp),
        csp: numeric(csp),
        csp_frac: numeric(fraction),
        stat_cur: numbers(field(row, "stat_cur")),
        stat_max: numbers(field(row, "stat_max")),
        timed: vec![0; TMD_COUNT],
        obj_k: Some(Box::new(snapshot_object(
            data,
            &objects[numeric::<usize>(field(row, "learned"))],
        ))),
        state: PlayerState {
            to_h: numeric(field(computed, "to_h")),
            to_d: numeric(field(computed, "to_d")),
            ammo_mult: numeric(field(computed, "ammo_mult")),
            ammo_tval: numeric(field(computed, "ammo_tval")),
            num_blows: numeric(field(computed, "num_blows")),
            num_shots: numeric(field(computed, "num_shots")),
            bless_wield: boolean(field(computed, "bless_wield")),
            stat_ind: numbers(field(computed, "stat_ind")),
            skills: numbers(field(computed, "skills")),
            pflags: numbers(field(computed, "pflags")),
            ..PlayerState::default()
        },
        ..Player::default()
    };
    state.character_dungeon = boolean(field(row, "character_dungeon"));
    player.upkeep.total_weight = numeric(field(row, "total_weight"));
    player.opts.opt[OPT_BIRTH_PERCENT_DAMAGE as usize] =
        boolean(field(row, "birth_percent_damage"));
    for entry in array(field(row, "timed")) {
        let [index, timer] = array(entry) else {
            panic!("expected a timed effect index and counter");
        };
        player.timed[numeric::<usize>(index)] = numeric(timer);
    }
    let [melee, ranged] = array(field(row, "alternate_critical_dice")) else {
        panic!("expected alternate critical dice for melee and ranged");
    };
    let fraction = |value| {
        let [n, d] = numbers(value);
        MyRational { n, d }
    };
    data.constants.o_m_max_added = fraction(melee);
    data.constants.o_r_max_added = fraction(ranged);

    let equipment = array(equipment);
    let slot_types = array(field(row, "slot_types"));
    let slot_count = usize::from(player.body.count);
    assert_eq!(equipment.len(), slot_count);
    assert_eq!(slot_types.len(), slot_count);
    for (index, pair) in equipment.iter().enumerate() {
        let id = (pair != &JsonValue::Null).then(|| {
            gear_insert_end(&mut player, &mut Some(snapshot_pair(data, objects, pair))).unwrap()
        });
        let slot = &mut data.bodies.slots[body_start + index];
        assert_eq!(slot.r#type, numeric(&slot_types[index]));
        slot.obj = id;
    }
    for (name, key) in [(c"weapon", "weapon_slot"), (c"shooting", "shooting_slot")] {
        assert_eq!(
            slot_by_name(&data.bodies.slots, &player, name),
            numeric(field(row, key))
        );
    }
    player
}

fn restore_rng_at_sample(rng: &mut Rng, sample: &JsonValue) {
    let checkpoint = field(sample, "rng_after_sample");
    rng.state_i = numeric(field(checkpoint, "index"));
    rng.state = numbers(field(checkpoint, "words"));
    rng.rand_quick = boolean(field(checkpoint, "quick"));
    rng.rand_value = numeric(field(checkpoint, "value"));
    assert!((rng.state_i as usize) < rng.state.len());
}

fn selected_damage(selection: &JsonValue, normal: i32, brands: &[i32], slays: &[i32]) -> i32 {
    let slot = |value| {
        let kind = field(value, "kind").as_str().unwrap();
        let index = optional_number::<usize>(field(value, "index"));
        match (kind, index) {
            ("normal", None) => normal,
            ("brand", Some(index)) => brands[index],
            ("slay", Some(index)) => slays[index],
            _ => panic!("unexpected damage slot {value:?}"),
        }
    };
    match field(selection, "kind").as_str().unwrap() {
        "copy" => {
            let [source] = array(field(selection, "operands")) else {
                panic!("expected one operand in {selection:?}");
            };
            slot(source)
        }
        "max" => {
            let [left, right] = array(field(selection, "operands")) else {
                panic!("expected two operands in {selection:?}");
            };
            slot(left).max(slot(right))
        }
        _ => slot(selection),
    }
}

#[test]
fn all_pinned_object_damage_outputs_and_statistical_bounds_replay() {
    let root = repository_root();
    let references = root.join("parity/reference/objects/info");
    let ReferenceArtifact::JsonLines(inputs) =
        load_artifact(&references.join("damage-inputs.jsonl")).unwrap()
    else {
        panic!("expected damage input JSONL");
    };
    let ReferenceArtifact::JsonLines(samples) =
        load_artifact(&references.join("object-info.jsonl")).unwrap()
    else {
        panic!("expected damage sample JSONL");
    };
    let ReferenceArtifact::JsonLines(results) =
        load_artifact(&references.join("damage-results.jsonl")).unwrap()
    else {
        panic!("expected damage result JSONL");
    };
    let (header, inputs) = inputs.split_first().unwrap();
    let (sample_header, samples) = samples.split_first().unwrap();
    let (result_header, results) = results.split_first().unwrap();
    assert_eq!(
        field(header, "format").as_str(),
        Some("angband-rs/object-info-damage-inputs@2")
    );
    assert_eq!(inputs.len(), CASES);
    assert_eq!(samples.len(), CASES);
    assert_eq!(results.len(), CASES);
    assert_eq!(
        field(result_header, "format").as_str(),
        Some("angband-rs/object-info-damage-results@1")
    );
    assert_eq!(field(header, "build"), field(sample_header, "build"));
    assert_eq!(field(header, "build"), field(result_header, "build"));
    let players = array(field(header, "players"));
    let objects = array(field(header, "objects"));

    let user = TempDir::new("object-damage-replay");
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
    let (mut data, mut state) =
        GameData::load(&paths, GameSeeds::default()).expect("pinned game data");
    let limits = field(header, "limits");
    assert_eq!(data.constants.brand_max, numeric(field(limits, "brands")));
    assert_eq!(data.constants.slay_max, numeric(field(limits, "slays")));
    assert_eq!(data.constants.curse_max, numeric(field(limits, "curses")));

    let seed = numeric(field(sample_header, "seed"));
    let mut rng = Rng::default();
    rand_state_init(&mut rng, seed);
    rng.rand_quick = false;
    let mut mismatches = Vec::new();
    for (case, ((input, sample), result)) in inputs.iter().zip(samples).zip(results).enumerate() {
        assert_eq!(case, numeric(field(input, "case")));
        assert_eq!(field(input, "group"), field(sample, "group"));
        assert_eq!(field(input, "comparison_line"), field(sample, "line"));
        for key in [
            "case",
            "group",
            "query_line",
            "query",
            "throw",
            "comparison_line",
        ] {
            assert_eq!(field(input, key), field(result, key), "case {case} {key}");
        }
        let group = field(input, "group").as_str().unwrap();
        let query = field(input, "query").as_str().unwrap();
        let query_line: usize = numeric(field(input, "query_line"));
        let line: usize = numeric(field(sample, "line"));
        let mut player = snapshot_player(
            &mut data,
            &mut state,
            &players[numeric::<usize>(field(input, "player"))],
            field(input, "equipment"),
            objects,
        );
        let mut detached;
        let target = if let Some(slot) = optional_number::<usize>(field(input, "target_slot")) {
            assert_eq!(
                field(input, "target"),
                &array(field(input, "equipment"))[slot]
            );
            let first = player.body.slots.unwrap().0;
            ObjectLocation::Listed(ObjectRef {
                container: ObjectContainer::Gear,
                id: data.bodies.slots[first + slot].obj.unwrap(),
            })
        } else {
            detached = Some(snapshot_pair(&mut data, objects, field(input, "target")));
            ObjectLocation::Detached(&mut detached)
        };

        // The pinned suite completes the sample before asking for the prediction.
        restore_rng_at_sample(&mut rng, sample);
        let projection = match query {
            "obj_known_damage" => obj_known_damage,
            "o_obj_known_damage" => o_obj_known_damage,
            _ => panic!("unexpected damage query {query} in case {case}"),
        };
        let mut normal = UNWRITTEN;
        let mut brands = vec![UNWRITTEN; usize::from(data.constants.brand_max)];
        let mut slays = vec![UNWRITTEN; usize::from(data.constants.slay_max)];
        let captured_off_weapon = field(result, "off_weapon");
        let expected_off_weapon =
            (*captured_off_weapon != JsonValue::Null).then(|| boolean(captured_off_weapon));
        // Start from the opposite of any expected flag to check that it is assigned.
        let initial_off_weapon = expected_off_weapon == Some(false);
        let mut nonweap = initial_off_weapon;
        let present = projection(
            &data,
            &state,
            &mut player,
            target,
            &mut normal,
            &mut brands,
            &mut slays,
            &mut nonweap,
            boolean(field(input, "throw")),
        );
        let mut differences = Vec::new();
        let expected_present = boolean(field(result, "present"));
        if present != expected_present {
            differences.push(format!(
                "present expected {expected_present}, got {present}"
            ));
        }
        let off_weapon =
            (expected_off_weapon.is_some() || nonweap != initial_off_weapon).then_some(nonweap);
        if off_weapon != expected_off_weapon {
            differences.push(format!(
                "off-weapon expected {expected_off_weapon:?}, got {off_weapon:?}"
            ));
        }
        let written = |value| (value != UNWRITTEN).then_some(value);
        let expected_normal: Option<i32> = optional_number(field(result, "normal"));
        if written(normal) != expected_normal {
            differences.push(format!(
                "normal expected {expected_normal:?}, got {:?}",
                written(normal)
            ));
        }
        for (name, actual) in [("brands", &brands), ("slays", &slays)] {
            let expected = array(field(result, name));
            assert_eq!(
                actual.len(),
                expected.len(),
                "case {case} {name} dimensions"
            );
            for (index, (&actual, expected)) in actual.iter().zip(expected).enumerate() {
                let expected: Option<i32> = optional_number(expected);
                if written(actual) != expected {
                    differences.push(format!(
                        "{name}[{index}] expected {expected:?}, got {:?}",
                        written(actual)
                    ));
                }
            }
        }
        let selection = field(input, "selection");
        let actual = selected_damage(selection, normal, &brands, &slays);
        let expected = numeric(field(sample, "prediction_tenths"));
        let statistic = |key| {
            let bits = field(sample, key).as_str().unwrap();
            f64::from_bits(u64::from_str_radix(bits, 16).unwrap())
        };
        let mean = statistic("mean_bits");
        let variance = statistic("variance_bits");
        let dev = 0.1 * f64::from(actual) - mean;
        // `check_averages` in pinned `src/tests/object/info.c:51-66`.
        let within_tolerance = dev.abs() <= 0.05 || dev * dev <= 5.0 * 5.0 * variance;
        if actual != expected || !within_tolerance {
            differences.push(format!(
                "selection {}, expected {expected}, got {actual}, \
                 mean {mean}, variance {variance}, within tolerance {within_tolerance}",
                selection.to_compact_string(),
            ));
        }
        if !differences.is_empty() {
            mismatches.push(format!(
                "case {case} {group}, query {query} at info.c:{query_line}, comparison at \
                 info.c:{line}: {}",
                differences.join(", ")
            ));
        }
    }
    assert!(
        mismatches.is_empty(),
        "{} of {CASES} damage cases differ:\n{}",
        mismatches.len(),
        mismatches.join("\n")
    );
}
