//! Executable representation pins for T1.12. Field-by-field C comparison is in
//! `scripts/check-types.py`; Rust sizes below are regression pins, not a C ABI.

use std::mem::size_of;

use angband::obj::types::Object;
use angband::player::types::{
    ChunkId, ClassBook, ClassMagic, ClassSpell, EquipSlot, HistoryInfo, Player, PlayerBody,
    PlayerClass, PlayerClassId, PlayerRace, PlayerRaceId, PlayerState, PlayerUpkeep, Quest,
    StartItem, TimedEffectData, ELEM_MAX, HIST_SIZE, OBJ_MOD_MAX, OF_SIZE, PF_SIZE, PY_MAX_LEVEL,
    SKILL_MAX, STAT_MAX, TMD_MAX,
};
use angband::types::misc::{AngbandConstants, ObjectId, ObjectRef};
use angband::types::option::PLAYER_NAME_LEN;

#[test]
fn fixed_capacities_match_the_c_enums_and_macros() {
    assert_eq!(STAT_MAX, 5);
    assert_eq!(SKILL_MAX, 10);
    assert_eq!(TMD_MAX, 53);
    assert_eq!(PY_MAX_LEVEL, 50);
    assert_eq!(OF_SIZE, 5);
    assert_eq!(PF_SIZE, 3);
    assert_eq!(ELEM_MAX, 25);
    assert_eq!(OBJ_MOD_MAX, 16);
    assert_eq!(HIST_SIZE, 2);
    assert_eq!(PLAYER_NAME_LEN, 32);

    let player = Player::default();
    assert_eq!(player.stat_max.len(), STAT_MAX);
    assert_eq!(player.stat_cur.len(), STAT_MAX);
    assert_eq!(player.stat_map.len(), STAT_MAX);
    assert_eq!(player.stat_birth.len(), STAT_MAX);
    assert_eq!(player.player_hp.len(), PY_MAX_LEVEL);
    assert_eq!(player.full_name.0.len(), PLAYER_NAME_LEN);
    assert_eq!(player.died_from.0.len(), 80);

    let state = PlayerState::default();
    assert_eq!(state.stat_add.len(), STAT_MAX);
    assert_eq!(state.skills.len(), SKILL_MAX);
    assert_eq!(state.flags.len(), OF_SIZE);
    assert_eq!(state.pflags.len(), PF_SIZE);
    assert_eq!(state.el_info.len(), ELEM_MAX);

    let history = HistoryInfo::default();
    assert_eq!(history.r#type.len(), HIST_SIZE);
    assert_eq!(history.event.0.len(), 80);
}

#[test]
fn player_links_and_dynamic_arrays_keep_their_c_roles() {
    let player = Player::default();
    let _: Option<PlayerRaceId> = player.race;
    let _: Option<PlayerClassId> = player.r#class;
    let _: Option<ChunkId> = player.cave;
    // gear and known gear are heads of two separate gear arenas (oidx stays zero)
    let _: Option<ObjectId> = player.gear;
    let _: Option<ObjectId> = player.gear_k;
    let _: Vec<i16> = player.timed;
    let _: Vec<u8> = player.spell_flags;
    let _: Vec<u8> = player.spell_order;
    let _: Vec<Quest> = player.quests;
    let _: Vec<HistoryInfo> = player.hist.entries;

    let upkeep = PlayerUpkeep::default();
    let _: Option<ObjectRef> = upkeep.object;
    let _: Vec<Option<ObjectId>> = upkeep.quiver;
    let _: Vec<Option<ObjectId>> = upkeep.inven;
    let _: Vec<i16> = upkeep.steps;

    let book = ClassBook::default();
    let _: Vec<ClassSpell> = book.spells;
    let magic = ClassMagic::default();
    let _: Vec<ClassBook> = magic.books;
    let item = StartItem::default();
    let _: Vec<i32> = item.eopts;
}

#[test]
fn equipment_slot_count_is_body_data_not_a_global_constant() {
    let body = PlayerBody::default();
    let _: u16 = body.count;
    let slot = EquipSlot::default();
    let _: u16 = slot.r#type;
    let _: Option<ObjectId> = slot.obj;
    // The number comes from each body in body.txt, not a universal slot array.
    let constants = AngbandConstants::default();
    let _: u16 = constants.equip_slots_max;
}

#[test]
fn saved_record_sizes_are_deliberate_regression_pins() {
    // The Rust player owns the rune knowledge and upkeep boxes (T2.24)
    // plus the gear slot vectors (T5.2) and private quest records (T6.67).
    assert_eq!(size_of::<Player>(), 1312);
    assert_eq!(size_of::<PlayerState>(), 288);
    assert_eq!(size_of::<PlayerUpkeep>(), 176);
    assert_eq!(size_of::<PlayerRace>(), 248);
    assert_eq!(size_of::<PlayerClass>(), 376);
    assert_eq!(size_of::<HistoryInfo>(), 92);
    assert_eq!(size_of::<TimedEffectData>(), 168);
    assert_eq!(size_of::<EquipSlot>(), 40);
    assert_eq!(size_of::<PlayerBody>(), 56);
}

#[test]
fn upkeep_and_rune_knowledge_are_owned_by_the_player() {
    // one `player_upkeep` per player (player.c:494) and one `obj_k` object
    // (player.c:498): neither is a reference into some other arena
    let mut player = Player::default();
    let _: &PlayerUpkeep = &player.upkeep;
    player.upkeep.playing = true;
    assert!(player.upkeep.playing);
    assert!(
        player.obj_k.is_none(),
        "obj_k is allocated by birth/load, not by Default"
    );
    player.obj_k = Some(Box::default());
    let knowledge: &Object = player.obj_k.as_deref().unwrap();
    assert_eq!(knowledge.oidx, 0, "rune knowledge is in no container");
    assert!(knowledge.prev.is_none() && knowledge.next.is_none());
    // a pointer slot, not a record, in the saved layout
    assert_eq!(size_of::<Box<PlayerUpkeep>>(), size_of::<usize>());
}
