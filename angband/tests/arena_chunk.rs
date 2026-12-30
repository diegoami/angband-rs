use angband::base::bitflag::{flag_has, flag_on};
use angband::base::types::loc;
use angband::cave::cave_new;
use angband::gen::cave::arena_gen;
use angband::list::mon_timed::MON_TMD_SLEEP;
use angband::list::square_flags::SQUARE_GLOW;
use angband::list::terrain::{FEAT_FLOOR, FEAT_MAX, FEAT_PERM};
use angband::list::terrain_flags::{TF_BRIGHT, TF_TRAP};
use angband::mon::types::{Monster, MonsterGroupType::PRIMARY_GROUP};
use angband::player::types::Player;
use angband::types::cave::{Feature, SQUARE_SIZE, TF_SIZE};
use angband::types::misc::{MonsterId, MonsterRaceId, ObjectId};
use angband::types::state::{CommandQueue, EventBus, GameData, GameState, Messages, Rng};
use std::io::Write;

#[test]
fn arena_chunks_match_the_pinned_generator() {
    let mut actual = Vec::new();
    let mut data = GameData {
        features: vec![Feature::default(); FEAT_MAX as usize],
        ..GameData::default()
    };
    data.constants.level_monster_max = 12;
    flag_on(
        &mut data.features[FEAT_FLOOR as usize].flags,
        TF_SIZE,
        TF_TRAP,
    );
    flag_on(
        &mut data.features[FEAT_PERM as usize].flags,
        TF_SIZE,
        TF_BRIGHT,
    );

    for (height, width, depth, slot, in_dungeon) in [
        (6, 6, 7, 1, false),
        (4, 8, 24, 5, true),
        (7, 5, 2, 11, false),
    ] {
        let mut game = GameState {
            character_dungeon: in_dungeon,
            turn: 348,
            ..GameState::default()
        };
        let active = cave_new(&data, &mut game, 5, 5).unwrap();
        game.cave = Some(active);
        let mut player = Player {
            depth,
            ..Player::default()
        };
        let target = MonsterId(slot);
        let mut opponent = Monster {
            race: Some(MonsterRaceId(0)),
            grid: loc(2, 3),
            midx: i32::from(slot),
            hp: 25,
            maxhp: 33,
            mspeed: 117,
            energy: 19,
            cdis: 21,
            held_obj: Some(ObjectId(1)),
            ..Monster::default()
        };
        opponent.m_timed[MON_TMD_SLEEP as usize] = 4;
        opponent.group_info[PRIMARY_GROUP as usize].index = 7;
        let initial_chunk = game.chunk_mut(active).unwrap();
        initial_chunk.monsters[slot as usize] = Some(opponent.clone());
        initial_chunk.mon_max = slot as u16 + 1;
        initial_chunk.mon_cnt = 1;
        player.upkeep.health_who = Some(target);
        player.upkeep.create_down_stair = true;
        player.upkeep.create_up_stair = true;

        let mut rng = Rng::default();
        let mut messages = Messages::default();
        let mut commands = CommandQueue::default();
        let mut events = EventBus::default();
        let arena = arena_gen(
            &mut data,
            &mut game,
            &mut player,
            &mut rng,
            &mut messages,
            &mut commands,
            &mut events,
            height,
            width,
        )
        .unwrap();
        assert_eq!(game.cave, Some(active));
        let old = game.chunk(active).unwrap().monsters[slot as usize]
            .as_ref()
            .unwrap();
        assert_eq!(old, &opponent);
        let chunk = game.chunk(arena).unwrap();
        let copy = chunk.monsters[slot as usize].as_ref().unwrap();
        let group_info = copy.group_info[PRIMARY_GROUP as usize];
        let group = chunk.monster_groups[group_info.index as usize]
            .as_ref()
            .unwrap();

        writeln!(
            actual,
            "A\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            chunk.name.as_deref().unwrap(),
            chunk.height,
            chunk.width,
            chunk.depth,
            chunk.turn,
            chunk.mon_max,
            chunk.mon_cnt,
            chunk.feat_count[FEAT_FLOOR as usize],
            chunk.feat_count[FEAT_PERM as usize],
        )
        .unwrap();
        writeln!(
            actual,
            "P\t{}\t{}\t{}\t{}\t{}",
            player.grid.x,
            player.grid.y,
            u8::from(player.upkeep.health_who == Some(target)),
            u8::from(player.upkeep.create_down_stair),
            u8::from(player.upkeep.create_up_stair),
        )
        .unwrap();
        writeln!(
            actual,
            "M\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            copy.midx,
            copy.grid.x,
            copy.grid.y,
            copy.hp,
            copy.maxhp,
            copy.mspeed,
            copy.energy,
            copy.cdis,
            copy.m_timed[MON_TMD_SLEEP as usize],
            u8::from(copy.held_obj.is_some()),
        )
        .unwrap();
        writeln!(
            actual,
            "G\t{}\t{}\t{}\t{}",
            group.index, group.leader, group.member_list[0].0, group_info.role as i32,
        )
        .unwrap();
        writeln!(
            actual,
            "O\t{}\t{}\t{}\t{}",
            old.grid.x,
            old.grid.y,
            old.group_info[PRIMARY_GROUP as usize].index,
            u8::from(old.held_obj == Some(ObjectId(1))),
        )
        .unwrap();
        for (y, row) in chunk.squares.iter().enumerate() {
            for (x, sq) in row.iter().enumerate() {
                writeln!(
                    actual,
                    "S\t{x}\t{y}\t{}\t{}\t{}",
                    sq.feat,
                    sq.mon,
                    u8::from(flag_has(&sq.info, SQUARE_SIZE, SQUARE_GLOW)),
                )
                .unwrap();
            }
        }
        assert_eq!(group.member_list, [target]);
    }
    let expected = include_str!("../../parity/tests/fixtures/arena-chunk.tsv");
    assert_eq!(std::str::from_utf8(&actual).unwrap(), expected);
}
