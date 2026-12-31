#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::bitflag::flag_has;
use crate::base::rand::{damroll, random_chance_check, RandomChance};
use crate::base::util::my_strcpy;
use crate::cave::square::{square, square_monster};
use crate::list::message::{MSG_HIT, MSG_SHOOT_HIT};
use crate::list::object_flags::OF_EXPLODE;
use crate::list::options::OPT_BIRTH_PERCENT_DAMAGE;
use crate::mon::types::Monster;
use crate::obj::gear::equipped_item_by_slot_name;
use crate::obj::knowledge::missile_learn_on_ranged_attack;
use crate::obj::slays::{
    get_monster_brand_multiplier, improve_attack_modifier, learn_brand_slay_from_launch,
    learn_brand_slay_from_throw,
};
use crate::obj::tval::tval_is_ammo;
use crate::obj::types::{Object, ObjectLocation, OF_SIZE};
use crate::obj::util::{obj_is_throwing, object_to_dam, object_to_hit, object_weight_one};
use crate::player::timed::PlayerTimedContext;
use crate::player::types::{Player, SKILL_TO_HIT_BOW, SKILL_TO_HIT_MELEE, SKILL_TO_HIT_THROW};
use crate::types::misc::{
    AngbandConstants, CriticalLevel, Loc, MonsterId, OCriticalLevel, ObjectContainer, ObjectId,
    ObjectRef, StrBuf,
};
use crate::types::state::{GameData, Messages, Rng};

/// Outcome of firing or throwing a missile at a monster.
/// The hit verb owns the 20-byte buffer used by the C helpers.
/// Port of `src/player-attack.h:attack_result:26-31`.
#[derive(Debug, PartialEq, Eq)]
pub struct RangedAttackResult {
    pub success: bool,
    pub damage: i32,
    pub message_type: u32,
    pub hit_verb: StrBuf<20>,
}

// Scale each point of hit bonus into the base score (`src/player.h:90`).
const BTH_PLUS_ADJ: i32 = 3;

/// Return the percentage chance that a thrown or fired item breaks.
///
/// A miss squares the hit probability. Artifacts have a zero chance.
/// Port of `src/player-attack.c:breakage_chance:67-78`.
pub fn breakage_chance(game_data: &GameData, obj: &Object, hit_target: bool) -> i32 {
    if obj.artifact.is_some() {
        return 0;
    }
    let kind_id = obj.kind.expect("a projectile has an object kind");
    let kind = &game_data.object_kinds.records[kind_id.0 as usize];
    let base_id = kind.base.expect("a projectile kind has an object base");
    let mut percent = game_data.object_bases[base_id.0 as usize].break_perc;
    if obj_is_throwing(Some(obj))
        && !flag_has(&obj.flags, OF_SIZE, OF_EXPLODE)
        && !tval_is_ammo(Some(obj))
    {
        percent = 1;
    }
    if hit_target {
        percent
    } else {
        percent * percent / 100
    }
}

/// Compute the base melee hit score with an optional weapon.
/// Port of `src/player-attack.c:chance_of_melee_hit_base:88-94`.
pub fn chance_of_melee_hit_base(
    game_data: &GameData,
    p: Option<&Player>,
    weapon: Option<&Object>,
) -> i32 {
    let p = p.expect("the melee hit score requires a player");
    let blessing = if p.state.bless_wield { 2 } else { 0 };
    let bonus = p.state.to_h + object_to_hit(game_data, weapon) + blessing;
    p.state.skills[SKILL_TO_HIT_MELEE] + bonus * BTH_PLUS_ADJ
}

/// Compute the base hit score for a fired or thrown item.
/// Port of `src/player-attack.c:chance_of_missile_hit_base:121-145`.
pub fn chance_of_missile_hit_base(
    game_data: &GameData,
    p: Option<&Player>,
    missile: Option<&Object>,
    launcher: Option<&Object>,
) -> i32 {
    let p = p.expect("the missile hit score requires a player");
    let missile = missile.expect("the missile hit score requires a missile");
    let bonus = object_to_hit(game_data, Some(missile));
    let (skill, bonus) = if let Some(launcher) = launcher {
        (
            p.state.skills[SKILL_TO_HIT_BOW],
            bonus + (p.state.to_h + object_to_hit(game_data, Some(launcher))),
        )
    } else if obj_is_throwing(Some(missile)) {
        (p.state.skills[SKILL_TO_HIT_THROW], bonus + p.state.to_h)
    } else {
        (3 * p.state.skills[SKILL_TO_HIT_THROW] / 2, bonus)
    };
    skill + bonus * BTH_PLUS_ADJ
}

/// Compute melee accuracy against a specific monster.
/// Port of `src/player-attack.c:chance_of_melee_hit:104-110`.
fn chance_of_melee_hit(
    game_data: &GameData,
    player: &Player,
    weapon: Option<&Object>,
    monster: &crate::mon::types::Monster,
) -> i32 {
    let chance = chance_of_melee_hit_base(game_data, Some(player), weapon);
    if crate::mon::predicate::monster_is_visible(Some(monster)) {
        chance
    } else {
        chance / 2
    }
}

/// Compute missile accuracy against a specific monster.
/// Port of `src/player-attack.c:chance_of_missile_hit:156-165`.
fn chance_of_missile_hit(
    game_data: &GameData,
    player: &Player,
    missile: &Object,
    launcher: Option<&Object>,
    monster: &crate::mon::types::Monster,
) -> i32 {
    let chance = chance_of_missile_hit_base(game_data, Some(player), Some(missile), launcher)
        - crate::cave::view::distance(player.grid, monster.grid);
    if crate::mon::predicate::monster_is_obvious(Some(monster)) {
        chance
    } else {
        chance / 2
    }
}

/// Check the timed effects that make a critical hit more likely.
/// Port of `src/player-attack.c:is_debuffed:293-299`.
fn is_debuffed(monster: &crate::mon::types::Monster) -> bool {
    use crate::list::mon_timed::{MON_TMD_CONF, MON_TMD_FEAR, MON_TMD_HOLD, MON_TMD_STUN};

    [MON_TMD_CONF, MON_TMD_HOLD, MON_TMD_FEAR, MON_TMD_STUN]
        .into_iter()
        .any(|effect| monster.m_timed[effect as usize] > 0)
}

/// Return the calculated player damage bonus.
/// Port of `src/player-attack.c:player_damage_bonus:657-660`.
fn player_damage_bonus(state: &crate::player::types::PlayerState) -> i32 {
    state.to_d
}

/// Consume a pending confusion attack and apply it to the struck monster.
/// Port of `src/player-attack.c:blow_side_effects:669-678`.
fn blow_side_effects(
    transition: &mut crate::mon::util::MonsterTransition<'_>,
    commands: &mut crate::types::state::CommandQueue,
    hooks: &mut dyn crate::player::timed::PlayerTimedHooks,
    log: &mut dyn crate::base::util::Log,
) {
    use crate::list::mon_timed::MON_TMD_CONF;
    use crate::list::player_timed::TMD_ATT_CONF;
    use crate::mon::timed::{mon_inc_timed, MON_TMD_FLG_NOTIFY};
    use crate::player::timed::{player_clear_timed, PlayerTimedContext};

    if transition.player.timed[TMD_ATT_CONF as usize] == 0 {
        return;
    }
    player_clear_timed(
        &mut PlayerTimedContext {
            data: transition.data,
            state: transition.state,
            player: transition.player,
            rng: transition.rng,
            commands,
            events: transition.events,
        },
        hooks,
        TMD_ATT_CONF,
        true,
        false,
    );
    let duration = 10 + transition.rng.randint0(i32::from(transition.player.lev)) / 10;
    mon_inc_timed(
        transition,
        log,
        MON_TMD_CONF,
        duration,
        MON_TMD_FLG_NOTIFY,
        false,
    );
}

#[test]
fn melee_confusion_side_effect_matches_pinned_c() {
    use crate::base::bitflag::flag_on;
    use crate::base::util::Log;
    use crate::cave::cave_new;
    use crate::data::gamedata::GameSeeds;
    use crate::game::message::{message_str, messages_init, messages_num};
    use crate::list::mon_race_flags::{RF_NO_CONF, RF_UNIQUE};
    use crate::list::mon_temp_flags::MFLAG_VISIBLE;
    use crate::list::mon_timed::MON_TMD_CONF;
    use crate::list::player_timed::TMD_ATT_CONF;
    use crate::mon::msg::show_monster_messages;
    use crate::mon::types::{MonsterLore, MonsterRace, MFLAG_SIZE, RF_SIZE};
    use crate::mon::util::MonsterTransition;
    use crate::player::birth::{make_simple_player, player_init, BirthContext};
    use crate::player::calcs::PlayerDisplay;
    use crate::player::timed::LivePlayerTimedHooks;
    use crate::types::misc::{MonsterId, MonsterRaceId};
    use crate::types::state::{CommandQueue, EventBus, Paths};
    use std::ffi::CString;
    use std::fmt::Write;
    use std::path::Path;

    struct TestLog;
    impl Log for TestLog {}

    let gamedata = Path::new(env!("CARGO_MANIFEST_DIR")).join("../engine/angband/lib/gamedata");
    let paths = Paths {
        gamedata: CString::new(gamedata.as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let (mut data, mut state) = GameData::load(&paths, GameSeeds::default()).unwrap();
    let mut player = Player::default();
    let mut rng = Rng::default();
    let mut messages = std::mem::take(&mut state.messages);
    let mut commands = CommandQueue::default();
    let mut events = EventBus::default();
    player_init(&mut data, &mut state, &mut events, &mut player);
    make_simple_player(
        &mut BirthContext {
            data: &mut data,
            state: &mut state,
            player: &mut player,
            rng: &mut rng,
            messages: &mut messages,
            commands: &mut commands,
            events: &mut events,
        },
        &paths,
        &mut TestLog,
        None,
        None,
        Some(c"Confusion"),
        |_| {},
    )
    .unwrap();
    let mut hooks = LivePlayerTimedHooks::for_timed_table(PlayerDisplay {
        character_generated: false,
        map_is_visible: &|| false,
    });
    let id = MonsterId(1);
    let race_id = data.monsters.records.len();
    data.monsters.records.push(MonsterRace::default());
    state
        .lore
        .records
        .resize_with(race_id + 1, MonsterLore::default);
    let chunk = cave_new(&data, &mut state, 1, 1).unwrap();
    state.cave = Some(chunk);
    let pinned = include_str!("../../../parity/tests/fixtures/melee-confusion-side-effect.tsv");
    let mut rows = pinned.lines();
    assert_eq!(
        rows.next(),
        Some("scenario\tseed\tplayer\tmonster\trng\tredraw\tlore\tmessages...")
    );
    // Status, tracked health, and monster list updates from these transitions.
    const SIDE_EFFECT_REDRAWS: u32 = 0x0080_2200;
    for scenario in 0i16..5 {
        for seed in [0, 17, 103, 9876] {
            let mut race = MonsterRace {
                name: Some(c"Lumen".to_owned()),
                level: 7 + i32::from(scenario) * 3,
                ridx: race_id as u32,
                ..MonsterRace::default()
            };
            if scenario == 3 {
                flag_on(&mut race.flags, RF_SIZE, RF_NO_CONF);
            }
            if scenario == 4 {
                flag_on(&mut race.flags, RF_SIZE, RF_UNIQUE);
            }
            data.monsters.records[race_id] = race;
            state.lore.records[race_id] = MonsterLore::default();
            let mut monster = Monster {
                race: Some(MonsterRaceId(race_id as u32)),
                midx: 1,
                ..Monster::default()
            };
            if scenario >= 2 {
                flag_on(&mut monster.mflag, MFLAG_SIZE, MFLAG_VISIBLE);
            }
            if scenario == 4 {
                monster.m_timed[MON_TMD_CONF as usize] = 8;
            }
            let arena = state.chunk_mut(chunk).unwrap();
            arena.mon_max = 2;
            arena.monsters[1] = Some(monster);
            arena.squares[0][0].mon = id.0;
            player.lev = 1 + scenario * 10;
            player.timed.fill(0);
            if scenario != 0 {
                player.timed[TMD_ATT_CONF as usize] = 5;
            }
            player.upkeep.update = 0;
            player.upkeep.redraw = 0;
            player.upkeep.health_who = (scenario >= 2).then_some(id);
            messages_init(&mut state.messages);
            rng.rand_quick = true;
            rng.rand_value = seed;
            blow_side_effects(
                &mut MonsterTransition {
                    data: &mut data,
                    state: &mut state,
                    player: &mut player,
                    rng: &mut rng,
                    events: &mut events,
                    chunk,
                    monster: id,
                    panel_contains: &|_| true,
                    relocate: &mut |_, _, _, _, _, _, _, _| {
                        panic!("confusion relocated the monster")
                    },
                },
                &mut commands,
                &mut hooks,
                &mut TestLog,
            );
            show_monster_messages(
                &data,
                &player,
                &mut state.messages,
                &mut events,
                &mut state.monster_messages,
            );
            let pending = player.timed[TMD_ATT_CONF as usize];
            let monster = state.chunk(chunk).unwrap().monsters[1].as_ref().unwrap();
            let timer = monster.m_timed[MON_TMD_CONF as usize];
            let random = rng.rand_value;
            let redraw = player.upkeep.redraw & SIDE_EFFECT_REDRAWS;
            let learned = u8::from(flag_has(
                &state.lore.records[race_id].flags,
                RF_SIZE,
                RF_NO_CONF,
            ));
            let mut result =
                format!("{scenario}\t{seed}\t{pending}\t{timer}\t{random}\t{redraw}\t{learned}");
            for i in 0..messages_num(&state.messages) {
                write!(
                    result,
                    "\t{}",
                    message_str(&state.messages, i).to_string_lossy()
                )
                .unwrap();
            }
            assert_eq!(Some(result.as_str()), rows.next());
        }
    }
    assert_eq!(rows.next(), None);
}

fn critical_damage(mut level: &CriticalLevel, power: i32, damage: i32) -> (i32, u32) {
    while power >= level.cutoff {
        let Some(next) = level.next.as_deref() else {
            break;
        };
        level = next;
    }
    (level.add + level.mult * damage, level.msgt as u32)
}

/// Roll ordinary ranged critical damage and the accompanying message type.
/// Port of `src/player-attack.c:critical_shot:306-346`.
pub fn critical_shot(
    constants: &AngbandConstants,
    rng: &mut Rng,
    p: &Player,
    mon: &Monster,
    weight: i32,
    plus: i32,
    damage: i32,
    launched: bool,
) -> (i32, u32) {
    let mut to_hit = p.state.to_h + plus;
    if is_debuffed(mon) {
        to_hit += constants.r_crit_debuff_toh;
    }
    let skill_bonus = if launched {
        constants.r_crit_chance_launched_toh_skill_scl * p.state.skills[SKILL_TO_HIT_BOW]
    } else {
        constants.r_crit_chance_thrown_toh_skill_scl * p.state.skills[SKILL_TO_HIT_THROW]
    };
    let chance = constants.r_crit_chance_weight_scl * weight
        + constants.r_crit_chance_toh_scl * to_hit
        + constants.r_crit_chance_level_scl * i32::from(p.lev)
        + constants.r_crit_chance_offset
        + skill_bonus;
    if rng.randint1(constants.r_crit_chance_range) <= chance {
        if let Some(level) = constants.r_crit_level_head.as_deref() {
            let power = constants.r_crit_power_weight_scl * weight
                + rng.randint1(constants.r_crit_power_random);
            return critical_damage(level, power, damage);
        }
    }
    (damage, MSG_SHOOT_HIT as u32)
}

/// Roll ordinary melee critical damage and the accompanying message type.
/// Port of `src/player-attack.c:critical_melee:399-434`.
pub fn critical_melee(
    constants: &AngbandConstants,
    rng: &mut Rng,
    p: &Player,
    mon: &Monster,
    weight: i32,
    plus: i32,
    damage: i32,
) -> (i32, u32) {
    let mut to_hit = p.state.to_h + plus;
    if is_debuffed(mon) {
        to_hit += constants.m_crit_debuff_toh;
    }
    let chance = constants.m_crit_chance_weight_scl * weight
        + constants.m_crit_chance_toh_scl * to_hit
        + constants.m_crit_chance_level_scl * i32::from(p.lev)
        + constants.m_crit_chance_toh_skill_scl * p.state.skills[SKILL_TO_HIT_MELEE]
        + constants.m_crit_chance_offset;
    if rng.randint1(constants.m_crit_chance_range) <= chance {
        if let Some(level) = constants.m_crit_level_head.as_deref() {
            let power = constants.m_crit_power_weight_scl * weight
                + rng.randint1(constants.m_crit_power_random);
            return critical_damage(level, power, damage);
        }
    }
    (damage, MSG_HIT as u32)
}

fn o_critical_dice(rng: &mut Rng, mut level: &OCriticalLevel) -> (i32, u32) {
    while let Some(next) = level.next.as_deref() {
        if rng.one_in_(level.chance as i32) {
            break;
        }
        level = next;
    }
    (level.added_dice as i32, level.msgt as u32)
}

fn o_damage_die_sides(rng: &mut Rng, mut average: i32, deadliness: i32) -> i32 {
    apply_deadliness(&mut average, deadliness);
    let scaled_sides = 2 * average - 10_000;
    let round_up = rng.randint0(10_000) < scaled_sides % 10_000;
    scaled_sides / 10_000 + i32::from(round_up)
}

/// Roll O-combat melee damage, including any extra critical dice.
/// Port of `src/player-attack.c:o_melee_damage:501-547`.
fn o_melee_damage(
    game_data: &GameData,
    rng: &mut Rng,
    player: &Player,
    monster: &Monster,
    weapon: Option<&Object>,
    brand: usize,
    slay: usize,
    message: &mut u32,
) -> i32 {
    let multiplier = if slay != 0 {
        game_data.slays[slay].o_multiplier
    } else if brand != 0 {
        crate::obj::slays::get_monster_brand_multiplier(
            game_data,
            Some(monster),
            Some(&game_data.brands[brand]),
            true,
        )
    } else {
        10
    };
    let average = 5 * (weapon.map_or(1, |obj| i32::from(obj.ds)) + 1) * multiplier;
    let deadliness = player.state.to_d + crate::obj::util::object_to_dam(game_data, weapon);
    let sides = o_damage_die_sides(rng, average, deadliness);
    let dice = if let Some(weapon) = weapon {
        let (extra, kind) = o_critical_melee(game_data, rng, player, monster, Some(weapon));
        *message = kind;
        i32::from(weapon.dd) + extra
    } else {
        1
    };
    crate::base::rand::damroll(rng, dice, sides) + multiplier - 10
}

/// Roll O-combat ranged damage with the appropriate launcher or throwing dice.
/// Port of `src/player-attack.c:o_ranged_damage:590-652`.
fn o_ranged_damage(
    game_data: &GameData,
    rng: &mut Rng,
    player: &Player,
    monster: &Monster,
    missile: &Object,
    launcher: Option<&Object>,
    brand: usize,
    slay: usize,
    message: &mut u32,
) -> i32 {
    let multiplier = if brand != 0 {
        crate::obj::slays::get_monster_brand_multiplier(
            game_data,
            Some(monster),
            Some(&game_data.brands[brand]),
            true,
        )
    } else if slay != 0 {
        game_data.slays[slay].o_multiplier
    } else {
        10
    };
    let launcher_multiplier = launcher.map_or(1, |_| player.state.ammo_mult);
    let throwing = launcher.is_none() && obj_is_throwing(Some(missile));
    let average = 5 * (i32::from(missile.ds) + 1) * launcher_multiplier * multiplier;
    let mut deadliness = crate::obj::util::object_to_dam(game_data, Some(missile));
    if launcher.is_some() || throwing {
        deadliness += player.state.to_d + crate::obj::util::object_to_dam(game_data, launcher);
    }
    let sides = o_damage_die_sides(rng, average, deadliness);
    let mut dice = i32::from(missile.dd);
    if launcher.is_some() || throwing {
        let (extra, kind) = o_critical_shot(game_data, rng, player, monster, missile, launcher);
        *message = kind;
        dice += extra;
    }
    if throwing {
        dice *= 2 + i32::from(crate::obj::util::object_weight_one(
            game_data,
            Some(missile),
        )) / 12;
    }
    crate::base::rand::damroll(rng, dice, sides) + multiplier - 10
}

#[test]
fn percent_attack_damage_matches_pinned_c() {
    use crate::base::bitflag::flag_on;
    use crate::base::rand::rand_state_init;
    use crate::list::message::MSG_HIT_GOOD;
    use crate::list::mon_race_flags::RF_HURT_FIRE;
    use crate::list::mon_timed::MON_TMD_STUN;
    use crate::list::object_flags::OF_THROWING;
    use crate::mon::types::{MonsterRace, RF_SIZE};
    use crate::obj::types::{Brand, Slay};
    use crate::types::misc::MonsterRaceId;

    let mut game_data = GameData {
        constants: AngbandConstants {
            o_m_crit_debuff_toh: 4,
            o_m_crit_power_toh_scl_num: 1,
            o_m_crit_power_toh_scl_den: 2,
            o_m_crit_chance_power_scl_num: 3,
            o_m_crit_chance_power_scl_den: 4,
            o_m_crit_chance_add_den: 150,
            o_r_crit_debuff_toh: 5,
            o_r_crit_power_launched_toh_scl_num: 2,
            o_r_crit_power_launched_toh_scl_den: 3,
            o_r_crit_power_thrown_toh_scl_num: 1,
            o_r_crit_power_thrown_toh_scl_den: 5,
            o_r_crit_chance_power_scl_num: 3,
            o_r_crit_chance_power_scl_den: 4,
            o_r_crit_chance_add_den: 200,
            ..AngbandConstants::default()
        },
        ..GameData::default()
    };
    game_data.brands.extend([
        Brand::default(),
        Brand {
            vuln_flag: RF_HURT_FIRE,
            o_multiplier: 17,
            ..Brand::default()
        },
    ]);
    game_data.slays.extend([
        Slay::default(),
        Slay {
            o_multiplier: 22,
            ..Slay::default()
        },
    ]);
    game_data.monsters.records.push(MonsterRace::default());
    let critical = OCriticalLevel {
        chance: 1,
        added_dice: 2,
        msgt: MSG_HIT_GOOD,
        next: None,
    };
    let pinned = include_str!("../../../parity/tests/fixtures/percent-attack-damage.tsv");
    let mut rows = pinned.lines();
    assert_eq!(
        rows.next(),
        Some("mode\tseed\tmelee\tmelee_msg\tranged\tranged_msg\tnext_rng")
    );
    for (mode, deadliness) in [-240, -80, -20, 0, 9, 30, 149, 260].into_iter().enumerate() {
        let mode = mode as i16;
        let mut player = Player::default();
        player.state.to_d = deadliness;
        player.state.ammo_mult = i32::from(2 + mode % 4);
        game_data.constants.o_m_crit_level_head = (mode != 7).then(|| Box::new(critical.clone()));
        game_data.constants.o_r_crit_level_head = (mode != 7).then(|| Box::new(critical.clone()));
        let flags = &mut game_data.monsters.records[0].flags;
        flags.fill(0);
        if mode & 1 != 0 {
            flag_on(flags, RF_SIZE, RF_HURT_FIRE);
        }
        let mut mon = Monster {
            race: Some(MonsterRaceId(0)),
            ..Monster::default()
        };
        if mode & 4 != 0 {
            mon.m_timed[MON_TMD_STUN as usize] = 3;
        }
        let weapon = Object {
            dd: 3,
            ds: 5,
            to_d: 6 - mode,
            ..Object::default()
        };
        let mut missile = Object {
            dd: 2,
            ds: 6,
            to_d: mode - 5,
            weight: 12 * mode - 9,
            ..Object::default()
        };
        let launcher = Object {
            to_d: mode - 2,
            ..Object::default()
        };
        if mode & 2 != 0 {
            flag_on(&mut missile.flags, OF_SIZE, OF_THROWING);
        }
        for seed in 0..8 {
            let held = (seed % 4 != 0).then_some(&weapon);
            let bow = (seed % 3 == 0).then_some(&launcher);
            let brand = (seed & 1) as usize;
            let slay = ((seed >> 1) & 1) as usize;
            player.state.skills[SKILL_TO_HIT_MELEE] = 8 + seed * 44;
            player.state.skills[SKILL_TO_HIT_BOW] = 5 + seed * 45;
            player.state.skills[SKILL_TO_HIT_THROW] = 7 + seed * 67;
            let mut rng = Rng::default();
            rand_state_init(&mut rng, 71073 + 17 * mode as u32 + seed as u32);
            rng.rand_quick = false;
            let (mut melee_msg, mut ranged_msg) = (91, 91);
            let melee = o_melee_damage(
                &game_data,
                &mut rng,
                &player,
                &mon,
                held,
                brand,
                slay,
                &mut melee_msg,
            );
            let ranged = o_ranged_damage(
                &game_data,
                &mut rng,
                &player,
                &mon,
                &missile,
                bow,
                brand,
                slay,
                &mut ranged_msg,
            );
            let next_rng = rng.randint0(100_000);
            let result =
                format!("{mode}\t{seed}\t{melee}\t{melee_msg}\t{ranged}\t{ranged_msg}\t{next_rng}");
            assert_eq!(Some(result.as_str()), rows.next());
        }
    }
    assert_eq!(rows.next(), None);
}

/// Roll extra O-combat ranged damage dice and the accompanying message type.
/// Port of `src/player-attack.c:o_critical_shot:351-393`.
pub fn o_critical_shot(
    data: &GameData,
    rng: &mut Rng,
    p: &Player,
    mon: &Monster,
    missile: &Object,
    launcher: Option<&Object>,
) -> (i32, u32) {
    let constants = &data.constants;
    let mut power = chance_of_missile_hit_base(data, Some(p), Some(missile), launcher);
    if is_debuffed(mon) {
        power += constants.o_r_crit_debuff_toh;
    }
    power = if launcher.is_some() {
        power * constants.o_r_crit_power_launched_toh_scl_num
            / constants.o_r_crit_power_launched_toh_scl_den
    } else {
        power * constants.o_r_crit_power_thrown_toh_scl_num
            / constants.o_r_crit_power_thrown_toh_scl_den
    };
    let numerator = power * constants.o_r_crit_chance_power_scl_num;
    let denominator =
        power * constants.o_r_crit_chance_power_scl_den + constants.o_r_crit_chance_add_den;
    if rng.randint1(denominator) <= numerator {
        if let Some(level) = constants.o_r_crit_level_head.as_deref() {
            return o_critical_dice(rng, level);
        }
    }
    (0, MSG_SHOOT_HIT as u32)
}

/// Roll extra O-combat melee damage dice and the accompanying message type.
/// Port of `src/player-attack.c:o_critical_melee:439-474`.
pub fn o_critical_melee(
    data: &GameData,
    rng: &mut Rng,
    p: &Player,
    mon: &Monster,
    weapon: Option<&Object>,
) -> (i32, u32) {
    let constants = &data.constants;
    let mut power = chance_of_melee_hit_base(data, Some(p), weapon);
    if is_debuffed(mon) {
        power += constants.o_m_crit_debuff_toh;
    }
    power = power * constants.o_m_crit_power_toh_scl_num / constants.o_m_crit_power_toh_scl_den;
    let numerator = power * constants.o_m_crit_chance_power_scl_num;
    let denominator =
        power * constants.o_m_crit_chance_power_scl_den + constants.o_m_crit_chance_add_den;
    if rng.randint1(denominator) <= numerator {
        if let Some(level) = constants.o_m_crit_level_head.as_deref() {
            return o_critical_dice(rng, level);
        }
    }
    (0, MSG_SHOOT_HIT as u32)
}

// Deadliness bonus to percentage adjustment (`src/player-attack.c:231-249`).
const DEADLINESS_CONVERSION: [u8; 151] = [
    0, 5, 10, 14, 18, 22, 26, 30, 33, 36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78,
    81, 84, 87, 90, 93, 96, 99, 102, 104, 107, 109, 112, 114, 117, 119, 122, 124, 127, 129, 132,
    134, 137, 139, 142, 144, 147, 149, 152, 154, 157, 159, 162, 164, 167, 169, 172, 174, 176, 178,
    180, 182, 184, 186, 188, 190, 192, 194, 196, 198, 200, 202, 204, 206, 208, 210, 212, 214, 216,
    218, 220, 222, 224, 226, 228, 230, 232, 234, 236, 238, 240, 242, 244, 246, 248, 250, 251, 253,
    255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255,
    255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255,
    255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255,
];

/// Multiply a dice average by the integer damage percentage for a deadliness bonus.
/// The result has an additional factor of 100 for the caller's averaging calculation.
/// Port of `src/player-attack.c:apply_deadliness:261-287`.
pub fn apply_deadliness(die_average: &mut i32, deadliness: i32) {
    let cap = DEADLINESS_CONVERSION.len() as i32 - 1;
    let deadliness = deadliness.clamp(-cap, cap);
    let adjustment = i32::from(DEADLINESS_CONVERSION[deadliness.unsigned_abs() as usize]);
    let percent = if deadliness >= 0 {
        100 + adjustment
    } else {
        (100 - adjustment).max(0)
    };
    *die_average *= percent;
}

/// Roll standard melee damage with the selected modifier and weapon bonus.
/// Port of `src/player-attack.c:melee_damage:480-493`.
fn melee_damage(
    game_data: &GameData,
    rng: &mut Rng,
    mon: &Monster,
    weapon: Option<&Object>,
    brand: usize,
    slay: usize,
) -> i32 {
    let dice = weapon.map_or(1, |obj| damroll(rng, i32::from(obj.dd), i32::from(obj.ds)));
    let multiplier = if slay != 0 {
        game_data.slays[slay].multiplier
    } else if brand != 0 {
        get_monster_brand_multiplier(game_data, Some(mon), Some(&game_data.brands[brand]), false)
    } else {
        1
    };
    dice * multiplier + object_to_dam(game_data, weapon)
}

/// Roll standard ranged damage for a launched or thrown item.
/// Port of `src/player-attack.c:ranged_damage:554-582`.
fn ranged_damage(
    game_data: &GameData,
    rng: &mut Rng,
    player: &Player,
    mon: &Monster,
    missile: &Object,
    launcher: Option<&Object>,
    brand: usize,
    slay: usize,
) -> i32 {
    let mut multiplier = launcher.map_or(1, |_| player.state.ammo_mult);
    if brand != 0 {
        multiplier += get_monster_brand_multiplier(
            game_data,
            Some(mon),
            Some(&game_data.brands[brand]),
            false,
        );
    } else if slay != 0 {
        multiplier += game_data.slays[slay].multiplier;
    }

    let mut damage = damroll(rng, i32::from(missile.dd), i32::from(missile.ds))
        + object_to_dam(game_data, Some(missile));
    if let Some(launcher) = launcher {
        damage += object_to_dam(game_data, Some(launcher));
    } else if obj_is_throwing(Some(missile)) {
        damage *= 2 + i32::from(object_weight_one(game_data, Some(missile))) / 12;
    }
    damage * multiplier
}

#[test]
fn standard_attack_damage_matches_pinned_c() {
    use crate::base::bitflag::flag_on;
    use crate::base::rand::rand_state_init;
    use crate::list::mon_race_flags::RF_HURT_FIRE;
    use crate::list::object_flags::OF_THROWING;
    use crate::mon::types::{MonsterRace, RF_SIZE};
    use crate::obj::types::{Brand, Curse, CurseData, Slay};
    use crate::types::misc::{MonsterRaceId, ObjectId};
    use std::fmt::Write;

    let mut game_data = GameData::default();
    game_data.brands.extend([
        Brand::default(),
        Brand {
            vuln_flag: RF_HURT_FIRE,
            multiplier: 3,
            ..Brand::default()
        },
    ]);
    game_data.slays.extend([
        Slay::default(),
        Slay {
            multiplier: 5,
            ..Slay::default()
        },
    ]);
    game_data.curses.records.extend([
        Curse::default(),
        Curse {
            obj: Some(ObjectId(0)),
            ..Curse::default()
        },
    ]);
    game_data.curses.objects.push(Object {
        to_d: -4,
        weight: 15,
        ..Object::default()
    });
    game_data.monsters.records.push(MonsterRace::default());
    let mon = Monster {
        race: Some(MonsterRaceId(0)),
        ..Monster::default()
    };
    let mut output = String::from("mode\tseed\tmelee\tranged\tnext_rng\n");
    for mode in 0i16..8 {
        let mut player = Player::default();
        player.state.ammo_mult = i32::from(2 + mode % 4);
        let flags = &mut game_data.monsters.records[0].flags;
        flags.fill(0);
        if mode & 1 != 0 {
            flag_on(flags, RF_SIZE, RF_HURT_FIRE);
        }
        let mut weapon = Object {
            dd: 3,
            ds: 5,
            to_d: 6 - mode,
            ..Object::default()
        };
        let mut missile = Object {
            dd: 2,
            ds: 6,
            to_d: mode - 5,
            weight: 12 * mode - 9,
            ..Object::default()
        };
        let mut launcher = Object {
            to_d: -2 + mode,
            ..Object::default()
        };
        if mode & 2 != 0 {
            flag_on(&mut missile.flags, OF_SIZE, OF_THROWING);
        }
        if mode & 4 != 0 {
            for item in [&mut weapon, &mut missile, &mut launcher] {
                item.curses = vec![
                    CurseData::default(),
                    CurseData {
                        power: 1,
                        timeout: 0,
                    },
                ];
            }
        }
        for seed in 0u32..8 {
            let held = (seed % 4 != 0).then_some(&weapon);
            let bow = (seed % 3 == 0).then_some(&launcher);
            let brand = (seed & 1) as usize;
            let slay = ((seed >> 1) & 1) as usize;
            let mut rng = Rng::default();
            rand_state_init(&mut rng, 90210 + 17 * mode as u32 + seed);
            rng.rand_quick = false;
            let melee = melee_damage(&game_data, &mut rng, &mon, held, brand, slay);
            let ranged = ranged_damage(
                &game_data, &mut rng, &player, &mon, &missile, bow, brand, slay,
            );
            let next_rng = rng.randint0(100_000);
            writeln!(output, "{mode}\t{seed}\t{melee}\t{ranged}\t{next_rng}").unwrap();
        }
    }
    let pinned = include_str!("../../../parity/tests/fixtures/standard-attack-damage.tsv");
    assert_eq!(output, pinned);
}

/// Roll a physical attack against the specified armor class.
/// Port of `src/player-attack.c:test_hit:174-179`.
pub fn test_hit(rng: &mut Rng, to_hit: i32, ac: i32) -> bool {
    let mut chance = RandomChance::default();
    hit_chance(Some(&mut chance), to_hit, ac);
    random_chance_check(rng, chance)
}

/// Calculate the exact hit chance on the pinned 10,000-point scale.
/// Port of `src/player-attack.c:hit_chance:196-220`.
pub fn hit_chance(chance: Option<&mut RandomChance>, to_hit: i32, ac: i32) {
    const FULL: i32 = 10000;
    const ALWAYS_HIT: i32 = 1200;
    const ALWAYS_MISS: i32 = 500;
    let chance = chance.expect("a hit chance output");
    let to_hit = to_hit.max(9);
    let rate = FULL * (to_hit - ac * 2 / 3).max(0) / to_hit;
    chance.numerator = rate * (FULL - ALWAYS_HIT - ALWAYS_MISS) / FULL + ALWAYS_HIT;
    chance.denominator = FULL;
}

#[test]
fn physical_hit_rolls_match_the_pinned_c_chances() {
    use crate::base::rand::rand_state_init;

    let mut rng = Rng::default();
    rand_state_init(&mut rng, 17);
    rng.rand_quick = false;
    let mut rows = include_str!("../../../parity/tests/fixtures/hit-chance.tsv").lines();
    assert_eq!(
        rows.next(),
        Some("to_hit\tac\tnumerator\tdenominator\thit\tnext_draw")
    );
    for to_hit in [-20, 0, 8, 9, 10, 26, 75, 120, 400] {
        for ac in [-45, -1, 0, 1, 4, 12, 14, 30, 94, 210, 499] {
            let mut chance = RandomChance::default();
            hit_chance(Some(&mut chance), to_hit, ac);
            let hit = i32::from(test_hit(&mut rng, to_hit, ac));
            let actual = format!(
                "{to_hit}\t{ac}\t{}\t{}\t{hit}\t{}",
                chance.numerator,
                chance.denominator,
                rng.randint0(10000)
            );
            assert_eq!(rows.next(), Some(actual.as_str()));
        }
    }
    assert_eq!(rows.next(), None);
}

#[test]
fn target_hit_and_damage_queries_match_pinned_c() {
    use crate::base::bitflag::flag_on;
    use crate::list::mon_temp_flags::{MFLAG_CAMOUFLAGE, MFLAG_VISIBLE};
    use crate::list::mon_timed::{
        MON_TMD_CONF, MON_TMD_FAST, MON_TMD_FEAR, MON_TMD_HOLD, MON_TMD_SLEEP, MON_TMD_SLOW,
        MON_TMD_STUN,
    };
    use crate::list::object_flags::OF_THROWING;
    use crate::mon::types::{Monster, MFLAG_SIZE};
    use crate::player::types::PlayerState;
    use crate::types::misc::Loc;

    let mut rows = include_str!("../../../parity/tests/fixtures/target-hit-queries.tsv").lines();
    assert_eq!(rows.next(), Some("case	melee	missile	debuffed	damage"));
    let data = GameData::default();
    let timers = [
        MON_TMD_CONF,
        MON_TMD_HOLD,
        MON_TMD_FEAR,
        MON_TMD_STUN,
        MON_TMD_SLEEP,
        MON_TMD_SLOW,
        MON_TMD_FAST,
    ];
    for case in 0..128 {
        let mut player = Player {
            grid: Loc { x: 4, y: 9 },
            state: PlayerState {
                to_h: [-15, -3, 0, 7][(case / 32) as usize],
                to_d: case - 63,
                bless_wield: case & 16 != 0,
                ..PlayerState::default()
            },
            ..Player::default()
        };
        player.state.skills[SKILL_TO_HIT_MELEE] = 15 + case % 33;
        player.state.skills[SKILL_TO_HIT_BOW] = 25 + case % 37;
        player.state.skills[SKILL_TO_HIT_THROW] = 11 + case % 43;
        let mut monster = Monster {
            grid: Loc {
                x: case % 25 - 8,
                y: case % 31 - 2,
            },
            ..Monster::default()
        };
        let weapon = Object {
            to_h: (case % 7 - 3) as i16,
            ..Object::default()
        };
        let mut missile = Object {
            to_h: (case % 13 - 6) as i16,
            ..Object::default()
        };
        let launcher = Object {
            to_h: (case % 11 - 5) as i16,
            ..Object::default()
        };
        if case & 1 != 0 {
            flag_on(&mut monster.mflag, MFLAG_SIZE, MFLAG_VISIBLE);
        }
        if case & 2 != 0 {
            flag_on(&mut monster.mflag, MFLAG_SIZE, MFLAG_CAMOUFLAGE);
        }
        if case & 4 != 0 {
            flag_on(&mut missile.flags, OF_SIZE, OF_THROWING);
        }
        if case % 8 != 0 {
            monster.m_timed[timers[(case % 8 - 1) as usize] as usize] =
                if case & 64 != 0 { -3 } else { 3 };
        }

        let melee =
            chance_of_melee_hit(&data, &player, (case & 8 != 0).then_some(&weapon), &monster);
        let ranged = chance_of_missile_hit(
            &data,
            &player,
            &missile,
            (case & 16 != 0).then_some(&launcher),
            &monster,
        );
        let debuffed = i32::from(is_debuffed(&monster));
        let damage = player_damage_bonus(&player.state);
        let actual = format!("{case}	{melee}	{ranged}	{debuffed}	{damage}");
        assert_eq!(rows.next(), Some(actual.as_str()));
    }
    assert_eq!(rows.next(), None);
}

#[test]
fn target_hit_scores_and_critical_rolls_match_the_pinned_c() {
    use crate::base::bitflag::flag_on;
    use crate::base::rand::rand_state_init;
    use crate::base::util::TextHooks;
    use crate::data::constants::{finish_parse_constants, init_parse_constants};
    use crate::data::parser::{parser_parse, ParserError};
    use crate::list::mon_temp_flags::{MFLAG_CAMOUFLAGE, MFLAG_VISIBLE};
    use crate::list::mon_timed::{
        MON_TMD_CONF, MON_TMD_FEAR, MON_TMD_HOLD, MON_TMD_SLEEP, MON_TMD_STUN,
    };
    use crate::list::object_flags::OF_THROWING;
    use crate::mon::types::MFLAG_SIZE;
    use crate::types::misc::Loc;
    use crate::types::state::Log;
    use std::ffi::CString;

    struct TestLog;
    impl Log for TestLog {}

    let mut parser = init_parse_constants().unwrap();
    let mut log = TestLog;
    let hooks = TextHooks::default();
    let source = include_str!("../../../engine/angband/lib/gamedata/constants.txt");
    for line in source.lines() {
        let line = CString::new(line).unwrap();
        assert_eq!(
            parser_parse(&mut parser, &line, &hooks, &mut log).unwrap(),
            ParserError::None
        );
    }
    let mut data = GameData {
        constants: finish_parse_constants(parser, &mut log).unwrap(),
        ..GameData::default()
    };
    let fixture = include_str!("../../../parity/tests/fixtures/critical-attacks.tsv");
    let mut rows = fixture.lines();
    assert_eq!(rows.next(), Some("mode\tseed\tmelee_hit\tmissile_hit\tdebuff\tmelee\tmissile\to_melee\to_missile\tnext_rng"));
    let timers = [
        MON_TMD_CONF,
        MON_TMD_HOLD,
        MON_TMD_FEAR,
        MON_TMD_STUN,
        MON_TMD_SLEEP,
    ];
    for mode in 0..10 {
        if mode == 9 {
            data.constants.m_crit_level_head = None;
            data.constants.r_crit_level_head = None;
            data.constants.o_m_crit_level_head = None;
            data.constants.o_r_crit_level_head = None;
        }
        for seed in 0..24 {
            let mut p = Player {
                grid: Loc { x: 11, y: 12 },
                lev: 1 + (seed % 50) as i16,
                ..Player::default()
            };
            p.state.to_h = if mode == 8 { 1000 } else { seed * 5 - 45 };
            p.state.bless_wield = seed % 2 == 1;
            p.state.skills[SKILL_TO_HIT_MELEE] = -7 + seed * 21;
            p.state.skills[SKILL_TO_HIT_BOW] = 2 + seed * 13;
            p.state.skills[SKILL_TO_HIT_THROW] = -2 + seed * 17;
            let mut mon = Monster {
                grid: Loc {
                    x: 1 + seed,
                    y: 7 + mode,
                },
                ..Monster::default()
            };
            if mode % 3 != 0 {
                flag_on(&mut mon.mflag, MFLAG_SIZE, MFLAG_VISIBLE);
            }
            if mode % 3 == 2 {
                flag_on(&mut mon.mflag, MFLAG_SIZE, MFLAG_CAMOUFLAGE);
            }
            if (1..=timers.len() as i32).contains(&mode) {
                mon.m_timed[timers[mode as usize - 1] as usize] = 5;
            }
            if mode == 6 {
                mon.m_timed[MON_TMD_STUN as usize] = -1;
            }
            let weapon = Object {
                to_h: (19 - seed) as i16,
                ..Object::default()
            };
            let mut missile = Object {
                to_h: (seed - 15) as i16,
                ..Object::default()
            };
            let launcher = Object {
                to_h: (7 - mode) as i16,
                ..Object::default()
            };
            if mode % 2 == 0 {
                flag_on(&mut missile.flags, OF_SIZE, OF_THROWING);
            }
            let held = (seed % 4 != 0).then_some(&weapon);
            let bow = (seed % 3 == 0).then_some(&launcher);
            let weight = 7 + seed * 42;
            let plus = seed * 3 - 25;
            let damage = 3 + mode * 4;
            let mut rng = Rng::default();
            rand_state_init(&mut rng, (2345 + 17 * mode + seed) as u32);
            rng.rand_quick = false;
            let melee_hit = chance_of_melee_hit(&data, &p, held, &mon);
            let missile_hit = chance_of_missile_hit(&data, &p, &missile, bow, &mon);
            let debuff = u8::from(is_debuffed(&mon));
            let (melee, melee_msg) =
                critical_melee(&data.constants, &mut rng, &p, &mon, weight, plus, damage);
            let (shot, shot_msg) = critical_shot(
                &data.constants,
                &mut rng,
                &p,
                &mon,
                weight,
                plus,
                damage,
                bow.is_some(),
            );
            let (extra_melee, extra_melee_msg) = o_critical_melee(&data, &mut rng, &p, &mon, held);
            let (extra_shot, extra_shot_msg) =
                o_critical_shot(&data, &mut rng, &p, &mon, &missile, bow);
            let next_rng = rng.randint0(100_000);
            let actual = format!("{mode}\t{seed}\t{melee_hit}\t{missile_hit}\t{debuff}\t{melee},{melee_msg}\t{shot},{shot_msg}\t{extra_melee},{extra_melee_msg}\t{extra_shot},{extra_shot_msg}\t{next_rng}");
            assert_eq!(
                Some(actual.as_str()),
                rows.next(),
                "mode {mode}, seed {seed}"
            );
        }
    }
    assert_eq!(rows.next(), None);
}

/// Attempt a shield bash and report whether it defeated the monster.
/// Port of `src/player-attack.c:attempt_shield_bash:897-978`.
fn attempt_shield_bash(
    transition: &mut crate::mon::util::MonsterTransition<'_>,
    paths: &crate::types::state::Paths,
    messages: &mut crate::types::state::Messages,
    commands: &mut crate::types::state::CommandQueue,
    target: &mut crate::types::target::Target,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    timed_hooks: &mut dyn crate::player::timed::PlayerTimedHooks,
    fear: &mut bool,
) -> bool {
    use crate::game::message::msgt;
    use crate::list::message::{MSG_GENERIC, MSG_HIT_HI_SUPERB};
    use crate::list::mon_timed::{MON_TMD_CONF, MON_TMD_STUN};
    use crate::list::options::OPT_SHOW_DAMAGE;
    use crate::list::stats::{STAT_DEX, STAT_STR};
    use crate::mon::timed::mon_inc_timed;
    use crate::mon::util::mon_take_hit;
    use crate::obj::gear::equipped_item_by_slot_name;
    use crate::player::calcs::{ADJ_DEX_TH, ADJ_STR_TD};
    use crate::types::state::VariadicArg::Signed;

    let player = &*transition.player;
    let slots = &transition.data.bodies.slots;
    let Some(shield) =
        equipped_item_by_slot_name(slots, player, c"arm").and_then(|id| player.gear_object(id))
    else {
        return false;
    };
    let Some(race) = transition
        .monster()
        .and_then(|monster| monster.race)
        .and_then(|id| transition.data.monsters.records.get(id.0 as usize))
    else {
        return false;
    };
    let monster_level = race.level;
    let level = i32::from(player.lev);
    if monster_level < level / 2 {
        return false;
    }

    let melee_skill = player.state.skills[SKILL_TO_HIT_MELEE];
    let dexterity_bonus = ADJ_DEX_TH[player.state.stat_ind[STAT_DEX as usize] as usize];
    let strength_bonus = ADJ_STR_TD[player.state.stat_ind[STAT_STR as usize] as usize];
    let mut chance = melee_skill / 8 + dexterity_bonus / 2;
    let shield_dice = i32::from(shield.dd);
    let shield_sides = i32::from(shield.ds);
    match equipped_item_by_slot_name(slots, player, c"weapon").and_then(|id| player.gear_object(id))
    {
        None => chance *= 4,
        Some(weapon)
            if i32::from(weapon.dd) * i32::from(weapon.ds) * (player.state.num_blows / 100)
                < shield_dice * shield_sides * 3 =>
        {
            chance *= 2
        }
        Some(_) => (),
    }
    if chance <= transition.rng.randint0(200 + monster_level) {
        return false;
    }

    let quality = melee_skill / 4
        + i32::from(player.wt) / 8
        + player.upkeep.total_weight / 80
        + i32::from(object_weight_one(transition.data, Some(shield))) / 2;
    let damage = damroll(transition.rng, shield_dice, shield_sides) * (quality / 40 + level / 14)
        + strength_bonus;
    if damage <= 0 {
        return false;
    }
    let damage = damage.min(125);
    if player.opts.opt[OPT_SHOW_DAMAGE as usize] {
        msgt(
            player,
            messages,
            transition.events,
            MSG_HIT as u32,
            Some(c"You get in a shield bash! (%d)"),
            &[Signed(i64::from(damage))],
        );
    } else {
        msgt(
            player,
            messages,
            transition.events,
            MSG_HIT as u32,
            Some(c"You get in a shield bash!"),
            &[],
        );
    }
    if transition.rng.randint1(damage) > 30 + transition.rng.randint1(damage / 2) {
        msgt(
            player,
            messages,
            transition.events,
            MSG_HIT_HI_SUPERB as u32,
            Some(c"WHAMM!"),
            &[],
        );
    }
    if mon_take_hit(
        transition,
        paths,
        messages,
        commands,
        target,
        ui,
        log,
        timed_hooks,
        damage,
        fear,
        None,
    ) {
        return true;
    }

    if quality + level > transition.rng.randint1(200 + monster_level * 8) {
        let duration = transition.rng.randint0(level / 5) + 4;
        mon_inc_timed(transition, log, MON_TMD_STUN, duration, 0, false);
    }
    if quality + level > transition.rng.randint1(300 + monster_level * 12) {
        let duration = transition.rng.randint0(level / 5) + 4;
        mon_inc_timed(transition, log, MON_TMD_CONF, duration, 0, false);
    }
    if 35 + dexterity_bonus < transition.rng.randint1(60) {
        let energy_percent = transition.rng.randint1(50) + 25;
        msgt(
            transition.player,
            messages,
            transition.events,
            MSG_GENERIC as u32,
            Some(c"You stumble!"),
            &[],
        );
        transition.player.upkeep.energy_use +=
            energy_percent * i32::from(transition.data.constants.move_energy) / 100;
    }
    false
}

#[test]
fn shield_bash_matches_pinned_c_messages_timers_and_rng() {
    use crate::base::bitflag::flag_on;
    use crate::cave::cave_new;
    use crate::game::message::{message_str, message_type, messages_init, messages_num};
    use crate::list::equip_slots::{EQUIP_SHIELD, EQUIP_WEAPON};
    use crate::list::mon_race_flags::{RF_NO_CONF, RF_NO_STUN};
    use crate::list::mon_temp_flags::MFLAG_VISIBLE;
    use crate::list::mon_timed::{MON_TMD_CONF, MON_TMD_HOLD, MON_TMD_SLEEP, MON_TMD_STUN};
    use crate::list::options::OPT_SHOW_DAMAGE;
    use crate::list::player_timed::{TMD_COUNT, TMD_COVERTRACKS};
    use crate::list::stats::{STAT_DEX, STAT_STR};
    use crate::list::terrain::FEAT_FLOOR;
    use crate::mon::msg::show_monster_messages;
    use crate::mon::types::{MonsterGroup, MonsterGroupInfo, MonsterRace, MFLAG_SIZE, RF_SIZE};
    use crate::mon::util::MonsterTransition;
    use crate::player::calcs::PlayerDisplay;
    use crate::player::timed::LivePlayerTimedHooks;
    use crate::player::types::{EquipSlot, EquipSlotId, PlayerBody};
    use crate::types::misc::{Loc, MonsterId, MonsterRaceId, ObjectId};
    use crate::types::state::{CommandQueue, EventBus, GameState, Log, Messages, Paths, Ui};
    use crate::types::target::Target;
    use std::fmt::Write as _;

    struct ProbeFrontend;
    impl Log for ProbeFrontend {}
    impl Ui for ProbeFrontend {}

    let fixture = include_str!("../../../parity/tests/fixtures/player-shield-bash.tsv");
    let mut rows = fixture.lines();
    assert_eq!(rows.next(), Some("mode\tseed\tdefeated\thp\tfear\tsleep\thold\tstun\tconfusion\tenergy\tredraw\tgenerate\tcovertracks\tnext_rng\tmessages"));
    for mode in 0..=8 {
        for seed in [1, 2, 17, 47, 123, 837, 12345] {
            let mut race = MonsterRace {
                ridx: 1,
                name: Some(c"Lumen".to_owned()),
                level: if mode == 1 { 4 } else { 30 },
                speed: 110,
                cur_num: 1,
                max_num: 9,
                ..MonsterRace::default()
            };
            if mode == 7 {
                flag_on(&mut race.flags, RF_SIZE, RF_NO_STUN);
                flag_on(&mut race.flags, RF_SIZE, RF_NO_CONF);
            }
            let mut data = GameData::default();
            data.monsters.records.extend([MonsterRace::default(), race]);
            data.constants.level_monster_max = 9;
            data.constants.move_energy = 100;
            data.bodies.slots.extend([
                EquipSlot {
                    r#type: EQUIP_WEAPON as u16,
                    name: Some(c"weapon".to_owned()),
                    obj: matches!(mode, 3 | 4).then_some(ObjectId(0)),
                    ..EquipSlot::default()
                },
                EquipSlot {
                    r#type: EQUIP_SHIELD as u16,
                    name: Some(c"arm".to_owned()),
                    obj: (mode != 0).then_some(ObjectId(1)),
                    ..EquipSlot::default()
                },
            ]);
            let mut state = GameState::default();
            let cave = cave_new(&data, &mut state, 9, 9).unwrap();
            state.cave = Some(cave);
            let mut player = Player {
                body: PlayerBody {
                    count: 2,
                    slots: Some(EquipSlotId(0)),
                    ..PlayerBody::default()
                },
                cave: cave_new(&data, &mut state, 9, 9),
                lev: 28,
                max_lev: 28,
                wt: 182,
                timed: vec![0; TMD_COUNT],
                grid: Loc { x: 3, y: 4 },
                gear_slots: vec![
                    Some(Object {
                        dd: if mode == 3 { 1 } else { 8 },
                        ds: if mode == 3 { 2 } else { 8 },
                        number: 1,
                        ..Object::default()
                    }),
                    Some(Object {
                        dd: if mode == 8 { 0 } else { 4 },
                        ds: 6,
                        weight: 70,
                        number: 1,
                        ..Object::default()
                    }),
                ],
                ..Player::default()
            };
            player.state.skills[SKILL_TO_HIT_MELEE] = if mode == 5 { 2200 } else { 550 };
            player.state.num_blows = 335;
            player.state.stat_ind[STAT_STR as usize] = if mode == 8 { 0 } else { 22 };
            player.state.stat_ind[STAT_DEX as usize] = if mode == 7 { 0 } else { 22 };
            player.opts.opt[OPT_SHOW_DAMAGE as usize] = (mode & 1) != 0;
            player.timed[TMD_COVERTRACKS as usize] = 18;
            player.upkeep.total_weight = 800;
            player.upkeep.energy_use = 11;
            player.upkeep.arena_level = mode == 6;
            let monster_id = MonsterId(7);
            player.upkeep.health_who = Some(monster_id);
            let mut monster = Monster {
                midx: 7,
                grid: Loc { x: 4, y: 4 },
                race: Some(MonsterRaceId(1)),
                hp: if mode == 6 { 4 } else { 260 },
                maxhp: 260,
                mspeed: 110,
                ..Monster::default()
            };
            flag_on(&mut monster.mflag, MFLAG_SIZE, MFLAG_VISIBLE);
            monster.m_timed[MON_TMD_SLEEP as usize] = 4;
            monster.m_timed[MON_TMD_HOLD as usize] = 3;
            monster.group_info[0] = MonsterGroupInfo {
                index: 1,
                ..MonsterGroupInfo::default()
            };
            let chunk = state.chunk_mut(cave).unwrap();
            chunk.mon_max = 8;
            chunk.mon_cnt = 1;
            chunk.monsters[7] = Some(monster);
            chunk.monster_groups[1] = Some(MonsterGroup {
                index: 1,
                leader: 7,
                member_list: vec![monster_id],
            });
            chunk.squares[4][3].feat = FEAT_FLOOR as u8;
            chunk.squares[4][4].feat = FEAT_FLOOR as u8;
            chunk.squares[4][4].mon = 7;

            let mut rng = Rng::default();
            rng.rand_quick = true;
            rng.rand_value = seed;
            let mut events = EventBus::default();
            let mut messages = Messages::default();
            messages_init(&mut messages);
            let mut fear = true;
            let defeated = attempt_shield_bash(
                &mut MonsterTransition {
                    data: &mut data,
                    player: &mut player,
                    rng: &mut rng,
                    events: &mut events,
                    state: &mut state,
                    chunk: cave,
                    monster: monster_id,
                    panel_contains: &|_| true,
                    relocate: &mut |_, _, _, _, _, _, _, _| {
                        panic!("a shield bash relocated the monster")
                    },
                },
                &Paths::default(),
                &mut messages,
                &mut CommandQueue::default(),
                &mut Target::default(),
                &mut ProbeFrontend,
                &mut ProbeFrontend,
                &mut LivePlayerTimedHooks::for_timed_table(PlayerDisplay {
                    character_generated: false,
                    map_is_visible: &|| true,
                }),
                &mut fear,
            );
            show_monster_messages(
                &data,
                &player,
                &mut messages,
                &mut events,
                &mut state.monster_messages,
            );
            let monster = state.chunk(cave).unwrap().monsters[7].as_ref().unwrap();
            let count = messages_num(&messages);
            let mut row = format!(
                "{mode}\t{seed}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{count}",
                u8::from(defeated),
                monster.hp,
                u8::from(fear),
                monster.m_timed[MON_TMD_SLEEP as usize],
                monster.m_timed[MON_TMD_HOLD as usize],
                monster.m_timed[MON_TMD_STUN as usize],
                monster.m_timed[MON_TMD_CONF as usize],
                player.upkeep.energy_use,
                player.upkeep.redraw,
                u8::from(player.upkeep.generate_level),
                player.timed[TMD_COVERTRACKS as usize],
                rng.randint0(100_000),
            );
            for age in (0..count).rev() {
                write!(
                    row,
                    "\t{}:{}",
                    message_type(&messages, age),
                    message_str(&messages, age).to_str().unwrap()
                )
                .unwrap();
            }
            assert_eq!(Some(row.as_str()), rows.next());
        }
    }
    assert_eq!(rows.next(), None);
}

fn missed_ranged_attack() -> RangedAttackResult {
    let mut hit_verb = StrBuf::default();
    my_strcpy(&mut hit_verb.0, c"hits", 20);
    RangedAttackResult {
        success: false,
        damage: 0,
        message_type: 0,
        hit_verb,
    }
}

fn ranged_attack_result(
    context: &mut PlayerTimedContext<'_>,
    messages: &mut Messages,
    missile_ref: ObjectRef,
    launcher_id: Option<ObjectId>,
    grid: Loc,
) -> RangedAttackResult {
    let mut result = missed_ranged_attack();
    let Some(cave) = context.state.cave else {
        return result;
    };
    let Some(level) = context.state.chunk(cave) else {
        return result;
    };
    let Some(monster) = square_monster(level, grid) else {
        return result;
    };
    let Some(race) = monster
        .race
        .and_then(|race| context.data.monsters.records.get(race.0 as usize))
    else {
        return result;
    };
    let Some(target_square) = square(level, grid) else {
        return result;
    };
    let target = MonsterId(target_square.mon);
    let missile = match missile_ref.container {
        ObjectContainer::Gear => context.player.gear_object(missile_ref.id),
        ObjectContainer::Chunk => level.object(missile_ref.id),
        _ => None,
    };
    let Some(missile) = missile else {
        return result;
    };
    let launcher = launcher_id.and_then(|id| context.player.gear_object(id));
    if launcher_id.is_some() && launcher.is_none() {
        return result;
    }

    let chance = chance_of_missile_hit(context.data, context.player, missile, launcher, monster);
    if !test_hit(context.rng, chance, race.ac) {
        return result;
    }
    result.success = true;

    let mut brand = 0;
    let mut slay = 0;
    for item in std::iter::once(missile).chain(launcher) {
        improve_attack_modifier(
            context.data,
            Some(context.player),
            Some(item),
            Some(monster),
            Some(&mut brand),
            Some(&mut slay),
            &mut result.hit_verb.0,
            true,
        );
    }
    if context.player.opts.opt[OPT_BIRTH_PERCENT_DAMAGE as usize] {
        result.damage = o_ranged_damage(
            context.data,
            context.rng,
            context.player,
            monster,
            missile,
            launcher,
            brand as usize,
            slay as usize,
            &mut result.message_type,
        );
    } else {
        let damage = ranged_damage(
            context.data,
            context.rng,
            context.player,
            monster,
            missile,
            launcher,
            brand as usize,
            slay as usize,
        );
        (result.damage, result.message_type) = critical_shot(
            &context.data.constants,
            context.rng,
            context.player,
            monster,
            i32::from(object_weight_one(context.data, Some(missile))),
            object_to_hit(context.data, Some(missile)),
            damage,
            launcher.is_some(),
        );
    }
    if let Some(id) = launcher_id {
        let launcher = ObjectRef {
            container: ObjectContainer::Gear,
            id,
        };
        missile_learn_on_ranged_attack(
            context.data,
            context.state,
            messages,
            context.events,
            context.player,
            ObjectLocation::Listed(launcher),
        );
        learn_brand_slay_from_launch(
            context.data,
            context.state,
            messages,
            context.events,
            context.player,
            ObjectLocation::Listed(missile_ref),
            ObjectLocation::Listed(launcher),
            cave,
            target,
        );
    } else {
        if flag_has(&missile.flags, OF_SIZE, OF_EXPLODE) {
            result.damage *= 3;
        }
        learn_brand_slay_from_throw(
            context.data,
            context.state,
            messages,
            context.events,
            context.player,
            ObjectLocation::Listed(missile_ref),
            cave,
            target,
        );
    }
    result
}

/// Roll a shot from the equipped launcher against the monster at the grid.
/// Port of `src/player-attack.c:make_ranged_shot:1229-1262`.
pub fn make_ranged_shot(
    context: &mut PlayerTimedContext<'_>,
    messages: &mut Messages,
    missile: ObjectRef,
    grid: Loc,
) -> RangedAttackResult {
    let Some(launcher) =
        equipped_item_by_slot_name(&context.data.bodies.slots, context.player, c"shooting")
    else {
        return missed_ranged_attack();
    };
    ranged_attack_result(context, messages, missile, Some(launcher), grid)
}

/// Roll a throw against the monster at the grid, including direct explosion damage.
/// Port of `src/player-attack.c:make_ranged_throw:1268-1302`.
pub fn make_ranged_throw(
    context: &mut PlayerTimedContext<'_>,
    messages: &mut Messages,
    missile: ObjectRef,
    grid: Loc,
) -> RangedAttackResult {
    ranged_attack_result(context, messages, missile, None, grid)
}

/// Apply blow after effects.
/// Port of `src/player-attack.c:blow_after_effects:683-697`.
fn blow_after_effects(
    paths: &crate::types::state::Paths,
    context: &mut crate::player::timed::PlayerTimedContext<'_>,
    messages: &mut crate::types::state::Messages,
    target: &mut crate::types::target::Target,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    timed_hooks: &mut dyn crate::player::timed::PlayerTimedHooks,
    panel_contains: &dyn Fn(crate::types::misc::Loc) -> bool,
    relocate: &mut crate::mon::util::ShapeRelocation<'_>,
    grid: crate::types::misc::Loc,
    quake: bool,
) -> bool {
    use crate::cave::square::square_monster;
    use crate::list::effects::EF_EARTHQUAKE;
    use crate::obj::source::source_player;
    use crate::rules::effects::{effect_simple, EffectRuntime};

    if quake {
        let mut runtime = EffectRuntime {
            paths,
            context,
            messages,
            target,
            ui,
            log,
            timed_hooks,
            panel_contains,
            relocate,
        };
        effect_simple(
            &mut runtime,
            EF_EARTHQUAKE,
            source_player(),
            Some(c"0"),
            0,
            10,
            0,
            0,
            0,
            None,
        );

        let cave_id = runtime.context.state.cave;
        let still_there = cave_id
            .and_then(|id| runtime.context.state.chunk(id))
            .is_some_and(|cave| square_monster(cave, grid).is_some());
        if !still_there {
            return true;
        }
    }

    false
}

/// Attack the monster at the given location with a single blow.
/// Port of `src/player-attack.c:py_attack_real:717-891`.
pub fn py_attack_real(
    paths: &crate::types::state::Paths,
    context: &mut crate::player::timed::PlayerTimedContext<'_>,
    messages: &mut crate::types::state::Messages,
    target: &mut crate::types::target::Target,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    timed_hooks: &mut dyn crate::player::timed::PlayerTimedHooks,
    panel_contains: &dyn Fn(crate::types::misc::Loc) -> bool,
    relocate: &mut crate::mon::util::ShapeRelocation<'_>,
    grid: crate::types::misc::Loc,
    fear: &mut bool,
) -> bool {
    use crate::base::util::my_strcpy;
    use crate::cave::square::square_monster;
    use crate::game::message::{msg, msgt};
    use crate::list::effects::EF_HEAL_HP;
    use crate::list::message::{
        MSG_AFRAID, MSG_HIT, MSG_HIT_GOOD, MSG_HIT_GREAT, MSG_HIT_HI_GREAT, MSG_HIT_HI_SUPERB,
        MSG_HIT_SUPERB, MSG_MISS,
    };
    use crate::list::mon_timed::MON_TMD_HOLD;
    use crate::list::object_flags::{OF_AFRAID, OF_IMPACT};
    use crate::list::options::{OPT_BIRTH_PERCENT_DAMAGE, OPT_SHOW_DAMAGE};
    use crate::list::player_timed::{TMD_ATT_VAMP, TMD_BLOODLUST};
    use crate::mon::desc::{monster_desc, MDESC_IND_HID, MDESC_OBJE, MDESC_PRO_HID};
    const MDESC_TARG: i32 = MDESC_OBJE | MDESC_IND_HID | MDESC_PRO_HID;
    use crate::mon::predicate::{monster_is_living, monster_is_visible};
    use crate::mon::timed::{mon_clear_timed, MON_TMD_FLG_NOTIFY};
    use crate::mon::util::{mon_take_hit, monster_wake, MonsterTransition};
    use crate::obj::gear::{equipped_item_by_slot_name, slot_object};
    use crate::obj::knowledge::{equip_learn_flag, equip_learn_on_melee_attack};
    use crate::obj::slays::{improve_attack_modifier, learn_brand_slay_from_melee};
    use crate::obj::source::source_player;
    use crate::obj::util::{object_to_hit, object_weight_one};
    use crate::player::calcs::{health_track, monster_race_track};
    use crate::player::util::{
        player_is_shapechanged, player_of_has, player_over_exert, PY_EXERT_CON, PY_EXERT_SCRAMBLE,
    };
    use crate::rules::effects::{effect_simple, EffectRuntime};
    use crate::types::misc::{MonsterId, ObjectContainer, ObjectRef};
    use crate::types::state::VariadicArg;
    use std::ffi::{CStr, CString};

    const MELEE_HIT_TYPES: &[(u32, Option<&CStr>)] = &[
        (MSG_MISS as u32, None),
        (MSG_HIT as u32, None),
        (MSG_HIT_GOOD as u32, Some(c"It was a good hit!")),
        (MSG_HIT_GREAT as u32, Some(c"It was a great hit!")),
        (MSG_HIT_SUPERB as u32, Some(c"It was a superb hit!")),
        (MSG_HIT_HI_GREAT as u32, Some(c"It was a *GREAT* hit!")),
        (MSG_HIT_HI_SUPERB as u32, Some(c"It was a *SUPERB* hit!")),
    ];

    let Some(cave_id) = context.state.cave else {
        return false;
    };
    let Some(mon_idx) = context
        .state
        .chunk(cave_id)
        .and_then(|cave| square_monster(cave, grid))
        .map(|mon| mon.midx)
    else {
        return false;
    };
    let mon_id = MonsterId(mon_idx as i16);

    /* The weapon used */
    let weapon_id =
        equipped_item_by_slot_name(&context.data.bodies.slots, context.player, c"weapon");

    /* Default to punching */
    let mut verb = [0u8; 20];
    let verb_len = verb.len();
    my_strcpy(&mut verb, c"punch", verb_len);

    /* Extract monster name (or "it") */
    let mut m_name = [0u8; 80];
    let m_name_len = m_name.len();
    let (visible, mon_race, mon_ac) = {
        let Some(cave) = context.state.chunk(cave_id) else {
            return false;
        };
        let Some(mon) = square_monster(cave, grid) else {
            return false;
        };
        let in_panel = panel_contains(mon.grid);
        monster_desc(
            &context.data.monsters.records,
            in_panel,
            &mut m_name,
            m_name_len,
            Some(mon),
            MDESC_TARG,
        );
        let ac = mon
            .race
            .and_then(|id| context.data.monsters.records.get(id.0 as usize))
            .map_or(0, |r| r.ac);
        (monster_is_visible(Some(mon)), mon.race, ac)
    };
    let m_name_cstr = CString::from(CStr::from_bytes_until_nul(&m_name).unwrap_or(c""));

    /* Auto-Recall and track if possible and visible */
    if visible {
        monster_race_track(&mut context.player.upkeep, mon_race);
        health_track(&mut context.player.upkeep, Some(mon_id));
    }

    /* Handle player fear (only for invisible monsters) */
    if player_of_has(Some(context.player), OF_AFRAID) {
        equip_learn_flag(
            context.data,
            context.state,
            messages,
            context.events,
            context.player,
            OF_AFRAID,
        );
        msgt(
            context.player,
            messages,
            context.events,
            MSG_AFRAID as u32,
            Some(c"You are too afraid to attack %s!"),
            &[VariadicArg::Text(m_name_cstr)],
        );
        return false;
    }

    /* Disturb the monster */
    {
        let mut transition = MonsterTransition {
            data: context.data,
            player: context.player,
            rng: context.rng,
            events: context.events,
            state: context.state,
            chunk: cave_id,
            monster: mon_id,
            panel_contains,
            relocate,
        };
        monster_wake(&mut transition, log, false, 100);
        mon_clear_timed(&mut transition, log, MON_TMD_HOLD, MON_TMD_FLG_NOTIFY);
    }

    /* See if the player hit */
    let hit_chance = {
        let Some(cave) = context.state.chunk(cave_id) else {
            return false;
        };
        let Some(mon) = square_monster(cave, grid) else {
            return false;
        };
        let weapon = weapon_id.and_then(|id| context.player.gear_object(id));
        chance_of_melee_hit(context.data, context.player, weapon, mon)
    };
    let success = test_hit(context.rng, hit_chance, mon_ac);

    /* If a miss, skip this hit */
    if !success {
        msgt(
            context.player,
            messages,
            context.events,
            MSG_MISS as u32,
            Some(c"You miss %s."),
            &[VariadicArg::Text(m_name_cstr)],
        );

        /* Small chance of bloodlust side-effects */
        if context.player.timed[TMD_BLOODLUST as usize] != 0 && context.rng.one_in_(50) {
            msg(messages, context.events, Some(c"You feel strange..."), &[]);
            player_over_exert(context, timed_hooks, ui, PY_EXERT_SCRAMBLE, 20, 20);
        }

        return false;
    }

    let weight = if let Some(wid) = weapon_id {
        let obj = context.player.gear_object(wid);
        my_strcpy(&mut verb, c"hit", verb_len);
        i32::from(object_weight_one(context.data, obj))
    } else {
        0
    };

    /* Best attack from all slays or brands on all non-launcher equipment */
    let mut b = 0i32;
    let mut s = 0i32;
    {
        let Some(cave) = context.state.chunk(cave_id) else {
            return false;
        };
        let mon = square_monster(cave, grid);
        let body_count = context.data.bodies.slots.len();
        for j in 2..body_count {
            let obj_local = slot_object(&context.data.bodies.slots, context.player, j as i32)
                .and_then(|id| context.player.gear_object(id));
            if obj_local.is_some() {
                improve_attack_modifier(
                    context.data,
                    Some(context.player),
                    obj_local,
                    mon,
                    Some(&mut b),
                    Some(&mut s),
                    &mut verb,
                    false,
                );
            }
        }
        /* Get the best attack from all slays or brands - weapon or temporary */
        if let Some(wid) = weapon_id {
            let weapon = context.player.gear_object(wid);
            improve_attack_modifier(
                context.data,
                Some(context.player),
                weapon,
                mon,
                Some(&mut b),
                Some(&mut s),
                &mut verb,
                false,
            );
        }
        improve_attack_modifier(
            context.data,
            Some(context.player),
            None,
            mon,
            Some(&mut b),
            Some(&mut s),
            &mut verb,
            false,
        );
    }

    /* Get the damage */
    let mut msg_type = MSG_HIT as u32;
    let percent_damage = context.player.opts.opt[OPT_BIRTH_PERCENT_DAMAGE as usize];
    let mut dmg = {
        let Some(cave) = context.state.chunk(cave_id) else {
            return false;
        };
        let Some(mon) = square_monster(cave, grid) else {
            return false;
        };
        let weapon = weapon_id.and_then(|id| context.player.gear_object(id));
        if !percent_damage {
            let base = melee_damage(
                context.data,
                context.rng,
                mon,
                weapon,
                b as usize,
                s as usize,
            );
            if let Some(w) = weapon {
                let (crit_dmg, crit_msg) = critical_melee(
                    &context.data.constants,
                    context.rng,
                    context.player,
                    mon,
                    weight,
                    object_to_hit(context.data, Some(w)),
                    base,
                );
                msg_type = crit_msg;
                crit_dmg
            } else {
                base
            }
        } else {
            o_melee_damage(
                context.data,
                context.rng,
                context.player,
                mon,
                weapon,
                b as usize,
                s as usize,
                &mut msg_type,
            )
        }
    };

    /* Splash damage and earthquakes */
    let mut do_quake = false;
    if player_of_has(Some(context.player), OF_IMPACT) && dmg > 50 {
        do_quake = true;
        equip_learn_flag(
            context.data,
            context.state,
            messages,
            context.events,
            context.player,
            OF_IMPACT,
        );
    }

    /* Learn by use */
    equip_learn_on_melee_attack(
        context.data,
        context.state,
        messages,
        context.events,
        context.player,
    );
    let weapon_loc = weapon_id.map(|id| {
        ObjectLocation::Listed(ObjectRef {
            container: ObjectContainer::Gear,
            id,
        })
    });
    learn_brand_slay_from_melee(
        context.data,
        context.state,
        messages,
        context.events,
        context.player,
        weapon_loc,
        cave_id,
        mon_id,
    );

    /* Apply the player damage bonuses */
    if !percent_damage {
        dmg += player_damage_bonus(&context.player.state);
    }

    /* Substitute shape-specific blows for shapechanged players */
    if player_is_shapechanged(&context.data.shapes.records, Some(context.player)) {
        if let Some(shape) = context
            .player
            .shape
            .and_then(|id| context.data.shapes.records.get(usize::try_from(id.0).ok()?))
        {
            if shape.num_blows > 0 {
                let mut choice = context.rng.randint0(shape.num_blows);
                let mut blow_id = shape.blows;
                while choice > 0 {
                    choice -= 1;
                    let Some(id) = blow_id else {
                        break;
                    };
                    blow_id = context.data.shapes.blows.get(id.0).and_then(|b| b.next);
                }
                if let Some(name) = blow_id
                    .and_then(|id| context.data.shapes.blows.get(id.0))
                    .and_then(|blow| blow.name.as_deref())
                {
                    my_strcpy(&mut verb, name, verb_len);
                }
            }
        }
    }

    /* No negative damage; change verb if no damage done */
    if dmg <= 0 {
        dmg = 0;
        msg_type = MSG_MISS as u32;
        my_strcpy(&mut verb, c"fail to harm", verb_len);
    }

    let verb_cstr = CString::from(CStr::from_bytes_until_nul(&verb).unwrap_or(c""));
    let show_damage = context.player.opts.opt[OPT_SHOW_DAMAGE as usize];
    for &(entry_type, entry_text) in MELEE_HIT_TYPES {
        if msg_type != entry_type {
            continue;
        }
        let dmg_text = if show_damage {
            CString::new(format!(" ({dmg})")).unwrap_or_default()
        } else {
            CString::default()
        };
        if let Some(extra) = entry_text {
            msgt(
                context.player,
                messages,
                context.events,
                msg_type,
                Some(c"You %s %s%s. %s"),
                &[
                    VariadicArg::Text(verb_cstr.clone()),
                    VariadicArg::Text(m_name_cstr.clone()),
                    VariadicArg::Text(dmg_text),
                    VariadicArg::Text(CString::from(extra)),
                ],
            );
        } else {
            msgt(
                context.player,
                messages,
                context.events,
                msg_type,
                Some(c"You %s %s%s."),
                &[
                    VariadicArg::Text(verb_cstr.clone()),
                    VariadicArg::Text(m_name_cstr.clone()),
                    VariadicArg::Text(dmg_text),
                ],
            );
        }
    }

    /* Pre-damage side effects */
    let (drain, is_living) = {
        let mut transition = MonsterTransition {
            data: context.data,
            player: context.player,
            rng: context.rng,
            events: context.events,
            state: context.state,
            chunk: cave_id,
            monster: mon_id,
            panel_contains,
            relocate,
        };
        blow_side_effects(&mut transition, context.commands, timed_hooks, log);
        let mon_hp = transition.monster().map_or(0, |m| i32::from(m.hp));
        let living = monster_is_living(&transition.data.monsters.records, transition.monster());
        (mon_hp.min(dmg), living)
    };

    /* Damage, check for hp drain, fear and death */
    let mut stop = {
        let mut transition = MonsterTransition {
            data: context.data,
            player: context.player,
            rng: context.rng,
            events: context.events,
            state: context.state,
            chunk: cave_id,
            monster: mon_id,
            panel_contains,
            relocate,
        };
        mon_take_hit(
            &mut transition,
            paths,
            messages,
            context.commands,
            target,
            ui,
            log,
            timed_hooks,
            dmg,
            fear,
            None,
        )
    };

    /* Small chance of bloodlust side-effects */
    if context.player.timed[TMD_BLOODLUST as usize] != 0 && context.rng.one_in_(50) {
        msg(
            messages,
            context.events,
            Some(c"You feel something give way!"),
            &[],
        );
        player_over_exert(context, timed_hooks, ui, PY_EXERT_CON, 20, 0);
    }

    if !stop && context.player.timed[TMD_ATT_VAMP as usize] != 0 && is_living {
        let dice_str = CString::new(format!("{drain}")).unwrap_or_default();
        let mut runtime = EffectRuntime {
            paths,
            context,
            messages,
            target,
            ui,
            log,
            timed_hooks,
            panel_contains,
            relocate,
        };
        effect_simple(
            &mut runtime,
            EF_HEAL_HP,
            source_player(),
            Some(&dice_str),
            0,
            0,
            0,
            0,
            0,
            None,
        );
    }

    if stop {
        *fear = false;
    }

    /* Post-damage effects */
    if blow_after_effects(
        paths,
        context,
        messages,
        target,
        ui,
        log,
        timed_hooks,
        panel_contains,
        relocate,
        grid,
        do_quake,
    ) {
        stop = true;
    }

    stop
}

/// Attack the monster at the given location
///
/// We get blows until energy drops below that required for another blow, or
/// until the target monster dies. Each blow is handled by py_attack_real().
/// We don't allow @ to spend more than 1 turn's worth of energy,
/// to avoid slower monsters getting double moves.
/// Port of `src/player-attack.c:py_attack:988-1026`.
pub fn py_attack(
    paths: &crate::types::state::Paths,
    context: &mut crate::player::timed::PlayerTimedContext<'_>,
    messages: &mut crate::types::state::Messages,
    target: &mut crate::types::target::Target,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    timed_hooks: &mut dyn crate::player::timed::PlayerTimedHooks,
    panel_contains: &dyn Fn(crate::types::misc::Loc) -> bool,
    relocate: &mut crate::mon::util::ShapeRelocation<'_>,
    grid: crate::types::misc::Loc,
) {
    use crate::base::bitflag::flag_has;
    use crate::cave::square::square_monster;
    use crate::list::mon_message::MON_MSG_FLEE_IN_TERROR;
    use crate::list::player_flags::{PF_COMBAT_REGEN, PF_SHIELD_BASH};
    use crate::mon::msg::add_monster_message;
    use crate::mon::predicate::monster_is_visible;
    use crate::mon::util::MonsterTransition;
    use crate::player::util::{disturb, player_adjust_mana_precise};
    use crate::types::misc::{MonsterId, PF_SIZE};

    let move_energy = i32::from(context.data.constants.move_energy);
    let avail_energy = i32::from(context.player.energy).min(move_energy);
    let num_blows = context.player.state.num_blows;
    let blow_energy = 100 * move_energy / num_blows;
    let mut slain = false;
    let mut fear = false;

    let Some(cave_id) = context.state.cave else {
        return;
    };
    let Some((mon_id, mon_visible)) = context
        .state
        .chunk(cave_id)
        .and_then(|cave| square_monster(cave, grid))
        .map(|mon| (MonsterId(mon.midx as i16), monster_is_visible(Some(mon))))
    else {
        return;
    };

    /* Disturb the player */
    disturb(
        context.commands,
        context.events,
        context.state,
        Some(context.player),
    );

    /* Initialize the energy used */
    context.player.upkeep.energy_use = 0;

    /* Reward BGs with 5% of max SPs, min 1/2 point */
    if flag_has(&context.player.state.pflags, PF_SIZE, PF_COMBAT_REGEN) {
        let sp_gain = (i32::from(context.player.msp).max(10) * 16384) / 5;
        player_adjust_mana_precise(Some(context.player), sp_gain);
    }

    /* Player attempts a shield bash if they can, and if monster is visible
     * and not too pathetic */
    if flag_has(&context.player.state.pflags, PF_SIZE, PF_SHIELD_BASH) && mon_visible {
        let mut transition = MonsterTransition {
            data: context.data,
            player: context.player,
            rng: context.rng,
            events: context.events,
            state: context.state,
            chunk: cave_id,
            monster: mon_id,
            panel_contains,
            relocate,
        };
        if attempt_shield_bash(
            &mut transition,
            paths,
            messages,
            context.commands,
            target,
            ui,
            log,
            timed_hooks,
            &mut fear,
        ) {
            return;
        }
    }

    /* Attack until the next attack would exceed energy available or
     * a full turn or until the enemy dies. We limit energy use
     * to avoid giving monsters a possible double move. */
    while avail_energy - context.player.upkeep.energy_use >= blow_energy && !slain {
        slain = py_attack_real(
            paths,
            context,
            messages,
            target,
            ui,
            log,
            timed_hooks,
            panel_contains,
            relocate,
            grid,
            &mut fear,
        );
        context.player.upkeep.energy_use =
            context.player.upkeep.energy_use.wrapping_add(blow_energy);
    }

    /* Hack - delay fear messages */
    if fear {
        let state = &mut *context.state;
        let mon_opt = state
            .chunks
            .get(cave_id.0)
            .and_then(|c| c.as_ref())
            .and_then(|cave| square_monster(cave, grid))
            .filter(|mon| monster_is_visible(Some(mon)));
        if let Some(mon) = mon_opt {
            add_monster_message(
                &mut context.player.upkeep,
                &mut state.monster_messages,
                cave_id,
                mon,
                panel_contains(mon.grid),
                MON_MSG_FLEE_IN_TERROR,
                true,
            );
        }
    }
}

// BEGIN GENERATED SIGNATURE STUBS

/// Fire an object from the quiver, pack or floor at a target.
/// Port of `src/player-attack.c:do_cmd_fire:1308-1356`.
pub fn do_cmd_fire(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Throw an object from the quiver, pack, floor, or, in limited circumstances,
/// the equipment.
/// Port of `src/player-attack.c:do_cmd_throw:1363-1407`.
pub fn do_cmd_throw(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Front-end command which fires at the nearest target with default ammo.
/// Port of `src/player-attack.c:do_cmd_fire_at_nearest:1412-1446`.
pub fn do_cmd_fire_at_nearest(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
