//! The cave fixture of the oracle's driver (`engine/frontend/vec_cave.c:20-230`)
//! in Rust: the map, its legend, flags and traps, the test player and the walk.
//! T4.3 checks the square's predicates on it; T4.4's producers (`vector_cave*.rs`)
//! capture the view and the map along its walk.
#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::repository_root;
use angband::base::bitflag::{flag_has, flag_on};
use angband::base::rand::Rng;
use angband::cave::cave_new;
use angband::cave::square::{square_set_feat, square_set_mon, square_set_trap};
use angband::cave::trap::lookup_trap;
use angband::data::gamedata::{GameData, GameSeeds, GameState};
use angband::game::event::EventBus;
use angband::game::message::Messages;
use angband::list::square_flags::*;
use angband::list::terrain::FEAT_MAX;
use angband::list::trap_flags::{TRF_TRAP, TRF_VISIBLE};
use angband::player::types::{ChunkId, Player, SKILL_DIGGING, SKILL_DISARM_PHYS};
use angband::types::cave::SQUARE_SIZE;
use angband::types::misc::{Loc, TrapKindId, TRF_SIZE};
use angband::types::state::Paths;
use angband::types::trap::Trap;
use std::ffi::{CStr, CString};

/// `room_map` (`vec_cave.c:20-30`).
pub const ROOM_MAP: [&str; 9] = [
    "XXXXXXXXXXXXXXXXX",
    "Xlll#ddd#dddddddX",
    "Xlll+ddd/dddddddX",
    "Xlll#dd,#dd>ddddX",
    "X<dd#ddd#ddrddddX",
    "X#####.##ddbddddX",
    "X......##dddddddX",
    "X########dddddddX",
    "XXXXXXXXXXXXXXXXX",
];

pub const ROOM_ROWS: i32 = 9;
pub const GALLERY_ROW: i32 = ROOM_ROWS;
pub const HEIGHT: i32 = GALLERY_ROW + 2;
pub const WIDTH: i32 = FEAT_MAX + 2;

/// `walk` (`vec_cave.c:39-48`): the test player's grid, light and the
/// `view_yellow_light` option at each step.
pub const WALK: [(Loc, i32, bool); 10] = [
    (Loc { x: 2, y: 2 }, 2, false),
    (Loc { x: 3, y: 2 }, 2, false),
    (Loc { x: 4, y: 2 }, 2, false),
    (Loc { x: 5, y: 2 }, 2, false),
    (Loc { x: 7, y: 2 }, 2, false),
    (Loc { x: 8, y: 2 }, 2, false),
    (Loc { x: 10, y: 2 }, 3, true),
    (Loc { x: 13, y: 3 }, 2, true),
    (Loc { x: 13, y: 3 }, 0, true),
    (Loc { x: 2, y: 2 }, 0, false),
];

pub const PLAYER_DEPTH: i16 = 1;
pub const PLAYER_LIGHT: i32 = 2;
pub const PLAYER_DIGGING: i32 = 50;
pub const PLAYER_DISARM: i32 = 50;

/// `legend` (`vec_cave.c:57-72`): a glyph, its feature, and whether its
/// grids are room grids and glow.
pub const LEGEND: [(char, i32, bool, bool); 12] = [
    ('X', angband::list::terrain::FEAT_PERM, false, false),
    ('#', angband::list::terrain::FEAT_GRANITE, false, false),
    ('.', angband::list::terrain::FEAT_FLOOR, false, false),
    ('d', angband::list::terrain::FEAT_FLOOR, true, false),
    ('l', angband::list::terrain::FEAT_FLOOR, true, true),
    ('+', angband::list::terrain::FEAT_CLOSED, false, false),
    ('/', angband::list::terrain::FEAT_OPEN, false, false),
    ('b', angband::list::terrain::FEAT_BROKEN, false, false),
    (',', angband::list::terrain::FEAT_PASS_RUBBLE, false, false),
    ('r', angband::list::terrain::FEAT_RUBBLE, false, false),
    ('<', angband::list::terrain::FEAT_LESS, false, false),
    ('>', angband::list::terrain::FEAT_MORE, false, false),
];

/// `fixture_traps` (`vec_cave.c:77-91`).
pub const FIXTURE_TRAPS: [(Loc, &CStr, u8, u8, bool); 7] = [
    (Loc { x: 4, y: 2 }, c"door lock", 3, 0, false),
    (Loc { x: 6, y: 3 }, c"pit", 5, 0, false),
    (Loc { x: 10, y: 3 }, c"pit", 5, 0, true),
    (Loc { x: 10, y: 4 }, c"pit", 5, 6, true),
    (Loc { x: 13, y: 5 }, c"glyph of warding", 0, 0, true),
    (Loc { x: 14, y: 5 }, c"decoy", 0, 0, true),
    (Loc { x: 15, y: 5 }, c"web", 0, 0, true),
];

/// `fixture_flags` (`vec_cave.c:93-111`): a grid, its flag and the flag's
/// name in the vector.
pub const FIXTURE_FLAGS: [(Loc, i32, &str); 13] = [
    (Loc { x: 2, y: 2 }, SQUARE_MARK, "MARK"),
    (Loc { x: 2, y: 3 }, SQUARE_DTRAP, "DTRAP"),
    (Loc { x: 3, y: 3 }, SQUARE_DTRAP, "DTRAP"),
    (Loc { x: 9, y: 3 }, SQUARE_VAULT, "VAULT"),
    (Loc { x: 9, y: 4 }, SQUARE_MON_RESTRICT, "MON_RESTRICT"),
    (Loc { x: 11, y: 4 }, SQUARE_NO_MAP, "NO_MAP"),
    (Loc { x: 13, y: 4 }, SQUARE_NO_ESP, "NO_ESP"),
    (Loc { x: 14, y: 4 }, SQUARE_NO_TELEPORT, "NO_TELEPORT"),
    (Loc { x: 15, y: 4 }, SQUARE_NO_STAIRS, "NO_STAIRS"),
    (Loc { x: 2, y: 4 }, SQUARE_PROJECT, "PROJECT"),
    (Loc { x: 4, y: 1 }, SQUARE_WALL_INNER, "WALL_INNER"),
    (Loc { x: 4, y: 3 }, SQUARE_WALL_OUTER, "WALL_OUTER"),
    (Loc { x: 4, y: 4 }, SQUARE_WALL_SOLID, "WALL_SOLID"),
];

/// `pairs` (`vec_cave.c:113-128`): the named grid pairs of `vec-distance`.
pub const PAIRS: [(&str, Loc, Loc); 10] = [
    ("same-grid", Loc { x: 2, y: 2 }, Loc { x: 2, y: 2 }),
    ("closed-entrance", Loc { x: 2, y: 2 }, Loc { x: 7, y: 2 }),
    ("reverse-entrance", Loc { x: 7, y: 2 }, Loc { x: 2, y: 2 }),
    ("open-entrance", Loc { x: 7, y: 2 }, Loc { x: 10, y: 2 }),
    ("diagonal-corner", Loc { x: 3, y: 3 }, Loc { x: 5, y: 1 }),
    ("out-of-line", Loc { x: 2, y: 6 }, Loc { x: 13, y: 3 }),
    ("westward", Loc { x: 13, y: 3 }, Loc { x: 10, y: 4 }),
    (
        "permanent-boundary",
        Loc { x: 2, y: 2 },
        Loc { x: 16, y: 0 },
    ),
    ("rubble-detour", Loc { x: 10, y: 4 }, Loc { x: 12, y: 4 }),
    (
        "isolated-gallery",
        Loc { x: 10, y: 3 },
        Loc {
            x: 10,
            y: GALLERY_ROW,
        },
    ),
];

/// The oracle's pin, which every cave vector's `build` names.
pub const PIN: &str = "c14fa18b0c94c29904ce834f243a5d2af1152935";

/// The game of `capture_fixture` (`vec_cave.c:651-689`): the loaded data, the
/// two chunks (`known` is `player->cave`, `actual` is `cave`), the actor and
/// the parts the cave functions take.
pub struct Fixture {
    pub data: GameData,
    pub state: GameState,
    pub player: Player,
    pub messages: Messages,
    pub event_bus: EventBus,
    pub rng: Rng,
    pub known: ChunkId,
    pub actual: ChunkId,
}

/// The cave vectors of the reference, by name (`vec-<name>.json`), checked to
/// name the pin.
pub fn vector(name: &str) -> angband_parity::reference::VectorFile {
    let path = repository_root()
        .join("parity/reference/cave")
        .join(format!("vec-{name}.json"));
    let vector = angband_parity::reference::VectorFile::load(&path).unwrap();
    assert_eq!(vector.name, format!("vec-{name}"));
    assert_eq!(
        angband_parity::reference::build_engine_pin(&vector.value).unwrap(),
        PIN
    );
    vector
}

impl Fixture {
    /// `capture_fixture` (`vec_cave.c:651-689`): the chunks and the actor,
    /// then `fixture_setup` (`vec_cave.c:180-230`). The commands run before
    /// a dungeon exists (`character_dungeon` is false), so `square_set_feat`
    /// keeps the generation's wall flags off and does not maintain the map.
    pub fn new() -> Self {
        let root = repository_root();
        let user = std::env::temp_dir().join("angband-parity-cave-fixture-user");
        std::fs::create_dir_all(&user).unwrap();
        let paths = Paths {
            gamedata: CString::new(
                root.join("engine/angband/lib/gamedata")
                    .as_os_str()
                    .as_encoded_bytes(),
            )
            .unwrap(),
            user: CString::new(user.as_os_str().as_encoded_bytes()).unwrap(),
            ..Paths::default()
        };
        let (data, mut state) = GameData::load(
            &paths,
            GameSeeds {
                flavor: 1,
                randart: 0,
            },
        )
        .expect("data initialization");
        assert!(!state.character_dungeon);
        let known = cave_new(&data, &mut state, HEIGHT, WIDTH).unwrap();
        let actual = cave_new(&data, &mut state, HEIGHT, WIDTH).unwrap();
        /* struct player actor = {0}; with its upkeep, timed effects and one
         * weapon slot (vec_cave.c:657-660) */
        let mut state_skills = [0; angband::player::types::SKILL_MAX];
        state_skills[SKILL_DIGGING] = PLAYER_DIGGING;
        state_skills[SKILL_DISARM_PHYS] = PLAYER_DISARM;
        let player = Player {
            timed: vec![0; angband::list::player_timed::TMD_MAX as usize],
            state: angband::player::types::PlayerState {
                cur_light: PLAYER_LIGHT,
                skills: state_skills,
                ..angband::player::types::PlayerState::default()
            },
            body: angband::player::types::PlayerBody {
                count: 1,
                ..angband::player::types::PlayerBody::default()
            },
            depth: PLAYER_DEPTH,
            cave: Some(known),
            ..Player::default()
        };
        state.cave = Some(actual);
        for chunk in [known, actual] {
            state.chunk_mut(chunk).unwrap().depth = i32::from(PLAYER_DEPTH);
        }
        // The game's message buffer, as the oracle's has it when the command runs.
        let mut messages = Messages::default();
        angband::game::message::messages_init(&mut messages);
        let mut fixture = Self {
            data,
            state,
            player,
            messages,
            event_bus: EventBus::default(),
            rng: Rng::default(),
            known,
            actual,
        };
        fixture.setup();
        fixture
    }

    /// The level in play.
    pub fn cave(
        &self,
    ) -> &angband::types::cave::Chunk<angband::obj::types::Object, angband::mon::types::Monster>
    {
        self.state.chunk(self.actual).unwrap()
    }

    /// The player's knowledge of the level in play.
    pub fn player_cave(
        &self,
    ) -> &angband::types::cave::Chunk<angband::obj::types::Object, angband::mon::types::Monster>
    {
        self.state.chunk(self.known).unwrap()
    }

    /// `fixture_setup` (`vec_cave.c:180-230`).
    fn setup(&mut self) {
        let Self {
            data,
            state,
            player,
            rng,
            messages,
            event_bus,
            ..
        } = self;
        for y in 0..HEIGHT {
            let row_width = if y < ROOM_ROWS {
                ROOM_MAP[y as usize].len()
            } else {
                0
            };
            for x in 0..WIDTH {
                let grid = Loc { x, y };
                let mut feat = angband::list::terrain::FEAT_PERM;
                if y == GALLERY_ROW && x > 0 && x <= FEAT_MAX {
                    feat = x - 1;
                } else if (x as usize) < row_width {
                    let entry = LEGEND
                        .iter()
                        .find(|entry| {
                            entry.0 == ROOM_MAP[y as usize].chars().nth(x as usize).unwrap()
                        })
                        .expect("a legend entry for the glyph");
                    feat = entry.1;
                    let info = &mut state.chunk_mut(self.actual).unwrap().squares[y as usize]
                        [x as usize]
                        .info;
                    if entry.2 {
                        flag_on(info, SQUARE_SIZE, SQUARE_ROOM);
                    }
                    if entry.3 {
                        flag_on(info, SQUARE_SIZE, SQUARE_GLOW);
                    }
                }
                square_set_feat(
                    data,
                    player,
                    rng,
                    messages,
                    event_bus,
                    state,
                    self.actual,
                    grid,
                    feat,
                );
            }
        }
        for &(grid, flag, _) in &FIXTURE_FLAGS {
            flag_on(
                &mut state.chunk_mut(self.actual).unwrap().squares[grid.y as usize]
                    [grid.x as usize]
                    .info,
                SQUARE_SIZE,
                flag,
            );
        }
        for &(grid, kind_name, power, timeout, visible) in &FIXTURE_TRAPS {
            let kind = lookup_trap(data, Some(kind_name)).expect("a trap kind");
            let mut trap = Trap {
                t_idx: kind.tidx as u8,
                kind: Some(TrapKindId(kind.tidx as u16)),
                next: None,
                grid,
                power,
                timeout,
                flags: kind.flags,
            };
            if visible {
                flag_on(&mut trap.flags, TRF_SIZE, TRF_VISIBLE);
            }
            let invisible_player_trap = !visible && flag_has(&trap.flags, TRF_SIZE, TRF_TRAP);
            let chunk = state.chunk_mut(self.actual).unwrap();
            square_set_trap(chunk, grid, Some(Box::new(trap)));
            flag_on(
                &mut chunk.squares[grid.y as usize][grid.x as usize].info,
                SQUARE_SIZE,
                SQUARE_TRAP,
            );
            if invisible_player_trap {
                flag_on(
                    &mut chunk.squares[grid.y as usize][grid.x as usize].info,
                    SQUARE_SIZE,
                    SQUARE_INVIS,
                );
            }
            if kind_name == c"decoy" {
                chunk.decoy = grid;
            }
        }
        player.grid = WALK[0].0;
        square_set_mon(state.chunk_mut(self.actual).unwrap(), player.grid, -1);
    }
}
