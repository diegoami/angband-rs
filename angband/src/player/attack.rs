#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::bitflag::flag_has;
use crate::base::rand::{random_chance_check, RandomChance};
use crate::list::object_flags::OF_EXPLODE;
use crate::obj::tval::tval_is_ammo;
use crate::obj::types::{Object, OF_SIZE};
use crate::obj::util::{obj_is_throwing, object_to_hit};
use crate::player::types::{Player, SKILL_TO_HIT_BOW, SKILL_TO_HIT_MELEE, SKILL_TO_HIT_THROW};
use crate::types::state::{GameData, Rng};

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

// BEGIN GENERATED SIGNATURE STUBS

/// Attack the monster at the given location with a single blow.
/// Port of `src/player-attack.c:py_attack_real:717-891`.
pub fn py_attack_real(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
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
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::player::types::Player>,
    grid: crate::types::misc::Loc,
    fear: Option<&mut bool>,
) -> bool {
    todo!()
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
    game_data: &mut crate::types::state::GameData,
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
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::player::types::Player>,
    grid: crate::types::misc::Loc,
) {
    todo!()
}
/// Helper function used with ranged_helper by do_cmd_fire.
/// Port of `src/player-attack.c:make_ranged_shot:1229-1262`.
pub fn make_ranged_shot(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
    ammo: Option<&mut crate::obj::types::Object>,
    grid: crate::types::misc::Loc,
) -> crate::types::state::OpaqueAttackResult {
    todo!()
}
/// Helper function used with ranged_helper by do_cmd_throw.
/// Port of `src/player-attack.c:make_ranged_throw:1268-1302`.
pub fn make_ranged_throw(
    game_data: &mut crate::types::state::GameData,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    p: Option<&mut crate::player::types::Player>,
    obj: Option<&mut crate::obj::types::Object>,
    grid: crate::types::misc::Loc,
) -> crate::types::state::OpaqueAttackResult {
    todo!()
}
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
