use std::cell::Cell;

use angband::base::bitflag::flag_on;
use angband::cave::square::{square_in_bounds, square_object, square_set_mon};
use angband::cave::{cave_new, object_lists_check_integrity};
use angband::game::event::event_add_handler;
use angband::game::message::messages_init;
use angband::gen::util::place_gold;
use angband::list::options::{OPT_BIRTH_NO_SELLING, OPT_BIRTH_STACKING};
use angband::list::origins::ORIGIN_FLOOR;
use angband::list::square_flags::SQUARE_TRAP;
use angband::list::terrain::{FEAT_FLOOR, FEAT_NONE};
use angband::list::terrain_flags::TF_OBJECT;
use angband::list::tvals::TV_GOLD;
use angband::obj::make::object_prep;
use angband::obj::pile::floor_carry;
use angband::obj::types::{DetachedObject, Object, ObjectBase, ObjectBaseId, ObjectKind};
use angband::player::types::Player;
use angband::types::cave::{Feature, SQUARE_SIZE, TF_SIZE};
use angband::types::event::{GameEventData, GameEventType};
use angband::types::misc::{Aspect, HostDataId, Loc};
use angband::types::state::{EventBus, GameData, GameState, Messages, Rng};

const GRID: Loc = Loc { x: 2, y: 2 };
const HEADER: &str = "case\tseed\tlevel\tmode\tno_selling\tcount\tkind\tvalue\tindex\torigin\torigin_depth\tx\ty\tmap_events\trating\trng\tnext";

thread_local! {
    static MAP_EVENTS: Cell<u32> = const { Cell::new(0) };
}

fn observe_map(event: GameEventType, data: Option<&mut GameEventData>, _: Option<HostDataId>) {
    assert_eq!(event, GameEventType::EVENT_MAP);
    assert!(matches!(data, Some(GameEventData::Point(grid)) if *grid == GRID));
    MAP_EVENTS.update(|count| count + 1);
}

fn place_case(case: &str, seed: u32, level: i32, mode: u8, no_selling: bool) -> String {
    let mut data = GameData {
        features: vec![Feature::default(); FEAT_FLOOR as usize + 1],
        ..GameData::default()
    };
    data.constants.floor_size = if mode == 5 { 0 } else { 2 };
    data.constants.max_depth = 100;
    data.constants.max_obj_depth = 100;
    data.constants.k_max = 4;
    data.constants.ordinary_kind_max = 4;
    data.constants.level_monster_max = 8;
    data.object_bases.push(ObjectBase {
        max_stack: 99,
        ..ObjectBase::default()
    });
    data.object_kinds.records.push(ObjectKind::default());
    for (name, index, subtype) in [
        (c"Alpha token", 1, 7),
        (c"Beta token", 2, 2),
        (c"Gamma token", 3, 9),
    ] {
        data.object_kinds.records.push(ObjectKind {
            name: Some(name.into()),
            kidx: index,
            tval: TV_GOLD,
            sval: subtype,
            base: Some(ObjectBaseId(0)),
            ..ObjectKind::default()
        });
    }
    flag_on(
        &mut data.features[FEAT_FLOOR as usize].flags,
        TF_SIZE,
        TF_OBJECT,
    );

    let mut state = GameState::default();
    let live = cave_new(&data, &mut state, 5, 5).unwrap();
    let memory = cave_new(&data, &mut state, 5, 5).unwrap();
    state.cave = Some(live);
    let mut player = Player {
        cave: Some(memory),
        depth: if mode == 7 { 0 } else { 36 },
        obj_k: Some(Box::default()),
        ..Player::default()
    };
    player.opts.opt[OPT_BIRTH_STACKING as usize] = true;
    player.opts.opt[OPT_BIRTH_NO_SELLING as usize] = no_selling;
    let chunk = state.chunk_mut(live).unwrap();
    chunk.depth = 36;
    chunk.obj_rating = 932;
    chunk.squares[2][2].feat = if mode == 2 { FEAT_NONE } else { FEAT_FLOOR } as u8;

    let mut messages = Messages::default();
    messages_init(&mut messages);
    let mut events = EventBus::default();
    event_add_handler(&mut events, GameEventType::EVENT_MAP, observe_map, None);
    let mut rng = Rng::default();
    let mut grid = GRID;
    match mode {
        1 => grid.x = -1,
        3 => {
            flag_on(&mut chunk.squares[2][2].info, SQUARE_SIZE, SQUARE_TRAP);
        }
        4 => {
            let mut existing = Object::default();
            object_prep(
                &data,
                &mut rng,
                &mut existing,
                &data.object_kinds.records[1],
                0,
                Aspect::MINIMISE,
            );
            let mut item = Some(DetachedObject {
                real: existing,
                known: None,
            });
            let mut note = true;
            assert!(floor_carry(
                &mut data,
                &mut state,
                &mut player,
                &mut rng,
                &mut messages,
                &mut events,
                live,
                grid,
                &mut item,
                Some(&mut note),
            ));
        }
        6 => square_set_mon(chunk, grid, -1),
        _ => {}
    }
    MAP_EVENTS.set(0);
    rng.rand_value = seed;
    place_gold(
        &mut data,
        &mut state,
        &mut player,
        &mut rng,
        &mut messages,
        &mut events,
        live,
        grid,
        level,
        ORIGIN_FLOOR as u8,
    );
    let continuation = rng.rand_value;
    let next = rng.randint0(100_000);

    object_lists_check_integrity(&state, &player, live, Some(memory));
    let chunk = state.chunk(live).unwrap();
    let count = chunk.objects.iter().flatten().count();
    let result = if square_in_bounds(chunk, grid) {
        square_object(chunk, grid).and_then(|id| chunk.object(id))
    } else {
        None
    };
    let (kind, value, index, origin, depth, x, y) =
        result.map_or((0, 0, 0, 0, 0, -1, -1), |item| {
            (
                item.kind.unwrap().0,
                item.pval,
                item.oidx,
                item.origin,
                item.origin_depth,
                item.grid.x,
                item.grid.y,
            )
        });
    let map_events = MAP_EVENTS.get();
    let rating = chunk.obj_rating;
    let no_selling = u8::from(no_selling);
    format!("{case}\t{seed}\t{level}\t{mode}\t{no_selling}\t{count}\t{kind}\t{value}\t{index}\t{origin}\t{depth}\t{x}\t{y}\t{map_events}\t{rating}\t{continuation}\t{next}\n")
}

#[test]
fn live_floor_gold_placement_matches_pinned_c() {
    let mut actual = String::from(HEADER);
    actual.push('\n');
    for (case, seed, level, mode, no_selling) in [
        ("floor", 7693, 40, 0, false),
        ("out-of-bounds", 7693, 40, 1, false),
        ("no-floor", 7693, 40, 2, false),
        ("trap", 7693, 40, 3, false),
        ("existing-item", 7693, 40, 4, false),
        ("floor-limit", 7693, 40, 5, false),
        ("player-square", 7693, 40, 6, false),
        ("no-selling-town", 7693, 40, 7, true),
        ("no-selling-dungeon", 7693, 40, 0, true),
        ("rare-increase", 66, 100, 0, false),
        ("depth-clamp", 3053, 500, 0, true),
    ] {
        actual.push_str(&place_case(case, seed, level, mode, no_selling));
    }
    assert_eq!(actual, include_str!("fixtures/live-floor-gold.tsv"));
}
