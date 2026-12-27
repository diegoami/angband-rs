#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use std::sync::OnceLock;

use crate::base::bitflag::{flag_diff, flag_has, flag_is_empty, flag_is_inter};
use crate::cave::{cave_find_decoy, view::los};
use crate::list::mon_race_flags::{
    RF_EMPTY_MIND, RF_EVIL, RF_INVISIBLE, RF_KILL_WALL, RF_NONLIVING, RF_NO_FEAR, RF_PASS_WALL,
    RF_POWERFUL, RF_SMART, RF_SMASH_WALL, RF_SPIRIT, RF_STUPID, RF_UNDEAD, RF_UNIQUE,
    RF_WEIRD_MIND,
};
use crate::list::mon_temp_flags::{MFLAG_CAMOUFLAGE, MFLAG_VIEW, MFLAG_VISIBLE};
use crate::mon::spell::{create_mon_spell_mask, RST_ARCHERY, RST_BREATH, RST_INNATE, RST_NONE};
use crate::mon::types::{Monster, MonsterRace, MFLAG_SIZE, RF_SIZE, RSF_SIZE};
use crate::obj::types::Object;
use crate::types::cave::Chunk;
use crate::types::misc::{Bitflag, Loc};
use crate::types::state::{GameData, VariadicArg};

fn race_of<'a>(races: &'a [MonsterRace], mon: Option<&Monster>) -> Option<&'a MonsterRace> {
    races.get(mon?.race?.0 as usize)
}

fn race_has_flag(races: &[MonsterRace], mon: Option<&Monster>, flag: i32) -> bool {
    race_of(races, mon).is_some_and(|race| flag_has(&race.flags, RF_SIZE, flag))
}

fn spell_mask(kind: i32) -> [Bitflag; RSF_SIZE] {
    let mut mask = [0; RSF_SIZE];
    create_mon_spell_mask(
        &mut mask,
        &[
            VariadicArg::Signed(i64::from(kind)),
            VariadicArg::Signed(i64::from(RST_NONE)),
        ],
    );
    mask
}

fn innate_spell_mask() -> &'static [Bitflag; RSF_SIZE] {
    static MASK: OnceLock<[Bitflag; RSF_SIZE]> = OnceLock::new();
    MASK.get_or_init(|| spell_mask(RST_INNATE))
}

/// Undead monsters
/// Port of `src/mon-predicate.c:monster_is_undead:33-36`.
pub fn monster_is_undead(races: &[MonsterRace], mon: Option<&Monster>) -> bool {
    race_has_flag(races, mon, RF_UNDEAD)
}

/// Nonliving monsters are immune to life drain
/// Port of `src/mon-predicate.c:monster_is_nonliving:41-44`.
pub fn monster_is_nonliving(races: &[MonsterRace], mon: Option<&Monster>) -> bool {
    monster_is_undead(races, mon) || race_has_flag(races, mon, RF_NONLIVING)
}

/// Living monsters
/// Port of `src/mon-predicate.c:monster_is_living:49-52`.
pub fn monster_is_living(races: &[MonsterRace], mon: Option<&Monster>) -> bool {
    race_of(races, mon).is_some() && !monster_is_nonliving(races, mon)
}

/// Nonliving and stupid monsters are destroyed rather than dying
/// Port of `src/mon-predicate.c:monster_is_destroyed:57-60`.
pub fn monster_is_destroyed(races: &[MonsterRace], mon: Option<&Monster>) -> bool {
    monster_is_nonliving(races, mon) || monster_is_stupid(races, mon)
}

/// Monster can pass through walls
/// Port of `src/mon-predicate.c:monster_passes_walls:66-70`.
pub fn monster_passes_walls(races: &[MonsterRace], mon: Option<&Monster>) -> bool {
    race_of(races, mon).is_some_and(|race| {
        [RF_PASS_WALL, RF_KILL_WALL, RF_SMASH_WALL]
            .into_iter()
            .any(|flag| flag_has(&race.flags, RF_SIZE, flag))
    })
}

/// Monster is invisible
/// Port of `src/mon-predicate.c:monster_is_invisible:75-78`.
pub fn monster_is_invisible(races: &[MonsterRace], mon: Option<&Monster>) -> bool {
    race_has_flag(races, mon, RF_INVISIBLE)
}

/// Monster is visible, in principle
/// Port of `src/mon-predicate.c:monster_is_not_invisible:83-86`.
pub fn monster_is_not_invisible(races: &[MonsterRace], mon: Option<&Monster>) -> bool {
    race_of(races, mon).is_some_and(|race| !flag_has(&race.flags, RF_SIZE, RF_INVISIBLE))
}

/// Monster's unshifted form is unique
/// Port of `src/mon-predicate.c:monster_is_unique:91-95`.
pub fn monster_is_unique(races: &[MonsterRace], mon: Option<&Monster>) -> bool {
    mon.and_then(|mon| mon.original_race.or(mon.race))
        .and_then(|race| races.get(race.0 as usize))
        .is_some_and(|race| flag_has(&race.flags, RF_SIZE, RF_UNIQUE))
}

/// Monster's current form is unique
/// Port of `src/mon-predicate.c:monster_is_shape_unique:100-103`.
pub fn monster_is_shape_unique(races: &[MonsterRace], mon: Option<&Monster>) -> bool {
    race_has_flag(races, mon, RF_UNIQUE)
}

/// Monster is stupid
/// Port of `src/mon-predicate.c:monster_is_stupid:108-111`.
pub fn monster_is_stupid(races: &[MonsterRace], mon: Option<&Monster>) -> bool {
    race_has_flag(races, mon, RF_STUPID)
}

/// Monster is (or was) smart
/// Port of `src/mon-predicate.c:monster_is_smart:116-122`.
pub fn monster_is_smart(races: &[MonsterRace], mon: Option<&Monster>) -> bool {
    mon.and_then(|mon| mon.original_race)
        .and_then(|race| races.get(race.0 as usize))
        .is_some_and(|race| flag_has(&race.flags, RF_SIZE, RF_SMART))
        || race_has_flag(races, mon, RF_SMART)
}

/// Monster is (or was) detectable by telepathy
///
/// Note that weirdness may result if WEIRD_MIND monsters shapechange
/// Port of `src/mon-predicate.c:monster_is_esp_detectable:129-148`.
pub fn monster_is_esp_detectable(races: &[MonsterRace], mon: Option<&Monster>) -> bool {
    let Some(mon) = mon else {
        return false;
    };
    let Some(race) = race_of(races, Some(mon)) else {
        return false;
    };
    let empty_mind = flag_has(&race.flags, RF_SIZE, RF_EMPTY_MIND)
        && mon.original_race.is_none_or(|id| {
            races
                .get(id.0 as usize)
                .is_some_and(|original| flag_has(&original.flags, RF_SIZE, RF_EMPTY_MIND))
        });
    !empty_mind && (!flag_has(&race.flags, RF_SIZE, RF_WEIRD_MIND) || mon.midx % 10 == 5)
}

/// Monster has a spirit
/// Port of `src/mon-predicate.c:monster_has_spirit:153-156`.
pub fn monster_has_spirit(races: &[MonsterRace], mon: Option<&Monster>) -> bool {
    race_has_flag(races, mon, RF_SPIRIT)
}

/// Monster is evil
/// Port of `src/mon-predicate.c:monster_is_evil:161-164`.
pub fn monster_is_evil(races: &[MonsterRace], mon: Option<&Monster>) -> bool {
    race_has_flag(races, mon, RF_EVIL)
}

/// Monster can be frightened
/// Port of `src/mon-predicate.c:monster_is_fearful:169-172`.
pub fn monster_is_fearful(races: &[MonsterRace], mon: Option<&Monster>) -> bool {
    race_of(races, mon).is_some_and(|race| !flag_has(&race.flags, RF_SIZE, RF_NO_FEAR))
}

/// Monster is powerful
/// Port of `src/mon-predicate.c:monster_is_powerful:177-180`.
pub fn monster_is_powerful(races: &[MonsterRace], mon: Option<&Monster>) -> bool {
    race_has_flag(races, mon, RF_POWERFUL)
}

/// Monster has spells
/// Port of `src/mon-predicate.c:monster_has_spells:185-188`.
pub fn monster_has_spells(races: &[MonsterRace], mon: Option<&Monster>) -> bool {
    race_of(races, mon).is_some_and(|race| !flag_is_empty(&race.spell_flags, RSF_SIZE))
}

/// Monster has damaging breath
/// Port of `src/mon-predicate.c:monster_breathes:193-208`.
pub fn monster_breathes(races: &[MonsterRace], mon: Option<&Monster>) -> bool {
    static MASK: OnceLock<[Bitflag; RSF_SIZE]> = OnceLock::new();
    race_of(races, mon).is_some_and(|race| {
        flag_is_inter(
            MASK.get_or_init(|| spell_mask(RST_BREATH)),
            &race.spell_flags,
            RSF_SIZE,
        )
    })
}

/// Monster has innate spells
/// Port of `src/mon-predicate.c:monster_has_innate_spells:213-228`.
pub fn monster_has_innate_spells(races: &[MonsterRace], mon: Option<&Monster>) -> bool {
    race_of(races, mon)
        .is_some_and(|race| flag_is_inter(innate_spell_mask(), &race.spell_flags, RSF_SIZE))
}

/// Monster has non-innate spells
/// Port of `src/mon-predicate.c:monster_has_non_innate_spells:233-252`.
pub fn monster_has_non_innate_spells(races: &[MonsterRace], mon: Option<&Monster>) -> bool {
    race_of(races, mon).is_some_and(|race| {
        let mut spells = race.spell_flags;
        flag_diff(&mut spells, innate_spell_mask(), RSF_SIZE);
        !flag_is_empty(&spells, RSF_SIZE)
    })
}

/// Monster has frequent and good archery attacks
/// Port of `src/mon-predicate.c:monster_loves_archery:257-273`.
pub fn monster_loves_archery(races: &[MonsterRace], mon: Option<&Monster>) -> bool {
    static MASK: OnceLock<[Bitflag; RSF_SIZE]> = OnceLock::new();
    race_of(races, mon).is_some_and(|race| {
        flag_is_inter(
            MASK.get_or_init(|| spell_mask(RST_ARCHERY)),
            &race.spell_flags,
            RSF_SIZE,
        ) && race.freq_innate > 25
    })
}

/// Monster is in the player's field of view
/// Port of `src/mon-predicate.c:monster_is_in_view:283-286`.
pub fn monster_is_in_view(mon: Option<&Monster>) -> bool {
    mon.is_some_and(|mon| flag_has(&mon.mflag, MFLAG_SIZE, MFLAG_VIEW))
}

/// Monster is visible to the player
/// Port of `src/mon-predicate.c:monster_is_visible:291-294`.
pub fn monster_is_visible(mon: Option<&Monster>) -> bool {
    mon.is_some_and(|mon| flag_has(&mon.mflag, MFLAG_SIZE, MFLAG_VISIBLE))
}

/// Player doesn't recognise the monster as a monster
/// Port of `src/mon-predicate.c:monster_is_camouflaged:299-302`.
pub fn monster_is_camouflaged(mon: Option<&Monster>) -> bool {
    mon.is_some_and(|mon| flag_has(&mon.mflag, MFLAG_SIZE, MFLAG_CAMOUFLAGE))
}

/// Monster is recognisably a monster to the player
/// Port of `src/mon-predicate.c:monster_is_obvious:307-310`.
pub fn monster_is_obvious(mon: Option<&Monster>) -> bool {
    monster_is_visible(mon) && !monster_is_camouflaged(mon)
}

/// Monster is currently mimicking an item
/// Port of `src/mon-predicate.c:monster_is_mimicking:315-318`.
pub fn monster_is_mimicking(mon: Option<&Monster>) -> bool {
    mon.is_some_and(|mon| monster_is_camouflaged(Some(mon)) && mon.mimicked_obj.is_some())
}

/// Monster attracted to a decoy, not the player
/// Port of `src/mon-predicate.c:monster_is_decoyed:347-358`.
pub fn monster_is_decoyed(
    game_data: &GameData,
    chunk: &Chunk<Object, Monster>,
    mon: Option<&Monster>,
) -> bool {
    let decoy = cave_find_decoy(chunk);
    decoy != Loc::default() && mon.is_some_and(|mon| los(game_data, chunk, mon.grid, decoy))
}

#[test]
fn shifted_monster_queries_distinguish_current_and_original_race() {
    use crate::base::bitflag::flag_on;
    use crate::types::misc::{MonsterRaceId, ObjectId};

    let mut races = [MonsterRace::default(), MonsterRace::default()];
    flag_on(&mut races[0].flags, RF_SIZE, RF_UNIQUE);
    flag_on(&mut races[0].flags, RF_SIZE, RF_SMART);
    flag_on(&mut races[1].flags, RF_SIZE, RF_WEIRD_MIND);
    flag_on(&mut races[1].flags, RF_SIZE, RF_EMPTY_MIND);
    let mut mon = Monster {
        original_race: Some(MonsterRaceId(0)),
        race: Some(MonsterRaceId(1)),
        midx: 15,
        mimicked_obj: Some(ObjectId(1)),
        ..Monster::default()
    };

    assert!(monster_is_unique(&races, Some(&mon)));
    assert!(!monster_is_shape_unique(&races, Some(&mon)));
    assert!(monster_is_smart(&races, Some(&mon)));
    assert!(monster_is_esp_detectable(&races, Some(&mon)));
    mon.midx = 16;
    assert!(!monster_is_esp_detectable(&races, Some(&mon)));
    flag_on(&mut races[0].flags, RF_SIZE, RF_EMPTY_MIND);
    mon.midx = 15;
    assert!(!monster_is_esp_detectable(&races, Some(&mon)));
    assert!(!monster_is_mimicking(Some(&mon)));
    flag_on(&mut mon.mflag, MFLAG_SIZE, MFLAG_CAMOUFLAGE);
    assert!(monster_is_mimicking(Some(&mon)));
    assert!(!monster_is_living(&[], Some(&mon)));
}

#[test]
fn spell_queries_distinguish_breaths_and_archery_frequency() {
    use crate::base::bitflag::flag_on;
    use crate::list::mon_spells::{RSF_ARROW, RSF_BR_ACID, RSF_HASTE};
    use crate::types::misc::MonsterRaceId;

    let mon = Monster {
        race: Some(MonsterRaceId(0)),
        ..Monster::default()
    };
    let mut races = [MonsterRace::default()];

    assert!(!monster_has_spells(&races, Some(&mon)));
    flag_on(&mut races[0].spell_flags, RSF_SIZE, RSF_BR_ACID);
    assert!(monster_breathes(&races, Some(&mon)));
    assert!(monster_has_innate_spells(&races, Some(&mon)));
    assert!(!monster_has_non_innate_spells(&races, Some(&mon)));
    flag_on(&mut races[0].spell_flags, RSF_SIZE, RSF_HASTE);
    assert!(monster_has_non_innate_spells(&races, Some(&mon)));
    flag_on(&mut races[0].spell_flags, RSF_SIZE, RSF_ARROW);
    races[0].freq_innate = 25;
    assert!(!monster_loves_archery(&races, Some(&mon)));
    races[0].freq_innate = 26;
    assert!(monster_loves_archery(&races, Some(&mon)));
}

/// Monster can be frightened
///
/// Note that differing group roles imply a chance of avoiding fear:
/// - bodyguards are fearless
/// - servants have a one in 3 chance
/// - others have a chance depending on the size of the group
/// Port of `src/mon-predicate.c:monster_can_be_scared:328-342`.
pub fn monster_can_be_scared(
    races: &[crate::mon::types::MonsterRace],
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    rng: &mut crate::types::state::Rng,
    mon: Option<&crate::mon::types::Monster>,
) -> bool {
    use crate::mon::group::monster_primary_group_size;
    use crate::mon::types::MonsterGroupRole::{MON_GROUP_BODYGUARD, MON_GROUP_SERVANT};
    use crate::mon::types::MonsterGroupType::PRIMARY_GROUP;
    use crate::types::misc::MonsterId;

    let Some(monster) = mon else {
        return false;
    };
    if !monster_is_fearful(races, Some(monster)) {
        return false;
    }
    match monster.group_info[PRIMARY_GROUP as usize].role {
        MON_GROUP_BODYGUARD => false,
        MON_GROUP_SERVANT => !rng.one_in_(3),
        _ => {
            let Ok(slot) = i16::try_from(monster.midx) else {
                return false;
            };
            let count = monster_primary_group_size(chunk, MonsterId(slot));
            (1..count).all(|_| !rng.one_in_(20))
        }
    }
}
