//! Executable pins for T1.11. The full C/Rust comparison is in
//! `scripts/check-types.py`; these tests guard the resulting representation and
//! index conventions. Rust struct sizes are not a C ABI or save-format claim.

use std::mem::size_of;

use angband::obj::types::{
    ArtifactId, ArtifactUpkeep, CurseData, Effect, EgoItemId, FlavorId, Object,
};
use angband::types::misc::{
    EffectId, MonsterRaceId, ObjectContainer, ObjectId, ObjectKindId, ObjectRef,
};

// Keep the semantic index conventions visible beside their executable checks.
const INDEX_CONVENTIONS: &[(&str, &str)] = &[
    (
        "object.oidx",
        "u16; the chunk list slot, zero for gear and store stock; not an ObjectId",
    ),
    (
        "object.prev/next/known",
        "Option<ObjectId>; container-local arena slots, links do not own the target",
    ),
    ("object.kind", "Option<ObjectKindId> into the kind table"),
    (
        "object.ego/artifact",
        "typed ego/artifact IDs, never copied definitions",
    ),
    (
        "object.held_m_idx",
        "i16; zero for floor/gear/store/detached, positive monster",
    ),
    (
        "object.mimicking_m_idx",
        "i16; zero for none, positive monster",
    ),
    ("object.origin_race", "Option<MonsterRaceId>"),
    (
        "object.note",
        "usize quark index; zero means no inscription",
    ),
    (
        "monster.midx",
        "C int; compaction can change it, no generation ID",
    ),
    ("monster.race/original_race", "Option<MonsterRaceId>"),
    ("monster.held_obj/mimicked_obj", "Option<ObjectId>"),
    (
        "monster.group.index/leader",
        "C int chunk-local group indices",
    ),
    ("monster_lore.ridx", "C int, including its sentinel values"),
    (
        "artifact_upkeep.aidx",
        "u32 cross-index into the artifact table",
    ),
];

#[test]
fn record_sizes_are_deliberate_regressions_not_a_c_abi_claim() {
    assert_eq!(size_of::<Object>(), 352);
    assert_eq!(size_of::<angband::mon::types::Monster>(), 184);
    assert_eq!(size_of::<angband::mon::types::MonsterRace>(), 296);
    assert_eq!(size_of::<angband::mon::types::MonsterLore>(), 168);
}

#[test]
fn object_indices_and_fixed_arrays_keep_their_c_widths() {
    let object = Object::default();
    let _: Option<ObjectId> = object.prev;
    let _: Option<ObjectId> = object.next;
    let _: Option<ObjectId> = object.known;
    let _: Option<ObjectKindId> = object.kind;
    let _: Option<EgoItemId> = object.ego;
    let _: Option<ArtifactId> = object.artifact;
    let _: Option<MonsterRaceId> = object.origin_race;
    let _: Option<FlavorId> = None;
    let _: u16 = object.oidx;
    let _: i16 = object.held_m_idx;
    let _: i16 = object.mimicking_m_idx;
    let _: usize = object.note;
    let _: &Vec<CurseData> = &object.curses;
    assert_eq!(object.flags.len(), 5);
    assert_eq!(object.modifiers.len(), 16);
    assert_eq!(object.el_info.len(), 25);
}

#[test]
fn monster_indices_arrays_and_group_conventions_are_explicit() {
    let monster = angband::mon::types::Monster::default();
    let _: i32 = monster.midx;
    let _: Option<MonsterRaceId> = monster.race;
    let _: Option<MonsterRaceId> = monster.original_race;
    let _: Option<ObjectId> = monster.mimicked_obj;
    let _: Option<ObjectId> = monster.held_obj;
    assert_eq!(monster.m_timed.len(), 10);
    assert_eq!(monster.mflag.len(), 2);
    assert_eq!(monster.group_info.len(), 2);

    let race = angband::mon::types::MonsterRace::default();
    let _: u32 = race.ridx;
    let _: i32 = race.cur_num;
    let _: u8 = race.max_num;
    let _: &Vec<angband::mon::types::MonsterBlow> = &race.blow;
    assert_eq!(race.flags.len(), 11);
    assert_eq!(race.spell_flags.len(), 12);

    let lore = angband::mon::types::MonsterLore::default();
    let _: i32 = lore.ridx;
    let _: &Vec<angband::mon::types::MonsterBlow> = &lore.blows;
    let _: &Vec<bool> = &lore.blow_known;
    assert_eq!(lore.flags.len(), 11);
    assert_eq!(lore.spell_flags.len(), 12);
}

#[test]
fn artifact_upkeep_is_indexed_but_not_a_global() {
    let upkeep = ArtifactUpkeep::default();
    let _: u32 = upkeep.aidx;
    assert!(!upkeep.created && !upkeep.seen && !upkeep.everseen);
    assert_eq!(INDEX_CONVENTIONS.len(), 14);
}

#[test]
fn oidx_is_the_chunk_slot_and_not_an_object_id() {
    // The C oidx is a plain field of the object; gear and stock keep it at zero.
    let object = Object::default();
    let _: u16 = object.oidx;
    assert_eq!(object.oidx, 0);
    // An ObjectId is a slot of the arena of the container that holds the object:
    // the same number names different objects in different containers, which is
    // why a reference that can cross containers carries the container.
    let gear = ObjectRef {
        container: ObjectContainer::Gear,
        id: ObjectId(1),
    };
    let floor = ObjectRef {
        container: ObjectContainer::Chunk,
        id: ObjectId(1),
    };
    let known = ObjectRef {
        container: ObjectContainer::KnownGear,
        id: ObjectId(1),
    };
    assert_eq!(gear.id, floor.id);
    assert_ne!(gear, floor);
    assert_ne!(gear, known);
    assert_eq!(ObjectContainer::default(), ObjectContainer::Chunk);
}

#[test]
fn the_three_containers_each_have_a_real_and_a_known_list() {
    let all = [
        ObjectContainer::Chunk,
        ObjectContainer::KnownChunk,
        ObjectContainer::Gear,
        ObjectContainer::KnownGear,
        ObjectContainer::Stock,
        ObjectContainer::KnownStock,
    ];
    for (i, a) in all.iter().enumerate() {
        for b in &all[i + 1..] {
            assert_ne!(a, b);
        }
    }
}

#[test]
fn an_effect_id_is_a_chain_link_and_the_kind_is_the_index_field() {
    // object.h:49-62: `next` links the chain, `index` is the kind (EF_*)
    let mut effect = Effect::default();
    let _: Option<EffectId> = effect.next;
    let _: u16 = effect.index;
    effect.index = 7;
    effect.next = Some(EffectId(3));
    assert_ne!(
        effect.next.unwrap().0,
        effect.index,
        "a link is not the kind"
    );
    // an object, ego, trap, etc. holds the head of a chain, not a kind number
    let object = Object::default();
    let _: Option<EffectId> = object.effect;
}
