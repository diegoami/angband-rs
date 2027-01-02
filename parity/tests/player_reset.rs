//! Numeric lifecycle and ownership checks against the pinned C player reset.

use std::ffi::CString;

use angband::base::bitflag::flag_has;
use angband::cave::cave_new;
use angband::data::gamedata::GameSeeds;
use angband::list::mon_race_flags::RF_UNIQUE;
use angband::list::options::OPT_BIRTH_AI_LEARN;
use angband::list::player_timed::TMD_FAST;
use angband::mon::types::RF_SIZE;
use angband::obj::util::{mark_artifact_created, mark_artifact_everseen, mark_artifact_seen};
use angband::player::birth::player_init;
use angband::player::types::{Player, PlayerClassId, PlayerRaceId};
use angband::types::state::{EventBus, GameData, Paths};

mod common;
use common::{repository_root, TempDir};

#[test]
fn reset_matches_the_pinned_per_life_state() {
    let source = repository_root().join("engine/angband/lib/gamedata");
    let user = TempDir::new("m6-player-reset");
    let paths = Paths {
        gamedata: CString::new(source.as_os_str().as_encoded_bytes()).unwrap(),
        user: CString::new(user.path().as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let (mut data, mut game) = GameData::load(&paths, GameSeeds::default()).unwrap();
    let mut player = Player::default();
    let mut events = EventBus::default();
    player_init(&mut data, &mut game, &mut events, &mut player);

    let active = cave_new(&data, &mut game, 4, 4).unwrap();
    let remembered = cave_new(&data, &mut game, 3, 3).unwrap();
    game.cave = Some(active);
    player.cave = Some(remembered);
    player.opts.opt[OPT_BIRTH_AI_LEARN as usize] = true;
    player.lev = 21;
    player.upkeep.total_weight = 90;
    player.timed[TMD_FAST as usize] = 15;
    player.history = Some(c"old profile".to_owned());
    player.quests[0].cur_num = 7;

    data.object_kinds.records[1].tried = true;
    data.object_kinds.records[1].aware = true;
    data.object_kinds.records[1].everseen = true;
    let artifact = Some(&data.artifacts.records[1]);
    let artifact_id = data.artifacts.records[1].aidx as usize;
    mark_artifact_created(&mut game.artifact_upkeep, artifact, true);
    mark_artifact_seen(&mut game.artifact_upkeep, artifact, true);
    mark_artifact_everseen(&mut game.artifact_upkeep, artifact, true);
    let unique_race =
        |race: &angband::mon::types::MonsterRace| flag_has(&race.flags, RF_SIZE, RF_UNIQUE);
    let [ordinary, unique] = [false, true].map(|wanted| {
        data.monsters
            .records
            .iter()
            .enumerate()
            .skip(1)
            .find(|(_, race)| unique_race(race) == wanted)
            .unwrap()
            .0
    });
    for index in [ordinary, unique] {
        data.monsters.records[index].cur_num = 5;
        data.monsters.records[index].max_num = 3;
    }
    let lore_id = data.monsters.records[ordinary].ridx as usize;
    game.lore.records[lore_id].pkills = 4;
    game.lore.records[lore_id].thefts = 6;
    game.lore.records[lore_id].tkills = 9;
    game.turn = 450;
    player_init(&mut data, &mut game, &mut events, &mut player);

    assert_eq!(
        (
            player.lev,
            player.upkeep.total_weight,
            player.timed[TMD_FAST as usize],
            player.opts.opt[OPT_BIRTH_AI_LEARN as usize],
            game.turn,
            player.cave,
            player.history
        ),
        (0, 0, 0, true, 1, None, None),
    );
    assert_eq!(game.cave, Some(active));
    assert!(game.chunk(active).is_some());
    assert!(game.chunk(remembered).is_none());
    let kind = &data.object_kinds.records[1];
    assert_eq!(
        (kind.tried, kind.aware, kind.everseen),
        (false, false, true)
    );
    let artifact = &game.artifact_upkeep[artifact_id];
    assert_eq!(
        (artifact.created, artifact.seen, artifact.everseen),
        (false, false, true)
    );
    let ordinary = &data.monsters.records[ordinary];
    let unique = &data.monsters.records[unique];
    assert_eq!(
        (
            ordinary.cur_num,
            ordinary.max_num,
            unique.cur_num,
            unique.max_num
        ),
        (0, 100, 0, 1)
    );
    let lore = &game.lore.records[lore_id];
    assert_eq!((lore.pkills, lore.thefts, lore.tkills), (0, 0, 9));
    assert_eq!(player.quests.len(), data.quests.len());
    for (quest, template) in player.quests.iter().zip(&data.quests) {
        assert_eq!((quest.cur_num, quest.index, quest.next), (0, 0, None));
        assert_eq!(
            (quest.level, quest.race, quest.max_num, &quest.name),
            (
                template.level,
                template.race,
                template.max_num,
                &template.name
            ),
        );
        if let (Some(name), Some(original)) = (quest.name.as_deref(), template.name.as_deref()) {
            assert_ne!(name.as_ptr(), original.as_ptr());
        }
    }

    assert_eq!(
        (player.race, player.r#class),
        (Some(PlayerRaceId(0)), Some(PlayerClassId(0)))
    );
    let shape = &data.shapes.records[player.shape.unwrap().0 as usize];
    assert_eq!(shape.name.as_deref(), Some(c"normal"));
    let known = player.obj_k.as_ref().unwrap();
    assert_eq!(
        (
            player.upkeep.inven.len(),
            player.upkeep.quiver.len(),
            player.timed.len(),
            known.brands.len(),
            known.slays.len(),
            known.curses.len()
        ),
        (24, 10, 53, 11, 12, 28),
    );
    assert!(player.upkeep.inven.iter().all(Option::is_none));
    assert!(player.upkeep.quiver.iter().all(Option::is_none));
    assert!(player.timed.iter().all(|&timer| timer == 0));
}
