use std::ffi::CString;

use angband::base::bitflag::{flag_off, flag_on};
use angband::base::rand::Rng;
use angband::base::types::loc;
use angband::cave::cave_new;
use angband::cave::square::square_set_feat;
use angband::data::gamedata::{GameData, GameSeeds, GameState};
use angband::game::event::EventBus;
use angband::game::message::Messages;
use angband::game::paths::Paths;
use angband::list::mon_temp_flags::{MFLAG_CAMOUFLAGE, MFLAG_VIEW, MFLAG_VISIBLE};
use angband::list::player_timed::TMD_IMAGE;
use angband::list::square_flags::SQUARE_SEEN;
use angband::list::terrain::{FEAT_FLOOR, FEAT_GRANITE};
use angband::mon::types::{Monster, MFLAG_SIZE};
use angband::player::types::{ChunkId, Player, TMD_MAX};
use angband::rules::target::{
    target_fix, target_get, target_get_monster, target_is_set, target_okay, target_release,
    target_set_location, target_set_monster, target_sighted,
};
use angband::types::cave::SQUARE_SIZE;
use angband::types::misc::{Loc, MonsterRaceId};
use angband::types::state::Ui;
use angband::types::target::Target;

mod common;

struct Panel(bool);

impl Ui for Panel {
    fn panel_contains(&mut self, _y: u32, _x: u32) -> bool {
        self.0
    }
}

struct Level {
    data: GameData,
    state: GameState,
    player: Player,
    id: ChunkId,
    target: Target,
    panel: Panel,
    rng: Rng,
    messages: Messages,
    events: EventBus,
}

impl Level {
    fn set_feature(&mut self, grid: Loc, feature: i32) {
        square_set_feat(
            &mut self.data,
            &mut self.player,
            &mut self.rng,
            &mut self.messages,
            &mut self.events,
            &mut self.state,
            self.id,
            grid,
            feature,
        );
    }

    fn set_monster_target(&mut self, select: bool) -> bool {
        let monster = self.state.chunk(self.id).unwrap().monsters[1].as_ref();
        target_set_monster(
            &self.data,
            &self.player,
            &self.state,
            self.id,
            &mut self.target,
            if select { monster } else { None },
        )
    }

    fn monster_mut(&mut self) -> &mut Monster {
        self.state.chunk_mut(self.id).unwrap().monsters[1]
            .as_mut()
            .unwrap()
    }

    fn point_target(&mut self, grid: Loc) {
        target_set_location(
            self.state.chunk(self.id).unwrap(),
            &mut self.target,
            grid.y,
            grid.x,
        );
    }

    fn record(&mut self, scenario: &str, operation: bool) -> String {
        let okay = target_okay(
            &self.data,
            &self.player,
            &self.state,
            self.id,
            &mut self.target,
        );
        let sighted = target_sighted(
            &self.data,
            &self.player,
            &self.state,
            self.id,
            &mut self.target,
            &mut self.panel,
        );
        let mut grid = Loc::default();
        target_get(&self.target, Some(&mut grid));
        let selected = target_get_monster(self.state.chunk(self.id).unwrap(), &self.target);
        format!(
            "{scenario}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            u8::from(operation),
            u8::from(target_is_set(&self.target)),
            u8::from(okay),
            u8::from(sighted),
            grid.x,
            grid.y,
            selected.map_or(0, |monster| monster.midx),
        )
    }
}

#[test]
fn live_targeting_matches_pinned_c() {
    let user = common::TempDir::new("m6-level-targeting");
    let paths = Paths {
        gamedata: CString::new(
            common::repository_root()
                .join("engine/angband/lib/gamedata")
                .as_os_str()
                .as_encoded_bytes(),
        )
        .unwrap(),
        user: CString::new(user.path().as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let (data, mut state) = GameData::load(&paths, GameSeeds::default()).unwrap();
    let id = cave_new(&data, &mut state, 9, 11).unwrap();
    let mut level = Level {
        data,
        state,
        player: Player {
            grid: loc(3, 3),
            timed: vec![0; TMD_MAX],
            ..Player::default()
        },
        id,
        target: Target::default(),
        panel: Panel(true),
        rng: Rng::default(),
        messages: Messages::default(),
        events: EventBus::default(),
    };

    for y in 0..9 {
        for x in 0..11 {
            level.set_feature(loc(x, y), FEAT_FLOOR);
        }
    }
    let origin = loc(6, 3);
    let mut monster = Monster {
        midx: 1,
        race: Some(MonsterRaceId(1)),
        grid: origin,
        ..Monster::default()
    };
    flag_on(&mut monster.mflag, MFLAG_SIZE, MFLAG_VISIBLE);
    flag_on(&mut monster.mflag, MFLAG_SIZE, MFLAG_VIEW);
    level.state.chunk_mut(id).unwrap().monsters[1] = Some(monster);
    let mut rows = include_str!("fixtures/level-targeting.tsv").lines().skip(1);
    let mut check = |level: &mut Level, scenario, operation| {
        let expected = rows.next().expect("a target oracle row");
        assert_eq!(level.record(scenario, operation), expected);
    };

    check(&mut level, "initial", false);
    let selected = level.set_monster_target(true);
    check(&mut level, "visible", selected);
    level.monster_mut().grid = loc(7, 4);
    check(&mut level, "moved", false);
    level.panel.0 = false;
    check(&mut level, "outside_panel", false);
    level.panel.0 = true;
    flag_off(&mut level.monster_mut().mflag, MFLAG_SIZE, MFLAG_VISIBLE);
    check(&mut level, "lost_visibility", false);
    flag_on(&mut level.monster_mut().mflag, MFLAG_SIZE, MFLAG_VISIBLE);
    flag_on(&mut level.monster_mut().mflag, MFLAG_SIZE, MFLAG_CAMOUFLAGE);
    let selected = level.set_monster_target(true);
    check(&mut level, "camouflage", selected);
    flag_off(&mut level.monster_mut().mflag, MFLAG_SIZE, MFLAG_CAMOUFLAGE);
    level.player.timed[TMD_IMAGE as usize] = 1;
    let selected = level.set_monster_target(true);
    check(&mut level, "hallucinating", selected);
    level.player.timed[TMD_IMAGE as usize] = 0;
    level.monster_mut().grid = origin;
    level.set_feature(loc(5, 3), FEAT_GRANITE);
    let selected = level.set_monster_target(true);
    check(&mut level, "wall", selected);
    level.set_feature(loc(5, 3), FEAT_FLOOR);
    let selected = level.set_monster_target(true);
    check(&mut level, "visible_again", selected);
    target_fix(&mut level.target);
    let selected = level.set_monster_target(false);
    check(&mut level, "fixed_clear", selected);
    flag_off(&mut level.monster_mut().mflag, MFLAG_SIZE, MFLAG_VIEW);
    target_release(level.state.chunk(id).unwrap(), &mut level.target);
    check(&mut level, "released_lost_view", false);
    level.point_target(loc(4, 2));
    check(&mut level, "point_unseen", false);
    let square = &mut level.state.chunk_mut(id).unwrap().squares[2][4];
    flag_on(&mut square.info, SQUARE_SIZE, SQUARE_SEEN);
    check(&mut level, "point_seen", false);
    level.panel.0 = false;
    check(&mut level, "point_outside_panel", false);
    level.point_target(loc(0, 0));
    check(&mut level, "point_edge", false);
    level.point_target(loc(4, 2));
    let selected = level.set_monster_target(false);
    check(&mut level, "clear_point", selected);
    assert!(rows.next().is_none());
}
