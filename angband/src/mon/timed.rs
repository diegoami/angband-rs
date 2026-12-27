#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::bitflag::flag_has;
use crate::list::mon_message::{
    MON_MSG_COMMAND, MON_MSG_CONFUSED, MON_MSG_DAZED, MON_MSG_DISEN, MON_MSG_FALL_ASLEEP,
    MON_MSG_FLEE_IN_TERROR, MON_MSG_HASTED, MON_MSG_HELD, MON_MSG_MORE_AFRAID,
    MON_MSG_MORE_CONFUSED, MON_MSG_MORE_DAZED, MON_MSG_MORE_HASTED, MON_MSG_MORE_SLOWED,
    MON_MSG_NOT_AFRAID, MON_MSG_NOT_COMMAND, MON_MSG_NOT_CONFUSED, MON_MSG_NOT_DAZED,
    MON_MSG_NOT_DISEN, MON_MSG_NOT_HASTED, MON_MSG_NOT_HELD, MON_MSG_NOT_SLOWED, MON_MSG_SLOWED,
    MON_MSG_WAKES_UP,
};
use crate::list::mon_race_flags::{
    RF_IM_DISEN, RF_NO_CONF, RF_NO_FEAR, RF_NO_HOLD, RF_NO_SLEEP, RF_NO_SLOW, RF_NO_STUN,
};
use crate::list::mon_timed::{MON_TMD_COUNT, MON_TMD_MAX};
use crate::mon::predicate::monster_is_unique;
use crate::mon::types::{Monster, MonsterRace, RF_SIZE};
use crate::player::types::{ChunkId, Player};
use crate::types::misc::MonsterId;
use crate::types::state::{EventBus, GameData, GameState, Log, Rng, Ui};

// `src/mon-timed.h:MON_TMD_FLG_NOFAIL:48`.
const MON_TMD_FLG_NOFAIL: i32 = 0x08;

#[derive(Clone, Copy)]
enum Stacking {
    Keep,
    Add,
    Maximum,
}

#[derive(Clone, Copy)]
struct TimedRule {
    name: &'static str,
    saving_throw: bool,
    stacking: Stacking,
    resist_flag: i32,
    max_timer: i32,
    begin_message: i32,
    end_message: i32,
    increase_message: i32,
}

// `src/mon-timed.c:effects:41-54` uses the pinned list for names and rule data.
const TIMED_RULES: [TimedRule; MON_TMD_COUNT] = {
    macro_rules! stacking {
        (NO) => {
            Stacking::Keep
        };
        (INCR) => {
            Stacking::Add
        };
        (MAX) => {
            Stacking::Maximum
        };
    }

    let mut rules = [TimedRule {
        name: "",
        saving_throw: false,
        stacking: Stacking::Keep,
        resist_flag: 0,
        max_timer: 0,
        begin_message: 0,
        end_message: 0,
        increase_message: 0,
    }; MON_TMD_COUNT];
    let mut index = 0;
    macro_rules! add_rule {
        ($name:ident, $save:expr, $stack:ident, $resist:expr, $max:expr,
            $begin:expr, $end:expr, $increase:expr) => {
            rules[index] = TimedRule {
                name: stringify!($name),
                saving_throw: $save,
                stacking: stacking!($stack),
                resist_flag: $resist,
                max_timer: $max,
                begin_message: $begin,
                end_message: $end,
                increase_message: $increase,
            };
            index += 1;
        };
    }
    crate::list_mon_timed_entries!(add_rule);
    assert!(index == MON_TMD_COUNT);
    rules
};

/// A proposed timer change before resistance and live transition side effects.
#[derive(Debug, PartialEq, Eq)]
struct TimedChange {
    timer: i32,
    message: i32,
    notify: bool,
    check_resistance: bool,
}

#[derive(Debug, PartialEq, Eq)]
enum TimedResistance {
    None,
    Flag(i32),
    SavingThrow,
}

impl TimedRule {
    /// Compute the requested timer before the shared cap and transition rules.
    /// Extracted from `src/mon-timed.c:mon_inc_timed:243-279`.
    fn timer_after_increase(self, current: i32, turns: i32) -> i32 {
        assert!(turns > 0);
        let turns = if current == 0 { turns.max(2) } else { turns };
        match self.stacking {
            Stacking::Keep if current != 0 => current,
            Stacking::Keep => turns,
            Stacking::Add => current.saturating_add(turns),
            Stacking::Maximum => current.max(turns),
        }
    }

    /// Plan only the timer and notification portion of the transition.
    /// Extracted from `src/mon-timed.c:mon_set_timed:134-234`.
    fn plan_change(self, current: i32, requested: i32) -> Option<TimedChange> {
        assert!(requested >= 0);
        let timer = requested.min(self.max_timer);
        if current == timer {
            return None;
        }
        let (message, notify) = if timer == 0 {
            (self.end_message, true)
        } else if current == 0 {
            (self.begin_message, true)
        } else if timer > current {
            (self.increase_message, false)
        } else {
            (0, false)
        };
        Some(TimedChange {
            timer,
            message,
            notify,
            check_resistance: timer != 0 && timer > current,
        })
    }

    /// Report which resistance occurred so the caller can update visible lore.
    /// Extracted from `src/mon-timed.c:does_resist:92-119`.
    fn resistance(
        self,
        rng: &mut Rng,
        races: &[MonsterRace],
        monster: &Monster,
        timer: i32,
        flags: i32,
    ) -> TimedResistance {
        if flags & MON_TMD_FLG_NOFAIL != 0 {
            return TimedResistance::None;
        }
        let race = &races[monster.race.expect("live monster race").0 as usize];
        if flag_has(&race.flags, RF_SIZE, self.resist_flag) {
            TimedResistance::Flag(self.resist_flag)
        } else if self.saving_throw && saving_throw(rng, races, monster, race, timer) {
            TimedResistance::SavingThrow
        } else {
            TimedResistance::None
        }
    }
}

/// Port of `src/mon-timed.c:saving_throw:74-87`.
fn saving_throw(
    rng: &mut Rng,
    races: &[MonsterRace],
    monster: &Monster,
    race: &MonsterRace,
    timer: i32,
) -> bool {
    let chance = (race.level + (25 - timer / 2).max(0)).min(90);
    (monster_is_unique(races, Some(monster)) && rng.randint0(100) < chance)
        || rng.randint0(100) < chance
}

/// Port of `src/mon-timed.c:mon_timed_name_to_idx:61-69`.
pub fn mon_timed_name_to_idx(name: Option<&std::ffi::CStr>) -> i32 {
    let Some(name) = name else {
        return -1;
    };
    TIMED_RULES[..MON_TMD_MAX as usize]
        .iter()
        .position(|rule| rule.name.as_bytes() == name.to_bytes())
        .map_or(-1, |index| index as i32)
}

/// Return the current effect's level on the zero-to-five scale.
/// Port of `src/mon-timed.c:monster_effect_level:325-330`.
pub fn monster_effect_level(mon: Option<&Monster>, effect_type: i32) -> i32 {
    let (Some(mon), Ok(index)) = (mon, usize::try_from(effect_type)) else {
        return 0;
    };
    let Some(&timer) = mon.m_timed.get(index) else {
        return 0;
    };
    let divisor = (TIMED_RULES[index].max_timer / 5).max(1);
    ((i32::from(timer) + divisor - 1) / divisor).min(5)
}

#[test]
fn monster_timed_name_lookup_matches_the_pinned_list() {
    use crate::list::mon_timed::{MON_TMD_CHANGED, MON_TMD_SLEEP};

    assert_eq!(mon_timed_name_to_idx(Some(c"SLEEP")), MON_TMD_SLEEP);
    assert_eq!(mon_timed_name_to_idx(Some(c"CHANGED")), MON_TMD_CHANGED);
    assert_eq!(mon_timed_name_to_idx(Some(c"sleep")), -1);
    assert_eq!(mon_timed_name_to_idx(Some(c"MAX")), -1);
}

#[test]
fn monster_timers_preserve_stacking_caps_and_notifications() {
    use crate::list::mon_timed::{MON_TMD_COMMAND, MON_TMD_FEAR, MON_TMD_SLEEP, MON_TMD_STUN};

    let sleep = TIMED_RULES[MON_TMD_SLEEP as usize];
    assert_eq!(
        sleep.plan_change(0, sleep.timer_after_increase(0, 1)),
        Some(TimedChange {
            timer: 2,
            message: MON_MSG_FALL_ASLEEP,
            notify: true,
            check_resistance: true,
        })
    );
    assert_eq!(
        sleep.plan_change(12, sleep.timer_after_increase(12, 24)),
        None
    );

    let stun = TIMED_RULES[MON_TMD_STUN as usize];
    assert_eq!(stun.timer_after_increase(12, 4), 12);
    assert_eq!(
        stun.plan_change(12, stun.timer_after_increase(12, 55)),
        Some(TimedChange {
            timer: 50,
            message: MON_MSG_MORE_DAZED,
            notify: false,
            check_resistance: true,
        })
    );
    assert_eq!(
        stun.plan_change(12, 3),
        Some(TimedChange {
            timer: 3,
            message: 0,
            notify: false,
            check_resistance: false,
        })
    );

    let fear = TIMED_RULES[MON_TMD_FEAR as usize];
    assert_eq!(fear.timer_after_increase(10, 4), 14);
    assert_eq!(
        fear.plan_change(10_000, fear.timer_after_increase(10_000, 4)),
        None
    );

    let command = TIMED_RULES[MON_TMD_COMMAND as usize];
    assert_eq!(
        command.plan_change(4, 0),
        Some(TimedChange {
            timer: 0,
            message: MON_MSG_NOT_COMMAND,
            notify: true,
            check_resistance: false,
        })
    );
}

#[test]
fn monster_effect_levels_round_up_by_the_pinned_interval() {
    use crate::list::mon_timed::{MON_TMD_SLEEP, MON_TMD_STUN};

    let mut monster = Monster::default();
    for (effect, cases) in [
        (
            MON_TMD_STUN,
            [(0, 0), (1, 1), (10, 1), (11, 2), (50, 5), (51, 5)],
        ),
        (
            MON_TMD_SLEEP,
            [
                (0, 0),
                (1, 1),
                (2000, 1),
                (2001, 2),
                (10_000, 5),
                (10_001, 5),
            ],
        ),
    ] {
        for (timer, level) in cases {
            monster.m_timed[effect as usize] = timer;
            assert_eq!(monster_effect_level(Some(&monster), effect), level);
        }
    }
    assert_eq!(monster_effect_level(None, MON_TMD_STUN), 0);
    assert_eq!(monster_effect_level(Some(&monster), MON_TMD_MAX), 0);
}

#[test]
fn monster_resistance_matches_pinned_decisions_and_rng_states() {
    use crate::base::bitflag::flag_on;
    use crate::list::mon_race_flags::RF_UNIQUE;
    use crate::list::mon_timed::{MON_TMD_FEAR, MON_TMD_SLEEP, MON_TMD_STUN};
    use crate::types::misc::MonsterRaceId;

    let mut races = [15, 70, 30, 10].map(|level| MonsterRace {
        level,
        ..MonsterRace::default()
    });
    flag_on(&mut races[1].flags, RF_SIZE, RF_UNIQUE);
    flag_on(&mut races[2].flags, RF_SIZE, RF_NO_SLEEP);

    let scenarios = [
        (MON_TMD_SLEEP, 10, 0, 0, None),
        (MON_TMD_SLEEP, 10, 0, 0, Some(MonsterRaceId(1))),
        (MON_TMD_FEAR, 2, 0, 1, None),
        (MON_TMD_SLEEP, 10, 0, 2, None),
        (MON_TMD_SLEEP, 10, MON_TMD_FLG_NOFAIL, 2, None),
        (MON_TMD_STUN, 10, 0, 3, None),
    ];
    // Results and post-call quick RNG states from the pinned C timed-effect probe.
    let expected = [
        [
            (TimedResistance::SavingThrow, 1_103_527_590),
            (TimedResistance::None, 3_310_558_080),
            (TimedResistance::SavingThrow, 233_191_843),
            (TimedResistance::None, 2_338_904_795),
        ],
        [
            (TimedResistance::SavingThrow, 1_103_527_590),
            (TimedResistance::SavingThrow, 465_823_161),
            (TimedResistance::SavingThrow, 233_191_843),
            (TimedResistance::SavingThrow, 783_686_008),
        ],
        [
            (TimedResistance::SavingThrow, 1_103_527_590),
            (TimedResistance::SavingThrow, 3_310_558_080),
            (TimedResistance::SavingThrow, 233_191_843),
            (TimedResistance::SavingThrow, 2_338_904_795),
        ],
        [
            (TimedResistance::Flag(RF_NO_SLEEP), 1),
            (TimedResistance::Flag(RF_NO_SLEEP), 3),
            (TimedResistance::Flag(RF_NO_SLEEP), 1_234),
            (TimedResistance::Flag(RF_NO_SLEEP), 2_026),
        ],
        [
            (TimedResistance::None, 1),
            (TimedResistance::None, 3),
            (TimedResistance::None, 1_234),
            (TimedResistance::None, 2_026),
        ],
        [
            (TimedResistance::None, 1),
            (TimedResistance::None, 3),
            (TimedResistance::None, 1_234),
            (TimedResistance::None, 2_026),
        ],
    ];
    for ((effect, timer, flags, race, original_race), outcomes) in
        scenarios.into_iter().zip(expected)
    {
        let monster = Monster {
            race: Some(MonsterRaceId(race)),
            original_race,
            ..Monster::default()
        };
        let rule = TIMED_RULES[effect as usize];
        for (seed, (resistance, state)) in [1, 3, 1234, 2026].into_iter().zip(outcomes) {
            let mut rng = Rng::default();
            rng.rand_value = seed;
            assert_eq!(
                rule.resistance(&mut rng, &races, &monster, timer, flags),
                resistance
            );
            assert_eq!(rng.rand_value, state);
        }
    }
}

// BEGIN GENERATED SIGNATURE STUBS

/// Increases the timed effect `effect_type` by `timer`.
///
/// Calculates the new timer, then passes that to mon_set_timed().
/// Note that each effect has a maximum number of turns it can be active for.
/// If this function would put an effect timer over that cap, it sets it for
/// that cap instead.
///
/// Returns true if the monster's timer changed.
/// Rust ownership signature.
/// Port of `src/mon-timed.c:mon_inc_timed:243-279`.
pub fn mon_inc_timed(
    game_data: &mut GameData,
    player: &mut Player,
    rng: &mut Rng,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    ui: &mut dyn Ui,
    log: &mut dyn Log,
    chunk: ChunkId,
    monster: MonsterId,
    effect_type: i32,
    timer: i32,
    flag: i32,
) -> bool {
    todo!()
}
/// Decreases the timed effect `effect_type` by `timer`.
///
/// Calculates the new timer, then passes that to mon_set_timed().
/// If a timer would be set to a negative number, it is set to 0 instead.
/// Note that decreasing a timed effect should never fail.
///
/// Returns true if the monster's timer changed.
/// Rust ownership signature.
/// Port of `src/mon-timed.c:mon_dec_timed:290-302`.
pub fn mon_dec_timed(
    game_data: &mut GameData,
    player: &mut Player,
    rng: &mut Rng,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    ui: &mut dyn Ui,
    log: &mut dyn Log,
    chunk: ChunkId,
    monster: MonsterId,
    effect_type: i32,
    timer: i32,
    flag: i32,
) -> bool {
    todo!()
}
/// Clears the timed effect `effect_type`.
///
/// Returns true if the monster's timer was changed.
/// Rust ownership signature.
/// Port of `src/mon-timed.c:mon_clear_timed:309-319`.
pub fn mon_clear_timed(
    game_data: &mut GameData,
    player: &mut Player,
    rng: &mut Rng,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    ui: &mut dyn Ui,
    log: &mut dyn Log,
    chunk: ChunkId,
    monster: MonsterId,
    effect_type: i32,
    flag: i32,
) -> bool {
    todo!()
}
// END GENERATED SIGNATURE STUBS
