//! Compare length and digest only. Description bytes stay in the local buffer.

mod common;

use angband::base::rand::{rand_state_init, Rng};
use angband::data::gamedata::{GameData, GameSeeds, GameState};
use angband::obj::desc::{
    object_desc, ODESC_ALTNUM, ODESC_BASE, ODESC_CAPITAL, ODESC_COMBAT, ODESC_EXTRA, ODESC_FULL,
    ODESC_NOEGO, ODESC_PLURAL, ODESC_PREFIX, ODESC_SINGULAR, ODESC_SPOIL, ODESC_STORE, ODESC_TERSE,
};
use angband::obj::make::{ego_apply_magic, make_fake_artifact, object_prep};
use angband::obj::pile::object_copy;
use angband::obj::tval::tval_is_chest;
use angband::obj::types::{EgoItemId, Object, OBJ_NOTICE_ASSESSED};
use angband::obj::util::flavor_init;
use angband::player::types::Player;
use angband::types::misc::{Aspect, Bitflag};
use angband::types::state::{EventBus, Log, Paths};
use angband_parity::diff::json_difference_ordered_with;
use angband_parity::json::JsonValue;
use angband_parity::reference::{build_engine_pin, VectorFile};
use angband_parity::transcript::sha256_hex;
use common::cave_capture::{number, object, text};
use common::{repository_root, TempDir};
use std::ffi::CString;

const FIXTURE_SEED: u32 = 23_063;
const FLAVOR_SEED: u32 = 24_301;
const CASE_COUNT: usize = 101_701;

// engine/frontend/vec_obj.c:template_desc:394-429.
const MODES: [u32; 13] = [
    ODESC_BASE,
    ODESC_PREFIX,
    ODESC_COMBAT,
    ODESC_EXTRA,
    ODESC_PREFIX | ODESC_FULL,
    ODESC_STORE | ODESC_FULL,
    ODESC_SPOIL | ODESC_FULL,
    ODESC_TERSE | ODESC_PREFIX,
    ODESC_PLURAL,
    ODESC_SINGULAR,
    ODESC_CAPITAL | ODESC_PREFIX,
    ODESC_NOEGO,
    ODESC_PREFIX | ODESC_ALTNUM | (7 << 16),
];

struct QuietLog;
impl Log for QuietLog {}

struct Capture<'a> {
    expected: &'a [JsonValue],
    player: &'a Player,
    state: &'a GameState,
    index: usize,
    chest_cases: usize,
    unavailable_egos: usize,
}

impl Capture<'_> {
    fn compare(&mut self, source: &str, id: usize, fields: Vec<(&str, JsonValue)>) {
        let expected = self
            .expected
            .get(self.index)
            .expect("unexpected extra description case");
        let mut row = vec![
            ("name", text(&format!("case-{}", self.index))),
            ("source", text(source)),
            ("id", number(id as i64)),
        ];
        row.extend(fields);
        if let Some(difference) =
            json_difference_ordered_with(expected, &object(row), "$", &|_| false)
        {
            panic!(
                "vec-objdesc case-{} {source} {id}: {difference}",
                self.index
            );
        }
        self.index += 1;
    }

    // engine/frontend/vec_obj.c:description:369-392.
    fn description(
        &mut self,
        data: &mut GameData,
        template: (&str, usize),
        obj: &Object,
        known: &Object,
        knowledge: i64,
        mode: u32,
    ) {
        let (source, id) = template;
        let mut output = [0; 1024];
        let max = output.len();
        let len = object_desc(
            data,
            self.state,
            &mut output,
            max,
            Some(obj),
            Some(known),
            mode,
            Some(self.player),
        );
        assert_eq!(
            output.iter().position(|&b| b == 0),
            Some(len),
            "{source} {id}, state {knowledge}, mode {mode}"
        );
        self.compare(
            source,
            id,
            vec![
                (
                    "kind",
                    number(i64::from(obj.kind.expect("materialized kind").0)),
                ),
                ("knowledge", number(knowledge)),
                ("count", number(i64::from(obj.number))),
                ("pval", number(i64::from(obj.pval))),
                ("mode", number(i64::from(mode))),
                ("bytes", number(len as i64)),
                ("sha256", text(&sha256_hex(&output[..len]))),
            ],
        );
    }

    // engine/frontend/vec_obj.c:template_desc:394-429.
    fn template(&mut self, data: &mut GameData, source: &str, id: usize, mut obj: Object) {
        let kind_index = obj.kind.expect("materialized kind").0 as usize;
        let aware = data.object_kinds.records[kind_index].aware;
        for knowledge in 0..4 {
            data.object_kinds.records[kind_index].aware = knowledge >= 2;
            for count in 0..=2 {
                obj.number = count;
                let known = known_record(&obj, knowledge);
                for mode in MODES {
                    self.description(data, (source, id), &obj, &known, knowledge, mode);
                }
            }
            if tval_is_chest(Some(&obj)) {
                let pval = obj.pval;
                obj.number = 1;
                for chest_value in [0, 1, 2, 6, -1, -2] {
                    obj.pval = chest_value;
                    let known = known_record(&obj, knowledge);
                    self.description(
                        data,
                        ("chest", id),
                        &obj,
                        &known,
                        knowledge,
                        ODESC_PREFIX | ODESC_FULL,
                    );
                    self.chest_cases += 1;
                }
                obj.pval = pval;
            }
        }
        data.object_kinds.records[kind_index].aware = aware;
    }
}

// engine/frontend/vec_obj.c:set_knowledge:316-330.
fn known_record(real: &Object, knowledge: i64) -> Object {
    let mut known = Object::default();
    if knowledge == 3 {
        object_copy(&mut known, real);
        known.notice |= OBJ_NOTICE_ASSESSED as Bitflag;
    } else if knowledge > 0 {
        known.kind = real.kind;
        known.tval = real.tval;
        known.sval = real.sval;
        known.number = real.number;
    }
    known
}

// engine/frontend/vec_obj.c:templates:212-256.
fn sweep(capture: &mut Capture<'_>, data: &mut GameData, rng: &mut Rng) {
    let mut messages = Default::default();
    let mut event_bus = EventBus::default();
    for id in 1..usize::from(data.constants.k_max) {
        let kind = &data.object_kinds.records[id];
        if kind.name.is_some() {
            let mut obj = Object::default();
            object_prep(data, rng, &mut obj, kind, 0, Aspect::AVERAGE);
            capture.template(data, "kind", id, obj);
        }
    }
    let kind_cases = capture.index - capture.chest_cases;
    for id in 1..usize::from(data.constants.e_max) {
        let ego = &data.egos.records[id];
        if ego.name.is_none() {
            continue;
        }
        let Some(first) = ego.poss_items else {
            capture.compare("ego", id, vec![("available", JsonValue::Bool(false))]);
            capture.unavailable_egos += 1;
            continue;
        };
        let kind = &data.object_kinds.records[data.egos.possible_items[first.0].kidx as usize];
        let mut obj = Object::default();
        object_prep(data, rng, &mut obj, kind, 0, Aspect::AVERAGE);
        obj.ego = Some(EgoItemId(ego.eidx));
        ego_apply_magic(data, rng, &mut obj, kind.level);
        capture.template(data, "ego", id, obj);
    }
    let ego_cases = capture.index - capture.chest_cases - kind_cases;
    for id in 1..usize::from(data.constants.a_max) {
        let artifact = &data.artifacts.records[id];
        if artifact.name.is_none() {
            continue;
        }
        let mut obj = Object::default();
        if make_fake_artifact(data, rng, &mut messages, &mut event_bus, &mut obj, artifact) {
            capture.template(data, "artifact", id, obj);
        } else {
            capture.compare("artifact", id, vec![("available", JsonValue::Bool(false))]);
        }
    }
    let artifact_cases = capture.index - capture.chest_cases - kind_cases - ego_cases;
    assert_eq!(
        (
            kind_cases,
            ego_cases,
            artifact_cases,
            capture.chest_cases,
            capture.unavailable_egos
        ),
        (63_648, 16_381, 21_528, 144, 1)
    );
}

#[test]
fn descriptions_match_the_pinned_template_sweep() {
    let root = repository_root();
    let vector =
        VectorFile::load(&root.join("parity/reference/objects/vec-objdesc.json.xz")).unwrap();
    assert_eq!(vector.name, "vec-objdesc");
    assert_eq!(vector.case_count, CASE_COUNT);
    assert_eq!(build_engine_pin(&vector.value).unwrap(), common::cave::PIN);
    let fixture = object(vec![
        ("boundary", text("after-init")),
        ("class", text("Warrior")),
        ("rng_seed", number(i64::from(FIXTURE_SEED))),
        ("flavor_seed", number(i64::from(FLAVOR_SEED))),
    ]);
    assert_eq!(vector.value.get("fixture"), Some(&fixture));

    let user = TempDir::new("description-vector");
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
    let (mut data, mut state) = GameData::load(
        &paths,
        GameSeeds {
            flavor: FLAVOR_SEED,
            randart: 0,
        },
    )
    .expect("pinned data");
    let player = Player {
        obj_k: Some(Box::new(Object {
            dd: 1,
            ds: 1,
            ac: 1,
            to_h: 1,
            to_d: 1,
            to_a: 1,
            ..Object::default()
        })),
        ..Player::default()
    };
    let mut rng = Rng::default();
    rng.rand_value = FIXTURE_SEED;
    rand_state_init(&mut rng, FIXTURE_SEED);
    rng.rand_quick = false;
    flavor_init(
        &paths,
        &mut data,
        &player,
        &mut rng,
        &mut state,
        &mut QuietLog,
    );

    let expected = vector
        .value
        .get("cases")
        .and_then(JsonValue::as_array)
        .unwrap();
    let mut capture = Capture {
        expected,
        player: &player,
        state: &state,
        index: 0,
        chest_cases: 0,
        unavailable_egos: 0,
    };
    sweep(&mut capture, &mut data, &mut rng);
    assert_eq!(capture.index, CASE_COUNT);
}
