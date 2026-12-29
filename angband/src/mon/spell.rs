#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// src/mon-spell.h:mon_spell_type:30-45.
pub(crate) const RST_NONE: i32 = 0x0000;
const RST_BOLT: i32 = 0x0001;
const RST_BALL: i32 = 0x0002;
pub(crate) const RST_BREATH: i32 = 0x0004;
const RST_DIRECT: i32 = 0x0008;
const RST_ANNOY: i32 = 0x0010;
const RST_HASTE: i32 = 0x0020;
const RST_HEAL: i32 = 0x0040;
const RST_HEAL_OTHER: i32 = 0x0080;
const RST_TACTIC: i32 = 0x0100;
const RST_ESCAPE: i32 = 0x0200;
pub(crate) const RST_SUMMON: i32 = 0x0400;
pub(crate) const RST_INNATE: i32 = 0x0800;
pub(crate) const RST_ARCHERY: i32 = 0x1000;

/// Set the flags whose spell type intersects a type in `args` before `RST_NONE`.
/// Port of `src/mon-spell.c:create_mon_spell_mask:660-682`.
pub fn create_mon_spell_mask(
    f: &mut [crate::types::misc::Bitflag],
    args: &[crate::types::state::VariadicArg],
) {
    use crate::base::bitflag::{flag_on, flag_wipe};
    use crate::list::mon_spells::{RSF_COUNT, RSF_MAX};
    use crate::types::misc::RSF_SIZE;
    use crate::types::state::VariadicArg;

    // src/mon-spell.c:mon_spell_types:397-404.
    const SPELL_TYPES: [i32; RSF_COUNT] = {
        let mut types = [RST_NONE; RSF_COUNT];
        let mut index = 0;
        macro_rules! category {
            ($name:ident, $kind:expr) => {
                types[index] = $kind;
                index += 1;
            };
        }
        crate::list_mon_spells_entries!(category);
        assert!(index == RSF_COUNT);
        types
    };

    flag_wipe(f, RSF_SIZE);
    for arg in args {
        let kind = match arg {
            VariadicArg::Signed(value) => *value as i32,
            VariadicArg::Unsigned(value) => *value as i32,
            other => panic!("expected a monster spell type, got {other:?}"),
        };
        if kind == RST_NONE {
            break;
        }
        for (index, candidate) in SPELL_TYPES[..RSF_MAX as usize].iter().enumerate() {
            if candidate & kind != 0 {
                flag_on(f, RSF_SIZE, index as i32);
            }
        }
    }
}

#[test]
fn monster_spell_mask_matches_any_bit_and_stops_at_the_sentinel() {
    use crate::base::bitflag::flag_has;
    use crate::list::mon_spells::{RSF_BR_ACID, RSF_HASTE, RSF_SHRIEK};
    use crate::types::misc::RSF_SIZE;
    use crate::types::state::VariadicArg::Signed;

    let mut flags = [u8::MAX; RSF_SIZE];
    create_mon_spell_mask(
        &mut flags,
        &[
            Signed(i64::from(RST_INNATE | RST_BREATH)),
            Signed(i64::from(RST_NONE)),
            Signed(i64::from(RST_HASTE)),
        ],
    );
    assert!(flag_has(&flags, RSF_SIZE, RSF_BR_ACID));
    assert!(flag_has(&flags, RSF_SIZE, RSF_SHRIEK));
    assert!(!flag_has(&flags, RSF_SIZE, RSF_HASTE));
}

/// Port of `src/mon-spell.c:monster_spell_by_index:276-285`.
pub fn monster_spell_by_index(
    game_data: &crate::types::state::GameData,
    index: i32,
) -> Option<&crate::mon::types::MonsterSpell> {
    let catalogue = &game_data.monster_spells;
    let mut next = catalogue.head;
    while let Some(id) = next {
        let spell = catalogue.records.get(id.0)?;
        if i32::from(spell.index) == index {
            return Some(spell);
        }
        next = spell.next;
    }
    None
}

#[test]
fn monster_spell_lookup_follows_catalogue_links_and_keeps_first_match() {
    use crate::mon::types::{MonsterSpell, MonsterSpellId};
    use crate::types::state::GameData;

    let mut game_data = GameData::default();
    assert!(monster_spell_by_index(&game_data, 41).is_none());
    game_data.monster_spells.records = vec![
        MonsterSpell {
            index: 41,
            ..MonsterSpell::default()
        },
        MonsterSpell {
            index: 29,
            next: Some(MonsterSpellId(0)),
            ..MonsterSpell::default()
        },
        MonsterSpell {
            index: 41,
            next: Some(MonsterSpellId(1)),
            ..MonsterSpell::default()
        },
        MonsterSpell {
            index: 73,
            ..MonsterSpell::default()
        },
    ];
    game_data.monster_spells.head = Some(MonsterSpellId(2));

    for (index, id) in [(41, 2), (29, 1)] {
        assert!(std::ptr::eq(
            monster_spell_by_index(&game_data, index).unwrap(),
            &game_data.monster_spells.records[id]
        ));
    }
    for index in [-1, 73, 65_577] {
        assert!(monster_spell_by_index(&game_data, index).is_none());
    }
}

/// Port of `src/mon-spell.c:mon_spell_is_valid:407-410`.
fn mon_spell_is_valid(index: i32) -> bool {
    use crate::list::mon_spells::{RSF_MAX, RSF_NONE};
    index > RSF_NONE && index < RSF_MAX
}

/// Select the lore description at the race's spell power.
/// Port of `src/mon-spell.c:mon_spell_lore_description:684-699`.
pub fn mon_spell_lore_description<'a>(
    game_data: &'a crate::types::state::GameData,
    index: i32,
    race: Option<&crate::mon::types::MonsterRace>,
) -> Option<&'a std::ffi::CStr> {
    if !mon_spell_is_valid(index) {
        return Some(c"");
    }
    let power = race?.spell_power;
    let spell = monster_spell_by_index(game_data, index)?;
    let levels = &game_data.monster_spells.levels;
    let mut level = levels.get(spell.level?.0)?;
    while let Some(next) = level.next.and_then(|id| levels.get(id.0)) {
        if power < next.power {
            break;
        }
        level = next;
    }
    level.lore_desc.as_deref()
}

// BEGIN GENERATED SIGNATURE STUBS

/// Process a monster spell
///
/// \param index is the monster spell flag (RSF_FOO)
/// \param mon is the attacking monster
/// \param seen is whether the player can see the monster at this moment
/// Port of `src/mon-spell.c:do_mon_spell:345-388`.
pub fn do_mon_spell(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    index: i32,
    mon: Option<&mut crate::mon::types::Monster>,
    seen: bool,
) {
    todo!()
}
/// Port of `src/mon-spell.c:mon_spell_is_innate:422-425`.
pub fn mon_spell_is_innate(index: i32) -> bool {
    todo!()
}
/// Test a spell bitflag for a type of spell.
/// Returns true if any desired type is among the flagset
///
/// \param f is the set of spell flags we're testing
/// \param types is the spell type(s) we're looking for
/// Port of `src/mon-spell.c:test_spells:434-443`.
pub fn test_spells(f: &mut [crate::types::misc::Bitflag], types: i32) -> bool {
    todo!()
}
/// Set a spell bitflag to ignore a specific set of spell types.
///
/// \param f is the set of spell flags we're pruning
/// \param types is the spell type(s) we're ignoring
/// Port of `src/mon-spell.c:ignore_spells:451-458`.
pub fn ignore_spells(f: &mut [crate::types::misc::Bitflag], types: i32) {
    todo!()
}
/// Turn off spells with a side effect or a proj_type that is resisted by
/// something in flags, subject to intelligence and chance.
///
/// \param spells is the set of spells we're pruning
/// \param flags is the set of object flags we're testing
/// \param pflags is the set of player flags we're testing
/// \param el is what we know about the player's elemental resists
/// \param mon is the monster whose spells we are considering
/// Port of `src/mon-spell.c:unset_spells:470-561`.
pub fn unset_spells(
    game_data: &crate::types::state::GameData,
    rng: &mut crate::types::state::Rng,
    spells: &mut [crate::types::misc::Bitflag],
    flags: &mut [crate::types::misc::Bitflag],
    pflags: &mut [crate::types::misc::Bitflag],
    el: &mut [crate::obj::types::ElementInfo],
    mon: Option<&crate::mon::types::Monster>,
) {
    todo!()
}
/// Determine the damage of a monster breath attack
///
/// \param type is the attack element type
/// \param hp is the monster's hp
/// Rust ownership signature.
/// Port of `src/mon-spell.c:breath_dam:614-627`.
pub fn breath_dam(game_data: &crate::types::state::GameData, r#type: i32, hp: i32) -> i32 {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/mon-spell.c:mon_spell_lore_damage:701-710`.
pub fn mon_spell_lore_damage(
    game_data: &crate::types::state::GameData,
    rng: &mut crate::types::state::Rng,
    index: i32,
    race: Option<&crate::mon::types::MonsterRace>,
    know_hp: bool,
) -> i32 {
    todo!()
}
// END GENERATED SIGNATURE STUBS
