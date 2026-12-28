//! \file player.c
//! \brief Player implementation
//!
//! Copyright (c) 2011 elly+angband@leptoquark.net. See the upstream notice.
//!
//! Port citation: `src/player.c:player_cleanup_members:443-480`. The generated
//! children are `types`, `path`, `birth`, `calcs`, `timed`, `attack`, `spell`,
//! `util`, `history`, `quest`, `properties`, `race` and `class`; T1.12/T1.18
//! own their types and signature reviews respectively.
#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use std::ffi::CStr;

use crate::base::bitflag::{flag_copy, flag_has, flag_on, flag_union};
use crate::base::color::{COLOUR_DARK, COLOUR_L_GREEN, COLOUR_RED, COLOUR_YELLOW};
use crate::list::object_flags::{OF_NONE, OF_PROT_FEAR};
use crate::list::player_flags::PF_BRAVERY_30;
use crate::list::player_timed::TMD_TRAPSAFE;
use crate::list::stats::STAT_COUNT;
use crate::types::misc::{Bitflag, OF_SIZE, PF_SIZE};
use crate::types::state::{GameData, GameState};
use types::{Player, TMD_MAX};

// Upkeep masks from src/player-calcs.h.
const PU_BONUS: u32 = 0x0000_0001;
const PR_STATS: u32 = 0x0000_0010;
const STAT_LIMIT: i16 = 18 + 100;

const STAT_NAMES: [&CStr; STAT_COUNT + 1] = {
    let mut names = [c"MAX"; STAT_COUNT + 1];
    let mut index = 0;
    macro_rules! add_name {
        ($name:ident) => {
            names[index] =
                match CStr::from_bytes_with_nul(concat!(stringify!($name), "\0").as_bytes()) {
                    Ok(name) => name,
                    Err(_) => panic!("stat names are identifiers"),
                };
            index += 1;
        };
    }
    crate::list_stats_entries!(add_name);
    assert!(index == STAT_COUNT);
    names
};

/// Port of `src/player.c:stat_name_to_idx:111-120`.
pub fn stat_name_to_idx(name: Option<&CStr>) -> i32 {
    let Some(name) = name else {
        return -1;
    };
    STAT_NAMES
        .iter()
        .position(|candidate| name.to_bytes().eq_ignore_ascii_case(candidate.to_bytes()))
        .map_or(-1, |index| index as i32)
}

#[test]
fn stat_name_lookup_matches_the_pinned_list() {
    use crate::list::stats::{STAT_MAX, STAT_STR};

    assert_eq!(stat_name_to_idx(Some(c"str")), STAT_STR);
    assert_eq!(stat_name_to_idx(Some(c"MAX")), STAT_MAX);
    assert_eq!(stat_name_to_idx(Some(c"STRx")), -1);
}

/// Port of `src/player.c:lookup_realm:130-143`.
pub fn lookup_realm(
    realms: &[crate::player::types::MagicRealm],
    log: &mut dyn crate::types::state::Log,
    name: Option<&std::ffi::CStr>,
) -> Result<crate::player::types::MagicRealmId, crate::base::util::Quit> {
    use crate::base::form::{format, FormatBuffer};
    use crate::base::util::{my_stricmp, quit};
    use crate::player::types::MagicRealmId;
    use crate::types::state::VariadicArg;
    if let Some(index) = name.and_then(|name| {
        realms.iter().position(|realm| {
            realm
                .name
                .as_deref()
                .is_some_and(|candidate| my_stricmp(name, candidate) == 0)
        })
    }) {
        return Ok(MagicRealmId(index));
    }
    let name = name.map_or(VariadicArg::Pointer(0), |name| {
        VariadicArg::Text(name.to_owned())
    });
    let mut buffer = FormatBuffer::default();
    let message = format(&mut buffer, Some(c"Failed to find %s magic realm"), &[name]);
    Err(quit(log, Some(message)))
}

#[test]
fn realm_lookup_preserves_first_match_and_failure_message() {
    use crate::base::util::{Log, Quit};
    use crate::player::types::{MagicRealm, MagicRealmId};
    struct TestLog;
    impl Log for TestLog {
        fn plog_aux(&mut self, _: &std::ffi::CStr) -> bool {
            true
        }
    }
    let realms = [
        MagicRealm {
            name: Some(c"first".to_owned()),
            ..MagicRealm::default()
        },
        MagicRealm {
            name: Some(c"FIRST".to_owned()),
            ..MagicRealm::default()
        },
    ];
    assert_eq!(
        lookup_realm(&realms, &mut TestLog, Some(c"FiRsT")),
        Ok(MagicRealmId(0))
    );
    assert_eq!(
        lookup_realm(&realms, &mut TestLog, Some(c"missing")),
        Err(Quit::Fatal(
            c"Failed to find missing magic realm".to_owned()
        ))
    );
}

/// Replace the output with the player's intrinsic object flags.
/// Port of `src/player.c:player_flags:303-313`.
pub fn player_flags(game_data: &GameData, p: &Player, f: &mut [Bitflag]) {
    let race_id = p.race.expect("intrinsic flags require a player race");
    let class_id = p.r#class.expect("intrinsic flags require a player class");
    let race = &game_data.player_races[race_id.0 as usize];
    let class = &game_data.classes.records[class_id.0 as usize];
    flag_copy(f, &race.flags, OF_SIZE);
    flag_union(f, &class.flags, OF_SIZE);
    if p.lev >= 30 && flag_has(&p.state.pflags, PF_SIZE, PF_BRAVERY_30) {
        flag_on(f, OF_SIZE, OF_PROT_FEAR);
    }
}

/// Add duplicated object flags from active timed effects.
/// Port of `src/player.c:player_flags_timed:323-333`.
pub fn player_flags_timed(game_data: &GameData, p: &Player, f: &mut [Bitflag]) {
    for (index, (&duration, effect)) in p
        .timed
        .iter()
        .zip(&game_data.timed_effects.records)
        .take(TMD_MAX)
        .enumerate()
    {
        // The trap-safe effect must not appear as a known trap immunity flag.
        if duration != 0 && effect.oflag_dup != OF_NONE && index != TMD_TRAPSAFE as usize {
            flag_on(f, OF_SIZE, effect.oflag_dup);
        }
    }
}

/// Port of `src/player.c:stat_idx_to_name:122-128`.
pub fn stat_idx_to_name<'a>(r#type: i32) -> Option<&'a CStr> {
    STAT_NAMES[..STAT_COUNT].get(r#type as usize).copied()
}

/// Port of `src/player.c:player_stat_inc:145-169`.
pub fn player_stat_inc(
    rng: &mut crate::types::state::Rng,
    p: Option<&mut Player>,
    stat: i32,
) -> bool {
    let Some(p) = p else {
        return false;
    };
    let stat = stat as usize;
    let Some(current) = p.stat_cur.get_mut(stat) else {
        return false;
    };
    *current = match *current {
        value if value >= STAT_LIMIT => return false,
        value if value < 18 => value + 1,
        value if value < 18 + 90 => {
            let gain = ((i32::from(STAT_LIMIT - value) / 2 + 3) / 2).max(1);
            (value + (rng.randint1(gain) + gain / 2) as i16).min(STAT_LIMIT - 1)
        }
        _ => STAT_LIMIT,
    };
    p.stat_max[stat] = p.stat_max[stat].max(*current);
    p.upkeep.update |= PU_BONUS;
    true
}

/// Port of `src/player.c:player_stat_dec:171-206`.
pub fn player_stat_dec(p: Option<&mut Player>, stat: i32, permanent: bool) -> bool {
    fn lower(value: i16) -> i16 {
        match value {
            value if value > 18 + 10 => value - 10,
            value if value > 18 => 18,
            value if value > 3 => value - 1,
            _ => value,
        }
    }

    let Some(p) = p else {
        return false;
    };
    let stat = stat as usize;
    let Some(current) = p.stat_cur.get_mut(stat) else {
        return false;
    };
    let maximum = &mut p.stat_max[stat];
    let reduced_current = lower(*current);
    let reduced_maximum = if permanent { lower(*maximum) } else { *maximum };
    let changed = if permanent {
        reduced_maximum != *maximum
    } else {
        reduced_current != *current
    };
    if changed {
        *current = reduced_current;
        *maximum = reduced_maximum;
        p.upkeep.update |= PU_BONUS;
        p.upkeep.redraw |= PR_STATS;
    }
    changed
}
/// Port of `src/player.c:player_hp_attr:336-348`.
pub fn player_hp_attr(p: Option<&mut Player>) -> u8 {
    p.map_or(COLOUR_DARK, |p| {
        resource_attr(p.chp, p.mhp, p.opts.hitpoint_warn)
    })
}
/// Port of `src/player.c:player_sp_attr:350-362`.
pub fn player_sp_attr(p: Option<&mut Player>) -> u8 {
    p.map_or(COLOUR_DARK, |p| {
        resource_attr(p.csp, p.msp, p.opts.hitpoint_warn)
    })
}

fn resource_attr(current: i16, maximum: i16, warning: u8) -> u8 {
    if current >= maximum {
        COLOUR_L_GREEN
    } else if i32::from(current) > i32::from(maximum) * i32::from(warning) / 10 {
        COLOUR_YELLOW
    } else {
        COLOUR_RED
    }
}

/// Release the remembered cave and the records owned by this player.
/// Rust ownership signature.
/// Port of `src/player.c:player_cleanup_members:443-483`.
pub fn player_cleanup_members(game_state: &mut GameState, p: &mut Player) {
    if let Some(remembered) = p.cave {
        crate::cave::cave_free(game_state, Some(p), remembered);
        p.cave = None;
    }
    p.hist = Default::default();
    p.obj_k = None;
    p.timed = Vec::new();
    *p.upkeep = Default::default();
    p.quests = Vec::new();
    p.spell_flags = Vec::new();
    p.spell_order = Vec::new();
    p.gear = None;
    p.gear_k = None;
    p.gear_slots = Vec::new();
    p.known_gear_slots = Vec::new();
    p.body = Default::default();
    p.history = None;
}

pub mod attack;
pub mod birth;
pub mod calcs;
pub mod class;
pub mod history;
pub mod path;
pub mod properties;
pub mod quest;
pub mod race;
pub mod spell;
pub mod timed;
pub mod types;
pub mod util;

// BEGIN GENERATED SIGNATURE STUBS

/// Port of `src/player.c:player_exp_gain:261-282`.
pub fn player_exp_gain(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::player::types::Player>,
    amount: i32,
) {
    todo!()
}
/// Port of `src/player.c:player_exp_lose:284-298`.
pub fn player_exp_lose(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    p: Option<&mut crate::player::types::Player>,
    amount: i32,
    permanent: bool,
) {
    todo!()
}
/// Port of `src/player.c:player_restore_mana:364-376`.
pub fn player_restore_mana(
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    p: Option<&mut crate::player::types::Player>,
    amt: i32,
) -> bool {
    todo!()
}
/// Construct a random player name appropriate for the setting.
///
/// \param buf is the buffer to contain the name.  Must have space for at
/// least buflen characters.
/// \param buflen is the maximum number of character that can be written to
/// buf.
/// \return the number of characters, excluding the terminating null, written
/// to the buffer
/// Port of `src/player.c:player_random_name:388-395`.
pub fn player_random_name(
    rng: &mut crate::types::state::Rng,
    game_state: &mut crate::types::state::GameState,
    buf: &mut [u8],
    buflen: usize,
) -> usize {
    todo!()
}
/// Return a version of the player's name safe for use in filesystems.
///
/// XXX This does not belong here.
/// Port of `src/player.c:player_safe_name:402-437`.
pub fn player_safe_name(
    safe: &mut [u8],
    safelen: usize,
    name: Option<&std::ffi::CStr>,
    strip_suffix: bool,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
