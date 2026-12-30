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

use std::ffi::{CStr, CString};

use crate::base::bitflag::{flag_copy, flag_has, flag_on, flag_union};
use crate::base::color::{COLOUR_DARK, COLOUR_L_GREEN, COLOUR_RED, COLOUR_YELLOW};
use crate::game::message::{msg, msgt};
use crate::list::history_types::HIST_GAIN_LEVEL;
use crate::list::message::MSG_LEVEL;
use crate::list::object_flags::{OF_NONE, OF_PROT_FEAR};
use crate::list::player_flags::PF_BRAVERY_30;
use crate::list::player_timed::TMD_TRAPSAFE;
use crate::list::stats::STAT_COUNT;
use crate::obj::properties::lookup_obj_property;
use crate::obj::types::OBJ_PROPERTY_STAT;
use crate::player::calcs::{handle_stuff, update_stuff, PlayerDisplay};
use crate::player::history::history_add;
use crate::types::misc::{Bitflag, OF_SIZE, PF_SIZE};
use crate::types::state::{
    CommandQueue, EventBus, GameData, GameState, Messages, Rng, VariadicArg,
};
use types::{Player, PY_MAX_LEVEL, TMD_MAX};

// Upkeep masks from src/player-calcs.h.
const PR_MANA: u32 = 0x0000_0080;
const PU_BONUS: u32 = 0x0000_0001;
const PU_HP: u32 = 0x0000_0004;
const PU_MANA: u32 = 0x0000_0008;
const PU_SPELLS: u32 = 0x0000_0010;
const PR_TITLE: u32 = 0x0000_0002;
const PR_LEV: u32 = 0x0000_0004;
const PR_EXP: u32 = 0x0000_0008;
const PR_STATS: u32 = 0x0000_0010;
const STAT_LIMIT: i16 = 18 + 100;

const PY_MAX_EXP: i32 = 99_999_999; // src/player.h:79

// Base experience for the next level, `src/player.c:48-100`.
const LEVEL_EXPERIENCE: [i32; PY_MAX_LEVEL] = [
    10, 25, 45, 70, 100, 140, 200, 280, 380, 500, 650, 850, 1100, 1400, 1800, 2300, 2900, 3600,
    4400, 5400, 6800, 8400, 10200, 12500, 17500, 25000, 35000, 50000, 75000, 100000, 150000,
    200000, 275000, 350000, 450000, 550000, 700000, 850000, 1000000, 1250000, 1500000, 1800000,
    2100000, 2400000, 2700000, 3000000, 3500000, 4000000, 4500000, 5000000,
];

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

/// Increase experience and process any resulting level changes.
/// Port of `src/player.c:player_exp_gain:261-282`.
pub fn player_exp_gain(
    game_data: &mut GameData,
    game_state: &mut GameState,
    rng: &mut Rng,
    messages: &mut Messages,
    commands: &mut CommandQueue,
    events: &mut EventBus,
    display: &PlayerDisplay<'_>,
    player: &mut Player,
    amount: i32,
) {
    if amount < 0 {
        msg(
            messages,
            events,
            Some(c"That triggered a negative experience gain.  Please report this bug."),
            &[],
        );
        return;
    }
    debug_assert!(0 <= player.exp && player.exp <= player.max_exp && player.max_exp <= PY_MAX_EXP);
    let gained = amount.min(PY_MAX_EXP - player.exp);
    player.exp += gained;
    if player.exp < player.max_exp {
        player.max_exp += (gained / 10).min(PY_MAX_EXP - player.max_exp);
    }
    adjust_level(
        game_data, game_state, rng, messages, commands, events, display, player,
    );
}

/// Drain experience and optionally lower the recorded maximum.
/// Port of `src/player.c:player_exp_lose:284-298`.
pub fn player_exp_lose(
    game_data: &mut GameData,
    game_state: &mut GameState,
    rng: &mut Rng,
    messages: &mut Messages,
    commands: &mut CommandQueue,
    events: &mut EventBus,
    display: &PlayerDisplay<'_>,
    player: &mut Player,
    amount: i32,
    permanent: bool,
) {
    if amount < 0 {
        msg(
            messages,
            events,
            Some(c"That triggered a negative experience drain.  Please report this bug."),
            &[],
        );
        return;
    }
    debug_assert!(0 <= player.exp && player.exp <= player.max_exp && player.max_exp <= PY_MAX_EXP);
    let lost = amount.min(player.exp);
    player.exp -= lost;
    if permanent {
        player.max_exp -= lost;
    }
    adjust_level(
        game_data, game_state, rng, messages, commands, events, display, player,
    );
}

/// Port of `src/player.c:adjust_level:208-259` for gain and drain.
fn adjust_level(
    game_data: &mut GameData,
    game_state: &mut GameState,
    rng: &mut Rng,
    messages: &mut Messages,
    commands: &mut CommandQueue,
    events: &mut EventBus,
    display: &PlayerDisplay<'_>,
    player: &mut Player,
) {
    let (old_level, old_highest) = (player.lev, player.max_lev);
    let factor = i64::from(player.expfact);
    let threshold =
        |level: i16| (i64::from(LEVEL_EXPERIENCE[(level - 1) as usize]) * factor / 100) as i32;
    player.max_exp = player.max_exp.max(player.exp);
    player.upkeep.redraw |= PR_EXP;

    while player.lev > 1 && player.exp < threshold(player.lev - 1) {
        player.lev -= 1;
    }
    while player.lev < PY_MAX_LEVEL as i16 && player.exp >= threshold(player.lev) {
        player.lev += 1;
        player.max_lev = player.max_lev.max(player.lev);

        let entry =
            CString::new(format!("Reached level {}", player.lev)).expect("level history text");
        history_add(Some(player), Some(&entry), HIST_GAIN_LEVEL);
        msgt(
            player,
            messages,
            events,
            MSG_LEVEL as u32,
            Some(c"Welcome to level %d."),
            &[VariadicArg::Signed(i64::from(player.lev))],
        );

        // The level-up path applies RESTORE_STAT with constant zero dice in stat order.
        // `src/effect-handler-general.c:effect_handler_RESTORE_STAT:773-798`.
        for stat in 0..STAT_COUNT {
            if player.stat_cur[stat] == player.stat_max[stat] {
                continue;
            }
            player.stat_cur[stat] = player.stat_max[stat];
            player.upkeep.update |= PU_BONUS;
            update_stuff(
                game_data, game_state, rng, messages, commands, events, display, player,
            );
            let description = lookup_obj_property(game_data, OBJ_PROPERTY_STAT as i32, stat as i32)
                .and_then(|property| property.neg_adj.clone())
                .expect("a stat property with a negative adjective");
            msg(
                messages,
                events,
                Some(c"You feel less %s."),
                &[VariadicArg::Text(description)],
            );
        }
    }
    while player.max_lev < PY_MAX_LEVEL as i16 && player.max_exp >= threshold(player.max_lev) {
        player.max_lev += 1;
    }
    if player.lev != old_level {
        player.upkeep.update |= PU_BONUS | PU_HP | PU_MANA | PU_SPELLS;
        player.upkeep.redraw |= PR_LEV | PR_TITLE;
    } else if player.max_lev != old_highest {
        player.upkeep.redraw |= PR_LEV;
    }
    handle_stuff(
        game_data, game_state, rng, messages, commands, events, display, player,
    );
}

/// Return the pinned filesystem stem for a player name.
/// Port of `src/player.c:player_safe_name:402-437`.
pub fn player_safe_name(
    safe: &mut [u8],
    safelen: usize,
    name: Option<&std::ffi::CStr>,
    _strip_suffix: bool,
) {
    if safe.is_empty() {
        return;
    }
    let name = name.map_or(&[][..], std::ffi::CStr::to_bytes);
    // The pinned implementation removes a recognized suffix for both flag values.
    let end = birth::roman_suffix_offset(name).map_or(name.len(), |offset| offset - 1);
    let copy_len = end.min(safelen).min(safe.len() - 1);
    for (out, &byte) in safe[..copy_len].iter_mut().zip(name) {
        *out = if byte.is_ascii_alphanumeric() {
            byte
        } else {
            b'_'
        };
    }
    safe[copy_len] = 0;
    if copy_len == 0 {
        let capacity = safelen.min(safe.len());
        crate::base::util::my_strcpy(safe, c"PLAYER", capacity);
    }
}

#[test]
fn player_filename_stems_match_pinned_c_bytes() {
    use std::ffi::CStr;
    use std::fmt::Write;

    let names: [Option<&CStr>; 11] = [
        None,
        Some(c""),
        Some(c"Arden"),
        Some(c"Arden II"),
        Some(c"Arden iv"),
        Some(c"Arden XLVII"),
        Some(c"Arden "),
        Some(c"Léa D"),
        Some(c" IV"),
        Some(c"a-b/c!"),
        Some(c"two words 9"),
    ];
    let mut rows = include_str!("../../../parity/tests/fixtures/player-safe-name.tsv").lines();
    assert_eq!(rows.next(), Some("name\tlimit\tstrip_suffix\tbytes_hex"));
    for (index, name) in names.into_iter().enumerate() {
        for limit in [0, 1, 6, 9, 23] {
            for strip_suffix in [false, true] {
                let mut out = [b'!'; 24];
                player_safe_name(&mut out, limit, name, strip_suffix);
                let mut actual = format!("{index}\t{limit}\t{}\t", i32::from(strip_suffix));
                for byte in out {
                    write!(actual, "{byte:02x}").unwrap();
                }
                assert_eq!(rows.next(), Some(actual.as_str()));
            }
        }
    }
    assert_eq!(rows.next(), None);
}

/// Add integer mana and announce the change through the ordinary message path.
/// Port of `src/player.c:player_restore_mana:364-376`.
pub fn player_restore_mana(
    messages: &mut Messages,
    event_bus: &mut EventBus,
    p: Option<&mut Player>,
    amt: i32,
) -> bool {
    let Some(player) = p else {
        return false;
    };
    let old_mana = player.csp;
    player.csp = player.csp.wrapping_add(amt as i16).min(player.msp);
    player.upkeep.redraw |= PR_MANA;
    msg(
        messages,
        event_bus,
        Some(c"You feel some of your energies returning."),
        &[],
    );
    player.csp != old_mana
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

/// Generate a Tolkien name and return its length before the terminating NUL.
/// The buffer must have at least `buflen` bytes, and `buflen` must be at least nine.
/// Port of `src/player.c:player_random_name:388-395`.
pub fn player_random_name(
    rng: &mut crate::types::state::Rng,
    generator: &mut crate::data::randname::RandnameGenerator,
    sections: &crate::data::randname::NameSections,
    buf: &mut [u8],
    buflen: usize,
) -> usize {
    use crate::base::util::my_strcap;
    use crate::data::randname::{randname_make, RandnameType};

    let length = randname_make(
        rng,
        generator,
        RandnameType::Tolkien,
        4,
        8,
        buf,
        buflen,
        sections,
    );
    my_strcap(Some(buf));
    length
}
