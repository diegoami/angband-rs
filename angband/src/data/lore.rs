#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]
use super::blow_effects::findeff;
use super::blow_methods::findmeth;
use super::brand::RACE_FLAGS;
use super::datafile::{
    grab_flag, parse_file, run_parser_with_contextual_finish, write_flags, FileParseError,
    FileParserContext,
};
use super::gamedata::GameData;
use super::monster::{parse_group_role, MonsterLookups};
use super::monster_spell::SPELL_FLAGS;
use super::p_race::split_flag_values;
use super::parser::{
    ignored, parser_destroy, parser_getint, parser_getrand, parser_getstr, parser_getsym,
    parser_getuint, parser_hasval, parser_new, parser_priv, parser_reg, parser_setpriv, Parser,
    ParserError,
};
use crate::base::bitflag::{flag_inter, flag_setall, flag_union};
use crate::base::file::{file_put, file_putf, AngFile};
use crate::base::util::{my_stricmp, Log, Quit};
use crate::game::event::event_signal_message;
use crate::mon::lore::lore_update;
use crate::mon::types::{
    MonsterDrop, MonsterDropId, MonsterFriends, MonsterFriendsBase, MonsterFriendsBaseId,
    MonsterFriendsId, MonsterGroupRole, MonsterLore, MonsterMimic, MonsterMimicId, MonsterRace,
};
use crate::mon::util::{lookup_monster, lookup_monster_base};
use crate::obj::tval::{tval_find_idx, tval_find_name};
use crate::obj::types::ObjectKind;
use crate::obj::util::{lookup_kind, lookup_sval, object_short_name};
use crate::types::event::GameEventType;
use crate::types::misc::{AngbandConstants, Errr, MonsterRaceId, ObjectKindId, RF_SIZE, RSF_SIZE};
use crate::types::state::VariadicArg;
use std::ffi::CStr;

/// Observed monster records and their owned auxiliary lists.
#[derive(Default)]
pub struct LoreTable {
    pub records: Vec<MonsterLore>,
    pub drops: Vec<MonsterDrop>,
    pub friends: Vec<MonsterFriends>,
    pub friends_bases: Vec<MonsterFriendsBase>,
    pub mimics: Vec<MonsterMimic>,
}

fn lore_text(value: &CStr) -> VariadicArg {
    VariadicArg::Text(value.to_owned())
}

fn lore_number(value: impl Into<i64>) -> VariadicArg {
    VariadicArg::Signed(value.into())
}

fn lore_object_name(kind: &ObjectKind) -> [VariadicArg; 2] {
    let mut buffer = [0; 120];
    object_short_name(&mut buffer, 120, kind.name.as_deref());
    [
        lore_text(tval_find_name(kind.tval).unwrap_or(c"")),
        lore_text(CStr::from_bytes_until_nul(&buffer).expect("a terminated name")),
    ]
}

fn write_relationship(
    file: &mut AngFile,
    directive: &CStr,
    name: &CStr,
    role: MonsterGroupRole,
    chance: u32,
    dice: u32,
    sides: u32,
) {
    let suffix = match role {
        MonsterGroupRole::MON_GROUP_MEMBER => c"",
        MonsterGroupRole::MON_GROUP_SERVANT => c":servant",
        MonsterGroupRole::MON_GROUP_BODYGUARD => c":bodyguard",
        _ => c":",
    };
    file_putf(
        Some(file),
        c"%s:%d:%dd%d:%s%s\n",
        &[
            lore_text(directive),
            lore_number(chance),
            lore_number(dice),
            lore_number(sides),
            lore_text(name),
            lore_text(suffix),
        ],
    );
}

/// Write the persistent lore text from the current catalogue and observations.
/// Port of `src/mon-lore.c:write_lore_entries:2147-2295`.
pub(crate) fn write_lore_entries(file: &mut AngFile, data: &GameData, table: &mut LoreTable) {
    let mut race_flags = RACE_FLAGS;
    let mut spell_flags = SPELL_FLAGS;
    let kind_for = |id: ObjectKindId| data.object_kinds.records.get(id.0 as usize);
    let base_name = |id: crate::types::misc::MonsterBaseId| {
        data.monster_bases.get(id.0 as usize)?.name.as_deref()
    };
    let LoreTable {
        records,
        drops,
        friends,
        friends_bases,
        mimics,
    } = table;
    for (race, lore) in data
        .monsters
        .records
        .iter()
        .zip(records)
        .take(usize::from(data.constants.r_max))
    {
        let Some(name) = race.name.as_deref() else {
            continue;
        };
        if lore.sights == 0 && !lore.all_known {
            continue;
        }

        file_putf(Some(file), c"name:%s\n", &[lore_text(name)]);
        if let Some(base) = race.base.filter(|_| lore.all_known).and_then(base_name) {
            file_putf(Some(file), c"base:%s\n", &[lore_text(base)]);
        }
        file_putf(
            Some(file),
            c"counts:%d:%d:%d:%d:%d:%d:%d\n",
            &[
                lore_number(lore.sights),
                lore_number(lore.deaths),
                lore_number(lore.tkills),
                lore_number(lore.wake),
                lore_number(lore.ignore),
                lore_number(lore.cast_innate),
                lore_number(lore.cast_spell),
            ],
        );

        for (index, blow) in lore
            .blows
            .iter()
            .take(usize::from(data.constants.mon_blows_max))
            .enumerate()
        {
            if !lore.all_known && !lore.blow_known.get(index).copied().unwrap_or(false) {
                continue;
            }
            let Some(method) = blow
                .method
                .and_then(|id| data.blow_methods.records.get(usize::from(id.0)))
            else {
                continue;
            };
            let effect = blow
                .effect
                .and_then(|id| data.blow_effects.get(usize::from(id.0)));
            file_putf(
                Some(file),
                c"blow:%s",
                &[lore_text(method.name.as_deref().unwrap_or(c""))],
            );
            file_putf(
                Some(file),
                c":%s",
                &[lore_text(
                    effect
                        .and_then(|effect| effect.name.as_deref())
                        .unwrap_or(c""),
                )],
            );
            file_putf(
                Some(file),
                c":%d+%dd%dM%d:%d:%d\n",
                &[
                    lore_number(blow.dice.base),
                    lore_number(blow.dice.dice),
                    lore_number(blow.dice.sides),
                    lore_number(blow.dice.m_bonus),
                    lore_number(blow.times_seen),
                    lore_number(index as i32),
                ],
            );
        }

        write_flags(
            Some(file),
            Some(c"flags:"),
            &lore.flags,
            RF_SIZE as i32,
            &mut race_flags,
        );
        flag_inter(&mut lore.spell_flags, &race.spell_flags, RSF_SIZE);
        write_flags(
            Some(file),
            Some(c"spells:"),
            &lore.spell_flags,
            RSF_SIZE as i32,
            &mut spell_flags,
        );

        let drop = lore.drops.and_then(|id| drops.get(id.0));
        for drop in std::iter::successors(drop, |drop| drop.next.and_then(|id| drops.get(id.0)))
            .take(drops.len())
        {
            let chance = lore_number(drop.percent_chance);
            let min = lore_number(drop.min);
            let max = lore_number(drop.max);
            if let Some(kind) = drop.kind.and_then(kind_for) {
                let [tval, name] = lore_object_name(kind);
                file_putf(
                    Some(file),
                    c"drop:%s:%s:%d:%d:%d\n",
                    &[tval, name, chance, min, max],
                );
            } else {
                let tval = lore_text(tval_find_name(drop.tval as i32).unwrap_or(c""));
                file_putf(
                    Some(file),
                    c"drop-base:%s:%d:%d:%d\n",
                    &[tval, chance, min, max],
                );
            }
        }

        let friend = lore.friends.and_then(|id| friends.get(id.0));
        for friend in std::iter::successors(friend, |friend| {
            friend.next.and_then(|id| friends.get(id.0))
        })
        .take(friends.len())
        {
            let name = friend
                .race
                .and_then(|id| data.monsters.records.get(id.0 as usize))
                .and_then(|race| race.name.as_deref())
                .unwrap_or(c"");
            write_relationship(
                file,
                c"friends",
                name,
                friend.role,
                friend.percent_chance,
                friend.number_dice,
                friend.number_side,
            );
        }

        let friend_base = lore.friends_base.and_then(|id| friends_bases.get(id.0));
        for friend in std::iter::successors(friend_base, |friend| {
            friend.next.and_then(|id| friends_bases.get(id.0))
        })
        .take(friends_bases.len())
        {
            let name = friend.base.and_then(base_name).unwrap_or(c"");
            write_relationship(
                file,
                c"friends-base",
                name,
                friend.role,
                friend.percent_chance,
                friend.number_dice,
                friend.number_side,
            );
        }

        let mimic = lore.mimic_kinds.and_then(|id| mimics.get(id.0));
        if let Some(kind) = mimic.and_then(|mimic| mimic.kind).and_then(kind_for) {
            // The persistent format repeats the head kind for every mimic node.
            let name = lore_object_name(kind);
            for _ in
                std::iter::successors(mimic, |mimic| mimic.next.and_then(|id| mimics.get(id.0)))
                    .take(mimics.len())
            {
                file_putf(Some(file), c"mimic:%s:%s\n", &name);
            }
        }

        file_put(Some(file), c"\n");
    }
}

/// Lore being loaded and the data it refers to.
pub struct LoreParse<'a> {
    pub table: LoreTable,
    pub races: &'a [MonsterRace],
    pub current: Option<MonsterRaceId>,
    pub lookups: MonsterLookups<'a>,
    pub max_blows: u16,
}

fn state<'p, 'a>(p: &'p mut Parser<LoreParse<'a>>) -> &'p mut LoreParse<'a> {
    parser_priv(p).expect("lore parser state")
}

fn current_lore<'p>(p: &'p mut Parser<LoreParse<'_>>) -> Option<&'p mut MonsterLore> {
    let parse = state(p);
    let current = parse.current?;
    Some(&mut parse.table.records[current.0 as usize])
}

/// Port of `src/mon-init.c:parse_lore_name:2300-2315`.
pub fn parse_lore_name(
    p: &mut Parser<LoreParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let races = state(p).races;
    let race = lookup_monster(races, Some(parser_getstr(p, log, c"name")?));
    let parse = state(p);
    parse.current = race
        .filter(|race| race.name.as_deref() != Some(c"<player>"))
        .map(|race| MonsterRaceId(race.ridx));
    if let Some(id) = parse.current {
        parse.table.records[id.0 as usize].ridx = id.0 as i32;
    }
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_lore_base:2317-2331`.
pub fn parse_lore_base(
    p: &mut Parser<LoreParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let bases = state(p).lookups.bases;
    let base = lookup_monster_base(bases, Some(parser_getsym(p, log, c"base")?));
    let Some(lore) = current_lore(p) else {
        return Ok(ParserError::None);
    };
    if base.is_none() {
        return Ok(ParserError::InvalidMonsterBase);
    }
    lore.all_known = true;
    flag_setall(&mut lore.flags, RF_SIZE);
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_lore_counts:2333-2355`.
pub fn parse_lore_counts(
    p: &mut Parser<LoreParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).current.is_none() {
        return Ok(ParserError::None);
    }
    let sightings = parser_getint(p, log, c"sights")?.clamp(0, i32::from(u16::MAX)) as u16;
    let deaths = parser_getint(p, log, c"deaths")?.clamp(0, i32::from(u16::MAX)) as u16;
    let kills = parser_getint(p, log, c"tkills")?.clamp(0, i32::from(u16::MAX)) as u16;
    let wake = parser_getint(p, log, c"wake")?.clamp(0, i32::from(u8::MAX)) as u8;
    let ignore = parser_getint(p, log, c"ignore")?.clamp(0, i32::from(u8::MAX)) as u8;
    let innate = parser_getint(p, log, c"innate")?.clamp(0, i32::from(u8::MAX)) as u8;
    let spell = parser_getint(p, log, c"spell")?.clamp(0, i32::from(u8::MAX)) as u8;
    let lore = current_lore(p).unwrap();
    lore.sights = sightings;
    lore.deaths = deaths;
    lore.tkills = kills;
    lore.wake = wake;
    lore.ignore = ignore;
    lore.cast_innate = innate;
    lore.cast_spell = spell;
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_lore_blow:2357-2395`.
pub fn parse_lore_blow(
    p: &mut Parser<LoreParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let parse = state(p);
    if parse.current.is_none() {
        return Ok(ParserError::None);
    }
    let methods = parse.lookups.methods;
    let effects = parse.lookups.effects;
    let max_blows = parse.max_blows;
    let Some(method) = findmeth(methods, parser_getsym(p, log, c"method")?) else {
        return Ok(ParserError::UnrecognisedBlow);
    };
    let effect = if parser_hasval(p, c"effect") {
        let Some(effect) = findeff(effects, parser_getsym(p, log, c"effect")?) else {
            return Ok(ParserError::InvalidEffect);
        };
        Some(effect)
    } else {
        None
    };
    let dice = if parser_hasval(p, c"damage") {
        parser_getrand(p, log, c"damage")?
    } else {
        Default::default()
    };
    let seen = if parser_hasval(p, c"seen") {
        parser_getint(p, log, c"seen")?
    } else {
        0
    };
    let index = if parser_hasval(p, c"index") {
        parser_getint(p, log, c"index")?
    } else {
        0
    };
    if index >= i32::from(max_blows) {
        return Ok(ParserError::TooManyEntries);
    }
    if seen != 0 {
        // A negative index would address outside the C array.
        let Ok(index) = usize::try_from(index) else {
            return Ok(ParserError::TooManyEntries);
        };
        let blow = &mut current_lore(p).unwrap().blows[index];
        blow.method = Some(method);
        blow.effect = effect;
        blow.dice = dice;
        blow.times_seen = seen;
    }
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_lore_flags:2397-2415`.
pub fn parse_lore_flags(
    p: &mut Parser<LoreParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).current.is_none() || !parser_hasval(p, c"flags") {
        return Ok(ParserError::None);
    }
    let text = parser_getstr(p, log, c"flags")?.to_owned();
    let lore = current_lore(p).unwrap();
    for flag in split_flag_values(&text) {
        grab_flag(&mut lore.flags, RF_SIZE, &RACE_FLAGS, &flag);
    }
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_lore_spells:2417-2434`.
pub fn parse_lore_spells(
    p: &mut Parser<LoreParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).current.is_none() {
        return Ok(ParserError::None);
    }
    let text = parser_getstr(p, log, c"spells")?.to_owned();
    let lore = current_lore(p).unwrap();
    for spell in split_flag_values(&text) {
        grab_flag(&mut lore.spell_flags, RSF_SIZE, &SPELL_FLAGS, &spell);
    }
    Ok(ParserError::None)
}

fn item_indices(
    p: &mut Parser<LoreParse<'_>>,
    log: &mut dyn Log,
) -> Result<Result<(i32, i32), ParserError>, Quit> {
    let kinds = state(p).lookups.kinds;
    let tval = tval_find_idx(Some(parser_getsym(p, log, c"tval")?));
    if tval < 0 {
        return Ok(Err(ParserError::UnrecognisedTval));
    }
    let sval = lookup_sval(kinds, tval, Some(parser_getsym(p, log, c"sval")?));
    if sval < 0 {
        return Ok(Err(ParserError::UnrecognisedSval));
    }
    Ok(Ok((tval, sval)))
}

fn item_kind(lookups: &mut MonsterLookups<'_>, tval: i32, sval: i32) -> Option<ObjectKindId> {
    lookup_kind(
        lookups.kinds,
        lookups.messages,
        lookups.event_bus,
        tval,
        sval,
    )
    .map(|kind| ObjectKindId(kind.kidx))
}

fn push_drop(parse: &mut LoreParse<'_>, mut drop: MonsterDrop) {
    let index = parse.current.unwrap().0 as usize;
    let lore = &mut parse.table.records[index];
    let id = MonsterDropId(parse.table.drops.len());
    drop.next = lore.drops;
    parse.table.drops.push(drop);
    lore.drops = Some(id);
}

/// Port of `src/mon-init.c:parse_lore_drop:2436-2466`.
pub fn parse_lore_drop(
    p: &mut Parser<LoreParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).current.is_none() {
        return Ok(ParserError::None);
    }
    let (tval, sval) = match item_indices(p, log)? {
        Ok(indices) => indices,
        Err(error) => return Ok(error),
    };
    let min = parser_getuint(p, log, c"min")?;
    let max = parser_getuint(p, log, c"max")?;
    if min > 99 || max > 99 {
        return Ok(ParserError::InvalidItemNumber);
    }
    let Some(kind) = item_kind(&mut state(p).lookups, tval, sval) else {
        return Ok(ParserError::UnrecognisedSval);
    };
    let chance = parser_getuint(p, log, c"chance")?;
    push_drop(
        state(p),
        MonsterDrop {
            kind: Some(kind),
            min,
            max,
            percent_chance: chance,
            ..MonsterDrop::default()
        },
    );
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_lore_drop_base:2468-2490`.
pub fn parse_lore_drop_base(
    p: &mut Parser<LoreParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).current.is_none() {
        return Ok(ParserError::None);
    }
    let tval = tval_find_idx(Some(parser_getsym(p, log, c"tval")?));
    if tval < 0 {
        return Ok(ParserError::UnrecognisedTval);
    }
    let min = parser_getuint(p, log, c"min")?;
    let max = parser_getuint(p, log, c"max")?;
    if min > 99 || max > 99 {
        return Ok(ParserError::InvalidItemNumber);
    }
    let chance = parser_getuint(p, log, c"chance")?;
    push_drop(
        state(p),
        MonsterDrop {
            tval: tval as u32,
            min,
            max,
            percent_chance: chance,
            ..MonsterDrop::default()
        },
    );
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_lore_friends:2491-2520`.
pub fn parse_lore_friends(
    p: &mut Parser<LoreParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let Some(current) = state(p).current else {
        return Ok(ParserError::None);
    };
    let number = parser_getrand(p, log, c"number")?;
    let chance = parser_getuint(p, log, c"chance")?;
    let name = parser_getsym(p, log, c"name")?.to_owned();
    let Some(role) = parse_group_role(p, log)? else {
        return Ok(ParserError::InvalidMonsterRole);
    };
    let table = &mut state(p).table;
    let lore = &mut table.records[current.0 as usize];
    let id = MonsterFriendsId(table.friends.len());
    table.friends.push(MonsterFriends {
        name: Some(name),
        race: None,
        role,
        percent_chance: chance,
        number_dice: number.dice as u32,
        number_side: number.sides as u32,
        next: lore.friends,
    });
    lore.friends = Some(id);
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_lore_friends_base:2522-2553`.
pub fn parse_lore_friends_base(
    p: &mut Parser<LoreParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let parse = state(p);
    let Some(current) = parse.current else {
        return Ok(ParserError::None);
    };
    let bases = parse.lookups.bases;
    let number = parser_getrand(p, log, c"number")?;
    let chance = parser_getuint(p, log, c"chance")?;
    let Some(base) = lookup_monster_base(bases, Some(parser_getsym(p, log, c"name")?)) else {
        return Ok(ParserError::UnrecognisedTval);
    };
    let Some(role) = parse_group_role(p, log)? else {
        return Ok(ParserError::InvalidMonsterRole);
    };
    let table = &mut state(p).table;
    let lore = &mut table.records[current.0 as usize];
    let id = MonsterFriendsBaseId(table.friends_bases.len());
    table.friends_bases.push(MonsterFriendsBase {
        base: Some(base),
        role,
        percent_chance: chance,
        number_dice: number.dice as u32,
        number_side: number.sides as u32,
        next: lore.friends_base,
    });
    lore.friends_base = Some(id);
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:parse_lore_mimic:2555-2578`.
pub fn parse_lore_mimic(
    p: &mut Parser<LoreParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let Some(current) = state(p).current else {
        return Ok(ParserError::None);
    };
    let (tval, sval) = match item_indices(p, log)? {
        Ok(indices) => indices,
        Err(error) => return Ok(error),
    };
    let parse = state(p);
    let Some(kind) = item_kind(&mut parse.lookups, tval, sval) else {
        return Ok(ParserError::NoKindFound);
    };
    let table = &mut parse.table;
    let lore = &mut table.records[current.0 as usize];
    let id = MonsterMimicId(table.mimics.len());
    table.mimics.push(MonsterMimic {
        next: lore.mimic_kinds,
        kind: Some(kind),
    });
    lore.mimic_kinds = Some(id);
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:init_parse_lore:2580-2620`.
pub fn init_parse_lore<'a>(
    races: &'a [MonsterRace],
    records: Vec<MonsterLore>,
    lookups: MonsterLookups<'a>,
    max_blows: u16,
) -> Option<Parser<LoreParse<'a>>> {
    let mut p = parser_new();
    parser_setpriv(
        &mut p,
        Some(LoreParse {
            table: LoreTable {
                records,
                ..LoreTable::default()
            },
            races,
            current: None,
            lookups,
            max_blows,
        }),
    );
    parser_reg(&mut p, c"name str name", parse_lore_name);
    parser_reg(&mut p, c"plural ?str plural", ignored);
    parser_reg(&mut p, c"base sym base", parse_lore_base);
    parser_reg(&mut p, c"glyph char glyph", ignored);
    parser_reg(&mut p, c"color sym color", ignored);
    parser_reg(&mut p, c"speed int speed", ignored);
    parser_reg(&mut p, c"hit-points int hp", ignored);
    parser_reg(&mut p, c"light int light", ignored);
    parser_reg(&mut p, c"hearing int hearing", ignored);
    parser_reg(&mut p, c"smell int smell", ignored);
    parser_reg(&mut p, c"armor-class int ac", ignored);
    parser_reg(&mut p, c"sleepiness int sleep", ignored);
    parser_reg(&mut p, c"depth int level", ignored);
    parser_reg(&mut p, c"rarity int rarity", ignored);
    parser_reg(&mut p, c"experience int mexp", ignored);
    parser_reg(
        &mut p,
        c"counts int sights int deaths int tkills int wake int ignore int innate int spell",
        parse_lore_counts,
    );
    parser_reg(
        &mut p,
        c"blow sym method ?sym effect ?rand damage ?int seen ?int index",
        parse_lore_blow,
    );
    parser_reg(&mut p, c"flags ?str flags", parse_lore_flags);
    parser_reg(&mut p, c"flags-off ?str flags", ignored);
    parser_reg(&mut p, c"desc str desc", ignored);
    parser_reg(&mut p, c"innate-freq int freq", ignored);
    parser_reg(&mut p, c"spell-freq int freq", ignored);
    parser_reg(&mut p, c"spell-power uint power", ignored);
    parser_reg(&mut p, c"spells str spells", parse_lore_spells);
    parser_reg(&mut p, c"message-vis sym spell ?str message", ignored);
    parser_reg(&mut p, c"message-invis sym spell ?str message", ignored);
    parser_reg(&mut p, c"message-miss sym spell ?str message", ignored);
    parser_reg(
        &mut p,
        c"drop sym tval sym sval uint chance uint min uint max",
        parse_lore_drop,
    );
    parser_reg(
        &mut p,
        c"drop-base sym tval uint chance uint min uint max",
        parse_lore_drop_base,
    );
    parser_reg(&mut p, c"drop-artifact str name", ignored);
    parser_reg(
        &mut p,
        c"friends uint chance rand number sym name ?sym role",
        parse_lore_friends,
    );
    parser_reg(
        &mut p,
        c"friends-base uint chance rand number sym name ?sym role",
        parse_lore_friends_base,
    );
    parser_reg(&mut p, c"mimic sym tval sym sval", parse_lore_mimic);
    parser_reg(&mut p, c"shape str name", ignored);
    parser_reg(&mut p, c"color-cycle sym group sym cycle", ignored);
    Some(p)
}

/// Port of `src/mon-init.c:run_parse_lore:2622-2628`.
pub fn run_parse_lore(
    p: &mut Parser<LoreParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    if parse_file(p, context, c"lore")? != ParserError::None {
        event_signal_message(
            state(p).lookups.event_bus,
            GameEventType::EVENT_INITSTATUS,
            0,
            Some("No monster lore file found"),
        );
    }
    Ok(ParserError::None)
}

/// Port of `src/mon-init.c:finish_parse_lore:2630-2668`.
pub fn finish_parse_lore(
    p: Parser<LoreParse<'_>>,
    constants: &AngbandConstants,
) -> Result<LoreTable, Errr> {
    let mut p = p;
    let parse = state(&mut p);
    let races = parse.races;
    let bases = parse.lookups.bases;
    let mut table = std::mem::take(&mut parse.table);
    for (race, lore) in races.iter().zip(&mut table.records) {
        if let Some(base) = race.base {
            flag_union(&mut lore.flags, &bases[base.0 as usize].flags, RF_SIZE);
        }
        for (blow, observed) in race.blow.iter().zip(&mut lore.blows) {
            if blow.effect.is_none() && blow.method.is_none() {
                observed.times_seen = 0;
            }
        }
        let mut next = lore.friends;
        while let Some(id) = next {
            let friend = &mut table.friends[id.0];
            let name = friend.name.take().expect("lore friend name");
            friend.race = if my_stricmp(&name, c"same") == 0 {
                Some(MonsterRaceId(race.ridx))
            } else {
                lookup_monster(races, Some(&name)).map(|race| MonsterRaceId(race.ridx))
            };
            next = friend.next;
        }
        lore_update(constants, Some(lore), None, Some(race));
    }
    parser_destroy(p);
    Ok(table)
}

/// Port of `src/mon-init.c:cleanup_lore:2670-2710`.
pub fn cleanup_lore(data: &mut LoreTable) {
    *data = LoreTable::default();
}

/// Read the optional monster lore file and refresh the known fields.
pub fn load_lore(
    races: &[MonsterRace],
    records: Vec<MonsterLore>,
    lookups: MonsterLookups<'_>,
    constants: &AngbandConstants,
    context: &mut FileParserContext<'_>,
) -> Result<LoreTable, FileParseError> {
    run_parser_with_contextual_finish(
        c"lore",
        || init_parse_lore(races, records, lookups, constants.mon_blows_max),
        run_parse_lore,
        context,
        |p, _| finish_parse_lore(p, constants),
    )
}
