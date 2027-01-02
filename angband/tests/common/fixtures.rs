//! `unit-test-data.h` at the pin. Each constructor starts with the C zero/NULL
//! state and applies every explicit initializer. Test-arena IDs represent links;
//! the C pointer values themselves are not observable test data.

use angband::list::elements::ELEM_FIRE;
use angband::list::object_modifiers::OBJ_MOD_LIGHT;
use angband::list::stats::{STAT_CON, STAT_DEX, STAT_INT, STAT_STR, STAT_WIS};
use angband::list::tvals::{TV_FLASK, TV_GOLD, TV_LIGHT, TV_ROD, TV_SWORD};
use angband::mon::types::{
    BlowEffect, BlowMessage, BlowMessageId, BlowMethod, BlowMethodId, MonsterBase, MonsterBlow,
    MonsterLore, MonsterRace,
};
use angband::obj::types::{Artifact, ElementInfo, Object, ObjectBase, ObjectBaseId, ObjectKind};
use angband::player::types::{
    ClassBook, ClassMagic, EquipSlot, MagicRealm, MagicRealmId, Player, PlayerBody, PlayerClass,
    PlayerClassId, PlayerRace, PlayerRaceId, PlayerShape, PlayerUpkeep, Quest, StartItem,
    StartItemId,
};
use angband::types::cave::{Chunk, Heatmap};
use angband::types::misc::{AngbandConstants, Loc, MonsterBaseId, ObjectId, RandomValue};
use angband::types::projection::Projection;
use std::ffi::CString;

// `player.h:118-130`. These private test indices are not a second game API.
const SKILL_DISARM_PHYS: usize = 0;
const SKILL_DISARM_MAGIC: usize = 1;
const SKILL_DEVICE: usize = 2;
const SKILL_SAVE: usize = 3;
const SKILL_SEARCH: usize = 4;
const SKILL_STEALTH: usize = 5;
const SKILL_TO_HIT_MELEE: usize = 6;
const SKILL_TO_HIT_BOW: usize = 7;
const SKILL_TO_HIT_THROW: usize = 8;
const SKILL_DIGGING: usize = 9;

const SWORD_BASE: i32 = 0;
const LIGHT_BASE: i32 = 1;
const FLASK_BASE: i32 = 2;
const ROD_BASE: i32 = 3;

fn text(value: &str) -> Option<String> {
    Some(value.to_owned())
}

fn random(base: i32) -> RandomValue {
    RandomValue {
        base,
        ..RandomValue::default()
    }
}

pub fn test_timed() -> [i16; 53] {
    [0; 53]
}

pub fn sword_base() -> ObjectBase {
    ObjectBase {
        name: Some(c"Test Sword".to_owned()),
        tval: TV_SWORD,
        break_perc: 50,
        ..ObjectBase::default()
    }
}

pub fn light_base() -> ObjectBase {
    ObjectBase {
        name: Some(c"Test Light~".to_owned()),
        tval: TV_LIGHT,
        break_perc: 50,
        ..ObjectBase::default()
    }
}

pub fn flask_base() -> ObjectBase {
    ObjectBase {
        name: Some(c"Test Flask~".to_owned()),
        tval: TV_FLASK,
        break_perc: 100,
        ..ObjectBase::default()
    }
}

pub fn rod_base() -> ObjectBase {
    ObjectBase {
        name: Some(c"Test Rod~".to_owned()),
        tval: TV_ROD,
        ..ObjectBase::default()
    }
}

pub fn test_artifact_sword() -> Artifact {
    Artifact {
        name: Some(c"Test Artifact".to_owned()),
        text: Some(c"A test artifact.".to_owned()),
        aidx: 0,
        tval: TV_SWORD,
        sval: 8,
        to_h: 2,
        to_d: 3,
        to_a: 1,
        ac: 5,
        dd: 2,
        ds: 5,
        weight: 16,
        cost: 40,
        ..Artifact::default()
    }
}

pub fn test_longsword() -> ObjectKind {
    ObjectKind {
        name: Some(c"Test Longsword".to_owned()),
        text: Some(c"A test longsword [0].".to_owned()),
        base: Some(ObjectBaseId(SWORD_BASE)),
        kidx: 0,
        tval: TV_SWORD,
        sval: 8,
        to_h: random(1),
        to_d: random(1),
        to_a: random(2),
        dd: 4,
        ds: 6,
        weight: 16,
        cost: 20,
        d_char: '|' as i32,
        alloc_prob: 20,
        alloc_min: 1,
        alloc_max: 10,
        ..ObjectKind::default()
    }
}

pub fn test_torch() -> ObjectKind {
    let mut modifiers = <[_; _]>::default();
    modifiers[OBJ_MOD_LIGHT as usize] = random(1);
    ObjectKind {
        name: Some(c"Test Torch".to_owned()),
        text: Some(c"A test torch [1].".to_owned()),
        base: Some(ObjectBaseId(LIGHT_BASE)),
        kidx: 2,
        tval: TV_LIGHT,
        sval: 1,
        pval: random(5000),
        dd: 1,
        ds: 1,
        weight: 22,
        cost: 1,
        flags: [0, 0, 4, 0, 0],
        kind_flags: [32, 0],
        modifiers,
        d_attr: 7,
        d_char: '~' as i32,
        alloc_prob: 70,
        alloc_min: 1,
        alloc_max: 40,
        level: 1,
        ..ObjectKind::default()
    }
}

pub fn test_lantern() -> ObjectKind {
    let mut modifiers = <[_; _]>::default();
    modifiers[OBJ_MOD_LIGHT as usize] = random(2);
    let mut el_info = <[_; _]>::default();
    el_info[ELEM_FIRE as usize] = ElementInfo {
        res_level: 0,
        flags: 4,
    };
    ObjectKind {
        name: Some(c"Test Lantern".to_owned()),
        text: Some(c"A test lantern.".to_owned()),
        base: Some(ObjectBaseId(LIGHT_BASE)),
        kidx: 3,
        tval: TV_LIGHT,
        sval: 2,
        pval: random(5000),
        dd: 1,
        ds: 1,
        weight: 50,
        cost: 1,
        flags: [0, 0, 8, 0, 0],
        kind_flags: [32, 0],
        modifiers,
        el_info,
        alloc_prob: 10,
        alloc_min: 1,
        alloc_max: 10,
        d_char: '~' as i32,
        ..ObjectKind::default()
    }
}

pub fn test_flask() -> ObjectKind {
    ObjectKind {
        name: Some(c"Text Flask".to_owned()),
        text: Some(c"A text flask.".to_owned()),
        base: Some(ObjectBaseId(FLASK_BASE)),
        kidx: 1,
        tval: TV_FLASK,
        sval: 0,
        pval: random(7500),
        dd: 1,
        ds: 4,
        weight: 20,
        cost: 3,
        d_attr: 11,
        d_char: '!' as i32,
        alloc_prob: 50,
        alloc_min: 1,
        alloc_max: 100,
        level: 1,
        ..ObjectKind::default()
    }
}

pub fn test_rod_treasure_location() -> ObjectKind {
    ObjectKind {
        name: Some(c"Test Rod of Treasure Location".to_owned()),
        text: Some(c"A test rod of treasure location.".to_owned()),
        base: Some(ObjectBaseId(ROD_BASE)),
        kidx: 1,
        tval: TV_ROD,
        sval: 1,
        weight: 15,
        cost: 1000,
        d_char: '-' as i32,
        alloc_prob: 30,
        alloc_min: 8,
        alloc_max: 75,
        level: 5,
        ..ObjectKind::default()
    }
}

pub fn test_gold() -> ObjectKind {
    ObjectKind {
        name: Some(c"Test Gold".to_owned()),
        text: Some(c"Test gold [2].".to_owned()),
        kidx: 2,
        tval: TV_GOLD,
        dd: 1,
        ds: 1,
        weight: 1,
        d_char: '$' as i32,
        ..ObjectKind::default()
    }
}

pub fn test_race() -> PlayerRace {
    let mut record = PlayerRace {
        name: Some(c"TestRace".to_owned()),
        r_mhp: 10,
        r_exp: 110,
        b_age: 14,
        m_age: 6,
        base_hgt: 72,
        mod_hgt: 6,
        base_wgt: 150,
        mod_wgt: 20,
        infra: 40,
        ..PlayerRace::default()
    };
    record.r_adj[STAT_STR as usize] = 2;
    record.r_adj[STAT_DEX as usize] = 1;
    record.r_adj[STAT_CON as usize] = 3;
    record.r_adj[STAT_INT as usize] = -1;
    record.r_adj[STAT_WIS as usize] = -2;
    record.r_skills[SKILL_DEVICE] = 5;
    record.r_skills[SKILL_SAVE] = 10;
    record.r_skills[SKILL_STEALTH] = -5;
    record.r_skills[SKILL_SEARCH] = -10;
    record
}

pub fn start_torch() -> StartItem {
    StartItem {
        tval: TV_LIGHT,
        sval: 1,
        min: 3,
        max: 5,
        ..StartItem::default()
    }
}

pub fn start_longsword() -> StartItem {
    StartItem {
        tval: TV_SWORD,
        sval: 8,
        min: 1,
        max: 1,
        next: Some(StartItemId(1)),
        ..StartItem::default()
    }
}

pub fn test_realm() -> MagicRealm {
    MagicRealm {
        name: Some(c"realm".to_owned()),
        stat: 1,
        verb: Some(c"spell_verb".to_owned()),
        spell_noun: Some(c"spell_noun".to_owned()),
        book_noun: Some(c"spell_book".to_owned()),
        ..MagicRealm::default()
    }
}

pub fn test_book() -> ClassBook {
    ClassBook {
        tval: 10,
        sval: 4,
        num_spells: 8,
        realm: Some(MagicRealmId(0)),
        ..ClassBook::default()
    }
}

pub fn test_class() -> PlayerClass {
    let mut record = PlayerClass {
        name: Some(c"TestClass".to_owned()),
        title: std::array::from_fn(|index| {
            Some(CString::new(format!("TestTitle{index}")).unwrap())
        }),
        c_mhp: 9,
        c_exp: 0,
        max_attacks: 6,
        min_weight: 30,
        att_multiply: 5,
        start_items: Some(StartItemId(0)),
        magic: ClassMagic {
            spell_first: 1,
            spell_weight: 300,
            num_books: 1,
            books: vec![test_book()],
            total_spells: 8,
        },
        ..PlayerClass::default()
    };
    record.c_adj[STAT_STR as usize] = 1;
    record.c_adj[STAT_DEX as usize] = 2;
    record.c_adj[STAT_CON as usize] = -1;
    record.c_adj[STAT_INT as usize] = -2;
    record.c_adj[STAT_WIS as usize] = 3;
    for (index, value) in [
        (SKILL_DISARM_PHYS, 25),
        (SKILL_DISARM_MAGIC, 25),
        (SKILL_DEVICE, 18),
        (SKILL_SAVE, 18),
        (SKILL_SEARCH, 14),
        (SKILL_STEALTH, 1),
        (SKILL_TO_HIT_MELEE, 70),
        (SKILL_TO_HIT_BOW, 55),
        (SKILL_TO_HIT_THROW, 55),
        (SKILL_DIGGING, 0),
    ] {
        record.c_skills[index] = value;
    }
    for (index, value) in [
        (SKILL_DISARM_PHYS, 10),
        (SKILL_DISARM_MAGIC, 10),
        (SKILL_DEVICE, 7),
        (SKILL_SAVE, 10),
        (SKILL_SEARCH, 0),
        (SKILL_STEALTH, 0),
        (SKILL_TO_HIT_MELEE, 45),
        (SKILL_TO_HIT_BOW, 45),
        (SKILL_TO_HIT_THROW, 45),
        (SKILL_DIGGING, 0),
    ] {
        record.x_skills[index] = value;
    }
    record
}

pub fn test_rb_info() -> MonsterBase {
    MonsterBase {
        name: Some(c"townsfolk".to_owned()),
        text: Some(c"Townsfolk".to_owned()),
        d_char: 116,
        ..MonsterBase::default()
    }
}

pub fn test_blow_message() -> BlowMessage {
    BlowMessage {
        act_msg: Some(c"hits {target}".to_owned()),
        ..BlowMessage::default()
    }
}

pub fn test_blow_method() -> BlowMethod {
    BlowMethod {
        name: Some(c"HIT".to_owned()),
        cut: true,
        stun: true,
        miss: false,
        phys: false,
        msgt: 34,
        messages: Some(BlowMessageId(0)),
        num_messages: 1,
        desc: Some(c"hit".to_owned()),
        ..BlowMethod::default()
    }
}

fn blow_effect(name: &str, power: i32, eval: i32, desc: &str) -> BlowEffect {
    BlowEffect {
        name: Some(CString::new(name).expect("fixture name contains no NUL")),
        power,
        eval,
        desc: Some(CString::new(desc).expect("fixture description contains no NUL")),
        ..BlowEffect::default()
    }
}

pub fn test_blow_effect_hurt() -> BlowEffect {
    blow_effect("HURT", 40, 0, "attack")
}

pub fn test_blow_effect_poison() -> BlowEffect {
    blow_effect("POISON", 20, 10, "poison")
}

pub fn test_blow_effect_acid() -> BlowEffect {
    blow_effect("ACID", 20, 20, "shoot acid")
}

pub fn test_blow_effect_elec() -> BlowEffect {
    blow_effect("ELEC", 40, 10, "electrify")
}

pub fn test_blow_effect_fire() -> BlowEffect {
    blow_effect("FIRE", 40, 10, "burn")
}

pub fn test_blow_effect_cold() -> BlowEffect {
    blow_effect("COLD", 40, 10, "freeze")
}

pub fn test_blow_effect_blind() -> BlowEffect {
    blow_effect("BLIND", 0, 20, "blind")
}

pub fn test_blows() -> [MonsterBlow; 4] {
    let mut blows: [MonsterBlow; 4] = Default::default();
    blows[0].method = Some(BlowMethodId(0));
    blows[0].effect = Some(angband::mon::types::BlowEffectId(0));
    blows[0].dice = RandomValue {
        base: 0,
        dice: 3,
        sides: 1,
        m_bonus: 0,
    };
    blows[0].times_seen = 1;
    blows
}

pub fn test_blows_known() -> [bool; 4] {
    [true, false, false, false]
}

pub fn test_r_human() -> MonsterRace {
    MonsterRace {
        ridx: 0,
        name: Some(c"Human".to_owned()),
        text: Some(c"A random test human.".to_owned()),
        base: Some(MonsterBaseId(0)),
        avg_hp: 10,
        ac: 12,
        hearing: 20,
        smell: 20,
        speed: 110,
        mexp: 50,
        blow: test_blows().to_vec(),
        level: 1,
        rarity: 1,
        d_char: 't' as i32,
        max_num: 100,
        ..MonsterRace::default()
    }
}

pub fn test_lore() -> MonsterLore {
    MonsterLore {
        ridx: 0,
        sights: 1,
        tkills: 5,
        wake: 1,
        ignore: 4,
        blows: test_blows().to_vec(),
        blow_known: test_blows_known().to_vec(),
        ..MonsterLore::default()
    }
}

pub fn test_z_info() -> AngbandConstants {
    AngbandConstants {
        store_max: 2,
        trap_max: 2,
        k_max: 2,
        a_max: 2,
        e_max: 2,
        r_max: 2,
        mp_max: 2,
        s_max: 2,
        pit_max: 2,
        act_max: 2,
        level_monster_max: 2,
        ..AngbandConstants::default()
    }
}

pub fn test_slot_light() -> EquipSlot {
    EquipSlot {
        r#type: 5,
        name: Some(c"light".to_owned()),
        ..EquipSlot::default()
    }
}

pub fn test_quest() -> Quest {
    Quest {
        index: 0,
        name: Some(c"Test".to_owned()),
        level: 1,
        race: Some(angband::types::misc::MonsterRaceId(0)),
        max_num: 4,
        ..Quest::default()
    }
}

pub fn test_player_body() -> PlayerBody {
    PlayerBody {
        name: Some(c"Humanoid".to_owned()),
        count: 12,
        ..PlayerBody::default()
    }
}

pub fn test_player_upkeep() -> PlayerUpkeep {
    PlayerUpkeep {
        playing: true,
        ..PlayerUpkeep::default()
    }
}

pub fn test_player_knowledge() -> Object {
    Object::default()
}

pub fn test_player_shape() -> PlayerShape {
    PlayerShape {
        name: Some(c"normal".to_owned()),
        ..PlayerShape::default()
    }
}

pub fn test_player() -> Player {
    let mut player = Player {
        race: Some(PlayerRaceId(0)),
        r#class: Some(PlayerClassId(0)),
        grid: Loc { x: 1, y: 1 },
        hitdie: 10,
        expfact: 100,
        age: 12,
        ht: 40,
        wt: 80,
        au: 500,
        max_depth: 10,
        depth: 6,
        max_lev: 3,
        lev: 3,
        max_exp: 100,
        exp: 80,
        mhp: 20,
        chp: 14,
        msp: 12,
        csp: 11,
        timed: test_timed().to_vec(),
        energy: 100,
        history: Some(c"no history".to_owned()),
        player_hp: std::array::from_fn(|index| ((index + 1) * 5) as i16),
        obj_k: Some(Box::new(test_player_knowledge())),
        upkeep: Box::new(test_player_upkeep()),
        ..Player::default()
    };
    for (index, value) in [14, 8, 10, 12, 14].into_iter().enumerate() {
        player.stat_max[index] = value;
    }
    for (index, value) in [14, 8, 10, 11, 14].into_iter().enumerate() {
        player.stat_cur[index] = value;
    }
    player
}

pub fn test_cave() -> Chunk {
    Chunk {
        name: text("Test"),
        turn: 1,
        depth: 1,
        feeling: 0,
        obj_rating: 0,
        mon_rating: 0,
        good_item: false,
        height: 2,
        width: 2,
        feeling_squares: 0,
        feat_count: Vec::new(),
        squares: Vec::new(),
        noise: Heatmap::default(),
        scent: Heatmap::default(),
        decoy: Loc::default(),
        objects: Vec::new(),
        obj_max: 0,
        monsters: Vec::new(),
        mon_max: 1,
        mon_cnt: 0,
        mon_current: -1,
        num_repro: 0,
        monster_groups: Vec::new(),
        join: None,
    }
}

fn test_projection(index: i32, name: &str, color: i32) -> Projection {
    let name = CString::new(name).expect("projection fixture name contains no NUL");
    Projection {
        index,
        name: Some(name.clone()),
        r#type: Some(c"element".to_owned()),
        desc: Some(name.clone()),
        player_desc: Some(name.clone()),
        blind_desc: Some(name),
        numerator: 1,
        denominator: random(3),
        divisor: 3,
        damage_cap: 1600,
        obvious: true,
        color,
        ..Projection::default()
    }
}

pub fn test_projections() -> [Projection; 4] {
    [
        test_projection(0, "acid", 2),
        test_projection(1, "electricity", 6),
        test_projection(2, "fire", 4),
        test_projection(3, "cold", 1),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture_values_match_the_c_nonzero_initializers() {
        assert_eq!(test_timed(), [0; 53]);
        assert_eq!(test_longsword().dd, 4);
        assert_eq!(test_torch().modifiers[OBJ_MOD_LIGHT as usize].base, 1);
        assert_eq!(test_lantern().el_info[ELEM_FIRE as usize].flags, 4);
        assert_eq!(test_class().title[9].as_deref(), Some(c"TestTitle9"));
        assert_eq!(test_class().c_skills[SKILL_TO_HIT_MELEE], 70);
        assert_eq!(test_race().r_adj[STAT_STR as usize], 2);
        assert_eq!(test_r_human().blow[0].dice.dice, 3);
        assert_eq!(test_player().player_hp[49], 250);
        assert_eq!(test_player().stat_cur[STAT_DEX as usize], 11);
        assert_eq!(test_cave().mon_current, -1);
        assert_eq!(test_projections()[3].denominator.base, 3);
    }

    #[test]
    fn fixture_links_are_explicit_and_c_nulls_remain_absent() {
        assert_eq!(test_longsword().base, Some(ObjectBaseId(SWORD_BASE)));
        assert_eq!(start_longsword().next, Some(StartItemId(1)));
        assert_eq!(start_torch().next, None);
        assert_eq!(*test_player().upkeep, test_player_upkeep());
        assert_eq!(test_player().gear, None);
        assert_eq!(test_player_knowledge().known, None);
        assert_eq!(test_projections()[0].next, None);
    }
}
