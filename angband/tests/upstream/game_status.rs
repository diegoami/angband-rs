//! Terrain and trap status cases from the pinned `src/tests/game/status.c`.

use std::{
    ffi::{CStr, CString},
    path::PathBuf,
};

use angband::base::{
    bitflag::{flag_off, flag_on},
    rand::Rng,
};
use angband::cave::{
    cave_new,
    map::{map_info, square_note_spot},
    square::{
        square_forget, square_isknown, square_isseen, square_memorize, square_set_feat, square_trap,
    },
    trap::{lookup_trap, square_memorize_traps, square_remove_all_traps},
    view::update_view,
};
use angband::data::gamedata::GameSeeds;
use angband::list::{
    player_timed::{TMD_BLIND, TMD_COUNT},
    square_flags::{SQUARE_SEEN, SQUARE_TRAP},
    terrain::{FEAT_FLOOR, FEAT_LAVA, FEAT_MORE, FEAT_PERM, FEAT_SECRET},
    trap_flags::TRF_VISIBLE,
};
use angband::player::types::{ChunkId, Player};
use angband::types::{
    cave::{GridData, GridLightLevel, Square, SQUARE_SIZE},
    misc::{Loc, TrapKindId, TRF_SIZE},
    state::{EventBus, GameData, GameState, Messages, Paths},
    trap::Trap,
};
use angband::ui::display::terrain_status;

const GRID: Loc = Loc { x: 4, y: 4 };

struct Arena {
    data: GameData,
    state: GameState,
    player: Player,
    live: ChunkId,
    known: ChunkId,
    rng: Rng,
    messages: Messages,
    events: EventBus,
}

impl Arena {
    fn new() -> Self {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../engine/angband/lib/gamedata");
        let paths = Paths {
            gamedata: CString::new(path.as_os_str().as_encoded_bytes()).unwrap(),
            ..Paths::default()
        };
        let (data, _) = GameData::load(&paths, GameSeeds::default()).unwrap();
        let mut state = GameState::default();
        let live = cave_new(&data, &mut state, 10, 10).unwrap();
        let known = cave_new(&data, &mut state, 10, 10).unwrap();
        state.cave = Some(live);
        let mut arena = Self {
            data,
            state,
            player: Player {
                grid: GRID,
                depth: 1,
                cave: Some(known),
                timed: vec![0; TMD_COUNT],
                ..Player::default()
            },
            live,
            known,
            rng: Rng::default(),
            messages: Messages::default(),
            events: EventBus::default(),
        };
        for id in [live, known] {
            arena.state.chunk_mut(id).unwrap().depth = 1;
        }
        for y in 0..10 {
            for x in 0..10 {
                let feature = if [0, 9].contains(&x) || [0, 9].contains(&y) {
                    FEAT_PERM
                } else {
                    FEAT_FLOOR
                };
                arena.set_feature(live, Loc { x, y }, feature);
            }
        }
        arena.set_feature(live, GRID, FEAT_MORE);
        arena.player.state.cur_light = 2;
        arena
    }

    fn set_feature(&mut self, chunk: ChunkId, grid: Loc, feature: i32) {
        square_set_feat(
            &mut self.data,
            &mut self.player,
            &mut self.rng,
            &mut self.messages,
            &mut self.events,
            &mut self.state,
            chunk,
            grid,
            feature,
        );
    }

    fn square(&mut self) -> &mut Square {
        &mut self.state.chunk_mut(self.live).unwrap().squares[GRID.y as usize][GRID.x as usize]
    }

    fn see(&mut self) {
        update_view(
            &mut self.data,
            &mut self.state,
            &mut self.rng,
            &mut self.messages,
            &mut self.events,
            self.live,
            &mut self.player,
        );
    }

    fn blind(&mut self) {
        self.player.timed[TMD_BLIND as usize] = 1;
    }

    fn remember_terrain(&mut self) {
        square_memorize(&mut self.state, &self.player, self.live, GRID);
    }

    fn forget_terrain(&mut self) {
        square_forget(&mut self.state, &self.player, self.live, GRID);
    }

    fn assert_visibility(&self, seen: bool, known: bool) {
        assert_eq!(
            square_isseen(self.state.chunk(self.live).unwrap(), GRID),
            seen
        );
        assert_eq!(
            square_isknown(&self.state, &self.player, self.live, GRID),
            known
        );
    }

    fn assert_status(&self, name: &CStr, attr: u8) {
        let (actual_name, actual_attr) = terrain_status(&self.data, &self.state, &self.player);
        assert_eq!((actual_name.as_c_str(), actual_attr), (name, attr));
    }

    fn put_pit(&mut self, visible: bool, timeout: u8) -> TrapKindId {
        // Supply the placed record. Trap selection and placement are M7 work.
        let pit = lookup_trap(&self.data, Some(c"pit")).unwrap();
        let id = TrapKindId(pit.tidx as u16);
        let mut flags = pit.flags;
        if visible {
            flag_on(&mut flags, TRF_SIZE, TRF_VISIBLE);
        }
        let square = self.square();
        square.trap = Some(Box::new(Trap {
            t_idx: id.0 as u8,
            kind: Some(id),
            next: None,
            grid: GRID,
            power: 0,
            timeout,
            flags,
        }));
        flag_on(&mut square.info, SQUARE_SIZE, SQUARE_TRAP);
        square_memorize_traps(
            &mut self.state,
            &mut self.player,
            &mut self.events,
            self.live,
            GRID,
        );
        id
    }

    fn trap(&self, chunk: ChunkId) -> Option<&Trap> {
        square_trap(self.state.chunk(chunk).unwrap(), GRID)
    }

    fn assert_known_pit(&mut self, id: TrapKindId) {
        let mut grid = GridData {
            m_idx: 0,
            f_idx: 0,
            first_kind: None,
            trap: None,
            multiple_objects: false,
            unseen_object: false,
            unseen_money: false,
            lighting: GridLightLevel::LIGHTING_LOS,
            in_view: false,
            is_player: false,
            hallucinate: false,
        };
        map_info(
            &self.data,
            &mut self.state,
            &self.player,
            &mut self.rng,
            GRID,
            &mut grid,
        );
        assert!(!grid.in_view);
        assert_eq!(grid.trap.unwrap().kind, Some(id));
        self.assert_status(c"Pit ", 2);
    }
}

// Text (including padding) and colours were extracted from the C terminal.
#[test]
fn seen_terrain_changes_with_the_live_square() {
    let mut arena = Arena::new();
    arena.see();
    arena.assert_visibility(true, true);
    arena.assert_status(c"Down staircase ", 1);
    arena.set_feature(arena.live, GRID, FEAT_LAVA);
    square_note_spot(
        &mut arena.data,
        &mut arena.state,
        &mut arena.player,
        &mut arena.rng,
        &mut arena.messages,
        &mut arena.events,
        arena.live,
        GRID,
    );
    arena.assert_status(c"Lava ", 4);
}

#[test]
fn blindness_hides_an_unremembered_square() {
    let mut arena = Arena::new();
    arena.blind();
    arena.see();
    arena.assert_visibility(false, false);
    arena.assert_status(c"Unknown grid ", 1);
}

#[test]
fn darkness_hides_an_unremembered_square() {
    let mut arena = Arena::new();
    arena.player.state.cur_light = 0;
    arena.see();
    arena.assert_visibility(false, false);
    arena.assert_status(c"Unknown grid ", 1);
}

#[test]
fn unlit_terrain_uses_the_remembered_feature() {
    let mut arena = Arena::new();
    arena.remember_terrain();
    arena.set_feature(arena.live, GRID, FEAT_FLOOR);
    arena.player.state.cur_light = 0;
    arena.see();
    arena.assert_visibility(false, true);
    arena.assert_status(c"Down staircase ", 1);
}

#[test]
fn remembered_secret_door_displays_as_granite() {
    let mut arena = Arena::new();
    arena.set_feature(arena.known, GRID, FEAT_SECRET);
    arena.assert_status(c"Granite wall ", 9);
}

#[test]
fn hidden_trap_does_not_replace_terrain() {
    let mut arena = Arena::new();
    arena.set_feature(arena.live, GRID, FEAT_FLOOR);
    arena.remember_terrain();
    arena.blind();
    arena.player.state.cur_light = 0;
    arena.see();
    arena.put_pit(false, 0);
    assert!(arena.trap(arena.live).is_some());
    assert!(arena.trap(arena.known).is_none());
    arena.assert_status(c"Open floor ", 1);
}

#[test]
fn remembered_trap_survives_darkness_forgetting_and_unseen_removal() {
    let mut arena = Arena::new();
    arena.set_feature(arena.live, GRID, FEAT_FLOOR);
    arena.remember_terrain();
    let pit = arena.put_pit(true, 0);
    assert!(arena.trap(arena.known).is_some());
    arena.assert_status(c"Pit ", 2);
    arena.blind();
    arena.see();
    arena.assert_known_pit(pit);
    arena.player.timed[TMD_BLIND as usize] = 0;
    arena.player.state.cur_light = 0;
    arena.see();
    arena.assert_known_pit(pit);
    arena.forget_terrain();
    arena.assert_known_pit(pit);
    flag_off(&mut arena.square().info, SQUARE_SIZE, SQUARE_SEEN);
    square_remove_all_traps(
        &mut arena.state,
        &mut arena.player,
        &mut arena.events,
        arena.live,
        GRID,
    );
    arena.assert_known_pit(pit);
}

#[test]
fn disabled_remembered_trap_does_not_replace_terrain() {
    let mut arena = Arena::new();
    arena.set_feature(arena.live, GRID, FEAT_FLOOR);
    arena.remember_terrain();
    arena.put_pit(true, 50);
    assert_eq!(arena.trap(arena.known).unwrap().timeout, 50);
    arena.assert_status(c"Open floor ", 1);
}
