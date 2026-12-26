//! The square's predicates against the oracle's `vec-cave` (`engine/frontend/vec_cave.c:capture_cave`),
//! on the fixture of `common/cave.rs`: the feature cases completely, and for
//! every grid of the map the feature, the occupant, the object and trap
//! links, `floors_nearby`, `shop`, `digging` and the wall counts, with every
//! predicate that reads neither a trap (`trap.c`, T4.4's) nor the light, view
//! and known terrain that `update_view` maintains (T4.4's). T4.4's
//! `vector_cave.rs` compares the whole vector.

mod common;

use angband::base::bitflag::flag_on;
use angband::cave::square::*;
use angband::list::square_flags::SQUARE_SEEN;
use angband::list::terrain::{FEAT_GRANITE, FEAT_NONE};
use angband::types::cave::SQUARE_SIZE;
use angband::types::misc::Loc;
use angband_parity::json::JsonValue;
use common::cave::{vector, Fixture};

/// `feature_checks` (`vec_cave.c:271-291`), in the C's order.
const FEATURE_PREDICATES: [&str; 19] = [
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
const SQUARE_PREDICATES: [&str; 81] = [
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

/// The predicates that wait for T4.4: they read a trap (`trap.c`), or the
/// light, the view and the known terrain that `update_view` maintains, or
/// they call one that does.
const DEFERRED: [&str; 21] = [
    "square_isknown",
    "square_ismemorybad",
    "square_isseen",
    "square_isview",
    "square_wasseen",
    "square_isempty",
    "square_isarrivable",
    "square_islit",
    "square_iswarded",
    "square_isdecoyed",
    "square_iswebbed",
    "square_islockeddoor",
    "square_isunlockeddoor",
    "square_isplayertrap",
    "square_isvisibletrap",
    "square_issecrettrap",
    "square_isdisabledtrap",
    "square_isdisarmabletrap",
    "square_isbelievedwall",
    "square_isknownpassable",
    "square_allows_summon",
];

fn feature_predicate(data: &angband::types::state::GameData, name: &str, feat: i32) -> bool {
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

/// The predicate's answer on the fixture's grid, or `None` when T4.4 ports it.
fn predicate(fixture: &Fixture, name: &str, grid: Loc) -> Option<bool> {
    let (data, c) = (&fixture.data, fixture.cave());
    if DEFERRED.contains(&name) {
        return None;
    }
    Some(match name {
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
        "square_ismark" => square_ismark(c, grid),
        "square_isglow" => square_isglow(c, grid),
        "square_isvault" => square_isvault(c, grid),
        "square_isroom" => square_isroom(c, grid),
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
        "square_isdamaging" => square_isdamaging(data, c, grid),
        "square_isnoflow" => square_isnoflow(data, c, grid),
        "square_isnoscent" => square_isnoscent(data, c, grid),
        "square_seemslikewall" => square_seemslikewall(data, c, grid),
        "square_isinteresting" => square_isinteresting(data, c, grid),
        "square_dtrap_edge" => square_dtrap_edge(c, grid),
        "square_changeable" => square_changeable(data, c, grid),
        "square_in_bounds" => square_in_bounds(c, grid),
        "square_in_bounds_fully" => square_in_bounds_fully(c, grid),
        other => panic!("unknown square predicate {other}"),
    })
}

fn field<'a>(case: &'a JsonValue, name: &str) -> &'a JsonValue {
    case.get(name).unwrap_or_else(|| panic!("no field {name}"))
}

fn number(case: &JsonValue, name: &str) -> i64 {
    match field(case, name) {
        JsonValue::Number(value) => value.parse().unwrap(),
        other => panic!("{name} is not a number: {other:?}"),
    }
}

fn boolean(case: &JsonValue, name: &str) -> bool {
    match field(case, name) {
        JsonValue::Bool(value) => *value,
        other => panic!("{name} is not a boolean: {other:?}"),
    }
}

fn text<'a>(case: &'a JsonValue, name: &str) -> &'a str {
    field(case, name).as_str().unwrap()
}

fn cases(vector: &angband_parity::reference::VectorFile) -> &[JsonValue] {
    vector.value.get("cases").unwrap().as_array().unwrap()
}

fn names<'a>(vector: &'a angband_parity::reference::VectorFile, name: &str) -> Vec<&'a str> {
    vector
        .value
        .get(name)
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .map(|value| value.as_str().unwrap())
        .collect()
}

#[test]
fn the_predicate_arrays_are_the_c_arrays() {
    let vector = vector("cave");
    assert_eq!(names(&vector, "feature_predicates"), FEATURE_PREDICATES);
    assert_eq!(names(&vector, "square_predicates"), SQUARE_PREDICATES);
    for name in DEFERRED {
        assert!(SQUARE_PREDICATES.contains(&name), "{name}");
    }
}

#[test]
fn every_feature_predicate_matches_every_feature() {
    let fixture = Fixture::new();
    let vector = vector("cave");
    let mut features = 0;
    for case in cases(&vector) {
        let name = text(case, "name");
        let Some(rest) = name.strip_prefix("feature-") else {
            continue;
        };
        let feat: i32 = rest.parse().unwrap();
        assert_eq!(number(case, "feature"), i64::from(feat));
        let expected = text(case, "predicates");
        assert_eq!(expected.len(), FEATURE_PREDICATES.len(), "{name}");
        let got: String = FEATURE_PREDICATES
            .iter()
            .map(|&predicate| {
                if feature_predicate(&fixture.data, predicate, feat) {
                    '1'
                } else {
                    '0'
                }
            })
            .collect();
        assert_eq!(got, expected, "{name}");
        features += 1;
    }
    assert_eq!(features, angband::list::terrain::FEAT_COUNT);
}

#[test]
fn the_square_predicates_and_links_match_every_grid() {
    let fixture = Fixture::new();
    let vector = vector("cave");
    let (width, height) = (
        number(vector.value.get("fixture").unwrap(), "width"),
        number(vector.value.get("fixture").unwrap(), "height"),
    );
    let c = fixture.cave();
    let mut squares = 0;
    let mut checked = 0;
    for case in cases(&vector) {
        let name = text(case, "name");
        let Some(rest) = name.strip_prefix("square-") else {
            continue;
        };
        let (x, y): (i32, i32) = rest
            .split_once('-')
            .map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap()))
            .unwrap();
        let grid = Loc { x, y };
        let square = angband::cave::square::square(c, grid).unwrap();
        assert_eq!(i64::from(square.feat), number(case, "feature"), "{name}");
        assert_eq!(i64::from(square.mon), number(case, "occupant"), "{name}");
        assert_eq!(
            square_monster(c, grid).is_some(),
            boolean(case, "has_monster"),
            "{name}"
        );
        assert_eq!(
            square_object(c, grid).is_some(),
            boolean(case, "has_object"),
            "{name}"
        );
        assert_eq!(
            square_holds_object(c, grid, None),
            boolean(case, "holds_object"),
            "{name}"
        );
        match field(case, "trap") {
            JsonValue::Null => assert!(square_trap(c, grid).is_none(), "{name}"),
            JsonValue::Number(expected) => assert_eq!(
                i64::from(square_trap(c, grid).unwrap().t_idx),
                expected.parse::<i64>().unwrap(),
                "{name}"
            ),
            other => panic!("{name}: trap is {other:?}"),
        }
        let expected = text(case, "predicates");
        assert_eq!(expected.len(), SQUARE_PREDICATES.len(), "{name}");
        for (index, &name) in SQUARE_PREDICATES.iter().enumerate() {
            if let Some(got) = predicate(&fixture, name, grid) {
                assert_eq!(got, expected.as_bytes()[index] == b'1', "{name}: {name}");
                checked += 1;
            }
        }
        let floors = |c: &angband::types::cave::Chunk<
            angband::obj::types::Object,
            angband::mon::types::Monster,
        >,
                      g: Loc| square_isfloor(&fixture.data, c, g);
        assert_eq!(
            i64::from(angband::cave::count_neighbors(None, c, grid, &floors, true)),
            number(case, "floors_nearby"),
            "{name}"
        );
        assert_eq!(
            i64::from(square_shopnum(&fixture.data, c, grid)),
            number(case, "shop"),
            "{name}"
        );
        assert_eq!(
            i64::from(square_digging(&fixture.data, c, grid)),
            number(case, "digging"),
            "{name}"
        );
        if case.get("walls_cardinal").is_some() {
            assert_eq!(
                i64::from(square_num_walls_adjacent(&fixture.data, c, grid)),
                number(case, "walls_cardinal"),
                "{name}"
            );
            assert_eq!(
                i64::from(square_num_walls_diagonal(&fixture.data, c, grid)),
                number(case, "walls_diagonal"),
                "{name}"
            );
        }
        squares += 1;
    }
    assert_eq!(squares, width * height);
    // Every grid: the predicates this task checks, less those the border cannot take.
    let checkable = (SQUARE_PREDICATES.len() - DEFERRED.len()) as i64;
    assert_eq!(checked, width * height * checkable);
}

#[test]
fn the_grid_outside_the_map_is_in_no_bounds() {
    let fixture = Fixture::new();
    let vector = vector("cave");
    let case = cases(&vector)
        .iter()
        .find(|case| text(case, "name") == "outside")
        .unwrap();
    let c = fixture.cave();
    assert!(!square_in_bounds(c, Loc { x: -1, y: 0 }));
    assert!(!square_in_bounds_fully(c, Loc { x: -1, y: 0 }));
    assert!(!boolean(case, "in_bounds") && !boolean(case, "interior"));
}

#[test]
fn the_terrain_changes_track_feature_counts_and_generation_flags() {
    // square_set_feat before a dungeon exists (vec_cave.c:210): the counts
    // change, bright terrain glows, and the wall flags of a former layout are
    // cleared. After (cave-square.c:1255-1261) is T4.4's, with the map.
    let mut fixture = Fixture::new();
    let before: Vec<i64> = fixture
        .cave()
        .feat_count
        .iter()
        .map(|&n| i64::from(n))
        .collect();
    let vector = vector("cave");
    let chunk_case = cases(&vector)
        .iter()
        .find(|case| text(case, "name") == "chunk")
        .unwrap();
    let expected = field(chunk_case, "feature_counts").as_array().unwrap();
    let expected: Vec<i64> = expected
        .iter()
        .map(|value| match value {
            JsonValue::Number(value) => value.parse().unwrap(),
            other => panic!("a feature count is not a number: {other:?}"),
        })
        .collect();
    assert_eq!(before[..expected.len()], expected[..]);
    assert_eq!(before.len(), expected.len() + 1);

    let grid = Loc { x: 3, y: 6 };
    let was = i32::from(
        angband::cave::square::square(fixture.cave(), grid)
            .unwrap()
            .feat,
    );
    let was_count = fixture.cave().feat_count[was as usize];
    square_set_feat(
        &mut fixture.data,
        &mut fixture.player,
        &mut fixture.rng,
        &mut fixture.messages,
        &mut fixture.event_bus,
        &mut fixture.state,
        fixture.actual,
        grid,
        angband::list::terrain::FEAT_QUARTZ_K,
    );
    let after = &fixture.cave().feat_count;
    assert_eq!(after[was as usize], was_count - 1);
    assert_eq!(
        i64::from(after[angband::list::terrain::FEAT_QUARTZ_K as usize]),
        before[angband::list::terrain::FEAT_QUARTZ_K as usize] + 1
    );
    // FEAT_LAVA is bright (terrain.txt): a square set to it glows.
    assert!(feat_is_bright(
        &fixture.data,
        angband::list::terrain::FEAT_LAVA
    ));
    assert!(!square_isglow(fixture.cave(), grid));
    let lava = Loc { x: 12, y: 6 };
    square_set_feat(
        &mut fixture.data,
        &mut fixture.player,
        &mut fixture.rng,
        &mut fixture.messages,
        &mut fixture.event_bus,
        &mut fixture.state,
        fixture.actual,
        lava,
        angband::list::terrain::FEAT_LAVA,
    );
    assert!(square_isglow(fixture.cave(), lava));
    // A wall flag of the old layout does not survive the change.
    let flagged = Loc { x: 4, y: 3 };
    assert!(square_iswall_outer(fixture.cave(), flagged));
    square_set_feat(
        &mut fixture.data,
        &mut fixture.player,
        &mut fixture.rng,
        &mut fixture.messages,
        &mut fixture.event_bus,
        &mut fixture.state,
        fixture.actual,
        flagged,
        angband::list::terrain::FEAT_FLOOR,
    );
    assert!(!square_iswall_outer(fixture.cave(), flagged));
}

#[test]
fn live_terrain_changes_update_memory_for_seen_squares() {
    let mut fixture = Fixture::new();
    fixture.state.character_dungeon = true;
    let seen = Loc { x: 3, y: 6 };
    let hidden = Loc { x: 4, y: 6 };
    let actual = fixture.state.chunk_mut(fixture.actual).unwrap();
    flag_on(
        &mut actual.squares[seen.y as usize][seen.x as usize].info,
        SQUARE_SIZE,
        SQUARE_SEEN,
    );

    for (grid, remembered) in [(seen, FEAT_GRANITE), (hidden, FEAT_NONE)] {
        square_set_feat(
            &mut fixture.data,
            &mut fixture.player,
            &mut fixture.rng,
            &mut fixture.messages,
            &mut fixture.event_bus,
            &mut fixture.state,
            fixture.actual,
            grid,
            FEAT_GRANITE,
        );
        assert_eq!(
            i32::from(square(fixture.cave(), grid).unwrap().feat),
            FEAT_GRANITE
        );
        assert_eq!(
            i32::from(square(fixture.player_cave(), grid).unwrap().feat),
            remembered,
        );
    }
}
