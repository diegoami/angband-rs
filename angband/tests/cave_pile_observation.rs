//! Numeric evidence for selected, touched, and stale remembered floor objects.

use angband::base::rand::Rng;
use angband::cave::{cave_new, map::square_note_spot, square::square_know_pile};
use angband::list::tvals::TV_LIGHT;
use angband::obj::types::{
    Artifact, ArtifactId, Curse, Object, ObjectBase, ObjectBaseId, ObjectKind, OBJ_NOTICE_ASSESSED,
};
use angband::player::types::Player;
use angband::types::misc::{Loc, ObjectId, ObjectKindId, RandomValue};
use angband::types::state::{EventBus, GameData, GameState, Messages};

const OBSERVED: Loc = Loc { x: 1, y: 1 };
const MOVED: Loc = Loc { x: 2, y: 1 };
const SEED: u32 = 7693;
const DISCOVERY_SEED: u32 = 3_917_738_768;

fn setup_data() -> GameData {
    let mut data = GameData::default();
    data.constants.ordinary_kind_max = 2;
    data.object_bases.push(ObjectBase::default());
    data.object_kinds.records = vec![
        ObjectKind::default(),
        ObjectKind {
            kidx: 1,
            tval: TV_LIGHT,
            sval: 1,
            name: Some(c"& Test lantern~".into()),
            base: Some(ObjectBaseId(0)),
            aware: true,
            ..ObjectKind::default()
        },
    ];
    data.artifacts.records = vec![
        Artifact::default(),
        Artifact {
            aidx: 1,
            name: Some(c"Copper marker".into()),
            tval: TV_LIGHT,
            sval: 1,
            curses: vec![0, 9],
            ..Artifact::default()
        },
    ];
    data.curses.records = vec![
        Curse::default(),
        Curse {
            obj: Some(ObjectId(0)),
            ..Curse::default()
        },
    ];
    data.curses.objects.push(Object {
        time: RandomValue {
            base: 20,
            dice: 1,
            sides: 4,
            ..RandomValue::default()
        },
        ..Object::default()
    });
    data
}

fn item(id: u16, number: u8, grid: Loc) -> Object {
    Object {
        oidx: id,
        number,
        kind: Some(ObjectKindId(1)),
        tval: TV_LIGHT as u8,
        sval: 1,
        grid,
        ..Object::default()
    }
}

fn report(label: &str, state: &GameState, player: &Player, rng: &Rng, expected: [u32; 13]) {
    let known = state.chunk(player.cave.unwrap()).unwrap();
    let first = known.squares[1][1].obj;
    let second = first.and_then(|id| known.object(id)?.next);
    let summary = |id| {
        known.object(ObjectId(id)).map_or([0; 3], |obj| {
            [
                u32::from(obj.number),
                u32::from(obj.notice & OBJ_NOTICE_ASSESSED as u8 != 0),
                obj.artifact.map_or(0, |artifact| artifact.0),
            ]
        })
    };
    let [first_number, first_assessed, artifact] = summary(1);
    let [second_number, second_assessed, _] = summary(2);
    let stale = known.object(ObjectId(3)).unwrap();
    let values = [
        u32::from(first.map_or(0, |id| id.0)),
        u32::from(second.map_or(0, |id| id.0)),
        first_number,
        first_assessed,
        artifact,
        second_number,
        second_assessed,
        stale.grid.x as u32,
        stale.grid.y as u32,
        u32::from(stale.prev.map_or(0, |id| id.0)),
        u32::from(stale.next.map_or(0, |id| id.0)),
        player.hist.next as u32,
        rng.rand_value,
    ];
    let row = values.map(|value| value.to_string()).join(" ");
    println!("cave-pile-observation {label} {row}");
    assert_eq!(values, expected, "{label}");
}

#[test]
fn observed_piles_touch_only_matching_local_objects_before_cleanup() {
    let mut data = setup_data();
    let mut state = GameState::default();
    let active = cave_new(&data, &mut state, 3, 3).unwrap();
    let remembered = cave_new(&data, &mut state, 3, 3).unwrap();
    state.cave = Some(active);
    let mut player = Player {
        cave: Some(remembered),
        grid: MOVED,
        obj_k: Some(Box::default()),
        ..Player::default()
    };
    let live = state.chunk_mut(active).unwrap();
    live.squares[1][1].obj = Some(ObjectId(1));
    live.squares[1][2].obj = Some(ObjectId(3));
    live.objects[1] = Some(Object {
        artifact: Some(ArtifactId(1)),
        next: Some(ObjectId(2)),
        ..item(1, 2, OBSERVED)
    });
    live.objects[2] = Some(Object {
        prev: Some(ObjectId(1)),
        ..item(2, 1, OBSERVED)
    });
    live.objects[3] = Some(Object {
        known: Some(ObjectId(3)),
        ..item(3, 3, MOVED)
    });
    let known = state.chunk_mut(remembered).unwrap();
    known.squares[1][1].obj = Some(ObjectId(3));
    known.objects[3] = Some(item(3, 3, OBSERVED));

    let mut rng = Rng::default();
    rng.rand_value = SEED;
    let mut messages = Messages::default();
    let mut events = EventBus::default();
    let stacks: fn(&Object) -> bool = |obj| obj.number > 1;
    let single: fn(&Object) -> bool = |obj| obj.number == 1;
    let cases = [
        (
            "inactive",
            remembered,
            MOVED,
            stacks,
            [3, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, SEED],
        ),
        (
            "distant-single",
            active,
            MOVED,
            single,
            [3, 2, 0, 0, 0, 1, 0, 1, 1, 0, 2, 0, SEED],
        ),
        (
            "distant-stack",
            active,
            MOVED,
            stacks,
            [2, 1, 2, 0, 0, 1, 0, 0, 0, 0, 0, 0, SEED],
        ),
        (
            "local-stack",
            active,
            OBSERVED,
            stacks,
            [2, 1, 2, 1, 1, 1, 0, 0, 0, 0, 0, 1, DISCOVERY_SEED],
        ),
    ];
    for (label, chunk, player_grid, predicate, expected) in cases {
        player.grid = player_grid;
        square_know_pile(
            &mut data,
            &mut state,
            &mut player,
            &mut rng,
            &mut messages,
            &mut events,
            chunk,
            OBSERVED,
            Some(&predicate),
        );
        report(label, &state, &player, &rng, expected);
    }
    state.chunk_mut(active).unwrap().squares[1][1].mon = -1;
    square_note_spot(
        &mut data,
        &mut state,
        &mut player,
        &mut rng,
        &mut messages,
        &mut events,
        active,
        OBSERVED,
    );
    report(
        "note-spot",
        &state,
        &player,
        &rng,
        [2, 1, 2, 1, 1, 1, 1, 0, 0, 0, 0, 1, DISCOVERY_SEED],
    );
}
