#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use std::borrow::Cow;
use std::ffi::{CStr, CString};

use crate::base::bitflag::flag_has;
use crate::base::form::strnfmt;
use crate::base::util::{is_a_vowel, my_strcap, my_strcat, my_strcpy};
use crate::list::mon_race_flags::{RF_FEMALE, RF_MALE, RF_NAME_COMMA, RF_UNIQUE};
use crate::mon::predicate::{monster_is_shape_unique, monster_is_visible};
use crate::mon::types::{Monster, MonsterRace, RF_SIZE};
use crate::types::state::VariadicArg;

// Description modes from `src/mon-desc.h`.
pub const MDESC_DEFAULT: i32 = 0;
pub const MDESC_OBJE: i32 = 1 << 0;
pub const MDESC_POSS: i32 = 1 << 1;
pub const MDESC_IND_HID: i32 = 1 << 2;
pub const MDESC_IND_VIS: i32 = 1 << 3;
pub const MDESC_PRO_HID: i32 = 1 << 4;
pub const MDESC_PRO_VIS: i32 = 1 << 5;
pub const MDESC_HIDE: i32 = 1 << 6;
pub const MDESC_SHOW: i32 = 1 << 7;
pub const MDESC_CAPITAL: i32 = 1 << 8;
pub const MDESC_COMMA: i32 = 1 << 9;

/// Append a regular English plural suffix to a name within its buffer capacity.
/// Port of `src/mon-desc.c:plural_aux:27-36`.
pub fn plural_aux(name: &mut [u8], max: usize) {
    let max = max.min(name.len());
    let Some(&last) = CStr::from_bytes_until_nul(&name[..max])
        .ok()
        .and_then(|name| name.to_bytes().last())
    else {
        return;
    };
    let suffix = if last == b's' { c"es" } else { c"s" };
    my_strcat(name, suffix, max);
}

/// Format a counted race name for a list, with a marker for unique races.
/// Port of `src/mon-desc.c:get_mon_name:44-64`.
pub fn get_mon_name(buf: &mut [u8], buflen: usize, race: Option<&MonsterRace>, num: i32) {
    let buflen = buflen.min(buf.len());
    if buflen == 0 {
        return;
    }
    buf[0] = 0;
    let Some(race) = race else {
        return;
    };
    let Some(name) = race.name.as_deref() else {
        return;
    };
    if flag_has(&race.flags, RF_SIZE, RF_UNIQUE) {
        my_strcpy(buf, c"[U] ", buflen);
        my_strcat(buf, name, buflen);
        return;
    }

    strnfmt(
        buf,
        buflen,
        Some(c"%3d "),
        &[VariadicArg::Signed(i64::from(num))],
    );
    if num == 1 {
        my_strcat(buf, name, buflen);
    } else if let Some(plural) = race.plural.as_deref() {
        my_strcat(buf, plural, buflen);
    } else {
        my_strcat(buf, name, buflen);
        plural_aux(buf, buflen);
    }
}

fn pronoun(race: Option<&MonsterRace>, mode: i32) -> &'static CStr {
    let variants = if race.is_some_and(|race| flag_has(&race.flags, RF_SIZE, RF_FEMALE)) {
        [
            c"she",
            c"her",
            c"her",
            c"herself",
            c"someone",
            c"someone",
            c"someone's",
            c"herself",
        ]
    } else if race.is_some_and(|race| flag_has(&race.flags, RF_SIZE, RF_MALE)) {
        [
            c"he",
            c"him",
            c"his",
            c"himself",
            c"someone",
            c"someone",
            c"someone's",
            c"himself",
        ]
    } else {
        [
            c"it",
            c"it",
            c"its",
            c"itself",
            c"something",
            c"something",
            c"something's",
            c"itself",
        ]
    };
    variants[(mode & (MDESC_OBJE | MDESC_POSS | MDESC_IND_HID)) as usize]
}

/// Describe a monster with a name or pronoun according to visibility and mode.
/// The caller supplies catalogue and panel information.
/// Port of `src/mon-desc.c:monster_desc:108-244`.
pub fn monster_desc(
    races: &[MonsterRace],
    in_panel: bool,
    desc: &mut [u8],
    max: usize,
    mon: Option<&Monster>,
    mode: i32,
) {
    let max = max.min(desc.len());
    if max == 0 {
        return;
    }
    desc[0] = 0;
    let Some(mon) = mon else {
        return;
    };
    let race = mon.race.and_then(|id| races.get(id.0 as usize));
    let seen = mode & MDESC_SHOW != 0 || (mode & MDESC_HIDE == 0 && monster_is_visible(Some(mon)));
    let use_pronoun = mode & (if seen { MDESC_PRO_VIS } else { MDESC_PRO_HID }) != 0;
    let possessive = mode & MDESC_POSS != 0;
    let reflexive = possessive && mode & MDESC_OBJE != 0;

    if !seen || use_pronoun || reflexive {
        let pronoun_race = race.filter(|_| seen || use_pronoun);
        my_strcpy(desc, pronoun(pronoun_race, mode), max);
    } else if let Some(race) = race {
        let Some(name) = race.name.as_deref() else {
            return;
        };
        if !monster_is_shape_unique(races, Some(mon)) {
            let article = if mode & MDESC_IND_VIS == 0 {
                c"the "
            } else if name
                .to_bytes()
                .first()
                .is_some_and(|&ch| is_a_vowel(i32::from(ch)))
            {
                c"an "
            } else {
                c"a "
            };
            my_strcpy(desc, article, max);
        }

        let name_has_comma = flag_has(&race.flags, RF_SIZE, RF_NAME_COMMA);
        let mut name = Cow::Borrowed(name);
        if possessive && name_has_comma {
            let bytes = name.to_bytes();
            if let Some(comma) = bytes.iter().take(1024).position(|&ch| ch == b',') {
                name = Cow::Owned(CString::new(&bytes[..comma]).expect("prefix of a C string"));
            }
        }
        my_strcat(desc, &name, max);
        if mode & MDESC_COMMA != 0 && name_has_comma {
            my_strcat(desc, c",", max);
        }
        if possessive {
            my_strcat(desc, c"'s", max);
        }
        if !in_panel {
            my_strcat(desc, c" (offscreen)", max);
        }
    }

    if mode & MDESC_CAPITAL != 0 {
        my_strcap(Some(desc));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::base::bitflag::flag_on;
    use crate::list::mon_temp_flags::MFLAG_VISIBLE;
    use crate::mon::types::MFLAG_SIZE;
    use crate::types::misc::MonsterRaceId;

    #[test]
    fn list_names_use_count_plurals_and_a_unique_marker() {
        let mut race = MonsterRace {
            name: Some(c"moss".to_owned()),
            ..MonsterRace::default()
        };
        let mut buf = [0; 32];

        get_mon_name(&mut buf, 32, Some(&race), 1);
        assert_eq!(CStr::from_bytes_until_nul(&buf).unwrap(), c"  1 moss");
        get_mon_name(&mut buf, 32, Some(&race), 12);
        assert_eq!(CStr::from_bytes_until_nul(&buf).unwrap(), c" 12 mosses");

        race.name = Some(c"spark".to_owned());
        get_mon_name(&mut buf, 32, Some(&race), 2345);
        assert_eq!(CStr::from_bytes_until_nul(&buf).unwrap(), c"2345 sparks");
        race.plural = Some(c"flashes".to_owned());
        get_mon_name(&mut buf, 32, Some(&race), 0);
        assert_eq!(CStr::from_bytes_until_nul(&buf).unwrap(), c"  0 flashes");

        flag_on(&mut race.flags, RF_SIZE, RF_UNIQUE);
        get_mon_name(&mut buf, 32, Some(&race), 9);
        assert_eq!(CStr::from_bytes_until_nul(&buf).unwrap(), c"[U] spark");
    }

    #[test]
    fn named_descriptions_use_the_current_shape_and_ordered_suffixes() {
        let mut original = MonsterRace::default();
        flag_on(&mut original.flags, RF_SIZE, RF_UNIQUE);
        let mut shape = MonsterRace {
            name: Some(c"iris, scout".to_owned()),
            ..MonsterRace::default()
        };
        flag_on(&mut shape.flags, RF_SIZE, RF_NAME_COMMA);
        let mut races = [original, shape];
        let mon = Monster {
            race: Some(MonsterRaceId(1)),
            original_race: Some(MonsterRaceId(0)),
            ..Monster::default()
        };
        let mut buf = [0; 64];

        monster_desc(
            &races,
            true,
            &mut buf,
            64,
            Some(&mon),
            MDESC_SHOW | MDESC_IND_VIS | MDESC_COMMA,
        );
        assert_eq!(
            CStr::from_bytes_until_nul(&buf).unwrap(),
            c"an iris, scout,"
        );
        monster_desc(
            &races,
            false,
            &mut buf,
            64,
            Some(&mon),
            MDESC_SHOW | MDESC_POSS | MDESC_CAPITAL | MDESC_COMMA,
        );
        assert_eq!(
            CStr::from_bytes_until_nul(&buf).unwrap(),
            c"The iris,'s (offscreen)"
        );

        flag_on(&mut races[1].flags, RF_SIZE, RF_UNIQUE);
        monster_desc(
            &races,
            true,
            &mut buf,
            64,
            Some(&mon),
            MDESC_SHOW | MDESC_POSS,
        );
        assert_eq!(CStr::from_bytes_until_nul(&buf).unwrap(), c"iris's");
    }

    #[test]
    fn pronouns_depend_on_visibility_and_the_grammatical_case() {
        let mut race = MonsterRace::default();
        flag_on(&mut race.flags, RF_SIZE, RF_FEMALE);
        let mut races = [race];
        let mut mon = Monster {
            race: Some(MonsterRaceId(0)),
            ..Monster::default()
        };
        let mut buf = [0; 64];

        for (mode, expected) in [
            (MDESC_IND_HID | MDESC_POSS, c"something's"),
            (MDESC_IND_HID | MDESC_PRO_HID | MDESC_POSS, c"someone's"),
            (
                MDESC_IND_HID | MDESC_PRO_HID | MDESC_POSS | MDESC_OBJE,
                c"herself",
            ),
            (
                MDESC_SHOW | MDESC_HIDE | MDESC_PRO_VIS | MDESC_CAPITAL,
                c"She",
            ),
        ] {
            monster_desc(&races, false, &mut buf, 64, Some(&mon), mode);
            assert_eq!(CStr::from_bytes_until_nul(&buf).unwrap(), expected);
        }

        races[0].flags.fill(0);
        flag_on(&mut races[0].flags, RF_SIZE, RF_MALE);
        flag_on(&mut mon.mflag, MFLAG_SIZE, MFLAG_VISIBLE);
        monster_desc(
            &races,
            false,
            &mut buf,
            64,
            Some(&mon),
            MDESC_POSS | MDESC_OBJE,
        );
        assert_eq!(CStr::from_bytes_until_nul(&buf).unwrap(), c"himself");
    }

    #[test]
    fn output_is_terminated_and_respects_the_declared_capacity() {
        let mut name = *b"moss\0???";
        plural_aux(&mut name, 6);
        assert_eq!(&name, b"mosse\0??");

        let mon = Monster::default();
        let mut desc = [b'?'; 4];
        monster_desc(&[], true, &mut desc, 2, Some(&mon), MDESC_CAPITAL);
        assert_eq!(&desc, b"I\0??");
        monster_desc(&[], true, &mut desc, 0, None, MDESC_DEFAULT);
        assert_eq!(&desc, b"I\0??");

        let race = MonsterRace {
            name: Some(c"spark".to_owned()),
            ..MonsterRace::default()
        };
        let mut counted = [b'?'; 4];
        get_mon_name(&mut counted, 32, Some(&race), 2);
        assert_eq!(&counted, b"  2\0");
    }
}
