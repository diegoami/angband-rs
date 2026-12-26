//! The captures of the oracle's driver (`engine/frontend/vec_cave.c:384-631`)
//! in Rust, on the fixture of `cave.rs`: the predicate tables, the five
//! vectors M4 owns (`vec-cave`, `vec-view`, `vec-mapinfo`, `vec-scatter`,
//! `vec-distance`; `vec-path` is P6.12's) as candidate values, and the
//! comparison `parity check --vector` makes.

use super::cave::{
    Fixture, FIXTURE_FLAGS, FIXTURE_TRAPS, GALLERY_ROW, HEIGHT, LEGEND, PAIRS, PIN, PLAYER_DEPTH,
    PLAYER_DIGGING, PLAYER_DISARM, PLAYER_LIGHT, ROOM_MAP, WALK, WIDTH,
};
use angband::cave::map::map_info;
use angband::cave::square::*;
use angband::cave::view::{distance, los, update_view};
use angband::cave::{
    cave_find_decoy, cave_monster, cave_monster_count, cave_monster_max, count_feats,
    count_neighbors, get_feat_code_name, lookup_feat, lookup_feat_code, motion_dir, next_grid,
    scatter, scatter_ext,
};
use angband::list::options::OPT_VIEW_YELLOW_LIGHT;
use angband::types::cave::{Chunk, GridData};
use angband::types::misc::Loc;
use angband::types::state::Log;
use angband_parity::json::JsonValue;
use angband_parity::reference::{build_engine_pin, BUILD_KEYS};
use std::path::Path;

type Cave = Chunk<angband::obj::types::Object, angband::mon::types::Monster>;

/// `feature_checks` (`vec_cave.c:271-291`), in the C's order.
pub const FEATURE_PREDICATES: [&str; 19] = [
    "feat_is_magma",
    "feat_is_quartz",
    "feat_is_granite",
    "feat_is_treasure",
    "feat_is_wall",
    "feat_is_floor",
    "feat_is_trap_holding",
    "feat_is_object_holding",
    "feat_is_monster_walkable",
    "feat_is_shop",
    "feat_is_los",
    "feat_is_passable",
    "feat_is_projectable",
    "feat_is_torch",
    "feat_is_bright",
    "feat_is_fiery",
    "feat_is_no_flow",
    "feat_is_no_scent",
    "feat_is_smooth",
];

/// `square_checks` (`vec_cave.c:295-380`), in the C's order.
pub const SQUARE_PREDICATES: [&str; 81] = [
    "square_isfloor",
    "square_istrappable",
    "square_isobjectholding",
    "square_isrock",
    "square_isgranite",
    "square_isperm",
    "square_ismagma",
    "square_isquartz",
    "square_ismineral",
    "square_hasgoldvein",
    "square_isrubble",
    "square_issecretdoor",
    "square_isopendoor",
    "square_iscloseddoor",
    "square_isbrokendoor",
    "square_isdoor",
    "square_isstairs",
    "square_isupstairs",
    "square_isdownstairs",
    "square_isshop",
    "square_isplayer",
    "square_isoccupied",
    "square_isknown",
    "square_ismemorybad",
    "square_ismark",
    "square_isglow",
    "square_isvault",
    "square_isroom",
    "square_isseen",
    "square_isview",
    "square_wasseen",
    "square_isfeel",
    "square_istrap",
    "square_isinvis",
    "square_iswall_inner",
    "square_iswall_outer",
    "square_iswall_solid",
    "square_ismon_restrict",
    "square_isno_teleport",
    "square_isno_map",
    "square_isno_esp",
    "square_isproject",
    "square_isdtrap",
    "square_isno_stairs",
    "square_isopen",
    "square_isempty",
    "square_isarrivable",
    "square_canputitem",
    "square_isdiggable",
    "square_iswebbable",
    "square_is_monster_walkable",
    "square_ispassable",
    "square_isprojectable",
    "square_allowsfeel",
    "square_allowslos",
    "square_isstrongwall",
    "square_isbright",
    "square_isfiery",
    "square_islit",
    "square_isdamaging",
    "square_isnoflow",
    "square_isnoscent",
    "square_iswarded",
    "square_isdecoyed",
    "square_iswebbed",
    "square_seemslikewall",
    "square_isinteresting",
    "square_islockeddoor",
    "square_isunlockeddoor",
    "square_isplayertrap",
    "square_isvisibletrap",
    "square_issecrettrap",
    "square_isdisabledtrap",
    "square_isdisarmabletrap",
    "square_dtrap_edge",
    "square_changeable",
    "square_in_bounds",
    "square_in_bounds_fully",
    "square_isbelievedwall",
    "square_isknownpassable",
    "square_allows_summon",
];

pub fn feature_predicate(data: &angband::types::state::GameData, name: &str, feat: i32) -> bool {
    match name {
        "feat_is_magma" => feat_is_magma(data, feat),
        "feat_is_quartz" => feat_is_quartz(data, feat),
        "feat_is_granite" => feat_is_granite(data, feat),
        "feat_is_treasure" => feat_is_treasure(data, feat),
        "feat_is_wall" => feat_is_wall(data, feat),
        "feat_is_floor" => feat_is_floor(data, feat),
        "feat_is_trap_holding" => feat_is_trap_holding(data, feat),
        "feat_is_object_holding" => feat_is_object_holding(data, feat),
        "feat_is_monster_walkable" => feat_is_monster_walkable(data, feat),
        "feat_is_shop" => feat_is_shop(data, feat),
        "feat_is_los" => feat_is_los(data, feat),
        "feat_is_passable" => feat_is_passable(data, feat),
        "feat_is_projectable" => feat_is_projectable(data, feat),
        "feat_is_torch" => feat_is_torch(data, feat),
        "feat_is_bright" => feat_is_bright(data, feat),
        "feat_is_fiery" => feat_is_fiery(data, feat),
        "feat_is_no_flow" => feat_is_no_flow(data, feat),
        "feat_is_no_scent" => feat_is_no_scent(data, feat),
        "feat_is_smooth" => feat_is_smooth(data, feat),
        other => panic!("unknown feature predicate {other}"),
    }
}

/// One of `square_checks` on a grid of the fixture's level (`cave`).
pub fn predicate(fixture: &Fixture, name: &str, grid: Loc) -> bool {
    let (data, state, player, c) = (
        &fixture.data,
        &fixture.state,
        &fixture.player,
        fixture.cave(),
    );
    let id = fixture.actual;
    match name {
        "square_isfloor" => square_isfloor(data, c, grid),
        "square_istrappable" => square_istrappable(data, c, grid),
        "square_isobjectholding" => square_isobjectholding(data, c, grid),
        "square_isrock" => square_isrock(data, c, grid),
        "square_isgranite" => square_isgranite(data, c, grid),
        "square_isperm" => square_isperm(data, c, grid),
        "square_ismagma" => square_ismagma(data, c, grid),
        "square_isquartz" => square_isquartz(data, c, grid),
        "square_ismineral" => square_ismineral(data, c, grid),
        "square_hasgoldvein" => square_hasgoldvein(data, c, grid),
        "square_isrubble" => square_isrubble(data, c, grid),
        "square_issecretdoor" => square_issecretdoor(data, c, grid),
        "square_isopendoor" => square_isopendoor(data, c, grid),
        "square_iscloseddoor" => square_iscloseddoor(data, c, grid),
        "square_isbrokendoor" => square_isbrokendoor(data, c, grid),
        "square_isdoor" => square_isdoor(data, c, grid),
        "square_isstairs" => square_isstairs(data, c, grid),
        "square_isupstairs" => square_isupstairs(data, c, grid),
        "square_isdownstairs" => square_isdownstairs(data, c, grid),
        "square_isshop" => square_isshop(data, c, grid),
        "square_isplayer" => square_isplayer(c, grid),
        "square_isoccupied" => square_isoccupied(c, grid),
        "square_isknown" => square_isknown(state, player, id, grid),
        "square_ismemorybad" => square_ismemorybad(state, player, id, grid),
        "square_ismark" => square_ismark(c, grid),
        "square_isglow" => square_isglow(c, grid),
        "square_isvault" => square_isvault(c, grid),
        "square_isroom" => square_isroom(c, grid),
        "square_isseen" => square_isseen(c, grid),
        "square_isview" => square_isview(c, grid),
        "square_wasseen" => square_wasseen(c, grid),
        "square_isfeel" => square_isfeel(c, grid),
        "square_istrap" => square_istrap(c, grid),
        "square_isinvis" => square_isinvis(c, grid),
        "square_iswall_inner" => square_iswall_inner(c, grid),
        "square_iswall_outer" => square_iswall_outer(c, grid),
        "square_iswall_solid" => square_iswall_solid(c, grid),
        "square_ismon_restrict" => square_ismon_restrict(c, grid),
        "square_isno_teleport" => square_isno_teleport(c, grid),
        "square_isno_map" => square_isno_map(c, grid),
        "square_isno_esp" => square_isno_esp(c, grid),
        "square_isproject" => square_isproject(c, grid),
        "square_isdtrap" => square_isdtrap(c, grid),
        "square_isno_stairs" => square_isno_stairs(c, grid),
        "square_isopen" => square_isopen(data, c, grid),
        "square_isempty" => square_isempty(data, c, grid),
        "square_isarrivable" => square_isarrivable(data, c, grid),
        "square_canputitem" => square_canputitem(data, c, grid),
        "square_isdiggable" => square_isdiggable(data, c, grid),
        "square_iswebbable" => square_iswebbable(data, c, grid),
        "square_is_monster_walkable" => square_is_monster_walkable(data, c, grid),
        "square_ispassable" => square_ispassable(data, c, grid),
        "square_isprojectable" => square_isprojectable(data, c, grid),
        "square_allowsfeel" => square_allowsfeel(data, c, grid),
        "square_allowslos" => square_allowslos(data, c, grid),
        "square_isstrongwall" => square_isstrongwall(data, c, grid),
        "square_isbright" => square_isbright(data, c, grid),
        "square_isfiery" => square_isfiery(data, c, grid),
        "square_islit" => square_islit(c, grid),
        "square_isdamaging" => square_isdamaging(data, c, grid),
        "square_isnoflow" => square_isnoflow(data, c, grid),
        "square_isnoscent" => square_isnoscent(data, c, grid),
        "square_iswarded" => square_iswarded(data, c, grid),
        "square_isdecoyed" => square_isdecoyed(data, c, grid),
        "square_iswebbed" => square_iswebbed(data, c, grid),
        "square_seemslikewall" => square_seemslikewall(data, c, grid),
        "square_isinteresting" => square_isinteresting(data, c, grid),
        "square_islockeddoor" => square_islockeddoor(data, c, grid),
        "square_isunlockeddoor" => square_isunlockeddoor(data, c, grid),
        "square_isplayertrap" => square_isplayertrap(c, grid),
        "square_isvisibletrap" => square_isvisibletrap(c, grid),
        "square_issecrettrap" => square_issecrettrap(c, grid),
        "square_isdisabledtrap" => square_isdisabledtrap(c, grid),
        "square_isdisarmabletrap" => square_isdisarmabletrap(c, grid),
        "square_dtrap_edge" => square_dtrap_edge(c, grid),
        "square_changeable" => square_changeable(data, c, grid),
        "square_in_bounds" => square_in_bounds(c, grid),
        "square_in_bounds_fully" => square_in_bounds_fully(c, grid),
        "square_isbelievedwall" => square_isbelievedwall(data, state, player, id, grid),
        "square_isknownpassable" => square_isknownpassable(data, state, player, id, grid),
        "square_allows_summon" => square_allows_summon(data, c, grid),
        other => panic!("unknown square predicate {other}"),
    }
}

pub fn grid_json(grid: Loc) -> JsonValue {
    JsonValue::Array(vec![
        JsonValue::Number(grid.x.to_string()),
        JsonValue::Number(grid.y.to_string()),
    ])
}

pub fn number(value: i64) -> JsonValue {
    JsonValue::Number(value.to_string())
}

pub fn boolean(value: bool) -> JsonValue {
    JsonValue::Bool(value)
}

pub fn text(value: &str) -> JsonValue {
    JsonValue::String(value.to_owned())
}

pub fn object(fields: Vec<(&str, JsonValue)>) -> JsonValue {
    JsonValue::Object(fields.into_iter().map(|(k, v)| (k.to_owned(), v)).collect())
}

/// The `build` of a Rust candidate: the pin, and the producer's name.
pub fn rust_build(build_name: &str) -> JsonValue {
    object(
        BUILD_KEYS
            .iter()
            .map(|key| {
                let value = match *key {
                    "impl" => "rust",
                    "build_name" => build_name,
                    "engine_upstream" => PIN,
                    _ => "n/a: the Rust producer",
                };
                (*key, text(value))
            })
            .collect(),
    )
}

/// A candidate vector: the header the oracle writes (`vec_cave.c:712-719`),
/// the fixture, then the command's own fields and cases.
pub fn vector_value(
    name: &str,
    fields: Vec<(&str, JsonValue)>,
    cases: Vec<JsonValue>,
) -> JsonValue {
    let mut all = vec![
        ("format".to_owned(), text("angband-rs/vector@1")),
        ("name".to_owned(), text(&format!("vec-{name}"))),
        ("build".to_owned(), rust_build("cave-vectors-rust")),
        ("fixture".to_owned(), fixture_json()),
    ];
    all.extend(fields.into_iter().map(|(k, v)| (k.to_owned(), v)));
    all.push(("cases".to_owned(), JsonValue::Array(cases)));
    JsonValue::Object(all)
}

/// `write_fixture` (`vec_cave.c:232-265`).
pub fn fixture_json() -> JsonValue {
    object(vec![
        ("width", number(i64::from(WIDTH))),
        ("height", number(i64::from(HEIGHT))),
        ("gallery_row", number(i64::from(GALLERY_ROW))),
        (
            "map",
            JsonValue::Array(ROOM_MAP.iter().map(|row| text(row)).collect()),
        ),
        (
            "legend",
            JsonValue::Array(
                LEGEND
                    .iter()
                    .map(|(glyph, feature, room, glow)| {
                        JsonValue::Array(vec![
                            text(&glyph.to_string()),
                            number(i64::from(*feature)),
                            boolean(*room),
                            boolean(*glow),
                        ])
                    })
                    .collect(),
            ),
        ),
        (
            "flags",
            JsonValue::Array(
                FIXTURE_FLAGS
                    .iter()
                    .map(|(grid, _, name)| JsonValue::Array(vec![grid_json(*grid), text(name)]))
                    .collect(),
            ),
        ),
        (
            "traps",
            JsonValue::Array(
                FIXTURE_TRAPS
                    .iter()
                    .map(|(grid, kind, power, timeout, visible)| {
                        JsonValue::Array(vec![
                            grid_json(*grid),
                            text(kind.to_str().unwrap()),
                            number(i64::from(*power)),
                            number(i64::from(*timeout)),
                            boolean(*visible),
                        ])
                    })
                    .collect(),
            ),
        ),
        (
            "player",
            object(vec![
                ("depth", number(i64::from(PLAYER_DEPTH))),
                ("cur_light", number(i64::from(PLAYER_LIGHT))),
                ("digging", number(i64::from(PLAYER_DIGGING))),
                ("disarm_physical", number(i64::from(PLAYER_DISARM))),
                ("search", number(0)),
                ("gear", JsonValue::Array(vec![])),
            ]),
        ),
    ])
}

/// The reference vector, loaded as the comparator loads a candidate.
pub fn reference(name: &str) -> JsonValue {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("reference/cave")
        .join(format!("vec-{name}.json"));
    angband_parity::reference::load_json(&path).unwrap()
}

/// `Repository::check_vector` on a cave vector (`parity/src/check.rs`): the
/// pin, then every value in order with `build` aside.
pub fn check_vector(name: &str, candidate: &JsonValue) -> Result<(), String> {
    let found = angband_parity::reference::VectorFile::from_value(candidate.clone())
        .map_err(|error| format!("{error}"))?;
    if found.name != format!("vec-{name}") {
        return Err(format!(
            "vector is named {:?}, requested {:?}",
            found.name,
            format!("vec-{name}")
        ));
    }
    let expected = reference(name);
    let expected_pin = build_engine_pin(&expected).map_err(|error| format!("{error}"))?;
    let found_pin = build_engine_pin(candidate).map_err(|error| format!("{error}"))?;
    if expected_pin != found_pin {
        return Err(format!(
            "build.engine_upstream: {expected_pin} vs {found_pin}"
        ));
    }
    match angband_parity::diff::json_difference_ordered_with(&expected, candidate, "$", &|path| {
        path == "$.build"
    }) {
        Some(difference) => Err(difference.to_string()),
        None => Ok(()),
    }
}

/// `fixture_place_player` (`vec_cave.c:173-178`).
pub fn place_player(fixture: &mut Fixture, grid: Loc) {
    let old = fixture.player.grid;
    square_set_mon(fixture.state.chunk_mut(fixture.actual).unwrap(), old, 0);
    fixture.player.grid = grid;
    square_set_mon(fixture.state.chunk_mut(fixture.actual).unwrap(), grid, -1);
}

/// `capture_cave` (`vec_cave.c:384-462`): `vec-cave`.
pub fn capture_cave(fixture: &mut Fixture) -> JsonValue {
    update_view(
        &mut fixture.data,
        &mut fixture.state,
        &mut fixture.rng,
        &mut fixture.messages,
        &mut fixture.event_bus,
        fixture.actual,
        &mut fixture.player,
    );
    let mut cases = Vec::new();
    struct Silence;
    impl Log for Silence {}
    let mut log = Silence;
    for feat in 0..angband::list::terrain::FEAT_MAX {
        let code = get_feat_code_name(feat);
        let name = fixture.data.features[feat as usize].name.as_deref();
        let predicates: String = FEATURE_PREDICATES
            .iter()
            .map(|&predicate| {
                if feature_predicate(&fixture.data, predicate, feat) {
                    '1'
                } else {
                    '0'
                }
            })
            .collect();
        cases.push(object(vec![
            ("name", text(&format!("feature-{feat}"))),
            ("feature", number(i64::from(feat))),
            ("lookup_code", number(i64::from(lookup_feat_code(code)))),
            (
                "lookup_name",
                number(i64::from(
                    lookup_feat(&fixture.data.features, &mut log, name).unwrap(),
                )),
            ),
            ("predicates", text(&predicates)),
        ]));
    }
    let cave = fixture.cave();
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let grid = Loc { x, y };
            let sq = square(cave, grid).unwrap();
            let interior = square_in_bounds_fully(cave, grid);
            let predicates: String = SQUARE_PREDICATES
                .iter()
                .map(|&name| {
                    if predicate(fixture, name, grid) {
                        '1'
                    } else {
                        '0'
                    }
                })
                .collect();
            let floors = |c: &Cave, g: Loc| square_isfloor(&fixture.data, c, g);
            let mut fields = vec![
                ("name", text(&format!("square-{x}-{y}"))),
                ("grid", grid_json(grid)),
                ("feature", number(i64::from(sq.feat))),
                ("light", number(i64::from(square_light(cave, grid)))),
                ("occupant", number(i64::from(sq.mon))),
                ("has_monster", boolean(square_monster(cave, grid).is_some())),
                ("has_object", boolean(square_object(cave, grid).is_some())),
                (
                    "holds_object",
                    boolean(square_holds_object(cave, grid, None)),
                ),
                (
                    "trap",
                    match square_trap(cave, grid) {
                        Some(trap) => number(i64::from(trap.t_idx)),
                        None => JsonValue::Null,
                    },
                ),
                ("predicates", text(&predicates)),
                (
                    "floors_nearby",
                    number(i64::from(count_neighbors(None, cave, grid, &floors, true))),
                ),
                (
                    "shop",
                    number(i64::from(square_shopnum(&fixture.data, cave, grid))),
                ),
                (
                    "digging",
                    number(i64::from(square_digging(&fixture.data, cave, grid))),
                ),
                (
                    "next_grid",
                    JsonValue::Array((1..=9).map(|dir| grid_json(next_grid(grid, dir))).collect()),
                ),
            ];
            if interior {
                fields.push((
                    "walls_cardinal",
                    number(i64::from(square_num_walls_adjacent(
                        &fixture.data,
                        cave,
                        grid,
                    ))),
                ));
                fields.push((
                    "walls_diagonal",
                    number(i64::from(square_num_walls_diagonal(
                        &fixture.data,
                        cave,
                        grid,
                    ))),
                ));
                fields.push((
                    "stairs_well",
                    boolean(square_suits_stairs_well(&fixture.data, cave, grid)),
                ));
                fields.push((
                    "stairs_ok",
                    boolean(square_suits_stairs_ok(&fixture.data, cave, grid)),
                ));
            }
            cases.push(object(fields));
        }
    }
    let mut last = Loc { x: -1, y: -1 };
    let floors = |c: &Cave, g: Loc| square_isfloor(&fixture.data, c, g);
    let count = count_feats(
        &fixture.state,
        &fixture.player,
        Some(&mut last),
        &floors,
        true,
    );
    let cave = fixture.cave();
    cases.push(object(vec![
        ("name", text("chunk")),
        ("start", grid_json(fixture.player.grid)),
        ("monster_count", number(i64::from(cave_monster_count(cave)))),
        ("monster_max", number(i64::from(cave_monster_max(cave)))),
        (
            "has_first_monster",
            boolean(cave_monster(cave, 1).is_some()),
        ),
        ("known_floors", number(i64::from(count))),
        ("last_floor", grid_json(last)),
        ("decoy", grid_json(cave_find_decoy(cave))),
        (
            "feature_counts",
            JsonValue::Array(
                cave.feat_count[..angband::list::terrain::FEAT_MAX as usize]
                    .iter()
                    .map(|&n| number(i64::from(n)))
                    .collect(),
            ),
        ),
    ]));
    cases.push(object(vec![
        ("name", text("outside")),
        ("grid", grid_json(Loc { x: -1, y: 0 })),
        (
            "in_bounds",
            boolean(square_in_bounds(cave, Loc { x: -1, y: 0 })),
        ),
        (
            "interior",
            boolean(square_in_bounds_fully(cave, Loc { x: -1, y: 0 })),
        ),
    ]));
    vector_value(
        "cave",
        vec![
            (
                "feature_predicates",
                JsonValue::Array(FEATURE_PREDICATES.iter().map(|p| text(p)).collect()),
            ),
            (
                "square_predicates",
                JsonValue::Array(SQUARE_PREDICATES.iter().map(|p| text(p)).collect()),
            ),
        ],
        cases,
    )
}

/// `capture_walk` (`vec_cave.c:465-511`): `vec-view` (`map` false) and
/// `vec-mapinfo` (`map` true).
pub fn capture_walk(fixture: &mut Fixture, map: bool) -> JsonValue {
    let names: &[&str] = if map {
        &[
            "feature",
            "monster",
            "lighting",
            "in_view",
            "is_player",
            "trap",
            "first_kind",
            "multiple_objects",
            "unseen_object",
            "unseen_money",
            "hallucinate",
        ]
    } else {
        &["light", "view", "seen"]
    };
    let columns: Vec<JsonValue> = names.iter().map(|column| text(column)).collect();
    let mut cases = Vec::new();
    for &(grid, light, yellow) in WALK.iter() {
        place_player(fixture, grid);
        fixture.player.state.cur_light = light;
        fixture.player.opts.opt[OPT_VIEW_YELLOW_LIGHT as usize] = yellow;
        update_view(
            &mut fixture.data,
            &mut fixture.state,
            &mut fixture.rng,
            &mut fixture.messages,
            &mut fixture.event_bus,
            fixture.actual,
            &mut fixture.player,
        );
        // One row-major array: the C's row breaks are newlines in one array.
        let mut squares = Vec::new();
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let grid = Loc { x, y };
                if map {
                    let mut data = GridData {
                        m_idx: 0,
                        f_idx: 0,
                        first_kind: None,
                        trap: None,
                        multiple_objects: false,
                        unseen_object: false,
                        unseen_money: false,
                        lighting: angband::types::cave::GridLightLevel::LIGHTING_LIT,
                        in_view: false,
                        is_player: false,
                        hallucinate: false,
                    };
                    map_info(
                        &fixture.data,
                        &mut fixture.state,
                        &fixture.player,
                        &mut fixture.rng,
                        grid,
                        &mut data,
                    );
                    squares.push(JsonValue::Array(vec![
                        number(i64::from(data.f_idx)),
                        number(i64::from(data.m_idx)),
                        number(i64::from(data.lighting as i32)),
                        boolean(data.in_view),
                        boolean(data.is_player),
                        match &data.trap {
                            Some(trap) => number(i64::from(trap.t_idx)),
                            None => JsonValue::Null,
                        },
                        boolean(data.first_kind.is_some()),
                        boolean(data.multiple_objects),
                        boolean(data.unseen_object),
                        boolean(data.unseen_money),
                        boolean(data.hallucinate),
                    ]));
                } else {
                    let cave = fixture.cave();
                    squares.push(JsonValue::Array(vec![
                        number(i64::from(square_light(cave, grid))),
                        boolean(square_isview(cave, grid)),
                        boolean(square_isseen(cave, grid)),
                    ]));
                }
            }
        }
        cases.push(object(vec![
            ("name", text(&format!("step-{}", cases.len()))),
            ("grid", grid_json(grid)),
            (
                "cur_light",
                number(i64::from(fixture.player.state.cur_light)),
            ),
            ("yellow_light", boolean(yellow)),
            ("squares", JsonValue::Array(squares)),
        ]));
    }
    vector_value(
        if map { "mapinfo" } else { "view" },
        vec![("columns", JsonValue::Array(columns))],
        cases,
    )
}

/// `capture_distance` (`vec_cave.c:524-539`): `vec-distance`.
pub fn capture_distance(fixture: &mut Fixture) -> JsonValue {
    let cave = fixture.cave();
    let cases = PAIRS
        .iter()
        .map(|(name, from, to)| {
            object(vec![
                ("name", text(name)),
                ("from", grid_json(*from)),
                ("to", grid_json(*to)),
                ("distance", number(i64::from(distance(*from, *to)))),
                ("los", boolean(los(&fixture.data, cave, *from, *to))),
                ("motion_dir", number(i64::from(motion_dir(*from, *to)))),
            ])
        })
        .collect();
    vector_value("distance", vec![], cases)
}

/// The `scatter` cases of `capture_scatter` (`vec_cave.c:544-557`).
const SCATTER_CASES: [(&str, u32, Loc, i32, bool, bool); 5] = [
    ("zero-radius", 0, Loc { x: 2, y: 2 }, 0, false, false),
    ("radius-three", 1, Loc { x: 3, y: 3 }, 3, false, false),
    ("need-los", 17, Loc { x: 3, y: 3 }, 4, true, false),
    ("floor-filter", 314_159, Loc { x: 7, y: 2 }, 5, true, true),
    (
        "isolated-floor-filter",
        4_294_967_295,
        Loc {
            x: 10,
            y: GALLERY_ROW,
        },
        0,
        false,
        true,
    ),
];

/// `capture_scatter` (`vec_cave.c:542-587`): `vec-scatter`.
pub fn capture_scatter(fixture: &mut Fixture) -> JsonValue {
    fixture.rng.rand_quick = true;
    let mut cases = Vec::new();
    for &(name, seed, origin, radius, need_los, floors_only) in SCATTER_CASES.iter() {
        // The level and the tables, apart from the generator the cases reset.
        let cave = fixture.state.chunk(fixture.actual).unwrap();
        let floors = |c: &Cave, g: Loc| square_isfloor(&fixture.data, c, g);
        fixture.rng.rand_value = seed;
        let mut single = Loc { x: -1, y: -1 };
        scatter(
            &fixture.data,
            &mut fixture.rng,
            cave,
            &mut single,
            origin,
            radius,
            need_los,
        );
        let after_single = fixture.rng.rand_value;
        fixture.rng.rand_value = seed;
        let mut places = [Loc { x: -1, y: -1 }; 8];
        let count = scatter_ext(
            &fixture.data,
            &mut fixture.rng,
            cave,
            &mut places,
            8,
            origin,
            radius,
            need_los,
            if floors_only { Some(&floors) } else { None },
        );
        cases.push(object(vec![
            ("name", text(name)),
            ("seed", number(i64::from(seed))),
            ("from", grid_json(origin)),
            ("radius", number(i64::from(radius))),
            ("need_los", boolean(need_los)),
            ("floors_only", boolean(floors_only)),
            ("requested", number(8)),
            ("scatter", grid_json(single)),
            ("after_scatter", number(i64::from(after_single))),
            (
                "scatter_ext",
                JsonValue::Array(
                    places[..count as usize]
                        .iter()
                        .map(|&place| grid_json(place))
                        .collect(),
                ),
            ),
            (
                "after_scatter_ext",
                number(i64::from(fixture.rng.rand_value)),
            ),
        ]));
    }
    vector_value("scatter", vec![], cases)
}
