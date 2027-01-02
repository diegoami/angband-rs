#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::bitflag::{
    flag_count, flag_has, flag_inter, flag_next, flag_off, flag_on, FLAG_END, FLAG_START,
};
use crate::cave::delist_object;
use crate::cave::map::square_light_spot;
use crate::cave::square::{
    square, square_allowslos, square_forget, square_in_bounds, square_is_monster_walkable,
    square_isno_esp, square_isseen, square_isview,
};
use crate::cave::{
    cave_monster, cave_monster_max,
    square::square_monster,
    view::{distance, los},
};
use crate::game::message::{msg, msgt};
use crate::list::effects::{EF_TELEPORT, EF_WAKE};
use crate::list::message::MSG_GENERIC;
use crate::list::mon_race_flags::{
    RF_COLD_BLOOD, RF_EMPTY_MIND, RF_INVISIBLE, RF_SMART, RF_STUPID, RF_WEIRD_MIND,
};
use crate::list::mon_temp_flags::{MFLAG_MARK, MFLAG_VIEW, MFLAG_VISIBLE};
use crate::list::mon_timed::{MON_TMD_COMMAND, MON_TMD_SLEEP};
use crate::list::object_flags::{OF_SEE_INVIS, OF_TELEPATHY};
use crate::list::options::{OPT_BIRTH_AI_LEARN, OPT_DISTURB_NEAR};
use crate::list::player_timed::TMD_BLIND;
use crate::list::player_timed::{TMD_ATT_RUN, TMD_CONFUSED, TMD_IMAGE};
use crate::list::square_flags::SQUARE_SEEN;
use crate::list::stats::STAT_DEX;
use crate::mon::desc::{
    monster_desc, MDESC_CAPITAL, MDESC_COMMA, MDESC_IND_HID, MDESC_OBJE, MDESC_PRO_HID,
};
use crate::mon::lore::{get_lore, lore_learn_flag, lore_record_sighting};
use crate::mon::make::{get_mon_num, get_mon_num_prep};
use crate::mon::predicate::{
    monster_is_camouflaged, monster_is_esp_detectable, monster_is_in_view, monster_is_invisible,
    monster_is_mimicking, monster_is_obvious, monster_is_smart, monster_is_stupid,
    monster_is_unique, monster_is_visible, monster_passes_walls,
};
use crate::mon::spell::{create_mon_spell_mask, monster_spell_by_index, RST_NONE, RST_SUMMON};
use crate::mon::summon::{select_shape, summon_name_to_idx};
use crate::mon::timed::{mon_dec_timed, MON_TMD_FLG_NOTIFY};
use crate::mon::types::{
    Monster, MonsterBase, MonsterRace, SummonId, ELEM_MAX, MFLAG_SIZE, OF_SIZE, PF_SIZE, RF_SIZE,
    RSF_SIZE,
};
use crate::obj::desc::{object_desc, ODESC_FULL, ODESC_PREFIX};
use crate::obj::gear::{inven_carry, inven_carry_okay};
use crate::obj::ignore::ignore_item_ok;
use crate::obj::knowledge::{equip_learn_element, equip_learn_flag};
use crate::obj::knowledge::{object_grab, object_see};
use crate::obj::pile::{drop_near, object_delete, pile_excise};
use crate::obj::pile::{object_absorb, object_mergeable, pile_insert};
use crate::obj::slays::react_to_slay;
use crate::obj::source::{source_monster, source_player, EffectSource};
use crate::obj::tval::tval_is_money;
use crate::obj::types::{DetachedObject, Object, ObjectLocation};
use crate::obj::util::object_weight_one;
use crate::player::calcs::ADJ_DEX_TH;
use crate::player::timed::{player_clear_timed, PlayerTimedContext};
use crate::player::types::SKILL_STEALTH;
use crate::player::types::{ChunkId, Player};
use crate::player::util::{disturb, player_of_has};
use crate::rules::effects::{effect_simple, EffectRuntime};
use crate::rules::project::{project_path, PROJECT_NONE};
use crate::types::cave::{Chunk, SQUARE_SIZE};
use crate::types::misc::{Loc, MonsterId, MonsterRaceId, ObjectContainer, ObjectId, ObjectRef};
use crate::types::slots::{self, LinkCursor};
use crate::types::state::{
    CommandQueue, EventBus, GameData, GameState, Log, Messages, Paths, Rng, VariadicArg,
};
use std::ffi::{CStr, CString};

const PR_HEALTH: u32 = 0x0000_0200;
const PR_MONLIST: u32 = 0x0080_0000;

/// Check whether the current race is susceptible to the square's terrain.
/// Port of `src/mon-util.c:monster_taking_terrain_damage:1341-1349`.
pub fn monster_taking_terrain_damage(
    game_data: &mut GameData,
    cave: Option<&mut Chunk<Object, Monster>>,
    monster: Option<&mut Monster>,
) -> bool {
    use crate::cave::square::feat_is_fiery;

    let (Some(cave), Some(monster)) = (cave, monster) else {
        return false;
    };
    let Some(square) = square(cave, monster.grid) else {
        return false;
    };
    if !feat_is_fiery(game_data, i32::from(square.feat)) {
        return false;
    }
    let Some(race) = monster
        .race
        .and_then(|id| game_data.monsters.records.get(id.0 as usize))
    else {
        return false;
    };
    let feature = &game_data.features[usize::from(square.feat)];
    !flag_has(&race.flags, RF_SIZE, feature.resist_flag)
}

#[cfg(test)]
#[test]
fn monster_terrain_query_matches_pinned_c() {
    use crate::cave::cave_new;
    use crate::list::mon_race_flags::{RF_IM_COLD, RF_IM_FIRE};
    use crate::list::terrain_flags::TF_FIERY;
    use crate::types::cave::{Feature, TF_SIZE};

    let mut data = GameData {
        features: vec![
            Feature {
                resist_flag: RF_IM_FIRE,
                ..Feature::default()
            },
            Feature {
                resist_flag: RF_IM_FIRE,
                ..Feature::default()
            },
            Feature {
                resist_flag: RF_IM_COLD,
                ..Feature::default()
            },
        ],
        ..GameData::default()
    };
    flag_on(&mut data.features[1].flags, TF_SIZE, TF_FIERY);
    flag_on(&mut data.features[2].flags, TF_SIZE, TF_FIERY);
    data.monsters.records = vec![
        MonsterRace {
            ridx: 0,
            ..MonsterRace::default()
        },
        MonsterRace {
            ridx: 1,
            ..MonsterRace::default()
        },
    ];
    let mut state = GameState::default();
    let cave = cave_new(&data, &mut state, 1, 1).unwrap();
    let cave = state.chunk_mut(cave).unwrap();
    let mut monster = Monster {
        race: Some(MonsterRaceId(0)),
        original_race: Some(MonsterRaceId(1)),
        ..Monster::default()
    };

    let mut cases =
        include_str!("../../../parity/tests/fixtures/monster-terrain-query.tsv").lines();
    assert_eq!(cases.next(), Some("feature\tresistance\tdamage"));
    for row in cases {
        let fields: Vec<u8> = row
            .split('\t')
            .map(|value| value.parse().unwrap())
            .collect();
        let [feature, resistances, expected] = fields.as_slice() else {
            panic!("invalid monster terrain row {row}");
        };
        cave.squares[0][0].feat = *feature;
        for race in &mut data.monsters.records {
            race.flags.fill(0);
        }
        for (index, flag) in [RF_IM_FIRE, RF_IM_COLD].into_iter().enumerate() {
            let race = usize::from(resistances & (1 << index) == 0);
            flag_on(&mut data.monsters.records[race].flags, RF_SIZE, flag);
        }
        let actual = monster_taking_terrain_damage(&mut data, Some(cave), Some(&mut monster));
        assert_eq!(actual, *expected != 0, "{row}");
    }
}

/// Synchronously request distance-one relocation when a shape cannot occupy its grid.
/// The operation is called after the new race is visible in the arena.
pub type ShapeRelocation<'a> = dyn FnMut(
        &mut GameData,
        &mut Player,
        &mut Rng,
        &mut EventBus,
        &mut GameState,
        ChunkId,
        MonsterId,
        Loc,
    ) + 'a;

/// Live inputs shared by shape and timed-effect transitions.
pub struct MonsterTransition<'a> {
    pub data: &'a mut GameData,
    pub player: &'a mut Player,
    pub rng: &'a mut Rng,
    pub events: &'a mut EventBus,
    pub state: &'a mut GameState,
    pub chunk: ChunkId,
    pub monster: MonsterId,
    pub panel_contains: &'a dyn Fn(Loc) -> bool,
    pub relocate: &'a mut ShapeRelocation<'a>,
}

impl MonsterTransition<'_> {
    pub(crate) fn monster(&self) -> Option<&Monster> {
        cave_monster(self.state.chunk(self.chunk)?, i32::from(self.monster.0))
            .filter(|monster| monster.race.is_some())
    }

    pub(crate) fn monster_mut(&mut self) -> Option<&mut Monster> {
        let index = usize::try_from(self.monster.0).ok()?;
        if index == 0 {
            return None;
        }
        let chunk = self.state.chunk_mut(self.chunk)?;
        slots::get_mut(&mut chunk.monsters, index).filter(|monster| monster.race.is_some())
    }

    pub(crate) fn redraw_monster(&mut self) {
        if self.state.cave == Some(self.chunk)
            && self.player.upkeep.health_who == Some(self.monster)
        {
            self.player.upkeep.redraw |= PR_HEALTH;
        }
        self.player.upkeep.redraw |= PR_MONLIST;
    }
}

/// Clear the selected monster's sleep and make the awareness roll.
/// Port of `src/mon-util.c:monster_wake:690-697`.
pub fn monster_wake(
    transition: &mut MonsterTransition<'_>,
    log: &mut dyn Log,
    notify: bool,
    aware_chance: i32,
) {
    use crate::list::mon_temp_flags::MFLAG_AWARE;
    use crate::list::mon_timed::MON_TMD_SLEEP;
    use crate::mon::timed::{mon_clear_timed, MON_TMD_FLG_NOMESSAGE, MON_TMD_FLG_NOTIFY};

    if transition.monster().is_none() {
        return;
    }
    let flags = if notify {
        MON_TMD_FLG_NOTIFY
    } else {
        MON_TMD_FLG_NOMESSAGE
    };
    mon_clear_timed(transition, log, MON_TMD_SLEEP, flags);
    if transition.rng.randint0(100) < aware_chance {
        if let Some(monster) = transition.monster_mut() {
            flag_on(&mut monster.mflag, MFLAG_SIZE, MFLAG_AWARE);
        }
    }
}

#[cfg(test)]
#[test]
fn monster_wake_matches_pinned_c() {
    use crate::cave::cave_new;
    use crate::game::message::{message_str, messages_init};
    use crate::list::mon_temp_flags::MFLAG_AWARE;
    use crate::list::mon_timed::MON_TMD_SLEEP;
    use crate::mon::msg::show_monster_messages;
    use crate::mon::types::MonsterLore;

    struct TestLog;
    impl Log for TestLog {}

    let mut cases = include_str!("../../../parity/tests/fixtures/monster-wake.tsv").lines();
    assert_eq!(
        cases.next(),
        Some("seed\ttimer\tnotify\tchance\tvisible\taware\ttracked\tsleep_after\taware_after\trng\tredraw\tmessage"),
    );
    let mut data = GameData::default();
    data.constants.level_monster_max = 2;
    data.monsters.records.push(MonsterRace {
        name: Some(c"Lumen".to_owned()),
        ..MonsterRace::default()
    });
    let id = MonsterId(1);
    for row in cases {
        let fields: Vec<&str> = row.split('\t').collect();
        let [seed, timer, notify, chance, visible, aware, tracked, sleep_after, aware_after, random, redraw, message] =
            fields.as_slice()
        else {
            panic!("invalid monster wake row {row}");
        };
        let mut state = GameState::default();
        messages_init(&mut state.messages);
        state.lore.records.push(MonsterLore::default());
        let chunk = cave_new(&data, &mut state, 1, 1).unwrap();
        state.cave = Some(chunk);
        let mut monster = Monster {
            race: Some(MonsterRaceId(0)),
            midx: 1,
            ..Monster::default()
        };
        monster.m_timed[MON_TMD_SLEEP as usize] = timer.parse().unwrap();
        if *visible == "1" {
            flag_on(&mut monster.mflag, MFLAG_SIZE, MFLAG_VISIBLE);
        }
        if *aware == "1" {
            flag_on(&mut monster.mflag, MFLAG_SIZE, MFLAG_AWARE);
        }
        let arena = state.chunk_mut(chunk).unwrap();
        arena.mon_max = 2;
        arena.monsters[1] = Some(monster);
        arena.squares[0][0].mon = id.0;

        let mut player = Player::default();
        player.upkeep.health_who = (*tracked == "1").then_some(id);
        let mut rng = Rng::default();
        rng.rand_quick = true;
        rng.rand_value = seed.parse().unwrap();
        let mut events = EventBus::default();
        monster_wake(
            &mut MonsterTransition {
                data: &mut data,
                player: &mut player,
                rng: &mut rng,
                events: &mut events,
                state: &mut state,
                chunk,
                monster: id,
                panel_contains: &|_| true,
                relocate: &mut |_, _, _, _, _, _, _, _| panic!("wake relocated the monster"),
            },
            &mut TestLog,
            *notify == "1",
            chance.parse().unwrap(),
        );
        show_monster_messages(
            &data,
            &player,
            &mut state.messages,
            &mut events,
            &mut state.monster_messages,
        );

        let observed = state.chunk(chunk).unwrap().monsters[1].as_ref().unwrap();
        assert_eq!(
            observed.m_timed[MON_TMD_SLEEP as usize],
            sleep_after.parse::<i16>().unwrap(),
            "{row}"
        );
        assert_eq!(
            flag_has(&observed.mflag, MFLAG_SIZE, MFLAG_AWARE),
            *aware_after == "1",
            "{row}"
        );
        assert_eq!(rng.rand_value, random.parse::<u32>().unwrap(), "{row}");
        assert_eq!(
            player.upkeep.redraw,
            redraw.parse::<u32>().unwrap(),
            "{row}"
        );
        let observed_message = message_str(&state.messages, 0).to_str().unwrap();
        assert_eq!(
            observed_message,
            if *message == "-" { "" } else { message },
            "{row}"
        );
    }
}

/// Print an obvious monster's shape message and redraw its old location.
/// Port of `src/mon-util.c:monster_change_shape:1665-1675`.
fn notify_shape_change(transition: &mut MonsterTransition<'_>) {
    let Some(monster) = transition
        .monster()
        .filter(|monster| monster_is_obvious(Some(monster)))
    else {
        return;
    };
    let grid = monster.grid;
    let mut name = [0; 80];
    monster_desc(
        &transition.data.monsters.records,
        (transition.panel_contains)(grid),
        &mut name,
        80,
        Some(monster),
        MDESC_CAPITAL | MDESC_IND_HID | MDESC_PRO_HID | MDESC_COMMA,
    );
    let name = std::ffi::CStr::from_bytes_until_nul(&name).expect("monster description");
    msgt(
        transition.player,
        &mut transition.state.messages,
        transition.events,
        MSG_GENERIC as u32,
        Some(c"%s shimmers and changes!"),
        &[VariadicArg::Text(name.to_owned())],
    );
    transition.redraw_monster();
    square_light_spot(
        transition.state,
        transition.player,
        transition.events,
        transition.chunk,
        grid,
    );
}

/// Request emergency relocation with the resulting race already in the arena.
/// Port of `src/mon-util.c:monster_change_shape:1684-1689`.
fn relocate_blocked_shape(transition: &mut MonsterTransition<'_>) {
    let monster = transition.monster().expect("live monster");
    let grid = monster.grid;
    let chunk = transition
        .state
        .chunk(transition.chunk)
        .expect("live chunk");
    if !monster_passes_walls(&transition.data.monsters.records, Some(monster))
        && !square_is_monster_walkable(transition.data, chunk, grid)
    {
        (transition.relocate)(
            transition.data,
            transition.player,
            transition.rng,
            transition.events,
            transition.state,
            transition.chunk,
            transition.monster,
            grid,
        );
    }
}

/// Apply the selected race to a live monster.
/// Port of `src/mon-util.c:monster_change_shape:1594-1693`.
pub fn monster_change_shape(
    transition: &mut MonsterTransition<'_>,
    seasonal_allowed: bool,
) -> bool {
    let Some(current) = transition.monster().and_then(|monster| monster.race) else {
        return false;
    };
    let records = &transition.data.monsters.records;
    let race = select_shape_candidate(
        transition.data,
        transition.rng,
        transition.state,
        &records[current.0 as usize],
        i32::from(transition.player.depth),
        seasonal_allowed,
    );

    notify_shape_change(transition);
    if let Some(race) = race {
        let original = transition
            .monster()
            .expect("live monster")
            .original_race
            .unwrap_or(current);
        let records = &transition.data.monsters.records;
        // A later shape change still uses the original race's base speed.
        let speed_delta = records[race.0 as usize].speed - records[original.0 as usize].speed;
        let monster = transition.monster_mut().expect("live monster");
        monster.original_race = Some(original);
        monster.race = Some(race);
        monster.mspeed = (i32::from(monster.mspeed) + speed_delta) as u8;
    }

    relocate_blocked_shape(transition);
    transition
        .monster()
        .is_some_and(|monster| monster.original_race.is_some())
}

/// Restore the monster's original race and remove the current shape's speed adjustment.
/// Port of `src/mon-util.c:monster_revert_shape:1698-1726`.
pub fn monster_revert_shape(transition: &mut MonsterTransition<'_>) -> bool {
    let Some((current, original)) = transition
        .monster()
        .and_then(|monster| Some((monster.race?, monster.original_race?)))
    else {
        return false;
    };

    notify_shape_change(transition);
    let records = &transition.data.monsters.records;
    let speed_delta = records[original.0 as usize].speed - records[current.0 as usize].speed;
    let monster = transition.monster_mut().expect("live monster");
    monster.mspeed = (i32::from(monster.mspeed) + speed_delta) as u8;
    monster.race = Some(original);
    monster.original_race = None;
    relocate_blocked_shape(transition);
    true
}

#[test]
fn live_shapes_preserve_the_pinned_speed_messages_and_relocation_order() {
    use std::cell::RefCell;

    use crate::base::bitflag::{flag_off, flag_on};
    use crate::cave::cave_new;
    use crate::game::message::{message_str, messages_init};
    use crate::list::mon_race_flags::RF_PASS_WALL;
    use crate::list::mon_temp_flags::MFLAG_VISIBLE;
    use crate::list::terrain_flags::TF_PASSABLE;
    use crate::mon::types::{MonsterShape, MonsterShapeId, MFLAG_SIZE, RF_SIZE};
    use crate::types::cave::{Feature, TF_SIZE};

    let original = MonsterRaceId(0);
    let shape = MonsterRaceId(1);
    let wall = Loc { x: 1, y: 1 };
    let floor = Loc { x: 2, y: 1 };
    let id = MonsterId(1);
    let mut data = GameData::default();
    data.constants.level_monster_max = 3;
    data.features = vec![Feature::default(), Feature::default()];
    flag_on(&mut data.features[1].flags, TF_SIZE, TF_PASSABLE);
    data.monsters.records = [(c"source", 105), (c"shape", 130)]
        .into_iter()
        .map(|(name, speed)| MonsterRace {
            name: Some(name.to_owned()),
            speed,
            shapes: Some(MonsterShapeId(0)),
            num_shapes: 1,
            ..MonsterRace::default()
        })
        .collect();
    data.monsters.shapes.push(MonsterShape {
        race: Some(shape),
        ..MonsterShape::default()
    });
    flag_on(&mut data.monsters.records[0].flags, RF_SIZE, RF_PASS_WALL);

    let mut player = Player::default();
    player.upkeep.health_who = Some(id);
    let mut rng = Rng::default();
    rng.rand_value = 1234;
    let mut events = EventBus::default();
    let mut state = GameState::default();
    let chunk = cave_new(&data, &mut state, 3, 4).unwrap();
    state.cave = Some(chunk);
    messages_init(&mut state.messages);

    let mut monster = Monster {
        midx: 1,
        grid: wall,
        race: Some(original),
        mspeed: 112,
        ..Monster::default()
    };
    flag_on(&mut monster.mflag, MFLAG_SIZE, MFLAG_VISIBLE);
    let arena = state.chunk_mut(chunk).unwrap();
    arena.monsters[1] = Some(monster);
    arena.squares[1][1].mon = id.0;
    arena.squares[1][2].feat = 1;

    let relocated = RefCell::new(Vec::new());
    let mut relocate = |_: &mut GameData,
                        _: &mut Player,
                        _: &mut Rng,
                        _: &mut EventBus,
                        state: &mut GameState,
                        chunk: ChunkId,
                        id: MonsterId,
                        from: Loc| {
        assert_eq!(from, wall);
        assert_eq!(id, MonsterId(1));
        let message = message_str(&state.messages, 0).to_owned();
        let arena = state.chunk_mut(chunk).unwrap();
        let monster = arena.monsters[1].as_mut().unwrap();
        relocated
            .borrow_mut()
            .push((monster.race, monster.original_race, monster.mspeed, message));
        arena.squares[1][1].mon = 0;
        arena.squares[1][2].mon = id.0;
        monster.grid = floor;
    };
    let mut transition = MonsterTransition {
        data: &mut data,
        player: &mut player,
        rng: &mut rng,
        events: &mut events,
        state: &mut state,
        chunk,
        monster: id,
        panel_contains: &|_| true,
        relocate: &mut relocate,
    };

    // The pinned C probe observes the description before application and
    // relocation after application. A repeated selection keeps race zero as
    // the speed baseline even though it adds the same adjustment twice.
    assert!(monster_change_shape(&mut transition, false));
    assert_eq!(transition.monster().unwrap().grid, floor);
    assert_eq!(transition.player.upkeep.redraw, 0x0080_0200);
    assert!(monster_change_shape(&mut transition, false));
    assert_eq!(transition.monster().unwrap().mspeed, 162);
    assert!(monster_revert_shape(&mut transition));
    let monster = transition.monster().unwrap();
    assert_eq!(
        (monster.race, monster.original_race, monster.mspeed),
        (Some(original), None, 137)
    );
    assert_eq!(
        message_str(&transition.state.messages, 0),
        c"The shape shimmers and changes!"
    );
    assert!(!monster_revert_shape(&mut transition));

    // Reversion can also need relocation. This monster is hidden and the
    // resulting original race can no longer occupy the wall.
    flag_off(
        &mut transition.data.monsters.records[0].flags,
        RF_SIZE,
        RF_PASS_WALL,
    );
    let arena = transition.state.chunk_mut(chunk).unwrap();
    let monster = arena.monsters[1].as_mut().unwrap();
    flag_off(&mut monster.mflag, MFLAG_SIZE, MFLAG_VISIBLE);
    monster.race = Some(shape);
    monster.original_race = Some(original);
    monster.grid = wall;
    arena.squares[1][1].mon = id.0;
    arena.squares[1][2].mon = 0;
    transition.player.upkeep.redraw = 0;
    assert!(monster_revert_shape(&mut transition));
    assert_eq!(transition.monster().unwrap().grid, floor);
    assert_eq!(transition.player.upkeep.redraw, 0);
    assert_eq!(transition.rng.rand_value, 1234);
    assert_eq!(
        *relocated.borrow(),
        [
            (
                Some(shape),
                Some(original),
                137,
                c"The source shimmers and changes!".to_owned()
            ),
            (
                Some(original),
                None,
                112,
                c"The shape shimmers and changes!".to_owned()
            ),
        ]
    );

    transition.monster = MonsterId(2);
    assert!(!monster_change_shape(&mut transition, false));
    assert!(!monster_revert_shape(&mut transition));
}

/// Return the monster base matching the given name.
/// Port of `src/mon-util.c:lookup_monster_base:149-160`.
pub fn lookup_monster_base(
    bases: &[crate::mon::types::MonsterBase],
    name: Option<&std::ffi::CStr>,
) -> Option<crate::types::misc::MonsterBaseId> {
    let name = name?;
    bases
        .iter()
        .position(|base| base.name.as_deref() == Some(name))
        .map(|index| crate::types::misc::MonsterBaseId(index as u32))
}

/// Returns the monster with the given name. If no monster has the exact name
/// given, returns the first monster with the given name as a (case-insensitive)
/// substring.
/// Port of `src/mon-util.c:lookup_monster:122-144`.
pub fn lookup_monster<'a>(
    races: &'a [crate::mon::types::MonsterRace],
    name: Option<&std::ffi::CStr>,
) -> Option<&'a crate::mon::types::MonsterRace> {
    use crate::base::util::{my_stricmp, my_stristr};
    let name = name?;
    let mut closest = None;
    for race in races {
        let Some(candidate) = race.name.as_deref() else {
            continue;
        };
        if my_stricmp(name, candidate) == 0 {
            return Some(race);
        }
        if closest.is_none() && my_stristr(candidate, name).is_some() {
            closest = Some(race);
        }
    }
    closest
}

#[test]
fn monster_name_lookup_prefers_exact_then_first_substring() {
    use crate::mon::types::MonsterRace;
    let races = [
        MonsterRace {
            name: Some(c"great name\xff".to_owned()),
            ridx: 0,
            ..MonsterRace::default()
        },
        MonsterRace {
            name: Some(c"name\xff".to_owned()),
            ridx: 1,
            ..MonsterRace::default()
        },
        MonsterRace {
            name: Some(c"second name\xff".to_owned()),
            ridx: 2,
            ..MonsterRace::default()
        },
    ];
    assert_eq!(lookup_monster(&races, Some(c"NAME\xff")).unwrap().ridx, 1);
    assert_eq!(lookup_monster(&races, Some(c"naMe")).unwrap().ridx, 0);
    assert!(lookup_monster(&races, Some(c"missing")).is_none());
}

/// Flag metadata from `src/mon-util.c:monster_flag_table:54-60`.
const MONSTER_FLAGS: [(crate::mon::types::MonsterFlagType, &std::ffi::CStr);
    crate::list::mon_race_flags::RF_COUNT] = {
    use crate::list::mon_race_flags::RF_COUNT;
    use crate::mon::types::MonsterFlagType::*;

    let mut flags = [(RFT_NONE, c""); RF_COUNT];
    let mut index = 0;
    macro_rules! describe {
        ($name:ident, $kind:ident, $desc:literal) => {
            let text = match std::ffi::CStr::from_bytes_with_nul(concat!($desc, "\0").as_bytes()) {
                Ok(text) => text,
                Err(_) => panic!("a pinned monster race flag description"),
            };
            flags[index] = ($kind, text);
            index += 1;
        };
    }
    crate::list_mon_race_flags_entries!(describe);
    assert!(index == RF_COUNT);
    flags
};

/// Return the description of a monster race flag or an empty string.
/// Port of `src/mon-util.c:describe_race_flag:69-77`.
pub fn describe_race_flag(flag: i32) -> Option<&'static std::ffi::CStr> {
    let description = MONSTER_FLAGS
        .get(flag as usize)
        .map_or(c"", |entry| entry.1);
    Some(description)
}

#[test]
fn monster_flag_descriptions_match_pinned_c_text() {
    let fixture = include_str!("../../../parity/tests/fixtures/race-flag-text.tsv");
    let mut rows = 0;
    for row in fixture.lines().skip(1) {
        let (index, expected) = row.split_once('\t').unwrap();
        let index = index.parse().unwrap();
        let expected = if expected == "-" { "" } else { expected };
        assert_eq!(
            describe_race_flag(index).unwrap().to_bytes(),
            expected.as_bytes(),
            "{index}"
        );
        rows += 1;
    }
    assert_eq!(rows, crate::list::mon_race_flags::RF_COUNT + 1);
    assert_eq!(describe_race_flag(-1), Some(c""));
    assert_eq!(describe_race_flag(i32::MAX), Some(c""));
}

/// Set the flags whose category occurs in `args` before `RFT_MAX`.
/// Port of `src/mon-util.c:create_mon_flag_mask:90-110`.
pub fn create_mon_flag_mask(
    f: &mut [crate::types::misc::Bitflag],
    args: &[crate::types::state::VariadicArg],
) {
    use crate::base::bitflag::{flag_on, flag_wipe};
    use crate::mon::types::MonsterFlagType::RFT_MAX;
    use crate::types::misc::RF_SIZE;
    use crate::types::state::VariadicArg;

    flag_wipe(f, RF_SIZE);
    for arg in args {
        let kind = match arg {
            VariadicArg::Signed(value) => *value as i32,
            VariadicArg::Unsigned(value) => *value as i32,
            other => panic!("expected a monster flag category, got {other:?}"),
        };
        if kind == RFT_MAX as i32 {
            break;
        }
        for (index, candidate) in MONSTER_FLAGS.iter().enumerate() {
            if candidate.0 as i32 == kind {
                flag_on(f, RF_SIZE, index as i32);
            }
        }
    }
}

#[test]
fn monster_flag_mask_clears_old_flags_and_stops_at_the_sentinel() {
    use crate::base::bitflag::flag_has;
    use crate::list::mon_race_flags::{RF_CHAR_CLEAR, RF_FORCE_DEPTH, RF_UNIQUE};
    use crate::mon::types::MonsterFlagType::{RFT_DISP, RFT_GEN, RFT_MAX, RFT_OBV};
    use crate::types::misc::RF_SIZE;
    use crate::types::state::VariadicArg::Signed;

    let mut flags = [u8::MAX; RF_SIZE];
    create_mon_flag_mask(
        &mut flags,
        &[
            Signed(RFT_OBV as i64),
            Signed(RFT_DISP as i64),
            Signed(RFT_MAX as i64),
            Signed(RFT_GEN as i64),
        ],
    );
    assert!(flag_has(&flags, RF_SIZE, RF_UNIQUE));
    assert!(flag_has(&flags, RF_SIZE, RF_CHAR_CLEAR));
    assert!(!flag_has(&flags, RF_SIZE, RF_FORCE_DEPTH));
}

/// Return whether the given base matches any of the names given.
///
/// Accepts a variable-length list of name strings. The list must end with NULL.
///
/// This function is currently unused, except in a test... -NRM-
/// Port of `src/mon-util.c:match_monster_bases:169-181`.
pub fn match_monster_bases(
    game_data: &GameData,
    base: Option<&MonsterBase>,
    args: &[VariadicArg],
) -> bool {
    args.iter()
        .take_while(|arg| !matches!(arg, VariadicArg::Pointer(0)))
        .any(|arg| {
            let VariadicArg::Text(name) = arg else {
                return false;
            };
            let candidate = lookup_monster_base(&game_data.monster_bases, Some(name))
                .and_then(|id| game_data.monster_bases.get(id.0 as usize));
            match (base, candidate) {
                (Some(base), Some(candidate)) => std::ptr::eq(base, candidate),
                (None, None) => true,
                _ => false,
            }
        })
}

/// Returns the monster currently commanded, or NULL
/// Port of `src/mon-util.c:get_commanded_monster:186-202`.
pub fn get_commanded_monster(chunk: &Chunk<Object, Monster>) -> Option<MonsterId> {
    (1..cave_monster_max(chunk)).find_map(|index| {
        let monster = cave_monster(chunk, index)?;
        if monster.race.is_some() && monster.m_timed[MON_TMD_COMMAND as usize] != 0 {
            i16::try_from(index).ok().map(MonsterId)
        } else {
            None
        }
    })
}

/// Monster can see a grid
/// Port of `src/mon-util.c:monster_can_see:702-705`.
pub fn monster_can_see(
    game_data: &GameData,
    chunk: &Chunk<Object, Monster>,
    monster: MonsterId,
    grid: Loc,
) -> bool {
    square_in_bounds(chunk, grid)
        && cave_monster(chunk, i32::from(monster.0))
            .filter(|monster| monster.race.is_some() && square_in_bounds(chunk, monster.grid))
            .is_some_and(|monster| los(game_data, chunk, monster.grid, grid))
}

/// Find out if there are any injured monsters nearby.
///
/// See get_injured_kin() above for more details on what monsters qualify.
/// Port of `src/mon-util.c:find_any_nearby_injured_kin:887-901`.
pub fn find_any_nearby_injured_kin(
    game_data: &GameData,
    chunk: &Chunk<Object, Monster>,
    monster: MonsterId,
) -> bool {
    injured_kin(game_data, chunk, monster).next().is_some()
}

/// Choose one injured monster of the same base in LOS of the provided monster.
///
/// Scan MAX_KIN_RADIUS grids around the monster to find potential grids,
/// using reservoir sampling with k = 1 to find a random one.
/// Port of `src/mon-util.c:choose_nearby_injured_kin:909-930`.
pub fn choose_nearby_injured_kin(
    game_data: &GameData,
    rng: &mut Rng,
    chunk: &Chunk<Object, Monster>,
    monster: MonsterId,
) -> Option<MonsterId> {
    let mut chosen = None;
    for (index, candidate) in injured_kin(game_data, chunk, monster).enumerate() {
        if rng.randint0((index + 1) as i32) == 0 {
            chosen = Some(candidate);
        }
    }
    chosen
}

/// Locate injured kin in the C scan order.
/// Port of `src/mon-util.c:get_injured_kin:851-880`.
fn injured_kin<'a>(
    game_data: &'a GameData,
    chunk: &'a Chunk<Object, Monster>,
    monster: MonsterId,
) -> impl Iterator<Item = MonsterId> + 'a {
    const MAX_KIN_RADIUS: i32 = 5;
    const MAX_KIN_DISTANCE: i32 = 5;

    let origin = cave_monster(chunk, i32::from(monster.0))
        .filter(|mon| square_in_bounds(chunk, mon.grid))
        .and_then(|mon| {
            let race = game_data.monsters.records.get(mon.race?.0 as usize)?;
            Some((mon.grid, race.base))
        });
    origin.into_iter().flat_map(move |(center, base)| {
        (center.y - MAX_KIN_RADIUS..=center.y + MAX_KIN_RADIUS)
            .flat_map(move |y| {
                (center.x - MAX_KIN_RADIUS..=center.x + MAX_KIN_RADIUS).map(move |x| Loc { x, y })
            })
            .filter_map(move |grid| {
                if grid == center {
                    return None;
                }
                let candidate = square_monster(chunk, grid)?;
                let race = game_data.monsters.records.get(candidate.race?.0 as usize)?;
                if race.base != base
                    || !los(game_data, chunk, center, grid)
                    || candidate.hp == candidate.maxhp
                    || distance(center, grid) > MAX_KIN_DISTANCE
                {
                    return None;
                }
                i16::try_from(candidate.midx).ok().map(MonsterId)
            })
    })
}

#[test]
fn injured_monster_queries_preserve_base_and_line_of_sight_checks() {
    use crate::base::bitflag::flag_on;
    use crate::cave::{cave_new, square::square_set_mon};
    use crate::list::terrain_flags::TF_PROJECT;
    use crate::mon::types::MonsterRace;
    use crate::types::cave::Feature;
    use crate::types::misc::{MonsterBaseId, MonsterRaceId};

    let mut data = GameData::default();
    data.constants.level_monster_max = 4;
    data.features = vec![Feature::default(), Feature::default()];
    let floor_flags = &mut data.features[0].flags;
    let floor_flag_count = floor_flags.len();
    flag_on(floor_flags, floor_flag_count, TF_PROJECT);
    data.monsters.records = vec![
        MonsterRace {
            base: Some(MonsterBaseId(0)),
            ..MonsterRace::default()
        },
        MonsterRace {
            base: Some(MonsterBaseId(0)),
            ..MonsterRace::default()
        },
        MonsterRace {
            base: Some(MonsterBaseId(1)),
            ..MonsterRace::default()
        },
    ];
    let mut state = GameState::default();
    let chunk = cave_new(&data, &mut state, 7, 7).unwrap();
    let chunk = state.chunk_mut(chunk).unwrap();
    for (slot, race, grid) in [
        (1, 0, Loc { x: 2, y: 2 }),
        (2, 1, Loc { x: 4, y: 2 }),
        (3, 2, Loc { x: 2, y: 3 }),
    ] {
        chunk.monsters[slot] = Some(Monster {
            race: Some(MonsterRaceId(race)),
            midx: slot as i32,
            grid,
            hp: if slot == 1 { 5 } else { 4 },
            maxhp: 5,
            ..Monster::default()
        });
        square_set_mon(chunk, grid, slot as i32);
    }
    let mut rng = Rng::default();
    assert!(find_any_nearby_injured_kin(&data, chunk, MonsterId(1)));
    assert_eq!(
        choose_nearby_injured_kin(&data, &mut rng, chunk, MonsterId(1)),
        Some(MonsterId(2))
    );

    chunk.squares[2][3].feat = 1;
    assert!(!monster_can_see(
        &data,
        chunk,
        MonsterId(1),
        Loc { x: 4, y: 2 }
    ));
    assert!(!find_any_nearby_injured_kin(&data, chunk, MonsterId(1)));
    assert_eq!(
        choose_nearby_injured_kin(&data, &mut rng, chunk, MonsterId(1)),
        None
    );
    assert!(!find_any_nearby_injured_kin(&data, chunk, MonsterId(0)));
}

#[test]
fn commanded_query_ignores_dead_slots_and_follows_slot_order() {
    use crate::cave::cave_new;
    use crate::types::misc::MonsterRaceId;

    let mut data = GameData::default();
    data.constants.level_monster_max = 4;
    let mut state = GameState::default();
    let chunk = cave_new(&data, &mut state, 1, 1).unwrap();
    let chunk = state.chunk_mut(chunk).unwrap();
    chunk.mon_max = 4;
    for (slot, entry) in chunk.monsters.iter_mut().enumerate().skip(1) {
        let monster = entry.as_mut().unwrap();
        monster.m_timed[MON_TMD_COMMAND as usize] = 2;
        if slot != 1 {
            monster.race = Some(MonsterRaceId(0));
        }
    }

    assert_eq!(get_commanded_monster(chunk), Some(MonsterId(2)));
    chunk.monsters[2].as_mut().unwrap().m_timed[MON_TMD_COMMAND as usize] = 0;
    assert_eq!(get_commanded_monster(chunk), Some(MonsterId(3)));
}

#[test]
fn matching_monster_bases_resolves_catalogue_records_in_order() {
    let data = GameData {
        monster_bases: vec![
            MonsterBase {
                name: Some(c"sample primary".to_owned()),
                ..MonsterBase::default()
            },
            MonsterBase {
                name: Some(c"sample alternate".to_owned()),
                ..MonsterBase::default()
            },
        ],
        ..GameData::default()
    };
    let args = [
        VariadicArg::Text(c"sample alternate".to_owned()),
        VariadicArg::Pointer(0),
        VariadicArg::Text(c"sample primary".to_owned()),
    ];
    assert!(match_monster_bases(
        &data,
        Some(&data.monster_bases[1]),
        &args
    ));
    assert!(!match_monster_bases(
        &data,
        Some(&data.monster_bases[0]),
        &args
    ));
}

/// Choose a race from the linked preferred shapes or the race's summon spells.
/// Candidate decision from `src/mon-util.c:monster_change_shape:1594-1664`.
pub(crate) fn select_shape_candidate(
    game_data: &GameData,
    rng: &mut Rng,
    game_state: &mut GameState,
    race: &MonsterRace,
    depth: i32,
    seasonal_allowed: bool,
) -> Option<MonsterRaceId> {
    if let Some(mut shape_id) = race.shapes {
        let shapes = &game_data.monsters.shapes;
        let choice = rng.randint0(race.num_shapes);
        for _ in 0..choice {
            shape_id = shapes.get(shape_id.0)?.next?;
        }
        let shape = shapes.get(shape_id.0)?;
        if let Some(selected) = shape.race {
            return Some(selected);
        }

        // The base comparison is from src/mon-util.c:monster_base_shape_okay:1581-1589.
        let filter = |candidate: &MonsterRace| candidate.base == shape.base;
        get_mon_num_prep(game_data, game_state, Some(&filter));
        let selected = get_mon_num(
            game_data,
            rng,
            game_state,
            depth + 5,
            depth,
            seasonal_allowed,
        );
        get_mon_num_prep(game_data, game_state, None);
        return selected;
    }

    let mut summon_mask = [0; RSF_SIZE];
    create_mon_spell_mask(
        &mut summon_mask,
        &[
            VariadicArg::Signed(i64::from(RST_SUMMON)),
            VariadicArg::Signed(i64::from(RST_NONE)),
        ],
    );
    let mut summon_spells = race.spell_flags;
    flag_inter(&mut summon_spells, &summon_mask, RSF_SIZE);
    // The rank draw still occurs. The C's inclusive rsf_next at line 1652
    // repeatedly finds the current flag, so selection uses the first summon flag.
    let _ = rng.randint0(flag_count(&summon_spells, RSF_SIZE));
    let index = flag_next(&summon_spells, RSF_SIZE, FLAG_START);
    if index == FLAG_END {
        return None;
    }
    let spell = monster_spell_by_index(game_data, index)?;
    let effect = game_data.monster_spells.effects.effect(spell.effect?)?;
    let summon = SummonId(effect.subtype);
    let kin_base = if summon.0 == summon_name_to_idx(&game_data.summons.records, Some(c"KIN")) {
        race.base
    } else {
        None
    };
    select_shape(
        game_data,
        rng,
        game_state,
        depth,
        summon,
        kin_base,
        seasonal_allowed,
    )
}

#[test]
fn shape_candidates_match_pinned_c_race_ids_and_quick_rng_states() {
    use crate::base::bitflag::flag_on;
    use crate::list::effects::EF_SUMMON;
    use crate::list::mon_race_flags::{RF_FORCE_DEPTH, RF_SEASONAL, RF_UNIQUE};
    use crate::list::mon_spells::{RSF_HASTE, RSF_S_KIN, RSF_S_MONSTER};
    use crate::mon::make::init_race_allocations;
    use crate::mon::types::{MonsterShape, MonsterShapeId, MonsterSpell, MonsterSpellId, Summon};
    use crate::obj::types::Effect;
    use crate::types::misc::{MonsterBaseId, RF_SIZE};

    struct TestLog;
    impl Log for TestLog {}

    let mut data = GameData::default();
    data.constants.max_depth = 40;
    data.constants.ood_monster_chance = 3;
    data.constants.ood_monster_amount = 5;
    let base_a = Some(MonsterBaseId(0));
    let base_b = Some(MonsterBaseId(1));
    let base_c = Some(MonsterBaseId(2));
    data.monsters.records = [
        (0, 0, None),
        (0, 2, base_a),
        (6, 3, base_a),
        (9, 2, base_b),
        (9, 2, base_b),
        (9, 1, base_c),
        (12, 1, base_a),
        (11, 2, base_a),
        (5, 1, base_a),
        (0, 0, None),
    ]
    .into_iter()
    .enumerate()
    .map(|(index, (level, rarity, base))| MonsterRace {
        ridx: index as u32,
        level,
        rarity,
        base,
        ..MonsterRace::default()
    })
    .collect();
    data.constants.r_max = data.monsters.records.len() as u16;
    let races = &mut data.monsters.records;
    flag_on(&mut races[4].flags, RF_SIZE, RF_UNIQUE);
    races[4].max_num = 1;
    flag_on(&mut races[6].flags, RF_SIZE, RF_FORCE_DEPTH);
    flag_on(&mut races[8].flags, RF_SIZE, RF_SEASONAL);

    data.monsters.shapes = vec![
        MonsterShape {
            race: Some(MonsterRaceId(5)),
            ..MonsterShape::default()
        },
        MonsterShape {
            next: Some(MonsterShapeId(0)),
            base: base_b,
            ..MonsterShape::default()
        },
        MonsterShape {
            base: Some(MonsterBaseId(3)),
            ..MonsterShape::default()
        },
        MonsterShape {
            base: base_a,
            ..MonsterShape::default()
        },
    ];
    data.summons.records = vec![
        Summon {
            name: Some(c"KIN".to_owned()),
            unique_allowed: true,
            ..Summon::default()
        },
        Summon {
            name: Some(c"unrestricted".to_owned()),
            unique_allowed: true,
            ..Summon::default()
        },
    ];
    let spells = &mut data.monster_spells;
    let kin = spells.effects.insert_effect(Effect {
        index: EF_SUMMON as u16,
        subtype: 0,
        ..Effect::default()
    });
    let open = spells.effects.insert_effect(Effect {
        index: EF_SUMMON as u16,
        subtype: 1,
        ..Effect::default()
    });
    spells.records = vec![
        MonsterSpell {
            index: RSF_S_KIN as u16,
            effect: kin,
            ..MonsterSpell::default()
        },
        MonsterSpell {
            next: Some(MonsterSpellId(0)),
            index: RSF_S_MONSTER as u16,
            effect: open,
            ..MonsterSpell::default()
        },
    ];
    spells.head = Some(MonsterSpellId(1));

    let mut state = GameState::default();
    init_race_allocations(&data, &mut state, &mut TestLog).unwrap();
    let scenarios = [
        (Some(MonsterShapeId(0)), 1, 8, false, [0, 0]),
        (
            Some(MonsterShapeId(1)),
            2,
            8,
            false,
            [RSF_S_KIN, RSF_S_MONSTER],
        ),
        (Some(MonsterShapeId(2)), 1, 8, false, [RSF_S_KIN, 0]),
        (Some(MonsterShapeId(3)), 1, 0, true, [0, 0]),
        (None, 0, 8, false, [RSF_S_KIN, RSF_S_MONSTER]),
        (None, 0, 8, false, [RSF_S_MONSTER, 0]),
    ];
    let seeds = [1, 3, 1234, 2026, 195_911_405];
    // The pinned C candidate decision produced these IDs and Rand_value states.
    // Seeds 3 and 2026 produce a nonzero rank in the two-summon scenario.
    let expected_races = [
        [5, 5, 5, 5, 5],
        [3, 5, 4, 5, 4],
        [0, 0, 0, 0, 0],
        [2, 8, 2, 8, 8],
        [3, 3, 3, 3, 3],
        [7, 5, 7, 5, 7],
    ];
    let one_draw = [
        1_103_527_590,
        3_310_558_080,
        233_191_843,
        2_338_904_795,
        1_678_496_034,
    ];
    let sampled = [
        3_295_386_429,
        2_692_258_143,
        3_709_390_079,
        2_513_352_886,
        3_669_613_934,
    ];
    let expected_states = [
        seeds,
        [sampled[0], one_draw[1], sampled[2], one_draw[3], sampled[4]],
        one_draw,
        sampled,
        [
            sampled[0],
            sampled[1],
            sampled[2],
            3_624_946_103,
            sampled[4],
        ],
        sampled,
    ];
    for (scenario, (shapes, num_shapes, depth, seasonal, spell_flags)) in
        scenarios.into_iter().enumerate()
    {
        let mut current = MonsterRace {
            base: base_b,
            shapes,
            num_shapes,
            ..MonsterRace::default()
        };
        flag_on(&mut current.spell_flags, RSF_SIZE, RSF_HASTE);
        for flag in spell_flags.into_iter().filter(|&flag| flag != FLAG_END) {
            flag_on(&mut current.spell_flags, RSF_SIZE, flag);
        }
        for (index, seed) in seeds.into_iter().enumerate() {
            let mut rng = Rng::default();
            rng.rand_value = seed;
            let selected =
                select_shape_candidate(&data, &mut rng, &mut state, &current, depth, seasonal);
            assert_eq!(
                selected.map_or(0, |race| race.0),
                expected_races[scenario][index],
                "scenario {scenario}, seed {seed}"
            );
            assert_eq!(
                rng.rand_value, expected_states[scenario][index],
                "scenario {scenario}, seed {seed}"
            );
            assert!(state
                .monster_allocations
                .iter()
                .all(|entry| entry.prepared_weight == entry.base_weight));
        }
    }

    let mut rng = Rng::default();
    rng.rand_value = 42;
    assert_eq!(
        select_shape_candidate(
            &data,
            &mut rng,
            &mut state,
            &MonsterRace::default(),
            8,
            false,
        ),
        None
    );
    assert_eq!(rng.rand_value, 42);
}

/// Add a detached object to a live monster's held pile.
/// A failed arena reservation leaves the caller's object intact.
/// Rust ownership signature.
/// Port of `src/mon-util.c:monster_carry:1362-1394`.
pub fn monster_carry(
    game_data: &mut GameData,
    player: &mut Player,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    chunk: ChunkId,
    monster: MonsterId,
    object: &mut Option<DetachedObject>,
) -> bool {
    // src/obj-pile.h:object_stack_t
    const OSTACK_MONSTER: u32 = 0x08;

    let (Some(arena), Some(item)) = (game_state.chunk(chunk), object.as_ref()) else {
        return false;
    };
    let Some(holder) = cave_monster(arena, i32::from(monster.0)).filter(|mon| mon.race.is_some())
    else {
        return false;
    };
    let mut held = LinkCursor::new(holder.held_obj);
    while let Some(entry) = held.advance(|id| arena.object(id), |obj| obj.next) {
        let (id, stack) = entry.expect("held pile link must name a listed object");
        if object_mergeable(
            game_data,
            player,
            stack,
            None,
            &item.real,
            None,
            OSTACK_MONSTER,
        ) {
            object_absorb(
                game_data,
                game_state,
                player,
                messages,
                event_bus,
                Some(chunk),
                ObjectLocation::Listed(ObjectRef {
                    container: ObjectContainer::Chunk,
                    id,
                }),
                ObjectLocation::Detached(object),
            );
            return true;
        }
    }

    let remembered = player.cave.filter(|&known| {
        game_state.cave == Some(chunk) && known != chunk && game_state.chunk(known).is_some()
    });
    if item.known.is_some()
        && remembered
            .and_then(|known| game_state.chunk(known))
            .is_none_or(|known| known.objects.len() < usize::from(arena.obj_max))
    {
        return false;
    }
    let Some(id) = crate::cave::reserve_object_slot(game_state, player, chunk, None) else {
        return false;
    };
    let DetachedObject { mut real, known } = object.take().expect("detached object");
    let index = usize::from(id.0);
    real.grid = Loc::default();
    real.held_m_idx = monster.0;
    real.oidx = id.0;
    real.known = known.as_ref().map(|_| id);
    if let Some(mut known) = known {
        known.oidx = id.0;
        game_state
            .chunk_mut(remembered.expect("remembered chunk"))
            .expect("live remembered chunk")
            .objects[index] = Some(known);
    }
    let arena = game_state.chunk_mut(chunk).expect("live holder chunk");
    let holder = arena.monsters[monster.0 as usize]
        .as_mut()
        .expect("live holder");
    arena.objects[index] = Some(real);
    pile_insert(&mut arena.objects, &mut holder.held_obj, id);
    true
}

#[test]
fn monster_carry_keeps_list_order_and_pairs_known_objects() {
    use crate::cave::cave_new;
    use crate::obj::types::{ObjectBase, ObjectBaseId, ObjectKind};
    use crate::types::misc::ObjectKindId;

    let mut data = GameData::default();
    data.constants.level_monster_max = 2;
    data.object_bases.push(ObjectBase {
        max_stack: 8,
        ..ObjectBase::default()
    });
    data.object_kinds.records.push(ObjectKind {
        base: Some(ObjectBaseId(0)),
        ..ObjectKind::default()
    });
    let mut state = GameState::default();
    let actual = cave_new(&data, &mut state, 3, 3).unwrap();
    let memory = cave_new(&data, &mut state, 3, 3).unwrap();
    state.cave = Some(actual);
    state.chunk_mut(actual).unwrap().monsters[1] = Some(Monster {
        midx: 1,
        race: Some(MonsterRaceId(0)),
        ..Monster::default()
    });
    let grid = Loc { x: 1, y: 1 };
    let mut player = Player::default();
    let mut messages = Messages::default();
    let mut events = EventBus::default();
    let detached = |number| {
        Some(DetachedObject {
            real: Object {
                kind: Some(ObjectKindId(0)),
                grid,
                number,
                ..Object::default()
            },
            known: Some(Object {
                number,
                ..Object::default()
            }),
        })
    };
    let mut item = detached(6);
    assert!(!monster_carry(
        &mut data,
        &mut player,
        &mut messages,
        &mut events,
        &mut state,
        actual,
        MonsterId(1),
        &mut item,
    ));
    assert_eq!(item.as_ref().unwrap().real.grid, grid);
    player.cave = Some(memory);

    for mut item in [item, detached(6), detached(2)] {
        assert!(monster_carry(
            &mut data,
            &mut player,
            &mut messages,
            &mut events,
            &mut state,
            actual,
            MonsterId(1),
            &mut item,
        ));
        assert!(item.is_none());
    }

    let arena = state.chunk(actual).unwrap();
    let remembered = state.chunk(memory).unwrap();
    let first = ObjectId(1);
    let second = ObjectId(2);
    assert_eq!(arena.monsters[1].as_ref().unwrap().held_obj, Some(second));
    assert_eq!(arena.object(second).unwrap().next, Some(first));
    assert_eq!(arena.object(first).unwrap().prev, Some(second));
    assert_eq!(arena.object(first).unwrap().number, 6);
    assert_eq!(arena.object(second).unwrap().number, 8);
    assert!(arena.object(ObjectId(3)).is_none());
    for id in [first, second] {
        let held = arena.object(id).unwrap();
        let known = remembered.object(id).unwrap();
        assert_eq!((held.grid, held.held_m_idx), (Loc::default(), 1));
        assert_eq!((held.oidx, held.known, known.oidx), (id.0, Some(id), id.0));
        assert_eq!(known.number, 6);
    }
}

/// Reveal a camouflaged monster and update its disguise and map memory.
/// Rust ownership signature.
/// Port of `src/mon-util.c:become_aware:715-781`.
pub fn become_aware(
    paths: &Paths,
    game_data: &mut GameData,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    command_queue: &mut CommandQueue,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    log: &mut dyn Log,
    chunk: ChunkId,
    monster: MonsterId,
) {
    use std::ffi::CStr;

    use crate::cave::map::square_note_spot;
    use crate::cave::square::square_delete_object;
    use crate::game::message::msg;
    use crate::list::mon_race_flags::{RF_MIMIC_INV, RF_UNAWARE};
    use crate::list::mon_temp_flags::MFLAG_CAMOUFLAGE;
    use crate::obj::desc::{object_desc, ODESC_BASE};
    use crate::obj::pile::object_copy;
    use crate::player::calcs::PR_ITEMLIST;

    const PU_UPDATE_VIEW: u32 = 0x0000_0020;
    const PU_MONSTERS: u32 = 0x0000_0040;

    let Some(arena) = game_state.chunk_mut(chunk) else {
        return;
    };
    let Some(mon) = usize::try_from(monster.0)
        .ok()
        .and_then(|index| slots::get_mut(&mut arena.monsters, index))
    else {
        return;
    };
    let Some(race_id) = mon.race else {
        return;
    };
    let Some(race) = game_data.monsters.records.get(race_id.0 as usize) else {
        return;
    };
    let grid = mon.grid;
    if flag_off(&mut mon.mflag, MFLAG_SIZE, MFLAG_CAMOUFLAGE) {
        let disguise = mon.mimicked_obj.take();
        let light = race.light != 0;
        let keep_disguise = flag_has(&race.flags, RF_SIZE, RF_MIMIC_INV);
        lore_learn_flag(
            &game_data.constants,
            get_lore(&mut game_state.lore, race_id),
            Some(player),
            Some(race),
            RF_UNAWARE,
        );
        let arena = game_state.chunk(chunk).expect("live monster chunk");
        if let Some((id, item)) = disguise.and_then(|id| arena.object(id).map(|item| (id, item))) {
            let item_grid = item.grid;
            let seen = square_isseen(arena, item_grid);
            let known = item.known.and_then(|id| {
                let remembered = player.cave.filter(|_| game_state.cave == Some(chunk))?;
                game_state.chunk(remembered)?.object(id)
            });
            let mut name = [0; 80];
            let capacity = name.len();
            object_desc(
                game_data,
                game_state,
                &mut name,
                capacity,
                Some(item),
                known,
                ODESC_BASE,
                Some(player),
            );
            if seen {
                let name = CStr::from_bytes_until_nul(&name).expect("a terminated description");
                msg(
                    messages,
                    event_bus,
                    Some(c"The %s was really a monster!"),
                    &[VariadicArg::Text(name.to_owned())],
                );
            }
            let mut held = keep_disguise.then(|| {
                let mut real = Object::default();
                object_copy(&mut real, item);
                real.oidx = 0;
                real.mimicking_m_idx = 0;
                let known = known.map(|item| {
                    let mut copy = Object::default();
                    object_copy(&mut copy, item);
                    copy.oidx = 0;
                    copy.grid = Loc::default();
                    copy
                });
                DetachedObject { real, known }
            });
            let arena = game_state.chunk_mut(chunk).expect("live monster chunk");
            if let Some(item) = slots::get_mut(&mut arena.objects, usize::from(id.0)) {
                item.mimicking_m_idx = 0;
            }
            if held.is_some() {
                monster_carry(
                    game_data, player, messages, event_bus, game_state, chunk, monster, &mut held,
                );
            }
            square_delete_object(
                game_data, game_state, player, rng, messages, event_bus, chunk, item_grid, id,
                false, false,
            );
            update_mon(
                game_data,
                player,
                command_queue,
                event_bus,
                game_state,
                monster,
                chunk,
                false,
            );
        }
        if light {
            player.upkeep.update |= PU_UPDATE_VIEW | PU_MONSTERS;
        }
        player.upkeep.redraw |= PR_MONLIST | PR_ITEMLIST;
    }
    square_note_spot(
        game_data, game_state, player, rng, messages, event_bus, chunk, grid,
    );
    square_light_spot(game_state, player, event_bus, chunk, grid);
}

#[test]
fn camouflaged_monster_reveal_matches_pinned_c() {
    use std::cell::Cell;

    use crate::cave::cave_new;
    use crate::game::event::event_add_handler;
    use crate::game::message::{message_str, messages_init, messages_num};
    use crate::list::mon_race_flags::{RF_MIMIC_INV, RF_UNAWARE};
    use crate::list::mon_temp_flags::MFLAG_CAMOUFLAGE;
    use crate::list::player_timed::TMD_MAX;
    use crate::list::square_flags::SQUARE_VIEW;
    use crate::list::terrain::FEAT_FLOOR;
    use crate::list::terrain_flags::{TF_LOS, TF_PROJECT};
    use crate::list::tvals::TV_LIGHT;
    use crate::mon::types::{MonsterBlow, MonsterLore};
    use crate::obj::types::{ObjectBase, ObjectBaseId, ObjectKind};
    use crate::types::cave::{Feature, TF_SIZE};
    use crate::types::event::{GameEventData, GameEventType};
    use crate::types::misc::{HostDataId, ObjectKindId};

    struct TestLog;
    impl Log for TestLog {}

    thread_local! {
        static MAPS: Cell<i32> = const { Cell::new(0) };
    }

    fn record_map(_: GameEventType, _: Option<&mut GameEventData>, _: Option<HostDataId>) {
        MAPS.set(MAPS.get() + 1);
    }

    let cases = include_str!("../../../parity/tests/fixtures/monster-reveal.tsv");
    assert_eq!(cases.lines().count(), 10);
    for row in cases.lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let values: Vec<i32> = fields[1..23]
            .iter()
            .map(|value| value.parse().unwrap())
            .collect();
        let [camo, disguise, remembered, seen, keep, memory, light, expected @ ..] =
            values.as_slice()
        else {
            panic!("Invalid vector {row}");
        };
        let mut data = GameData {
            features: vec![Feature::default(); FEAT_FLOOR as usize + 1],
            ..GameData::default()
        };
        data.constants.mon_blows_max = 1;
        data.constants.level_monster_max = 3;
        data.constants.max_sight = 6;
        data.constants.max_range = 6;
        for flag in [TF_LOS, TF_PROJECT] {
            flag_on(&mut data.features[FEAT_FLOOR as usize].flags, TF_SIZE, flag);
        }
        let mut race = MonsterRace {
            light: *light,
            ..MonsterRace::default()
        };
        flag_on(&mut race.flags, RF_SIZE, RF_UNAWARE);
        if *keep != 0 {
            flag_on(&mut race.flags, RF_SIZE, RF_MIMIC_INV);
        }
        data.monsters.records.push(race);
        data.object_bases.push(ObjectBase {
            max_stack: 8,
            ..ObjectBase::default()
        });
        data.object_kinds.records.push(ObjectKind {
            base: Some(ObjectBaseId(0)),
            tval: TV_LIGHT,
            sval: 1,
            name: Some(c"& Test lamp~".to_owned()),
            aware: true,
            ..ObjectKind::default()
        });
        let mut state = GameState::default();
        state.lore.records.push(MonsterLore {
            blows: vec![MonsterBlow::default()],
            blow_known: vec![false],
            ..MonsterLore::default()
        });
        let chunk = cave_new(&data, &mut state, 7, 7).unwrap();
        let memory = (*memory != 0).then(|| cave_new(&data, &mut state, 7, 7).unwrap());
        state.cave = Some(chunk);
        state.character_dungeon = true;
        let spot = Loc { x: 4, y: 3 };
        let player_grid = Loc { x: 3, y: 3 };
        let obj = ObjectId(1);
        let mut mon = Monster {
            midx: 1,
            race: Some(MonsterRaceId(0)),
            grid: spot,
            cdis: 1,
            mimicked_obj: (*disguise != 0).then_some(obj),
            ..Monster::default()
        };
        if *camo != 0 {
            flag_on(&mut mon.mflag, MFLAG_SIZE, MFLAG_CAMOUFLAGE);
        }
        let make_item = || Object {
            oidx: obj.0,
            grid: spot,
            kind: Some(ObjectKindId(0)),
            tval: TV_LIGHT as u8,
            sval: 1,
            number: 1,
            ..Object::default()
        };
        let arena = state.chunk_mut(chunk).unwrap();
        arena.mon_max = 2;
        arena.monsters[1] = Some(mon);
        arena.squares[3][4].mon = 1;
        arena.squares[3][4].feat = FEAT_FLOOR as u8;
        arena.squares[3][3].feat = FEAT_FLOOR as u8;
        if *seen != 0 {
            for flag in [SQUARE_SEEN, SQUARE_VIEW] {
                flag_on(&mut arena.squares[3][4].info, SQUARE_SIZE, flag);
            }
        }
        if *disguise != 0 {
            arena.objects[1] = Some(Object {
                known: (*remembered != 0).then_some(obj),
                mimicking_m_idx: 1,
                ..make_item()
            });
            arena.squares[3][4].obj = Some(obj);
        }
        if *remembered != 0 {
            let known = state.chunk_mut(memory.unwrap()).unwrap();
            known.objects[1] = Some(make_item());
            known.squares[3][4].obj = Some(obj);
        }
        let mut player = Player {
            grid: player_grid,
            cave: memory,
            obj_k: Some(Box::default()),
            timed: vec![0; TMD_MAX as usize],
            ..Player::default()
        };
        let mut messages = Messages::default();
        let mut events = EventBus::default();
        MAPS.set(0);
        messages_init(&mut messages);
        event_add_handler(&mut events, GameEventType::EVENT_MAP, record_map, None);

        become_aware(
            &Paths::default(),
            &mut data,
            &mut player,
            &mut Rng::default(),
            &mut messages,
            &mut CommandQueue::default(),
            &mut events,
            &mut state,
            &mut TestLog,
            chunk,
            MonsterId(1),
        );

        let level = state.chunk(chunk).unwrap();
        let mon = level.monsters[1].as_ref().unwrap();
        let held = mon.held_obj.and_then(|id| level.object(id));
        let memory = memory.and_then(|id| state.chunk(id));
        let actual = [
            i32::from(flag_has(&mon.mflag, MFLAG_SIZE, MFLAG_CAMOUFLAGE)),
            i32::from(flag_has(&state.lore.records[0].flags, RF_SIZE, RF_UNAWARE)),
            i32::from(mon.mimicked_obj.is_some()),
            i32::from(level.squares[3][4].obj.is_some()),
            i32::from(level.object(obj).is_some()),
            i32::from(memory.is_some_and(|level| level.squares[3][4].obj.is_some())),
            i32::from(memory.is_some_and(|level| level.object(obj).is_some())),
            held.map_or(0, |item| i32::from(item.number)),
            i32::from(held.is_some_and(|item| item.known.is_some())),
            i32::from(flag_has(&mon.mflag, MFLAG_SIZE, MFLAG_VISIBLE)),
            i32::from(data.object_kinds.records[0].everseen),
            player.upkeep.update as i32,
            player.upkeep.redraw as i32,
            MAPS.get(),
            i32::from(messages_num(&messages)),
        ];
        assert_eq!(actual, expected, "{}", fields[0]);
        assert_eq!(
            message_str(&messages, 0).to_bytes(),
            fields[23].as_bytes(),
            "{}",
            fields[0]
        );
    }
}

/// Forget remembered obstacles before the monster at the end of the path.
/// `src/mon-util.c:path_analyse:212-233` (static).
fn path_analyse(
    game_data: &GameData,
    player: &mut Player,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    chunk: ChunkId,
    grid: Loc,
) {
    let Some(known_chunk) = player.cave else {
        return;
    };
    let mut path = [Loc::default(); 256];
    let len = project_path(
        game_data,
        game_state,
        player,
        chunk,
        &mut path,
        i32::from(game_data.constants.max_range),
        player.grid,
        grid,
        PROJECT_NONE,
    ) as usize;
    for &step in &path[..len.saturating_sub(1)] {
        let blocked = game_state.chunk(known_chunk).is_some_and(|known| {
            square(known, step).is_some() && !square_allowslos(game_data, known, step)
        });
        if blocked {
            let arena = game_state.chunk_mut(chunk).expect("live monster chunk");
            let info = &mut arena.squares[step.y as usize][step.x as usize].info;
            flag_off(info, SQUARE_SIZE, SQUARE_SEEN);
            square_forget(game_state, player, chunk, step);
            square_light_spot(game_state, player, event_bus, chunk, step);
        }
    }
}

/// Update distance, visibility, learned flags and changes in sight.
/// Rust ownership signature.
/// Port of `src/mon-util.c:update_mon:294-480`.
pub fn update_mon(
    game_data: &GameData,
    player: &mut Player,
    command_queue: &mut CommandQueue,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    monster: MonsterId,
    chunk: ChunkId,
    full: bool,
) {
    if game_state.cave != Some(chunk) {
        return;
    }
    let Some(arena) = game_state.chunk(chunk) else {
        return;
    };
    let Some(mon) = cave_monster(arena, i32::from(monster.0)) else {
        return;
    };
    let Some(race_id) = mon.race else {
        return;
    };
    let races = &game_data.monsters.records;
    let Some(race) = races.get(race_id.0 as usize) else {
        return;
    };
    let grid = mon.grid;
    let origin = if game_state.character_dungeon {
        player.grid
    } else {
        Loc {
            x: arena.width / 2,
            y: arena.height / 2,
        }
    };
    let d = if full {
        distance(origin, grid).min(255) as u8
    } else {
        mon.cdis
    };
    let in_bounds = square(arena, grid).is_some();
    let telepathy = player_of_has(Some(player), OF_TELEPATHY)
        && in_bounds
        && !square_isno_esp(arena, grid)
        && square(arena, origin).is_some()
        && !square_isno_esp(arena, origin);
    let nearby = u16::from(d) <= game_data.constants.max_sight;
    let in_los = nearby && in_bounds && square_isview(arena, grid);
    let sensed = nearby && telepathy && monster_is_esp_detectable(races, Some(mon));
    let can_see = in_los && player.timed.get(TMD_BLIND as usize).copied().unwrap_or(0) == 0;
    let infra = can_see && i32::from(d) <= player.state.see_infra;
    let lit = can_see && square_isseen(arena, grid);
    let warm = infra && !flag_has(&race.flags, RF_SIZE, RF_COLD_BLOOD);
    let illuminated = lit
        && (!monster_is_invisible(races, Some(mon)) || player_of_has(Some(player), OF_SEE_INVIS));
    let mut easy = (sensed && in_los) || warm || illuminated;
    let mut visible = flag_has(&mon.mflag, MFLAG_SIZE, MFLAG_MARK) || sensed || easy;
    let was_visible = monster_is_visible(Some(mon));
    let was_easy = monster_is_in_view(Some(mon));
    let camouflaged = monster_is_camouflaged(Some(mon));
    let mimicking = monster_is_mimicking(Some(mon));
    let disguise = mon.mimicked_obj;
    let index = monster.0 as usize;

    if full {
        let arena = game_state.chunk_mut(chunk).expect("live monster chunk");
        arena.monsters[index].as_mut().expect("live monster").cdis = d;
    }
    for (eligible, flag) in [(infra, RF_COLD_BLOOD), (lit, RF_INVISIBLE)] {
        if eligible {
            lore_learn_flag(
                &game_data.constants,
                get_lore(&mut game_state.lore, race_id),
                Some(player),
                Some(race),
                flag,
            );
        }
    }
    if can_see {
        path_analyse(game_data, player, event_bus, game_state, chunk, grid);
    }

    let ignored = disguise.is_some_and(|id| {
        let real = game_state.chunk(chunk).and_then(|arena| arena.object(id));
        let known = player
            .cave
            .and_then(|id| game_state.chunk(id))
            .and_then(|arena| arena.object(real?.known?));
        ignore_item_ok(game_data, game_state, Some(player), real, known)
    });
    if mimicking && ignored {
        visible = false;
        easy = false;
    }
    if let Some(lore) = get_lore(&mut game_state.lore, race_id).filter(|_| visible && telepathy) {
        for flag in [RF_EMPTY_MIND, RF_WEIRD_MIND, RF_SMART, RF_STUPID] {
            flag_on(&mut lore.flags, RF_SIZE, flag);
        }
    }

    if visible != was_visible && (visible || disguise.is_none() || ignored) {
        let arena = game_state.chunk_mut(chunk).expect("live monster chunk");
        let flags = &mut arena.monsters[index].as_mut().expect("live monster").mflag;
        if visible {
            flag_on(flags, MFLAG_SIZE, MFLAG_VISIBLE);
        } else {
            flag_off(flags, MFLAG_SIZE, MFLAG_VISIBLE);
        }
        square_light_spot(game_state, player, event_bus, chunk, grid);
        if player.upkeep.health_who == Some(monster) {
            player.upkeep.redraw |= PR_HEALTH;
        }
        if visible {
            lore_record_sighting(
                &game_data.constants,
                get_lore(&mut game_state.lore, race_id),
                Some(player),
                Some(race),
            );
        }
        player.upkeep.redraw |= PR_MONLIST;
    }
    if easy != was_easy {
        let arena = game_state.chunk_mut(chunk).expect("live monster chunk");
        let flags = &mut arena.monsters[index].as_mut().expect("live monster").mflag;
        if easy {
            flag_on(flags, MFLAG_SIZE, MFLAG_VIEW);
        } else {
            flag_off(flags, MFLAG_SIZE, MFLAG_VIEW);
        }
        if player.opts.opt[OPT_DISTURB_NEAR as usize] && (easy || !camouflaged) {
            disturb(command_queue, event_bus, game_state, Some(player));
        }
        player.upkeep.redraw |= PR_MONLIST;
    }
}

/// Update all live monsters in arena order on the active level.
/// Rust ownership signature.
/// Port of `src/mon-util.c:update_monsters:485-497`.
pub fn update_monsters(
    game_data: &GameData,
    player: &mut Player,
    command_queue: &mut CommandQueue,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    full: bool,
) {
    let Some(chunk) = game_state.cave else {
        return;
    };
    let Some(arena) = game_state.chunk(chunk) else {
        return;
    };
    let end = cave_monster_max(arena).min(i32::from(i16::MAX) + 1);
    for midx in 1..end {
        update_mon(
            game_data,
            player,
            command_queue,
            event_bus,
            game_state,
            MonsterId(midx as i16),
            chunk,
            full,
        );
    }
}

#[test]
fn monster_visibility_preserves_senses_and_transition_side_effects() {
    use std::cell::Cell;

    use crate::cave::cave_new;
    use crate::game::event::event_add_handler;
    use crate::list::mon_temp_flags::MFLAG_CAMOUFLAGE;
    use crate::list::player_timed::TMD_MAX;
    use crate::list::square_flags::{SQUARE_NO_ESP, SQUARE_VIEW};
    use crate::list::terrain_flags::{TF_LOS, TF_PROJECT};
    use crate::mon::types::MonsterLore;
    use crate::obj::types::{OBJ_NOTICE_IGNORE, OF_SIZE};
    use crate::types::cave::{Feature, TF_SIZE};
    use crate::types::event::{
        GameEventData, GameEventType,
        GameEventType::{EVENT_INPUT_FLUSH, EVENT_MAP},
    };
    use crate::types::misc::HostDataId;

    thread_local! {
        static COUNTS: Cell<(u8, u8)> = const { Cell::new((0, 0)) };
    }

    fn record(event: GameEventType, _: Option<&mut GameEventData>, _: Option<HostDataId>) {
        COUNTS.set({
            let (maps, disturbances) = COUNTS.get();
            (
                maps + u8::from(event == EVENT_MAP),
                disturbances + u8::from(event == EVENT_INPUT_FLUSH),
            )
        });
    }

    let mut data = GameData::default();
    data.constants.level_monster_max = 3;
    data.constants.max_sight = 6;
    data.constants.max_range = 6;
    data.features = vec![Feature::default(); 3];
    for flag in [TF_LOS, TF_PROJECT] {
        flag_on(&mut data.features[1].flags, TF_SIZE, flag);
    }
    data.monsters.records.push(MonsterRace::default());
    let mut state = GameState::default();
    state.lore.records.push(MonsterLore::default());
    let chunk = cave_new(&data, &mut state, 9, 9).unwrap();
    let memory = cave_new(&data, &mut state, 9, 9).unwrap();
    state.cave = Some(chunk);
    let grid = Loc { x: 6, y: 4 };
    let id = MonsterId(1);
    let arena = state.chunk_mut(chunk).unwrap();
    arena.mon_max = 3;
    arena.monsters[1] = Some(Monster {
        midx: 1,
        race: Some(MonsterRaceId(0)),
        grid,
        cdis: 99,
        ..Monster::default()
    });
    for square in &mut arena.squares[4][3..=6] {
        square.feat = 1;
    }
    flag_on(&mut arena.squares[4][5].info, SQUARE_SIZE, SQUARE_SEEN);
    for flag in [SQUARE_VIEW, SQUARE_SEEN] {
        flag_on(&mut arena.squares[4][6].info, SQUARE_SIZE, flag);
    }
    let known = state.chunk_mut(memory).unwrap();
    known.squares[4][4].feat = 1;
    known.squares[4][5].feat = 2;
    let mut player = Player {
        cave: Some(memory),
        timed: vec![0; TMD_MAX as usize],
        ..Player::default()
    };
    player.upkeep.health_who = Some(id);
    player.state.see_infra = 2;
    player.opts.opt[OPT_DISTURB_NEAR as usize] = true;
    let mut commands = CommandQueue::default();
    let mut events = EventBus::default();
    event_add_handler(&mut events, EVENT_MAP, record, None);
    event_add_handler(&mut events, EVENT_INPUT_FLUSH, record, None);
    COUNTS.set((0, 0));

    // Pinned C rows: distance, visibility, line of sight, map events, disturbance,
    // sightings, health redraw, monster-list redraw, and learned blood/mind flags.
    for (phase, expected) in [
        (
            "off-level",
            (99, false, false, (0, 0), 0, false, false, false, false),
        ),
        (
            "generated-light",
            (2, true, true, (2, 1), 1, true, true, true, false),
        ),
        (
            "blind-marked",
            (2, true, false, (2, 2), 1, false, true, true, false),
        ),
        (
            "esp-through-blindness",
            (2, true, true, (2, 3), 1, false, true, true, true),
        ),
        (
            "esp-blocked",
            (2, false, false, (3, 4), 1, true, true, true, true),
        ),
        (
            "esp-restored",
            (2, true, true, (4, 5), 2, true, true, true, true),
        ),
        (
            "retained-mimic",
            (2, true, false, (4, 5), 2, false, true, true, true),
        ),
        (
            "ignored-mimic",
            (2, false, false, (5, 5), 2, true, true, true, true),
        ),
        (
            "cold-invisible",
            (2, false, false, (6, 5), 2, false, false, true, true),
        ),
        (
            "see-invisible",
            (2, true, true, (8, 6), 3, true, true, true, true),
        ),
    ] {
        let arena = state.chunk_mut(chunk).unwrap();
        let flags = &mut arena.monsters[1].as_mut().unwrap().mflag;
        match phase {
            "off-level" => (),
            "generated-light" => player.grid = Loc { x: 3, y: 4 },
            "blind-marked" => {
                flag_on(flags, MFLAG_SIZE, MFLAG_MARK);
                state.character_dungeon = true;
                player.grid = Loc { x: 4, y: 4 };
                player.timed[TMD_BLIND as usize] = 2;
            }
            "esp-through-blindness" => {
                flag_off(flags, MFLAG_SIZE, MFLAG_MARK);
                flag_on(&mut player.state.flags, OF_SIZE, OF_TELEPATHY);
            }
            "esp-blocked" => {
                flag_on(&mut arena.squares[4][4].info, SQUARE_SIZE, SQUARE_NO_ESP);
            }
            "esp-restored" => {
                flag_off(&mut arena.squares[4][4].info, SQUARE_SIZE, SQUARE_NO_ESP);
            }
            "retained-mimic" => {
                flag_on(flags, MFLAG_SIZE, MFLAG_CAMOUFLAGE);
                arena.monsters[1].as_mut().unwrap().mimicked_obj = Some(ObjectId(1));
                arena.objects[1] = Some(Object {
                    known: Some(ObjectId(1)),
                    ..Object::default()
                });
                flag_on(&mut arena.squares[4][4].info, SQUARE_SIZE, SQUARE_NO_ESP);
                state.chunk_mut(memory).unwrap().objects[1] = Some(Object::default());
            }
            "ignored-mimic" => {
                let known = state.chunk_mut(memory).unwrap().objects[1]
                    .as_mut()
                    .unwrap();
                known.notice |= OBJ_NOTICE_IGNORE as u8;
            }
            "cold-invisible" => {
                flag_off(flags, MFLAG_SIZE, MFLAG_CAMOUFLAGE);
                arena.monsters[1].as_mut().unwrap().mimicked_obj = None;
                player.timed[TMD_BLIND as usize] = 0;
                for flag in [RF_COLD_BLOOD, RF_INVISIBLE] {
                    flag_on(&mut data.monsters.records[0].flags, RF_SIZE, flag);
                }
            }
            "see-invisible" => {
                flag_on(&mut player.state.flags, OF_SIZE, OF_SEE_INVIS);
            }
            _ => unreachable!(),
        }

        if phase == "off-level" {
            update_mon(
                &data,
                &mut player,
                &mut commands,
                &mut events,
                &mut state,
                id,
                memory,
                true,
            );
        } else {
            update_monsters(
                &data,
                &mut player,
                &mut commands,
                &mut events,
                &mut state,
                phase == "generated-light",
            );
        }
        let arena = state.chunk(chunk).unwrap();
        let mon = arena.monsters[1].as_ref().unwrap();
        let lore = &state.lore.records[0];
        assert_eq!(
            (
                mon.cdis,
                monster_is_visible(Some(mon)),
                monster_is_in_view(Some(mon)),
                COUNTS.get(),
                lore.sights,
                player.upkeep.redraw & PR_HEALTH != 0,
                player.upkeep.redraw & PR_MONLIST != 0,
                flag_has(&lore.flags, RF_SIZE, RF_COLD_BLOOD),
                flag_has(&lore.flags, RF_SIZE, RF_EMPTY_MIND),
            ),
            expected,
            "{phase}",
        );
        assert_eq!(arena.monsters[2].as_ref().unwrap().cdis, 0);
        if phase == "generated-light" {
            assert!(!square_isseen(arena, Loc { x: 5, y: 4 }));
            assert_eq!(state.chunk(memory).unwrap().squares[4][5].feat, 0);
            assert!(flag_has(&lore.flags, RF_SIZE, RF_INVISIBLE));
        }
        player.upkeep.redraw = 0;
    }
}

/// Observe resistance on the player before the acting monster's learning checks.
/// Rust ownership signature.
/// Port of `src/mon-util.c:update_smart_learn:790-837`.
pub fn update_smart_learn(
    game_data: &mut GameData,
    game_state: &mut GameState,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    p: &mut Player,
    chunk: ChunkId,
    monster: MonsterId,
    flag: i32,
    pflag: i32,
    element: i32,
) {
    let index = element as usize;
    let element_ok = index < ELEM_MAX;
    if flag == 0 && !element_ok {
        return;
    }

    if flag != 0 {
        equip_learn_flag(game_data, game_state, messages, event_bus, p, flag);
    }
    if element_ok {
        equip_learn_element(game_data, game_state, messages, event_bus, p, element);
    }
    if !p.opts.opt[OPT_BIRTH_AI_LEARN as usize] {
        return;
    }

    let Some(mon) = game_state
        .chunk_mut(chunk)
        .and_then(|arena| slots::get_mut(&mut arena.monsters, monster.0 as usize))
        .filter(|mon| mon.race.is_some())
    else {
        return;
    };
    let races = &game_data.monsters.records;
    if monster_is_stupid(races, Some(mon))
        || (!monster_is_smart(races, Some(mon)) && rng.one_in_(2))
        || rng.one_in_(100)
    {
        return;
    }

    if flag != 0 {
        if player_of_has(Some(p), flag) {
            flag_on(&mut mon.known_pstate.flags, OF_SIZE, flag);
        } else {
            flag_off(&mut mon.known_pstate.flags, OF_SIZE, flag);
        }
    }
    if pflag != 0 {
        if flag_has(&p.state.pflags, PF_SIZE, pflag) {
            flag_on(&mut mon.known_pstate.pflags, PF_SIZE, pflag);
        } else {
            flag_off(&mut mon.known_pstate.pflags, PF_SIZE, pflag);
        }
    }
    if element_ok {
        mon.known_pstate.res_level[index] = p.state.el_info[index].res_level;
    }
}

#[test]
fn smart_learning_matches_pinned_resistances_and_draw_order() {
    use crate::base::rand::rand_state_init;
    use crate::cave::cave_new;
    use crate::list::elements::ELEM_POIS;
    use crate::list::object_flags::OF_FREE_ACT;
    use crate::list::player_flags::PF_ROCK;

    let mut data = GameData::default();
    data.constants.level_monster_max = 3;
    let mut smart = MonsterRace::default();
    let mut stupid = MonsterRace::default();
    flag_on(&mut smart.flags, RF_SIZE, RF_SMART);
    flag_on(&mut stupid.flags, RF_SIZE, RF_STUPID);
    data.monsters.records = vec![MonsterRace::default(), smart, stupid];
    let mut state = GameState::default();
    let chunk = cave_new(&data, &mut state, 1, 1).unwrap();
    let id = MonsterId(1);
    let element = ELEM_POIS as usize;
    let mut messages = Messages::default();
    let mut events = EventBus::default();
    let seeds = [1, 2, 3, 4, 5, 6, 7, 8, 17, 101, 314_159];

    // The pinned C probe records the index after observing or skipping both
    // RNG gates. A pristine index is zero, one advance is 31, and two is 30.
    for (race, original, allowed, resisted, indices) in [
        (1, None, false, true, [0; 11]),
        (2, None, true, true, [0; 11]),
        (
            0,
            None,
            true,
            true,
            [30, 31, 31, 30, 30, 31, 31, 31, 30, 30, 30],
        ),
        (0, Some(MonsterRaceId(1)), true, true, [31; 11]),
        (1, None, true, false, [31; 11]),
    ] {
        for (seed, expected_index) in seeds.into_iter().zip(indices) {
            let mut rng = Rng::default();
            rand_state_init(&mut rng, seed);
            rng.rand_quick = false;
            let mut p = Player {
                obj_k: Some(Box::default()),
                ..Player::default()
            };
            p.opts.opt[OPT_BIRTH_AI_LEARN as usize] = allowed;
            p.state.el_info[element].res_level = if resisted { 2 } else { -1 };
            let mut mon = Monster {
                race: Some(MonsterRaceId(race)),
                original_race: original,
                ..Monster::default()
            };
            if resisted {
                flag_on(&mut p.state.flags, OF_SIZE, OF_FREE_ACT);
                flag_on(&mut p.state.pflags, PF_SIZE, PF_ROCK);
            } else {
                flag_on(&mut mon.known_pstate.flags, OF_SIZE, OF_FREE_ACT);
                flag_on(&mut mon.known_pstate.pflags, PF_SIZE, PF_ROCK);
                mon.known_pstate.res_level[element] = 2;
            }
            state.chunk_mut(chunk).unwrap().monsters[1] = Some(mon);

            update_smart_learn(
                &mut data,
                &mut state,
                &mut rng,
                &mut messages,
                &mut events,
                &mut p,
                chunk,
                id,
                OF_FREE_ACT,
                PF_ROCK,
                ELEM_POIS,
            );
            let known = &cave_monster(state.chunk(chunk).unwrap(), 1)
                .unwrap()
                .known_pstate;
            let expected = if !resisted {
                (false, false, -1)
            } else if original.is_some() || expected_index == 30 {
                (true, true, 2)
            } else {
                (false, false, 0)
            };
            assert_eq!(rng.state_i, expected_index, "race {race}, seed {seed}");
            assert_eq!(
                (
                    flag_has(&known.flags, OF_SIZE, OF_FREE_ACT),
                    flag_has(&known.pflags, PF_SIZE, PF_ROCK),
                    known.res_level[element],
                ),
                expected,
                "race {race}, seed {seed}",
            );
        }
    }
}

/// Get a random object from a monster's inventory
/// Port of `src/mon-util.c:get_random_monster_object:1399-1416`.
pub fn get_random_monster_object(
    game_data: &GameData,
    rng: &mut Rng,
    chunk: &Chunk<Object, Monster>,
    monster: MonsterId,
) -> Option<ObjectId> {
    use crate::list::kind_flags::KF_QUEST_ART;
    use crate::obj::types::KF_SIZE;

    let mon = cave_monster(chunk, i32::from(monster.0))?;
    let mut held = LinkCursor::new(mon.held_obj);
    let mut picked = None;
    let mut count = 0;
    while let Some(Ok((id, object))) = held.advance(|id| chunk.object(id), |object| object.next) {
        let quest_artifact = object.artifact.is_some()
            && object
                .kind
                .and_then(|kind| game_data.object_kinds.records.get(kind.0 as usize))
                .is_some_and(|kind| flag_has(&kind.kind_flags, KF_SIZE, KF_QUEST_ART));
        if quest_artifact {
            continue;
        }
        count += 1;
        if rng.one_in_(count) {
            picked = Some(id);
        }
    }
    picked
}

/// Apply the fear reaction after damage has already been deducted.
/// Port of `src/mon-util.c:monster_scared_by_damage:1131-1173`.
fn monster_scared_by_damage(
    transition: &mut MonsterTransition<'_>,
    log: &mut dyn Log,
    damage: i32,
) -> bool {
    use crate::list::mon_timed::MON_TMD_FEAR;
    use crate::mon::predicate::monster_can_be_scared;
    use crate::mon::timed::{
        mon_clear_timed, mon_dec_timed, mon_inc_timed, MON_TMD_FLG_NOFAIL, MON_TMD_FLG_NOMESSAGE,
    };

    let Some(chunk) = transition.state.chunk(transition.chunk) else {
        return false;
    };
    let Some(monster) = cave_monster(chunk, i32::from(transition.monster.0))
        .filter(|monster| monster.race.is_some())
    else {
        return false;
    };
    let current_fear = i32::from(monster.m_timed[MON_TMD_FEAR as usize]);
    if current_fear != 0 {
        let relief = transition.rng.randint1(damage);
        if relief < current_fear {
            mon_dec_timed(transition, log, MON_TMD_FEAR, relief, MON_TMD_FLG_NOMESSAGE);
        } else {
            mon_clear_timed(transition, log, MON_TMD_FEAR, MON_TMD_FLG_NOMESSAGE);
        }
        return false;
    }

    let hp = i32::from(monster.hp);
    let max_hp = i32::from(monster.maxhp);
    if !monster_can_be_scared(
        &transition.data.monsters.records,
        chunk,
        transition.rng,
        Some(monster),
    ) {
        return false;
    }

    let percentage = 100 * hp / max_hp;
    let low_hp = transition.rng.randint1(10) >= percentage;
    let big_hit = damage >= hp && transition.rng.randint0(100) < 80;
    if !low_hp && !big_hit {
        return false;
    }

    let mut time = transition.rng.randint1(10);
    if damage >= hp && percentage > 7 {
        time += 20;
    } else {
        time += (11 - percentage) * 5;
    }
    mon_inc_timed(
        transition,
        log,
        MON_TMD_FEAR,
        time,
        MON_TMD_FLG_NOMESSAGE | MON_TMD_FLG_NOFAIL,
        false,
    );
    true
}

#[test]
fn live_damage_fear_matches_pinned_c() {
    use crate::cave::cave_new;
    use crate::game::message::{messages_init, messages_num};
    use crate::list::mon_race_flags::RF_NO_FEAR;
    use crate::list::mon_timed::MON_TMD_FEAR;
    use crate::mon::msg::show_monster_messages;
    use crate::mon::types::{MonsterGroup, MonsterGroupInfo, MonsterGroupRole};

    struct TestLog;
    impl Log for TestLog {}

    let cases = include_str!("../../../parity/tests/fixtures/monster-damage-fear.tsv");
    let mut cases = cases.lines();
    assert_eq!(
        cases.next(),
        Some("seed\tdamage\thp\tmaxhp\tfear\trole\tgroup_size\timmune\ttracked\tacquired\ttimer\trng\tredraw\tmessages")
    );
    let id = MonsterId(1);
    let mut data = GameData::default();
    data.constants.level_monster_max = 5;
    data.monsters.records.push(MonsterRace {
        name: Some(c"Lumen".to_owned()),
        ..MonsterRace::default()
    });
    for row in cases {
        let fields: Vec<&str> = row.split('\t').collect();
        let [seed, damage, hp, maxhp, fear, role, group_size, immune, tracked, acquired, timer, random, redraw, messages] =
            fields.as_slice()
        else {
            panic!("invalid monster damage fear row {row}");
        };
        let role = match *role {
            "0" => MonsterGroupRole::MON_GROUP_LEADER,
            "1" => MonsterGroupRole::MON_GROUP_SERVANT,
            "2" => MonsterGroupRole::MON_GROUP_BODYGUARD,
            "3" => MonsterGroupRole::MON_GROUP_MEMBER,
            other => panic!("unexpected group role {other}"),
        };
        let flags = &mut data.monsters.records[0].flags;
        flag_off(flags, RF_SIZE, RF_NO_FEAR);
        if *immune == "1" {
            flag_on(flags, RF_SIZE, RF_NO_FEAR);
        }
        let mut state = GameState::default();
        messages_init(&mut state.messages);
        let chunk = cave_new(&data, &mut state, 1, 1).unwrap();
        state.cave = Some(chunk);
        let mut monster = Monster {
            race: Some(MonsterRaceId(0)),
            midx: 1,
            hp: hp.parse().unwrap(),
            maxhp: maxhp.parse().unwrap(),
            ..Monster::default()
        };
        monster.group_info[0] = MonsterGroupInfo { index: 1, role };
        monster.m_timed[MON_TMD_FEAR as usize] = fear.parse().unwrap();
        flag_on(&mut monster.mflag, MFLAG_SIZE, MFLAG_VISIBLE);
        let arena = state.chunk_mut(chunk).unwrap();
        arena.mon_max = 2;
        arena.monsters[1] = Some(monster);
        arena.squares[0][0].mon = id.0;
        arena.monster_groups[1] = Some(MonsterGroup {
            index: 1,
            leader: 1,
            member_list: (1..=group_size.parse().unwrap()).map(MonsterId).collect(),
        });

        let mut player = Player::default();
        player.upkeep.health_who = (*tracked == "1").then_some(id);
        let mut rng = Rng::default();
        rng.rand_quick = true;
        rng.rand_value = seed.parse().unwrap();
        let mut events = EventBus::default();
        let became_afraid = monster_scared_by_damage(
            &mut MonsterTransition {
                data: &mut data,
                player: &mut player,
                rng: &mut rng,
                events: &mut events,
                state: &mut state,
                chunk,
                monster: id,
                panel_contains: &|_| true,
                relocate: &mut |_, _, _, _, _, _, _, _| panic!("fear relocated the monster"),
            },
            &mut TestLog,
            damage.parse().unwrap(),
        );
        show_monster_messages(
            &data,
            &player,
            &mut state.messages,
            &mut events,
            &mut state.monster_messages,
        );
        let actual_timer = cave_monster(state.chunk(chunk).unwrap(), i32::from(id.0))
            .unwrap()
            .m_timed[MON_TMD_FEAR as usize];
        assert_eq!(
            (
                became_afraid,
                actual_timer,
                rng.rand_value,
                player.upkeep.redraw,
                messages_num(&state.messages)
            ),
            (
                *acquired == "1",
                timer.parse().unwrap(),
                random.parse().unwrap(),
                redraw.parse().unwrap(),
                messages.parse().unwrap()
            ),
            "{row}",
        );
    }
}

/// Apply damage from a monster or another nonplayer source.
/// Port of `src/mon-util.c:mon_take_nonplayer_hit:1187-1240`.
pub fn mon_take_nonplayer_hit(
    transition: &mut MonsterTransition<'_>,
    paths: &Paths,
    messages: &mut Messages,
    command_queue: &mut CommandQueue,
    target: &mut crate::types::target::Target,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn Log,
    dam: i32,
    hurt_msg: i32,
    die_msg: i32,
) -> bool {
    use crate::list::mon_message::MON_MSG_NONE;
    use crate::list::mon_timed::MON_TMD_FEAR;
    use crate::mon::make::delete_monster_idx;
    use crate::mon::msg::{add_monster_message, message_pain};
    use crate::mon::predicate::monster_is_unique;

    let Some(monster) = transition.monster() else {
        return false;
    };
    let damage = if monster_is_unique(&transition.data.monsters.records, Some(monster))
        || transition.player.upkeep.arena_level
    {
        dam.min(i32::from(monster.hp))
    } else {
        dam
    };
    if transition.state.cave == Some(transition.chunk)
        && transition.player.upkeep.health_who == Some(transition.monster)
    {
        transition.player.upkeep.redraw |= PR_HEALTH;
    }
    monster_wake(transition, log, false, 0);
    let monster = transition.monster_mut().expect("live monster");
    monster.hp = monster.hp.wrapping_sub(damage as i16);
    let dead = monster.hp < 0;
    if dead && monster.original_race.is_some() {
        // Shape changes write through the game state. Keep those messages in
        // the same queue as the damage and death consequences.
        std::mem::swap(messages, &mut transition.state.messages);
        monster_revert_shape(transition);
        std::mem::swap(messages, &mut transition.state.messages);
    }

    let state = &mut *transition.state;
    let monster = slots::get(&state.chunks, transition.chunk.0)
        .and_then(|chunk| cave_monster(chunk, i32::from(transition.monster.0)))
        .expect("live monster");
    if dead {
        add_monster_message(
            &mut transition.player.upkeep,
            &mut state.monster_messages,
            transition.chunk,
            monster,
            (transition.panel_contains)(monster.grid),
            die_msg,
            false,
        );
        monster_death(
            transition,
            paths,
            messages,
            command_queue,
            target,
            ui,
            log,
            false,
        );
        delete_monster_idx(
            paths,
            transition.data,
            transition.player,
            transition.rng,
            messages,
            command_queue,
            transition.events,
            target,
            transition.state,
            ui,
            log,
            transition.chunk,
            transition.monster,
        );
        return true;
    }

    if !monster_is_camouflaged(Some(monster)) {
        if hurt_msg != MON_MSG_NONE {
            add_monster_message(
                &mut transition.player.upkeep,
                &mut state.monster_messages,
                transition.chunk,
                monster,
                (transition.panel_contains)(monster.grid),
                hurt_msg,
                false,
            );
        } else if damage > 0 {
            message_pain(
                &mut transition.player.upkeep,
                &mut state.monster_messages,
                transition.chunk,
                monster,
                (transition.panel_contains)(monster.grid),
                damage,
            );
        }
    }
    if monster.m_timed[MON_TMD_FEAR as usize] == 0 && damage > 0 {
        monster_scared_by_damage(transition, log, damage);
    }
    false
}

#[cfg(test)]
fn nonplayer_damage_trace(terrain_damage: bool) -> String {
    use crate::cave::cave_new;
    use crate::game::message::{message_str, messages_init, messages_num};
    use crate::list::mon_message::{MON_MSG_CATCH_FIRE, MON_MSG_DISINTEGRATES, MON_MSG_NONE};
    use crate::list::mon_race_flags::{RF_IM_COLD, RF_IM_FIRE, RF_UNIQUE};
    use crate::list::mon_temp_flags::{MFLAG_AWARE, MFLAG_CAMOUFLAGE};
    use crate::list::mon_timed::{MON_TMD_FEAR, MON_TMD_SLEEP};
    use crate::list::terrain::{FEAT_FLOOR, FEAT_LAVA};
    use crate::list::terrain_flags::{TF_FIERY, TF_PASSABLE};
    use crate::mon::group::monster_group_assign;
    use crate::mon::msg::show_monster_messages;
    use crate::mon::types::{MonsterGroupInfo, MonsterLore, MonsterPain, MonsterPainId, GROUP_MAX};
    use crate::types::cave::{Feature, TF_SIZE};
    use crate::types::misc::MonsterBaseId;
    use crate::types::state::Ui;
    use crate::types::target::Target;
    use std::fmt::Write;

    struct TestHost;
    impl Log for TestHost {}
    impl Ui for TestHost {}

    const UNIQUE: u8 = 1;
    const ARENA: u8 = 2;
    const CAMOUFLAGED: u8 = 4;
    const TRACKED: u8 = 8;
    const SHAPED: u8 = 16;
    const FIERY: u8 = 32;
    const FIRE_IMMUNE: u8 = 64;
    const COLD_IMMUNE: u8 = 128;
    const MONSTER: MonsterId = MonsterId(7);
    const GRID: Loc = Loc { x: 4, y: 4 };
    let cases: &[(&str, i16, i32, i16, i32, u8)] = if terrain_damage {
        &[
            ("harmless", 40, 0, 0, MON_MSG_NONE, 0),
            ("fire-immune", 40, 0, 0, MON_MSG_NONE, FIERY | FIRE_IMMUNE),
            ("cold-immune", 250, 0, 0, MON_MSG_NONE, FIERY | COLD_IMMUNE),
            ("survival", 220, 0, 10, MON_MSG_NONE, FIERY | TRACKED),
            ("lethal", 40, 0, 0, MON_MSG_NONE, FIERY | TRACKED),
            ("unique", 40, 0, 0, MON_MSG_NONE, FIERY | UNIQUE),
            ("arena", 40, 0, 0, MON_MSG_NONE, FIERY | ARENA),
            (
                "shape-death",
                40,
                0,
                0,
                MON_MSG_NONE,
                FIERY | SHAPED | TRACKED,
            ),
        ]
    } else {
        &[
            ("lethal", 9, 10, 0, MON_MSG_NONE, TRACKED),
            ("exact", 9, 9, 0, MON_MSG_CATCH_FIRE, TRACKED),
            ("unique", 9, 15, 0, MON_MSG_CATCH_FIRE, UNIQUE),
            ("arena", 9, 15, 0, MON_MSG_CATCH_FIRE, ARENA),
            ("camouflaged", 15, 5, 10, MON_MSG_CATCH_FIRE, CAMOUFLAGED),
            ("pain", 40, 8, 0, MON_MSG_NONE, 0),
            ("zero", 40, 0, 0, MON_MSG_NONE, 0),
            ("already-afraid", 15, 1, 5, MON_MSG_CATCH_FIRE, 0),
            ("shape-death", 9, 10, 0, MON_MSG_NONE, SHAPED | TRACKED),
        ]
    };
    let mut trace = String::new();
    for seed in [0, 17, 91, 1234, 100000, u32::MAX] {
        for &(scenario, hp, damage, fear, hurt_msg, flags) in cases {
            let mut data = GameData {
                features: vec![
                    Feature::default();
                    (if terrain_damage {
                        FEAT_LAVA
                    } else {
                        FEAT_FLOOR
                    }) as usize
                        + 1
                ],
                ..GameData::default()
            };
            data.constants.level_monster_max = 8;
            flag_on(
                &mut data.features[FEAT_FLOOR as usize].flags,
                TF_SIZE,
                TF_PASSABLE,
            );
            if terrain_damage {
                let mut lava = data.features[FEAT_FLOOR as usize].clone();
                flag_on(&mut lava.flags, TF_SIZE, TF_FIERY);
                lava.resist_flag = RF_IM_COLD;
                data.features[FEAT_LAVA as usize] = lava;
            }
            data.monster_pain.push(MonsterPain {
                messages: [
                    c"twitch[es|].",
                    c"wince[s|].",
                    c"flinch[es|].",
                    c"stagger[s|].",
                    c"shake[s|].",
                    c"reel[s|].",
                    c"tremble[s|].",
                ]
                .map(|message| Some(message.into())),
                ..MonsterPain::default()
            });
            data.monster_bases.push(MonsterBase {
                pain: Some(MonsterPainId(0)),
                ..MonsterBase::default()
            });
            data.monsters.records = [(0, c"Original", 115), (1, c"Lumen", 110)]
                .map(|(ridx, name, speed)| MonsterRace {
                    ridx,
                    name: Some(name.into()),
                    base: Some(MonsterBaseId(0)),
                    speed,
                    cur_num: 1,
                    ..MonsterRace::default()
                })
                .into();
            if flags & UNIQUE != 0 {
                flag_on(&mut data.monsters.records[1].flags, RF_SIZE, RF_UNIQUE);
            }
            if flags & FIRE_IMMUNE != 0 {
                flag_on(&mut data.monsters.records[1].flags, RF_SIZE, RF_IM_FIRE);
            }
            if flags & COLD_IMMUNE != 0 {
                flag_on(&mut data.monsters.records[1].flags, RF_SIZE, RF_IM_COLD);
            }
            if terrain_damage && flags & SHAPED != 0 {
                flag_on(&mut data.monsters.records[0].flags, RF_SIZE, RF_IM_FIRE);
            }
            let mut state = GameState::default();
            state.lore.records = vec![MonsterLore::default(); 2];
            let cave = cave_new(&data, &mut state, 9, 9).unwrap();
            let memory = cave_new(&data, &mut state, 9, 9).unwrap();
            state.cave = Some(cave);
            let mut player = Player {
                cave: Some(memory),
                ..Player::default()
            };
            player.upkeep.arena_level = flags & ARENA != 0;
            player.upkeep.health_who = (flags & TRACKED != 0).then_some(MONSTER);
            let mut monster = Monster {
                midx: i32::from(MONSTER.0),
                race: Some(MonsterRaceId(1)),
                original_race: (flags & SHAPED != 0).then_some(MonsterRaceId(0)),
                grid: GRID,
                hp,
                maxhp: if terrain_damage { 250 } else { 50 },
                mspeed: 110,
                ..Monster::default()
            };
            flag_on(&mut monster.mflag, MFLAG_SIZE, MFLAG_VISIBLE);
            if flags & CAMOUFLAGED != 0 {
                flag_on(&mut monster.mflag, MFLAG_SIZE, MFLAG_CAMOUFLAGE);
            }
            monster.m_timed[MON_TMD_SLEEP as usize] = 4;
            monster.m_timed[MON_TMD_FEAR as usize] = fear;
            let chunk = state.chunk_mut(cave).unwrap();
            let index = MONSTER.0 as usize;
            chunk.monsters[index] = Some(monster);
            chunk.mon_cnt = 1;
            chunk.mon_max = 8;
            let square = &mut chunk.squares[GRID.y as usize][GRID.x as usize];
            square.mon = MONSTER.0;
            square.feat = if flags & FIERY != 0 {
                FEAT_LAVA
            } else {
                FEAT_FLOOR
            } as u8;
            monster_group_assign(
                &data,
                &mut TestHost,
                chunk,
                MONSTER,
                &[MonsterGroupInfo::default(); GROUP_MAX],
                false,
            );
            let group = chunk.monsters[index].as_ref().unwrap().group_info[0].index as usize;
            let mut rng = Rng::default();
            rng.rand_value = seed;
            let mut events = EventBus::default();
            let mut messages = Messages::default();
            messages_init(&mut messages);
            let mut transition = MonsterTransition {
                data: &mut data,
                player: &mut player,
                rng: &mut rng,
                events: &mut events,
                state: &mut state,
                chunk: cave,
                monster: MONSTER,
                panel_contains: &|_| true,
                relocate: &mut |_, _, _, _, _, _, _, _| panic!("the floor supports both races"),
            };
            let died = if terrain_damage {
                monster_take_terrain_damage(
                    &mut transition,
                    &Paths::default(),
                    &mut messages,
                    &mut CommandQueue::default(),
                    &mut Target::default(),
                    &mut TestHost,
                    &mut TestHost,
                );
                transition.monster().is_none()
            } else {
                mon_take_nonplayer_hit(
                    &mut transition,
                    &Paths::default(),
                    &mut messages,
                    &mut CommandQueue::default(),
                    &mut Target::default(),
                    &mut TestHost,
                    &mut TestHost,
                    damage,
                    hurt_msg,
                    MON_MSG_DISINTEGRATES,
                )
            };
            show_monster_messages(
                &data,
                &player,
                &mut messages,
                &mut events,
                &mut state.monster_messages,
            );
            let chunk = state.chunk(cave).unwrap();
            let monster = chunk.monsters[index].as_ref().unwrap();
            let latest = message_str(&messages, 0).to_str().unwrap();
            let prior = message_str(&messages, 1).to_str().unwrap();
            writeln!(
                trace,
                "{scenario}\t{seed}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                u8::from(died),
                monster.hp,
                monster.m_timed[MON_TMD_SLEEP as usize],
                monster.m_timed[MON_TMD_FEAR as usize],
                u8::from(flag_has(&monster.mflag, MFLAG_SIZE, MFLAG_AWARE)),
                chunk.squares[GRID.y as usize][GRID.x as usize].mon,
                chunk.mon_cnt,
                u8::from(chunk.monster_groups[group].is_some()),
                u8::from(player.upkeep.health_who == Some(MONSTER)),
                rng.rand_value,
                player.upkeep.redraw,
                player.upkeep.notice,
                messages_num(&messages),
                if latest.is_empty() { "-" } else { latest },
                if prior.is_empty() { "-" } else { prior },
            )
            .unwrap();
        }
    }
    trace
}

#[test]
fn nonplayer_monster_damage_matches_pinned_c() {
    assert_eq!(
        nonplayer_damage_trace(false),
        include_str!("../../../parity/tests/fixtures/nonplayer-monster-damage.tsv")
    );
}

#[test]
fn monster_terrain_damage_matches_pinned_c() {
    let actual = nonplayer_damage_trace(true);
    let expected = include_str!("../../../parity/tests/fixtures/monster-terrain-damage.tsv");
    for (index, (got, want)) in actual.lines().zip(expected.lines()).enumerate() {
        assert_eq!(got, want, "trace line {}", index + 1);
    }
    assert_eq!(actual, expected);
}

/// Drop a defeated monster's property and record the lore and quest effects.
/// Port of `src/mon-util.c:monster_death:951-1008`.
pub fn monster_death(
    transition: &mut MonsterTransition<'_>,
    paths: &Paths,
    messages: &mut Messages,
    command_queue: &mut CommandQueue,
    target: &mut crate::types::target::Target,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn Log,
    stats: bool,
) {
    use crate::cave::square::square_delete_object;
    use crate::list::origins::{
        ORIGIN_DROP, ORIGIN_DROP_BREED, ORIGIN_DROP_PIT, ORIGIN_DROP_POLY, ORIGIN_DROP_SPECIAL,
        ORIGIN_DROP_SUMMON, ORIGIN_DROP_UNKNOWN, ORIGIN_DROP_VAULT, ORIGIN_DROP_WIZARD,
        ORIGIN_STOLEN,
    };
    use crate::mon::lore::lore_treasure;
    use crate::mon::predicate::monster_is_unique;
    use crate::obj::pile::{drop_listed_near, pile_excise};
    use crate::obj::tval::tval_is_money;
    use crate::player::quest::check_defeated_monster;

    let Some(monster) = transition.monster() else {
        return;
    };
    let grid = monster.grid;
    let race = monster.race.expect("live monster race");
    let mimic = monster.mimicked_obj;
    let visible = monster_is_visible(Some(monster))
        || monster_is_unique(&transition.data.monsters.records, Some(monster));
    if let Some(mimic) = mimic {
        square_delete_object(
            transition.data,
            transition.state,
            transition.player,
            transition.rng,
            messages,
            transition.events,
            transition.chunk,
            grid,
            mimic,
            true,
            true,
        );
        transition.monster_mut().expect("live monster").mimicked_obj = None;
    }

    let mut dump_item = 0;
    let mut dump_gold = 0;
    loop {
        let chunk = transition
            .state
            .chunk_mut(transition.chunk)
            .expect("monster chunk");
        let monster = slots::get_mut(&mut chunk.monsters, transition.monster.0 as usize)
            .expect("live monster");
        let Some(id) = monster.held_obj else {
            break;
        };
        slots::get_mut(&mut chunk.objects, usize::from(id.0))
            .expect("carried item")
            .held_m_idx = 0;
        pile_excise(&mut chunk.objects, &mut monster.held_obj, id);
        let object =
            slots::get_mut(&mut chunk.objects, usize::from(id.0)).expect("unlinked carried item");
        if !stats {
            match (tval_is_money(Some(object)), i32::from(object.origin)) {
                (true, ORIGIN_STOLEN) => {}
                (true, _) => dump_gold += 1,
                (
                    false,
                    ORIGIN_DROP | ORIGIN_DROP_PIT | ORIGIN_DROP_VAULT | ORIGIN_DROP_SUMMON
                    | ORIGIN_DROP_SPECIAL | ORIGIN_DROP_BREED | ORIGIN_DROP_POLY
                    | ORIGIN_DROP_WIZARD,
                ) => {
                    dump_item += 1;
                }
                _ => {}
            }
            if !visible {
                object.origin = ORIGIN_DROP_UNKNOWN as u8;
            }
        }
        drop_listed_near(
            transition.data,
            transition.state,
            transition.player,
            transition.rng,
            messages,
            transition.events,
            transition.chunk,
            id,
            0,
            grid,
            true,
            false,
        );
    }

    if visible && (dump_item != 0 || dump_gold != 0) {
        let state = &mut *transition.state;
        let monster = slots::get(&state.chunks, transition.chunk.0)
            .and_then(|chunk| cave_monster(chunk, i32::from(transition.monster.0)));
        lore_treasure(
            transition.data,
            &mut state.lore,
            transition.rng,
            Some(transition.player),
            monster,
            dump_item,
            dump_gold,
        );
    }
    transition.player.upkeep.redraw |= PR_MONLIST;
    check_defeated_monster(
        paths,
        transition.data,
        transition.rng,
        messages,
        command_queue,
        transition.events,
        target,
        transition.state,
        ui,
        log,
        transition.player,
        race,
        grid,
    );
}

/// Apply fiery terrain damage through the normal nonplayer damage path.
/// Port of `src/mon-util.c:monster_take_terrain_damage:1321-1336`.
pub fn monster_take_terrain_damage(
    transition: &mut MonsterTransition<'_>,
    paths: &Paths,
    messages: &mut Messages,
    command_queue: &mut CommandQueue,
    target: &mut crate::types::target::Target,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn Log,
) {
    use crate::cave::square::square_isfiery;
    use crate::list::mon_message::{MON_MSG_CATCH_FIRE, MON_MSG_DISINTEGRATES};
    use crate::list::mon_race_flags::RF_IM_FIRE;

    let Some(monster) = transition.monster() else {
        return;
    };
    let Some(chunk) = transition.state.chunk(transition.chunk) else {
        return;
    };
    if !square_isfiery(transition.data, chunk, monster.grid) {
        return;
    }
    let Some(race) = monster
        .race
        .and_then(|id| transition.data.monsters.records.get(id.0 as usize))
    else {
        return;
    };
    if !flag_has(&race.flags, RF_SIZE, RF_IM_FIRE) {
        let damage = 100 + transition.rng.randint1(100);
        mon_take_nonplayer_hit(
            transition,
            paths,
            messages,
            command_queue,
            target,
            ui,
            log,
            damage,
            MON_MSG_CATCH_FIRE,
            MON_MSG_DISINTEGRATES,
        );
    }
}

/// Apply shared kill consequences for ordinary combat and arena defeat.
/// Port of `src/mon-util.c:player_kill_monster:1013-1126`.
fn player_kill_monster(
    transition: &mut MonsterTransition<'_>,
    paths: &Paths,
    messages: &mut Messages,
    command_queue: &mut CommandQueue,
    target: &mut crate::types::target::Target,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn Log,
    timed_hooks: &mut dyn crate::player::timed::PlayerTimedHooks,
    note: Option<&std::ffi::CStr>,
) {
    use crate::base::form::strnfmt;
    use crate::base::util::my_strcap;
    use crate::game::input::get_check;
    use crate::list::history_types::HIST_SLAY_UNIQUE;
    use crate::list::message::{MSG_KILL, MSG_KILL_KING, MSG_KILL_UNIQUE};
    use crate::list::player_timed::TMD_BLOODLUST;
    use crate::mon::desc::{MDESC_DEFAULT, MDESC_IND_VIS, MDESC_SHOW};
    use crate::mon::lore::lore_record_player_victory;
    use crate::mon::make::delete_monster_idx;
    use crate::mon::predicate::{monster_is_destroyed, monster_is_unique};
    use crate::player::calcs::{notice_stuff, PlayerDisplay};
    use crate::player::history::history_add;
    use crate::player::player_exp_gain;
    use crate::player::timed::{player_inc_timed, PlayerTimedContext};
    use crate::player::util::{player_over_exert, PY_EXERT_CONF, PY_EXERT_HALLU};
    use std::cell::RefCell;
    use std::ffi::CStr;

    if transition
        .monster()
        .is_some_and(|monster| monster.original_race.is_some())
    {
        std::mem::swap(messages, &mut transition.state.messages);
        monster_revert_shape(transition);
        std::mem::swap(messages, &mut transition.state.messages);
    }
    let monster = transition.monster().expect("the defeated monster");
    let race_id = monster.race.expect("the defeated monster's race");
    let races = &transition.data.monsters.records;
    let race = &races[race_id.0 as usize];
    let unique = monster_is_unique(races, Some(monster));
    let visible = monster_is_visible(Some(monster));
    let destroyed = monster_is_destroyed(races, Some(monster));
    let experience = i64::from(race.mexp) * i64::from(race.level);
    let sound = if !unique {
        MSG_KILL
    } else if race.base == lookup_monster_base(&transition.data.monster_bases, Some(c"Morgoth")) {
        MSG_KILL_KING
    } else {
        MSG_KILL_UNIQUE
    };
    let in_panel = (transition.panel_contains)(monster.grid);
    let show_death = note.is_none_or(|note| note.to_bytes().len() > 1);
    let mut name = [0; 80];
    let mut history = [0; 80];
    if show_death {
        let mode = MDESC_DEFAULT | if note.is_some() { MDESC_COMMA } else { 0 };
        monster_desc(races, in_panel, &mut name, 80, Some(monster), mode);
    }
    if unique {
        let mut unique_name = [0; 80];
        monster_desc(
            races,
            in_panel,
            &mut unique_name,
            80,
            Some(monster),
            MDESC_SHOW | MDESC_IND_VIS,
        );
        let unique_name = CStr::from_bytes_until_nul(&unique_name).expect("terminated unique name");
        strnfmt(
            &mut history,
            80,
            Some(c"Killed %s"),
            &[VariadicArg::Text(unique_name.to_owned())],
        );
    }

    if show_death {
        notice_stuff(
            transition.data,
            transition.state,
            messages,
            command_queue,
            transition.events,
            transition.player,
            &mut |_, _, _, _, prompt| get_check(ui, Some(prompt)),
        );
        if let Some(note) = note {
            my_strcap(Some(&mut name));
            let name = CStr::from_bytes_until_nul(&name).expect("terminated monster name");
            msgt(
                transition.player,
                messages,
                transition.events,
                sound as u32,
                Some(c"%s%s"),
                &[
                    VariadicArg::Text(name.to_owned()),
                    VariadicArg::Text(note.to_owned()),
                ],
            );
        } else {
            let name = CStr::from_bytes_until_nul(&name).expect("terminated monster name");
            let format = if !visible {
                c"You have killed %s."
            } else if destroyed {
                c"You have destroyed %s."
            } else {
                c"You have slain %s."
            };
            msgt(
                transition.player,
                messages,
                transition.events,
                sound as u32,
                Some(format),
                &[VariadicArg::Text(name.to_owned())],
            );
        }
    }

    let level = i64::from(transition.player.lev);
    let fraction = ((experience % level) * 0x10000 / level) + i64::from(transition.player.exp_frac);
    let carry = i64::from(fraction >= 0x10000);
    let gain = (experience / level + carry) as i32;
    transition.player.exp_frac = (fraction - carry * 0x10000) as u16;
    if unique {
        transition.data.monsters.records[race_id.0 as usize].max_num = 0;
        let history = CStr::from_bytes_until_nul(&history).expect("terminated history entry");
        history_add(Some(transition.player), Some(history), HIST_SLAY_UNIQUE);
    }
    {
        let frontend = RefCell::new(&mut *ui);
        let display = PlayerDisplay {
            character_generated: transition.state.character_dungeon,
            map_is_visible: &|| frontend.borrow_mut().map_is_visible(),
        };
        player_exp_gain(
            transition.data,
            transition.state,
            transition.rng,
            messages,
            command_queue,
            transition.events,
            &display,
            transition.player,
            gain,
        );
    }

    monster_death(
        transition,
        paths,
        messages,
        command_queue,
        target,
        ui,
        log,
        false,
    );

    if transition.player.timed[TMD_BLOODLUST as usize] != 0 {
        std::mem::swap(messages, &mut transition.state.messages);
        let context = &mut PlayerTimedContext {
            data: transition.data,
            state: transition.state,
            player: transition.player,
            rng: transition.rng,
            commands: command_queue,
            events: transition.events,
        };
        player_inc_timed(context, timed_hooks, TMD_BLOODLUST, 10, false, false, true);
        player_over_exert(context, timed_hooks, ui, PY_EXERT_CONF, 5, 3);
        player_over_exert(context, timed_hooks, ui, PY_EXERT_HALLU, 5, 10);
        std::mem::swap(messages, &mut transition.state.messages);
    }
    // The C asks again here: a level gained from the kill refreshes what is seen.
    if monster_is_visible(transition.monster()) || unique {
        let index = race_id.0 as usize;
        let mut lore = std::mem::take(&mut transition.state.lore.records[index]);
        lore_record_player_victory(
            transition.data,
            transition.state,
            Some(&mut lore),
            Some(transition.player),
            Some(&transition.data.monsters.records[index]),
        );
        transition.state.lore.records[index] = lore;
    }
    delete_monster_idx(
        paths,
        transition.data,
        transition.player,
        transition.rng,
        messages,
        command_queue,
        transition.events,
        target,
        transition.state,
        ui,
        log,
        transition.chunk,
        transition.monster,
    );
}

/// Apply damage from a player attack and report whether it defeated the monster.
/// Port of `src/mon-util.c:mon_take_hit:1258-1307`.
pub fn mon_take_hit(
    transition: &mut MonsterTransition<'_>,
    paths: &Paths,
    messages: &mut Messages,
    command_queue: &mut CommandQueue,
    target: &mut crate::types::target::Target,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn Log,
    timed_hooks: &mut dyn crate::player::timed::PlayerTimedHooks,
    dam: i32,
    fear: &mut bool,
    note: Option<&std::ffi::CStr>,
) -> bool {
    use crate::list::mon_timed::MON_TMD_HOLD;
    use crate::list::player_timed::TMD_COVERTRACKS;
    use crate::mon::timed::{mon_clear_timed, MON_TMD_FLG_NOTIFY};

    let Some(monster) = transition.monster() else {
        return false;
    };
    let hp = i32::from(monster.hp);
    if transition.state.cave == Some(transition.chunk)
        && transition.player.upkeep.health_who == Some(transition.monster)
    {
        transition.player.upkeep.redraw |= PR_HEALTH;
    }
    if dam <= hp {
        monster_wake(transition, log, false, 100);
        mon_clear_timed(transition, log, MON_TMD_HOLD, MON_TMD_FLG_NOTIFY);
    }
    if monster_is_camouflaged(transition.monster()) {
        become_aware(
            paths,
            transition.data,
            transition.player,
            transition.rng,
            messages,
            command_queue,
            transition.events,
            transition.state,
            log,
            transition.chunk,
            transition.monster,
        );
    }
    if dam == 0 {
        return false;
    }

    transition.player.timed[TMD_COVERTRACKS as usize] = 0;
    let monster = transition.monster_mut().expect("the attacked monster");
    monster.hp = monster.hp.wrapping_sub(dam as i16);
    if monster.hp >= 0 {
        *fear = monster_scared_by_damage(transition, log, dam);
        return false;
    }

    if transition.player.upkeep.arena_level {
        transition.player.upkeep.generate_level = true;
        transition.player.upkeep.health_who = Some(transition.monster);
    } else {
        player_kill_monster(
            transition,
            paths,
            messages,
            command_queue,
            target,
            ui,
            log,
            timed_hooks,
            note,
        );
    }
    *fear = false;
    true
}

/// Complete an arena defeat after returning to the monster's original cave.
/// Port of `src/mon-util.c:kill_arena_monster:1309-1316`.
pub fn kill_arena_monster(
    transition: &mut MonsterTransition<'_>,
    paths: &Paths,
    messages: &mut Messages,
    command_queue: &mut CommandQueue,
    target: &mut crate::types::target::Target,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn Log,
    timed_hooks: &mut dyn crate::player::timed::PlayerTimedHooks,
) {
    if transition.monster().is_none() {
        return;
    }
    update_mon(
        transition.data,
        transition.player,
        command_queue,
        transition.events,
        transition.state,
        transition.monster,
        transition.chunk,
        true,
    );
    transition.monster_mut().expect("the arena opponent").hp = -1;
    player_kill_monster(
        transition,
        paths,
        messages,
        command_queue,
        target,
        ui,
        log,
        timed_hooks,
        Some(c" is defeated!"),
    );
}

#[test]
fn player_monster_hits_match_pinned_c() {
    use crate::cave::cave_new;
    use crate::cave::square::square_object;
    use crate::data::gamedata::GameSeeds;
    use crate::game::event::event_add_handler;
    use crate::game::message::{message_str, message_type, messages_init, messages_num};
    use crate::list::mon_race_flags::{RF_UNDEAD, RF_UNIQUE};
    use crate::list::mon_temp_flags::{MFLAG_AWARE, MFLAG_CAMOUFLAGE};
    use crate::list::mon_timed::{MON_TMD_FEAR, MON_TMD_HOLD, MON_TMD_SLEEP};
    use crate::list::options::OPT_USE_SOUND;
    use crate::list::origins::ORIGIN_DROP;
    use crate::list::player_timed::{
        TMD_BLOODLUST, TMD_CONFUSED, TMD_COUNT, TMD_COVERTRACKS, TMD_IMAGE,
    };
    use crate::list::terrain::FEAT_FLOOR;
    use crate::list::tvals::TV_GOLD;
    use crate::mon::group::monster_group_assign;
    use crate::mon::msg::show_monster_messages;
    use crate::mon::types::{MonsterGroupInfo, MonsterLore, GROUP_MAX};
    use crate::player::calcs::PlayerDisplay;
    use crate::player::timed::LivePlayerTimedHooks;
    use crate::player::types::{PlayerClassId, PlayerRaceId, PlayerShapeId};
    use crate::types::event::GameEventType::{EVENT_INPUT_FLUSH, EVENT_MESSAGE, EVENT_SOUND};
    use crate::types::event::{GameEventData, GameEventType};
    use crate::types::misc::{HostDataId, ObjectKindId};
    use crate::types::state::Ui;
    use crate::types::target::Target;
    use std::cell::RefCell;
    use std::ffi::{CStr, CString};
    use std::fmt::Write as _;
    use std::path::Path;

    thread_local! {
        static TRACE: RefCell<String> = const { RefCell::new(String::new()) };
    }
    fn record_event(kind: GameEventType, _: Option<&mut GameEventData>, _: Option<HostDataId>) {
        TRACE.with_borrow_mut(|text| writeln!(text, "E\t{}", kind as i32).unwrap());
    }
    struct TestHost;
    impl Log for TestHost {}
    impl Ui for TestHost {}

    const TRACKED: u32 = 1;
    const INVISIBLE: u32 = 2;
    const UNIQUE: u32 = 4;
    const CAMOUFLAGED: u32 = 8;
    const ARENA: u32 = 16;
    const ARENA_FINISH: u32 = 32;
    const BLOODLUST: u32 = 64;
    const DESTROYED: u32 = 128;
    const SHAPED: u32 = 256;
    const TREASURE: u32 = 512;
    const MONARCH: u32 = 1024;
    const MONSTER: MonsterId = MonsterId(7);
    const GRID: Loc = Loc { x: 4, y: 4 };
    const PLAYER_GRID: Loc = Loc { x: 3, y: 4 };

    let gamedata = Path::new(env!("CARGO_MANIFEST_DIR")).join("../engine/angband/lib/gamedata");
    let paths = Paths {
        gamedata: CString::new(gamedata.as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let mut data = GameData::load(&paths, GameSeeds::default()).unwrap().0;
    let player_race = data
        .player_races
        .iter()
        .position(|race| race.ridx == 0)
        .unwrap();
    let player_class = data
        .classes
        .records
        .iter()
        .position(|class| class.cidx == 0)
        .unwrap();
    let shape = data
        .shapes
        .records
        .iter()
        .position(|shape| shape.name.as_deref() == Some(c"normal"))
        .unwrap();
    let orc = lookup_monster_base(&data.monster_bases, Some(c"orc"));
    let monarch = lookup_monster_base(&data.monster_bases, Some(c"Morgoth"));
    let treasure_kind = data
        .object_kinds
        .records
        .iter()
        .position(|kind| kind.tval == TV_GOLD)
        .unwrap();
    let treasure_sval = data.object_kinds.records[treasure_kind].sval;
    let pinned = include_str!("../../../parity/tests/fixtures/player-monster-hit.tsv");
    let mut actual = String::new();
    for row in pinned.lines().filter(|row| row.starts_with("C\t")) {
        let fields: Vec<_> = row.split('\t').collect();
        let ["C", _, seed, hp, damage, flags, note, "!"] = fields.as_slice() else {
            panic!("Invalid case {row}");
        };
        let flags: u32 = flags.parse().unwrap();
        data.monsters.records = [(0, c"Original", 115), (1, c"Lumen", 110)]
            .map(|(ridx, name, speed)| MonsterRace {
                ridx,
                name: Some(name.into()),
                base: orc,
                mexp: 7,
                level: 2,
                speed,
                cur_num: 1,
                max_num: 9,
                ..MonsterRace::default()
            })
            .into();
        if flags & UNIQUE != 0 {
            flag_on(&mut data.monsters.records[1].flags, RF_SIZE, RF_UNIQUE);
        }
        if flags & MONARCH != 0 {
            data.monsters.records[1].base = monarch;
        }
        if flags & DESTROYED != 0 {
            flag_on(&mut data.monsters.records[1].flags, RF_SIZE, RF_UNDEAD);
        }
        let mut state = GameState::default();
        state.lore.records = vec![MonsterLore::default(); 2];
        let cave = cave_new(&data, &mut state, 9, 9).unwrap();
        let memory = cave_new(&data, &mut state, 9, 9).unwrap();
        state.cave = Some(cave);
        let mut player = Player {
            cave: Some(memory),
            race: Some(PlayerRaceId(player_race as u32)),
            r#class: Some(PlayerClassId(player_class as u32)),
            shape: Some(PlayerShapeId(shape as i32)),
            obj_k: Some(Box::default()),
            timed: vec![0; TMD_COUNT],
            lev: 3,
            max_lev: 3,
            exp: 30,
            max_exp: 30,
            exp_frac: 40000,
            expfact: 100,
            total_energy: 300,
            grid: PLAYER_GRID,
            mhp: 100,
            chp: 80,
            stat_cur: [10; crate::player::types::STAT_MAX],
            stat_max: [10; crate::player::types::STAT_MAX],
            ..Player::default()
        };
        player.player_hp[2] = 100;
        player.opts.opt[OPT_USE_SOUND as usize] = true;
        player.timed[TMD_COVERTRACKS as usize] = 18;
        if flags & BLOODLUST != 0 {
            player.timed[TMD_BLOODLUST as usize] = 6;
        }
        player.upkeep.arena_level = flags & ARENA != 0;
        player.upkeep.health_who = (flags & TRACKED != 0).then_some(MONSTER);
        let mut monster = Monster {
            midx: i32::from(MONSTER.0),
            race: Some(MonsterRaceId(1)),
            original_race: (flags & SHAPED != 0).then_some(MonsterRaceId(0)),
            grid: GRID,
            hp: hp.parse().unwrap(),
            maxhp: 50,
            mspeed: 110,
            ..Monster::default()
        };
        if flags & INVISIBLE == 0 {
            flag_on(&mut monster.mflag, MFLAG_SIZE, MFLAG_VISIBLE);
        }
        if flags & CAMOUFLAGED != 0 {
            flag_on(&mut monster.mflag, MFLAG_SIZE, MFLAG_CAMOUFLAGE);
        }
        monster.m_timed[MON_TMD_SLEEP as usize] = 4;
        monster.m_timed[MON_TMD_HOLD as usize] = 3;
        let chunk = state.chunk_mut(cave).unwrap();
        let index = MONSTER.0 as usize;
        chunk.monsters[index] = Some(monster);
        chunk.mon_cnt = 1;
        chunk.mon_max = 8;
        chunk.squares[GRID.y as usize][GRID.x as usize].mon = MONSTER.0;
        for point in [GRID, PLAYER_GRID] {
            chunk.squares[point.y as usize][point.x as usize].feat = FEAT_FLOOR as u8;
        }
        monster_group_assign(
            &data,
            &mut TestHost,
            chunk,
            MONSTER,
            &[MonsterGroupInfo::default(); GROUP_MAX],
            false,
        );
        let mut messages = Messages::default();
        messages_init(&mut messages);
        let mut events = EventBus::default();
        if flags & TREASURE != 0 {
            let item = || Object {
                kind: Some(ObjectKindId(treasure_kind as u32)),
                tval: TV_GOLD as u8,
                sval: treasure_sval as u8,
                number: 1,
                pval: 31,
                origin: ORIGIN_DROP as u8,
                ..Object::default()
            };
            assert!(monster_carry(
                &mut data,
                &mut player,
                &mut messages,
                &mut events,
                &mut state,
                cave,
                MONSTER,
                &mut Some(DetachedObject {
                    real: item(),
                    known: Some(item())
                })
            ));
        }
        let mut rng = Rng::default();
        rng.rand_value = seed.parse().unwrap();
        for kind in [EVENT_SOUND, EVENT_INPUT_FLUSH, EVENT_MESSAGE] {
            event_add_handler(&mut events, kind, record_event, None);
        }
        let mut transition = MonsterTransition {
            data: &mut data,
            player: &mut player,
            rng: &mut rng,
            events: &mut events,
            state: &mut state,
            chunk: cave,
            monster: MONSTER,
            panel_contains: &|_| true,
            relocate: &mut |_, _, _, _, _, _, _, _| panic!("the floor supports both races"),
        };
        let mut hooks = LivePlayerTimedHooks::for_timed_table(PlayerDisplay {
            character_generated: false,
            map_is_visible: &|| false,
        });
        let mut commands = CommandQueue::default();
        let mut target = Target::default();
        let mut fear = true;
        let note = (*note != "-").then(|| CString::new(*note).unwrap());
        writeln!(actual, "{row}").unwrap();
        let defeated = mon_take_hit(
            &mut transition,
            &paths,
            &mut messages,
            &mut commands,
            &mut target,
            &mut TestHost,
            &mut TestHost,
            &mut hooks,
            damage.parse().unwrap(),
            &mut fear,
            note.as_deref(),
        );
        if flags & ARENA_FINISH != 0 {
            kill_arena_monster(
                &mut transition,
                &paths,
                &mut messages,
                &mut commands,
                &mut target,
                &mut TestHost,
                &mut TestHost,
                &mut hooks,
            );
        }
        show_monster_messages(
            &data,
            &player,
            &mut messages,
            &mut events,
            &mut state.monster_messages,
        );
        actual.push_str(&TRACE.with_borrow_mut(std::mem::take));
        let chunk = state.chunk(cave).unwrap();
        let monster = chunk.monsters[index].as_ref().unwrap();
        writeln!(
            actual,
            "R\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            u8::from(defeated),
            u8::from(monster.race.is_some()),
            monster.hp,
            monster.m_timed[MON_TMD_SLEEP as usize],
            monster.m_timed[MON_TMD_HOLD as usize],
            monster.m_timed[MON_TMD_FEAR as usize],
            u8::from(fear),
            u8::from(flag_has(&monster.mflag, MFLAG_SIZE, MFLAG_AWARE)),
            u8::from(monster_is_camouflaged(Some(monster))),
            u8::from(player.upkeep.generate_level),
            player.upkeep.redraw,
            rng.rand_value
        )
        .unwrap();
        writeln!(actual, "N\t{}", rng.randint0(100_000)).unwrap();
        writeln!(
            actual,
            "P\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            player.exp,
            player.exp_frac,
            player.timed[TMD_COVERTRACKS as usize],
            player.timed[TMD_BLOODLUST as usize],
            player.timed[TMD_CONFUSED as usize],
            player.timed[TMD_IMAGE as usize],
            state.lore.records[0].pkills,
            state.lore.records[1].pkills,
            state.lore.records[1].tkills,
            data.monsters.records[1].max_num
        )
        .unwrap();
        let floor = square_object(chunk, GRID).and_then(|id| chunk.object(id));
        writeln!(
            actual,
            "G\t{}\t{}\t{}\t{}",
            floor.map_or(0, |item| item.pval),
            floor.map_or(0, |item| item.origin),
            chunk.mon_cnt,
            u8::from(player.upkeep.health_who == Some(MONSTER))
        )
        .unwrap();
        for entry in &player.hist.entries[..player.hist.next] {
            let event = CStr::from_bytes_until_nul(&entry.event.0)
                .unwrap()
                .to_str()
                .unwrap();
            writeln!(actual, "H\t{event}\t!").unwrap();
        }
        for age in (0..messages_num(&messages)).rev() {
            let description = message_str(&messages, age).to_str().unwrap();
            writeln!(
                actual,
                "M\t{}\t{description}\t!",
                message_type(&messages, age)
            )
            .unwrap();
        }
    }
    for (index, (got, expected)) in actual.lines().zip(pinned.lines()).enumerate() {
        assert_eq!(got, expected, "record {}", index + 1);
    }
    assert_eq!(actual.lines().count(), pinned.lines().count());
}

/// Swap the occupants at two locations in the active cave.
/// Port of `src/mon-util.c:monster_swap:570-681`.
pub fn monster_swap(
    paths: &Paths,
    context: &mut crate::player::timed::PlayerTimedContext<'_>,
    messages: &mut Messages,
    target: &mut crate::types::target::Target,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn Log,
    timed_hooks: &mut dyn crate::player::timed::PlayerTimedHooks,
    grid1: Loc,
    grid2: Loc,
) {
    use crate::cave::square::square_set_mon;
    use crate::game::cmd::core::cmd_disable_repeat_floor_item;
    use crate::mon::make::move_mimicked_object;
    use crate::player::calcs::PR_ITEMLIST;

    // src/player-calcs.h:PU_* and PR_DTRAP.
    const PU_UPDATE_VIEW: u32 = 0x0000_0020;
    const PU_MONSTERS: u32 = 0x0000_0040;
    const PU_DISTANCE: u32 = 0x0000_0080;
    const PU_PANEL: u32 = 0x0000_0100;
    const PR_DTRAP: u32 = 0x0000_4000;

    let Some(cave_id) = context.state.cave else {
        return;
    };
    let Some(cave) = context.state.chunk_mut(cave_id) else {
        return;
    };
    let Some((first, second)) = square(cave, grid1).zip(square(cave, grid2)) else {
        return;
    };
    let (first, second) = (first.mon, second.mon);
    let original_player_grid = context.player.grid;
    square_set_mon(cave, grid1, i32::from(second));
    square_set_mon(cave, grid2, i32::from(first));

    for (occupant, other, from, to) in
        [(first, second, grid1, grid2), (second, first, grid2, grid1)]
    {
        if occupant < 0 {
            context.player.grid = to;
            player_leaving(
                paths,
                context,
                messages,
                target,
                ui,
                log,
                timed_hooks,
                cave_id,
                original_player_grid,
            );
            context.player.upkeep.redraw |= PR_DTRAP | PR_MONLIST;
            context.player.upkeep.update |= PU_PANEL | PU_UPDATE_VIEW | PU_DISTANCE;
            cmd_disable_repeat_floor_item(context.commands, context.state);
        } else if occupant > 0 {
            let id = MonsterId(occupant);
            let cave = context.state.chunk(cave_id).expect("the active cave");
            let Some(monster) = cave_monster(cave, i32::from(occupant)) else {
                continue;
            };
            if monster_is_camouflaged(Some(monster)) {
                let viewer = if other < 0 {
                    from
                } else {
                    original_player_grid
                };
                if monster_is_in_view(Some(monster)) || los(context.data, cave, viewer, to) {
                    become_aware(
                        paths,
                        context.data,
                        context.player,
                        context.rng,
                        messages,
                        context.commands,
                        context.events,
                        context.state,
                        log,
                        cave_id,
                        id,
                    );
                } else if monster_is_mimicking(Some(monster)) {
                    move_mimicked_object(
                        context.data,
                        context.state,
                        context.player,
                        context.rng,
                        messages,
                        context.events,
                        cave_id,
                        id,
                        from,
                        to,
                    );
                    context.player.upkeep.redraw |= PR_ITEMLIST;
                }
            }
            if let Some(monster) = context
                .state
                .chunk_mut(cave_id)
                .and_then(|cave| slots::get_mut(&mut cave.monsters, occupant as usize))
            {
                monster.grid = to;
            }
            update_mon(
                context.data,
                context.player,
                context.commands,
                context.events,
                context.state,
                id,
                cave_id,
                true,
            );
            let emits_light = context
                .state
                .chunk(cave_id)
                .and_then(|cave| cave_monster(cave, i32::from(occupant)))
                .and_then(|monster| monster.race)
                .and_then(|race| context.data.monsters.records.get(race.0 as usize))
                .is_some_and(|race| race.light != 0);
            if emits_light {
                context.player.upkeep.update |= PU_UPDATE_VIEW | PU_MONSTERS;
            }
            context.player.upkeep.redraw |= PR_MONLIST;
        }
    }
    square_light_spot(
        context.state,
        context.player,
        context.events,
        cave_id,
        grid1,
    );
    square_light_spot(
        context.state,
        context.player,
        context.events,
        cave_id,
        grid2,
    );
}

/// Apply the effects that follow departure from the player's old grid.
/// Port of `src/mon-util.c:player_leaving:507-519`.
fn player_leaving(
    paths: &Paths,
    context: &mut crate::player::timed::PlayerTimedContext<'_>,
    messages: &mut Messages,
    target: &mut crate::types::target::Target,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn Log,
    timed_hooks: &mut dyn crate::player::timed::PlayerTimedHooks,
    cave_id: ChunkId,
    old_grid: Loc,
) {
    use crate::base::types::loc_is_zero;
    use crate::cave::cave_find_decoy;
    use crate::cave::square::{square_destroy_decoy, square_trap};
    use crate::cave::trap::{hit_trap, square_memorize_traps};
    use crate::list::trap_flags::{TRF_DELAY, TRF_TRAP};
    use crate::types::misc::TRF_SIZE;

    let decoy = cave_find_decoy(context.state.chunk(cave_id).expect("the active cave"));
    if !loc_is_zero(decoy)
        && distance(decoy, context.player.grid) > i32::from(context.data.constants.max_sight)
    {
        square_destroy_decoy(
            context.data,
            context.state,
            context.player,
            messages,
            context.events,
            cave_id,
            decoy,
        );
    }

    let cave = context.state.chunk(cave_id).expect("the active cave");
    let traps = std::iter::successors(square_trap(cave, old_grid), |trap| trap.next.as_deref());
    let activates = traps
        .filter(|trap| trap.timeout == 0)
        .filter_map(|trap| {
            trap.kind
                .and_then(|id| context.data.traps.records.get(usize::from(id.0)))
        })
        .any(|kind| {
            flag_has(&kind.flags, TRF_SIZE, TRF_TRAP) && flag_has(&kind.flags, TRF_SIZE, TRF_DELAY)
        });
    if activates {
        hit_trap(
            paths,
            context,
            messages,
            target,
            ui,
            log,
            timed_hooks,
            old_grid,
            1,
        );
    } else {
        let seen = square_isseen(cave, old_grid);
        square_memorize_traps(
            context.state,
            context.player,
            context.events,
            cave_id,
            old_grid,
        );
        if seen {
            square_light_spot(
                context.state,
                context.player,
                context.events,
                cave_id,
                old_grid,
            );
        }
    }
}

#[test]
fn creature_position_swap_matches_pinned_c() {
    use crate::base::types::loc;
    use crate::cave::cave_new;
    use crate::cave::square::{square_set_mon, square_set_trap, square_trap};
    use crate::game::event::event_add_handler;
    use crate::game::message::{message_str, messages_init, messages_num};
    use crate::list::mon_temp_flags::MFLAG_CAMOUFLAGE;
    use crate::list::player_timed::TMD_MAX;
    use crate::list::square_flags::SQUARE_TRAP;
    use crate::list::terrain::{FEAT_FLOOR, FEAT_MAX, FEAT_PERM};
    use crate::list::terrain_flags::{TF_LOS, TF_PROJECT};
    use crate::list::trap_flags::{TRF_DELAY, TRF_TRAP, TRF_VISIBLE};
    use crate::player::calcs::PlayerDisplay;
    use crate::player::timed::{LivePlayerTimedHooks, PlayerTimedContext};
    use crate::types::cave::{Feature, TF_SIZE};
    use crate::types::event::{GameEventData, GameEventType};
    use crate::types::misc::{AngbandConstants, HostDataId, TrapKindId, TRF_SIZE};
    use crate::types::state::Ui;
    use crate::types::trap::{Trap, TrapKind};
    use std::cell::RefCell;
    use std::fmt::Write;

    thread_local! {
        static POINTS: RefCell<Vec<Loc>> = const { RefCell::new(Vec::new()) };
    }
    fn record_map(_: GameEventType, data: Option<&mut GameEventData>, _: Option<HostDataId>) {
        if let Some(GameEventData::Point(grid)) = data {
            POINTS.with_borrow_mut(|points| points.push(*grid));
        }
    }
    struct ProbeUi;
    impl Ui for ProbeUi {}
    struct ProbeLog;
    impl Log for ProbeLog {}

    let mut data = GameData {
        constants: AngbandConstants {
            level_monster_max: 6,
            max_sight: 2,
            trap_max: 3,
            ..AngbandConstants::default()
        },
        features: vec![Feature::default(); FEAT_MAX as usize],
        ..GameData::default()
    };
    for flag in [TF_LOS, TF_PROJECT] {
        flag_on(&mut data.features[FEAT_FLOOR as usize].flags, TF_SIZE, flag);
    }
    data.monsters.records = vec![
        MonsterRace::default(),
        MonsterRace {
            ridx: 1,
            light: 1,
            ..MonsterRace::default()
        },
    ];
    data.traps.records = vec![
        TrapKind::default(),
        TrapKind {
            tidx: 1,
            ..TrapKind::default()
        },
        TrapKind {
            tidx: 2,
            name: Some(c"Decoy".to_owned()),
            desc: Some(c"decoy".to_owned()),
            ..TrapKind::default()
        },
    ];
    flag_on(&mut data.traps.records[1].flags, TRF_SIZE, TRF_TRAP);
    flag_on(&mut data.traps.records[1].flags, TRF_SIZE, TRF_DELAY);

    let mut output = String::new();
    for mode in 0..11 {
        let a = loc(1, 2);
        let b = loc(4, 2);
        let decoy = loc(1, 1);
        let mut state = GameState {
            character_dungeon: true,
            ..GameState::default()
        };
        let active = cave_new(&data, &mut state, 5, 7).unwrap();
        let known = cave_new(&data, &mut state, 5, 7).unwrap();
        state.cave = Some(active);
        let starting_grid = match mode {
            3 | 7 | 8 => a,
            4 => b,
            _ => loc(1, 1),
        };
        let mut player = Player {
            grid: starting_grid,
            cave: Some(known),
            timed: vec![0; TMD_MAX as usize],
            ..Player::default()
        };
        let cave = state.chunk_mut(active).unwrap();
        for row in &mut cave.squares {
            for grid in row {
                grid.feat = if matches!(mode, 6 | 10) {
                    FEAT_PERM
                } else {
                    FEAT_FLOOR
                } as u8;
            }
        }
        for grid in [a, b, loc(1, 1)] {
            cave.squares[grid.y as usize][grid.x as usize].feat = FEAT_FLOOR as u8;
        }
        square_set_mon(cave, starting_grid, -1);
        if matches!(mode, 1 | 2 | 4 | 5 | 6 | 9 | 10) {
            let mut first = Monster {
                midx: 1,
                grid: a,
                race: Some(MonsterRaceId(0)),
                cdis: 99,
                ..Monster::default()
            };
            if mode == 2 {
                flag_on(&mut first.mflag, MFLAG_SIZE, MFLAG_VISIBLE);
            }
            if matches!(mode, 5 | 6 | 10) {
                flag_on(&mut first.mflag, MFLAG_SIZE, MFLAG_CAMOUFLAGE);
            }
            if mode == 10 {
                flag_on(&mut first.mflag, MFLAG_SIZE, MFLAG_VIEW);
            }
            cave.monsters[1] = Some(first);
            square_set_mon(cave, a, 1);
        }
        if matches!(mode, 2 | 3) {
            cave.monsters[2] = Some(Monster {
                midx: 2,
                grid: b,
                race: Some(MonsterRaceId(1)),
                cdis: 99,
                ..Monster::default()
            });
            square_set_mon(cave, b, 2);
        }
        if matches!(mode, 7 | 8) {
            let (grid, kind, timeout) = if mode == 7 { (a, 1, 3) } else { (decoy, 2, 0) };
            let mut trap = Trap {
                kind: Some(TrapKindId(kind)),
                t_idx: kind as u8,
                next: None,
                grid,
                power: 0,
                timeout,
                flags: [0; TRF_SIZE],
            };
            flag_on(&mut trap.flags, TRF_SIZE, TRF_VISIBLE);
            square_set_trap(cave, grid, Some(Box::new(trap)));
            flag_on(
                &mut cave.squares[grid.y as usize][grid.x as usize].info,
                SQUARE_SIZE,
                SQUARE_TRAP,
            );
            if mode == 7 {
                flag_on(
                    &mut cave.squares[a.y as usize][a.x as usize].info,
                    SQUARE_SIZE,
                    SQUARE_SEEN,
                );
            } else {
                cave.decoy = decoy;
            }
        }
        let b = if mode == 9 { a } else { b };

        let mut messages = Messages::default();
        messages_init(&mut messages);
        let mut events = EventBus::default();
        event_add_handler(&mut events, GameEventType::EVENT_MAP, record_map, None);
        let mut context = PlayerTimedContext {
            data: &mut data,
            state: &mut state,
            player: &mut player,
            rng: &mut Rng::default(),
            commands: &mut CommandQueue::default(),
            events: &mut events,
        };
        let mut hooks = LivePlayerTimedHooks::for_timed_table(PlayerDisplay {
            character_generated: true,
            map_is_visible: &|| true,
        });
        monster_swap(
            &Paths::default(),
            &mut context,
            &mut messages,
            &mut crate::types::target::Target::default(),
            &mut ProbeUi,
            &mut ProbeLog,
            &mut hooks,
            a,
            b,
        );
        let cave = state.chunk(active).unwrap();
        let remembered = state.chunk(known).unwrap();
        write!(
            output,
            "{mode}\t{},{}\t{},{}\t{},{}\t{},{}\t{},{}",
            square(cave, a).unwrap().mon,
            square(cave, b).unwrap().mon,
            player.grid.x,
            player.grid.y,
            player.upkeep.update,
            player.upkeep.redraw,
            cave.decoy.x,
            cave.decoy.y,
            u8::from(square_trap(cave, a).is_some()),
            u8::from(square_trap(remembered, a).is_some())
        )
        .unwrap();
        for id in [1, 2] {
            let monster = cave_monster(cave, id);
            let (grid, distance) = monster.map_or((Loc::default(), 0), |mon| (mon.grid, mon.cdis));
            write!(
                output,
                "\t{},{},{},{},{}",
                grid.x,
                grid.y,
                distance,
                u8::from(monster_is_camouflaged(monster)),
                u8::from(monster_is_visible(monster))
            )
            .unwrap();
        }
        let message = if messages_num(&messages) > 0 {
            message_str(&messages, 0).to_str().unwrap()
        } else {
            "-"
        };
        let points = POINTS.with_borrow_mut(std::mem::take);
        write!(output, "\t{message}\t{}", points.len()).unwrap();
        for point in points {
            write!(output, "|{},{}", point.x, point.y).unwrap();
        }
        output.push('\n');
    }
    assert_eq!(
        output,
        include_str!("../../../parity/tests/fixtures/creature-position-swap.tsv")
    );
}

// `src/player-calcs.h`.
const PR_GOLD: u32 = 0x0000_0100;
// `src/mon-desc.h`: MDESC_STANDARD and MDESC_TARG.
const MDESC_STANDARD: i32 = MDESC_CAPITAL | MDESC_IND_HID | MDESC_PRO_HID | MDESC_COMMA;
const MDESC_TARG: i32 = MDESC_OBJE | MDESC_IND_HID | MDESC_PRO_HID;

/// Take an item a monster holds off its pile and out of both object lists.
fn take_held_object(
    state: &mut GameState,
    player: &Player,
    cave: ChunkId,
    holder: MonsterId,
    id: ObjectId,
) -> DetachedObject {
    excise_held_object(state, cave, holder, id);
    // The remembered record goes first: the level's list keeps a remembered item.
    let known = player
        .cave
        .and_then(|known| delist_object(state, player, known, id));
    let real = delist_object(state, player, cave, id).expect("a listed held item");
    DetachedObject { real, known }
}

/// Unlink an item from its holder, leaving it listed on the level.
fn excise_held_object(state: &mut GameState, cave: ChunkId, holder: MonsterId, id: ObjectId) {
    let chunk = state.chunk_mut(cave).expect("the active dungeon");
    let monster = chunk.monsters[holder.0 as usize]
        .as_mut()
        .expect("the holder");
    chunk.objects[usize::from(id.0)]
        .as_mut()
        .expect("a held item")
        .held_m_idx = 0;
    pile_excise(&mut chunk.objects, &mut monster.held_obj, id);
}

fn theft_object_name(
    data: &mut GameData,
    state: &GameState,
    player: &Player,
    object: &Object,
    known: Option<&Object>,
) -> CString {
    let mut name = [0; 80];
    object_desc(
        data,
        state,
        &mut name,
        80,
        Some(object),
        known,
        ODESC_PREFIX | ODESC_FULL,
        Some(player),
    );
    CStr::from_bytes_until_nul(&name)
        .expect("a terminated object name")
        .to_owned()
}

fn theft_monster_name(transition: &MonsterTransition<'_>, id: MonsterId, mode: i32) -> CString {
    let chunk = transition
        .state
        .chunk(transition.chunk)
        .expect("the active dungeon");
    let monster = cave_monster(chunk, i32::from(id.0)).expect("a live monster");
    let mut name = [0; 80];
    monster_desc(
        &transition.data.monsters.records,
        (transition.panel_contains)(monster.grid),
        &mut name,
        80,
        Some(monster),
        mode,
    );
    CStr::from_bytes_until_nul(&name)
        .expect("a terminated monster name")
        .to_owned()
}

/// Steal an item from a monster.
///
/// The victim is the transition's monster. Without a thief the player steals.
/// Rust ownership signature.
/// Port of `src/mon-util.c:steal_monster_item:1424-1565`.
pub fn steal_monster_item(
    transition: &mut MonsterTransition<'_>,
    paths: &Paths,
    messages: &mut Messages,
    command_queue: &mut CommandQueue,
    target: &mut crate::types::target::Target,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn Log,
    timed_hooks: &mut dyn crate::player::timed::PlayerTimedHooks,
    thief: Option<MonsterId>,
) {
    let cave = transition.chunk;
    let victim = transition.monster;
    let obj = get_random_monster_object(
        transition.data,
        transition.rng,
        transition.state.chunk(cave).expect("the active dungeon"),
        victim,
    );
    let mon = transition.monster().expect("the monster stolen from");
    let race_id = mon.race.expect("a live monster");
    let mspeed = i32::from(mon.mspeed);
    let asleep = mon.m_timed[MON_TMD_SLEEP as usize] != 0;
    // Get the target monster name (or "it")
    let m_name = theft_monster_name(transition, victim, MDESC_TARG);

    let Some(thief) = thief else {
        // Base monster protection and player stealing skill
        let unique = monster_is_unique(&transition.data.monsters.records, transition.monster());
        let level = transition.data.monsters.records[race_id.0 as usize].level;
        let mut guard =
            (level * if unique { 4 } else { 3 }) / 4 + mspeed - transition.player.state.speed;
        let dex = transition.player.state.stat_ind[STAT_DEX as usize] as usize;
        let mut steal_skill = transition.player.state.skills[SKILL_STEALTH] + ADJ_DEX_TH[dex];

        // No object
        let Some(id) = obj else {
            msg(
                messages,
                transition.events,
                Some(c"You can find nothing to steal from %s."),
                &[VariadicArg::Text(m_name)],
            );
            if transition.rng.one_in_(3) {
                // Monster notices
                monster_wake(transition, log, false, 100);
            }
            return;
        };

        // Penalize some status conditions
        if [TMD_BLIND, TMD_CONFUSED, TMD_IMAGE]
            .iter()
            .any(|&effect| transition.player.timed[effect as usize] != 0)
        {
            steal_skill /= 4;
        }
        if asleep {
            guard /= 2;
        }

        // Monster base reaction, plus allowance for item weight
        let mut monster_reaction = guard / 2 + transition.rng.randint1(guard.max(1));
        let object = transition
            .state
            .chunk(cave)
            .and_then(|chunk| chunk.object(id))
            .expect("the chosen item");
        monster_reaction += i32::from(object.number)
            * i32::from(object_weight_one(transition.data, Some(object)))
            / 20;
        let money = tval_is_money(Some(object));
        let pval = i32::from(object.pval);
        let own_drop = object.origin_race == Some(race_id);

        // Try and steal
        if monster_reaction < steal_skill {
            // Success!
            let wake = 35 - transition.player.state.skills[SKILL_STEALTH];

            // Track thefts from the monster's own drop without wrapping the
            // counter around.
            if own_drop {
                let lore = get_lore(&mut transition.state.lore, race_id).expect("monster lore");
                lore.thefts = lore.thefts.saturating_add(1);
            }

            excise_held_object(transition.state, cave, victim, id);
            if money {
                msg(
                    messages,
                    transition.events,
                    Some(c"You steal treasure worth %d gold pieces."),
                    &[VariadicArg::Signed(i64::from(pval))],
                );
                transition.player.au = transition.player.au.wrapping_add(pval);
                transition.player.upkeep.redraw |= PR_GOLD;
                let known = transition.player.cave.expect("the player's chunk");
                let [actual, remembered] = transition
                    .state
                    .chunk_pair_mut(cave, known)
                    .expect("the level and its memory");
                object_delete(
                    ObjectContainer::Chunk,
                    &mut transition.player.upkeep.object,
                    &mut actual.objects,
                    Some(&mut remembered.objects),
                    &mut Some(id),
                );
            } else {
                object_grab(
                    transition.data,
                    transition.state,
                    transition.rng,
                    messages,
                    transition.events,
                    transition.player,
                    id,
                );
                let known = transition.player.cave.and_then(|known| {
                    delist_object(transition.state, transition.player, known, id)
                });
                let real = delist_object(transition.state, transition.player, cave, id)
                    .expect("the stolen item");
                // Drop immediately if ignored, or if inventory already full to
                // prevent pack overflow
                let drop = ignore_item_ok(
                    transition.data,
                    transition.state,
                    Some(transition.player),
                    Some(&real),
                    known.as_ref(),
                ) || !inven_carry_okay(
                    transition.data,
                    &transition.state.quarks,
                    messages,
                    transition.events,
                    transition.player,
                    &real,
                    known.as_ref(),
                );
                let name = drop.then(|| {
                    theft_object_name(
                        transition.data,
                        transition.state,
                        transition.player,
                        &real,
                        known.as_ref(),
                    )
                });
                let mut stolen = Some(DetachedObject { real, known });
                if let Some(name) = name {
                    let grid = transition.player.grid;
                    drop_near(
                        transition.data,
                        transition.state,
                        transition.player,
                        transition.rng,
                        messages,
                        transition.events,
                        cave,
                        &mut stolen,
                        0,
                        grid,
                        true,
                        true,
                    );
                    msg(
                        messages,
                        transition.events,
                        Some(c"You drop %s."),
                        &[VariadicArg::Text(name)],
                    );
                } else {
                    inven_carry(
                        transition.data,
                        transition.state,
                        messages,
                        transition.events,
                        transition.player,
                        &mut stolen,
                        true,
                        true,
                    );
                }
            }

            // Monster wakes a little
            mon_dec_timed(transition, log, MON_TMD_SLEEP, wake, MON_TMD_FLG_NOTIFY);
        } else if monster_reaction / 2 < steal_skill {
            // Decent attempt, at least
            object_see(
                transition.data,
                transition.state,
                cave,
                transition.player,
                id,
            );
            let o_name = if money {
                c"treasure".to_owned()
            } else {
                let chunk = transition.state.chunk(cave).expect("the active dungeon");
                let object = chunk.object(id).expect("the chosen item");
                let known = object.known.and_then(|known| {
                    transition
                        .player
                        .cave
                        .and_then(|c| transition.state.chunk(c))
                        .and_then(|chunk| chunk.object(known))
                });
                theft_object_name(
                    transition.data,
                    transition.state,
                    transition.player,
                    object,
                    known,
                )
            };
            msg(
                messages,
                transition.events,
                Some(c"You fail to steal %s from %s."),
                &[VariadicArg::Text(o_name), VariadicArg::Text(m_name)],
            );
            // Monster wakes, may notice
            monster_wake(transition, log, true, 50);
        } else {
            // Bungled it
            monster_wake(transition, log, true, 100);
            let name = theft_monster_name(transition, victim, MDESC_STANDARD);
            msg(
                messages,
                transition.events,
                Some(c"%s cries out in anger!"),
                &[VariadicArg::Text(name)],
            );
            theft_effect(
                transition,
                paths,
                messages,
                command_queue,
                target,
                ui,
                log,
                timed_hooks,
                EF_WAKE,
                source_monster(victim),
                c"",
            );
        }

        // Player hit and run
        if transition.player.timed[TMD_ATT_RUN as usize] != 0 {
            msg(
                messages,
                transition.events,
                Some(c"You vanish into the shadows!"),
                &[],
            );
            theft_effect(
                transition,
                paths,
                messages,
                command_queue,
                target,
                ui,
                log,
                timed_hooks,
                EF_TELEPORT,
                source_player(),
                c"20",
            );
            // The timer's upkeep reports through the game state's messages.
            std::mem::swap(&mut transition.state.messages, messages);
            player_clear_timed(
                &mut PlayerTimedContext {
                    data: transition.data,
                    state: transition.state,
                    player: transition.player,
                    rng: transition.rng,
                    commands: command_queue,
                    events: transition.events,
                },
                timed_hooks,
                TMD_ATT_RUN,
                false,
                false,
            );
            std::mem::swap(&mut transition.state.messages, messages);
        }
        return;
    };

    // Get the thief details
    let t_name = theft_monster_name(transition, thief, MDESC_STANDARD);

    // Try to steal
    let chunk = transition.state.chunk(cave).expect("the active dungeon");
    let stolen = obj.filter(|&id| {
        !react_to_slay(
            transition.data,
            chunk.object(id),
            cave_monster(chunk, i32::from(thief.0)),
        )
    });
    let Some(id) = stolen else {
        msg(
            messages,
            transition.events,
            Some(c"%s tries to steal something from %s, but fails."),
            &[VariadicArg::Text(t_name), VariadicArg::Text(m_name)],
        );
        return;
    };
    msg(
        messages,
        transition.events,
        Some(c"%s steals something from %s!"),
        &[VariadicArg::Text(t_name), VariadicArg::Text(m_name)],
    );

    // Steal and carry. The C keeps a listed item in its slot, so only a merge
    // with the thief's own stack takes it out of the object lists.
    let chunk = transition.state.chunk(cave).expect("the active dungeon");
    let item = chunk.object(id).expect("the chosen item");
    let holder = cave_monster(chunk, i32::from(thief.0)).expect("the thief");
    let mut held = LinkCursor::new(holder.held_obj);
    let mut merges = false;
    while let Some(entry) = held.advance(|id| chunk.object(id), |obj| obj.next) {
        let (_, stack) = entry.expect("held pile link must name a listed object");
        // src/obj-pile.h:object_stack_t
        const OSTACK_MONSTER: u32 = 0x08;
        merges |= object_mergeable(
            transition.data,
            transition.player,
            stack,
            None,
            item,
            None,
            OSTACK_MONSTER,
        );
    }
    if merges {
        let mut stolen = Some(take_held_object(
            transition.state,
            transition.player,
            cave,
            victim,
            id,
        ));
        monster_carry(
            transition.data,
            transition.player,
            messages,
            transition.events,
            transition.state,
            cave,
            thief,
            &mut stolen,
        );
    } else {
        excise_held_object(transition.state, cave, victim, id);
        let chunk = transition
            .state
            .chunk_mut(cave)
            .expect("the active dungeon");
        let holder = chunk.monsters[thief.0 as usize]
            .as_mut()
            .expect("the thief");
        let object = chunk.objects[usize::from(id.0)]
            .as_mut()
            .expect("the stolen item");
        object.grid = Loc::default();
        object.held_m_idx = thief.0;
        pile_insert(&mut chunk.objects, &mut holder.held_obj, id);
    }
}

/// Run one of the effects a theft sets off.
fn theft_effect(
    transition: &mut MonsterTransition<'_>,
    paths: &Paths,
    messages: &mut Messages,
    command_queue: &mut CommandQueue,
    target: &mut crate::types::target::Target,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn Log,
    timed_hooks: &mut dyn crate::player::timed::PlayerTimedHooks,
    index: i32,
    origin: EffectSource<'static>,
    dice: &CStr,
) {
    let mut context = PlayerTimedContext {
        data: transition.data,
        state: transition.state,
        player: transition.player,
        rng: transition.rng,
        commands: command_queue,
        events: transition.events,
    };
    let mut runtime = EffectRuntime {
        paths,
        context: &mut context,
        messages,
        target,
        ui,
        log,
        timed_hooks,
        panel_contains: transition.panel_contains,
        relocate: &mut *transition.relocate,
    };
    effect_simple(&mut runtime, index, origin, Some(dice), 0, 0, 0, 0, 0, None);
}
