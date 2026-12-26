//! Synthetic states for comparison with the pinned C bonus calculator.

use angband::base::bitflag::flag_on;
use angband::data::player_timed::TimedFoodThresholds;
use angband::game::world::is_daytime;
use angband::list::elements::{ELEM_ACID, ELEM_COLD, ELEM_FIRE, ELEM_POIS};
use angband::list::equip_slots::{
    EQUIP_BODY_ARMOR, EQUIP_BOW, EQUIP_LIGHT, EQUIP_RING, EQUIP_WEAPON,
};
use angband::list::kind_flags::KF_SHOOTS_ARROWS;
use angband::list::object_flags::{
    OF_AFRAID, OF_DIG_3, OF_FREE_ACT, OF_LIGHT_2, OF_LIGHT_3, OF_PROT_CONF, OF_SEE_INVIS,
    OF_TELEPATHY,
};
use angband::list::object_modifiers::{
    OBJ_MOD_BLOWS, OBJ_MOD_CON, OBJ_MOD_DAM_RED, OBJ_MOD_LIGHT, OBJ_MOD_MIGHT, OBJ_MOD_MOVES,
    OBJ_MOD_SEARCH, OBJ_MOD_SHOTS, OBJ_MOD_SPEED, OBJ_MOD_STR, OBJ_MOD_TUNNEL, OBJ_MOD_WIS,
};
use angband::list::player_flags::{PF_BLESS_WEAPON, PF_EVIL, PF_FAST_SHOT, PF_UNLIGHT};
use angband::list::player_timed::{
    TMD_AFRAID, TMD_BLESSED, TMD_BLOODLUST, TMD_CONFUSED, TMD_COUNT, TMD_FAST, TMD_FASTCAST,
    TMD_FOOD, TMD_HERO, TMD_OPP_ACID, TMD_POISONED, TMD_SHERO, TMD_STEALTH, TMD_STONESKIN,
    TMD_STUN,
};
use angband::list::stats::{STAT_DEX, STAT_INT, STAT_STR, STAT_WIS};
use angband::list::tvals::{TV_BOW, TV_DIGGING, TV_HAFTED, TV_LIGHT, TV_RING, TV_SOFT_ARMOR};
use angband::obj::types::{Curse, CurseData, Object, ObjectKind, KF_SIZE, OF_SIZE};
use angband::player::calcs::calc_bonuses;
use angband::player::types::{
    ClassBook, EquipSlot, EquipSlotId, MagicRealm, MagicRealmId, Player, PlayerBody, PlayerClass,
    PlayerClassId, PlayerRace, PlayerRaceId, PlayerShape, PlayerShapeId, PlayerState,
    TimedEffectData, TimedGrade, TimedGradeId, PF_SIZE,
};
use angband::types::misc::{ObjectId, ObjectKindId};
use angband::types::state::{GameData, GameState};

fn fixture() -> (GameData, Player) {
    let mut data = GameData::default();
    data.constants.day_length = 20;
    data.constants.curse_max = 2;

    let mut race = PlayerRace {
        infra: 2,
        r_adj: [1, 0, 0, 0, 0],
        r_skills: [13, 17, 26, 19, 11, 3, 21, 17, 15, 2],
        ..PlayerRace::default()
    };
    race.el_info[ELEM_ACID as usize].res_level = -1;
    flag_on(&mut race.flags, OF_SIZE, OF_PROT_CONF);
    data.player_races.push(race);
    let mut class = PlayerClass {
        max_attacks: 5,
        min_weight: 30,
        att_multiply: 4,
        c_adj: [0, 1, 0, 0, 0],
        c_skills: [4, 3, 11, 8, 4, 2, 12, 9, 6, 3],
        x_skills: [3, 2, 4, 3, 2, 1, 4, 3, 2, 1],
        ..PlayerClass::default()
    };
    flag_on(&mut class.pflags, PF_SIZE, PF_FAST_SHOT);
    flag_on(&mut class.pflags, PF_SIZE, PF_BLESS_WEAPON);
    class.magic.total_spells = 1;
    class.magic.spell_first = 5;
    class.magic.spell_weight = 70;
    class.magic.num_books = 3;
    class.magic.books = [0, 1, 0]
        .into_iter()
        .map(|realm| ClassBook {
            realm: Some(MagicRealmId(realm)),
            ..ClassBook::default()
        })
        .collect();
    data.classes.records.push(class);
    data.realms = vec![
        MagicRealm {
            name: Some(c"first".to_owned()),
            stat: STAT_INT,
            ..MagicRealm::default()
        },
        MagicRealm {
            name: Some(c"second".to_owned()),
            stat: STAT_WIS,
            ..MagicRealm::default()
        },
    ];

    let mut shape = PlayerShape {
        to_a: -2,
        to_h: 1,
        to_d: 3,
        ..PlayerShape::default()
    };
    shape.skills[5] = 5;
    shape.modifiers[OBJ_MOD_STR as usize] = 1;
    shape.modifiers[OBJ_MOD_SPEED as usize] = 2;
    shape.modifiers[OBJ_MOD_DAM_RED as usize] = 3;
    shape.modifiers[OBJ_MOD_MOVES as usize] = 1;
    shape.el_info[ELEM_FIRE as usize].res_level = -1;
    flag_on(&mut shape.flags, OF_SIZE, OF_FREE_ACT);
    flag_on(&mut shape.pflags, PF_SIZE, PF_UNLIGHT);
    flag_on(&mut shape.pflags, PF_SIZE, PF_EVIL);
    data.shapes.records.push(shape);

    let mut bow_kind = ObjectKind::default();
    flag_on(&mut bow_kind.kind_flags, KF_SIZE, KF_SHOOTS_ARROWS);
    data.object_kinds.records.push(bow_kind);
    data.bodies.slots.push(EquipSlot::default());
    for (index, (name, category)) in [
        (c"weapon", EQUIP_WEAPON),
        (c"shooting", EQUIP_BOW),
        (c"ring", EQUIP_RING),
        (c"armor", EQUIP_BODY_ARMOR),
        (c"light", EQUIP_LIGHT),
    ]
    .into_iter()
    .enumerate()
    {
        data.bodies.slots.push(EquipSlot {
            r#type: category as u16,
            name: Some(name.to_owned()),
            obj: Some(ObjectId(index as u16)),
            ..EquipSlot::default()
        });
    }

    let mut ring = Object {
        tval: TV_RING as u8,
        known: Some(ObjectId(2)),
        to_h: 9,
        to_d: 2,
        to_a: 4,
        curses: vec![
            CurseData::default(),
            CurseData {
                power: 20,
                timeout: 0,
            },
        ],
        ..Object::default()
    };
    ring.modifiers[OBJ_MOD_STR as usize] = 2;
    ring.modifiers[OBJ_MOD_WIS as usize] = 1;
    ring.modifiers[OBJ_MOD_SEARCH as usize] = 3;
    ring.modifiers[OBJ_MOD_DAM_RED as usize] = 1;
    ring.modifiers[OBJ_MOD_SPEED as usize] = 1;
    ring.modifiers[OBJ_MOD_MIGHT as usize] = 1;
    ring.modifiers[OBJ_MOD_SHOTS as usize] = 4;
    ring.modifiers[OBJ_MOD_LIGHT as usize] = 1;
    ring.el_info[ELEM_COLD as usize].res_level = 1;
    flag_on(&mut ring.flags, OF_SIZE, OF_SEE_INVIS);
    flag_on(&mut ring.flags, OF_SIZE, OF_TELEPATHY);
    let mut ring_known = Object {
        to_d: 1,
        ..Object::default()
    };
    flag_on(&mut ring_known.flags, OF_SIZE, OF_SEE_INVIS);

    let mut curse = Object {
        known: Some(ObjectId(1)),
        to_a: -1,
        to_h: -8,
        to_d: -3,
        ..Object::default()
    };
    curse.el_info[ELEM_COLD as usize].res_level = -1;
    curse.el_info[ELEM_POIS as usize].res_level = 1;
    curse.modifiers[OBJ_MOD_CON as usize] = -2;
    curse.modifiers[OBJ_MOD_TUNNEL as usize] = -1;
    data.curses.records = vec![
        Curse::default(),
        Curse {
            obj: Some(ObjectId(0)),
            ..Curse::default()
        },
    ];
    data.curses.objects = vec![
        curse,
        Object {
            to_h: 1,
            ..Object::default()
        },
    ];

    let mut weapon = Object {
        tval: TV_HAFTED as u8,
        weight: 85,
        known: Some(ObjectId(4)),
        ..Object::default()
    };
    weapon.modifiers[OBJ_MOD_BLOWS as usize] = 1;
    let bow = Object {
        tval: TV_BOW as u8,
        pval: 3,
        weight: 90,
        kind: Some(ObjectKindId(0)),
        known: Some(ObjectId(3)),
        ..Object::default()
    };
    let mut armor = Object {
        tval: TV_SOFT_ARMOR as u8,
        weight: 150,
        ac: 12,
        to_a: 5,
        known: Some(ObjectId(1)),
        ..Object::default()
    };
    armor.el_info[ELEM_ACID as usize].res_level = 1;
    let mut light = Object {
        tval: TV_LIGHT as u8,
        timeout: 10,
        known: Some(ObjectId(0)),
        ..Object::default()
    };
    light.modifiers[OBJ_MOD_LIGHT as usize] = 2;
    flag_on(&mut light.flags, OF_SIZE, OF_LIGHT_2);
    flag_on(&mut light.flags, OF_SIZE, OF_LIGHT_3);
    let mut knowledge = Object::default();
    knowledge.modifiers.fill(1);
    knowledge.modifiers[OBJ_MOD_SPEED as usize] = 0;

    data.timed_effects.records = vec![
        TimedEffectData {
            temp_resist: -1,
            ..TimedEffectData::default()
        };
        TMD_COUNT
    ];
    data.timed_effects.records[TMD_OPP_ACID as usize].temp_resist = ELEM_ACID;
    data.timed_effects.records[TMD_AFRAID as usize].oflag_dup = OF_AFRAID;
    data.timed_effects.food = TimedFoodThresholds {
        hungry: 1000,
        full: 3000,
        max: 4000,
        ..TimedFoodThresholds::default()
    };
    data.timed_effects.grades = vec![
        TimedGrade {
            name: Some(c"Hungry".to_owned()),
            max: 1000,
            next: Some(TimedGradeId(1)),
            ..TimedGrade::default()
        },
        TimedGrade {
            name: Some(c"Fed".to_owned()),
            max: 3000,
            next: Some(TimedGradeId(2)),
            ..TimedGrade::default()
        },
        TimedGrade {
            name: Some(c"Full".to_owned()),
            max: 4000,
            ..TimedGrade::default()
        },
        TimedGrade {
            name: Some(c"Stun".to_owned()),
            max: 50,
            next: Some(TimedGradeId(4)),
            ..TimedGrade::default()
        },
        TimedGrade {
            name: Some(c"Heavy Stun".to_owned()),
            max: 100,
            ..TimedGrade::default()
        },
    ];
    data.timed_effects.records[TMD_FOOD as usize].grade = Some(TimedGradeId(0));
    data.timed_effects.records[TMD_STUN as usize].grade = Some(TimedGradeId(3));

    let mut p = Player {
        race: Some(PlayerRaceId(0)),
        r#class: Some(PlayerClassId(0)),
        shape: Some(PlayerShapeId(0)),
        lev: 24,
        depth: 3,
        stat_cur: [18, 13, 16, 17, 10],
        stat_max: [28, 14, 18, 18, 12],
        msp: 100,
        csp: 90,
        csp_frac: 73,
        timed: vec![0; TMD_COUNT],
        body: PlayerBody {
            count: 5,
            slots: Some(EquipSlotId(1)),
            ..PlayerBody::default()
        },
        obj_k: Some(Box::new(knowledge)),
        gear_slots: vec![
            Some(weapon),
            Some(bow),
            Some(ring),
            Some(armor),
            Some(light),
        ],
        known_gear_slots: vec![
            Some(Object::default()),
            Some(Object {
                to_a: 5,
                ..Object::default()
            }),
            Some(ring_known),
            Some(Object::default()),
            Some(Object::default()),
        ],
        ..Player::default()
    };
    p.state.cur_light = 5;
    p.upkeep.total_weight = 1600;
    for (effect, duration) in [
        (TMD_FOOD, 3500),
        (TMD_STUN, 72),
        (TMD_FASTCAST, 8),
        (TMD_BLESSED, 9),
        (TMD_HERO, 16),
        (TMD_SHERO, 7),
        (TMD_FAST, 4),
        (TMD_STONESKIN, 5),
        (TMD_OPP_ACID, 4),
        (TMD_AFRAID, 3),
        (TMD_CONFUSED, 4),
        (TMD_POISONED, 1),
        (TMD_BLOODLUST, 27),
        (TMD_STEALTH, 4),
    ] {
        p.timed[effect as usize] = duration;
    }
    (data, p)
}

fn row(case: &str, section: &str, values: impl IntoIterator<Item = i32>) {
    print!("player-bonus {case}-{section}");
    for value in values {
        print!(" {value}");
    }
    println!();
}

fn report(case: &str, p: &Player, state: &PlayerState) {
    row(
        case,
        "combat",
        [
            state.ac,
            state.to_a,
            state.to_h,
            state.to_d,
            state.dam_red,
            state.speed,
            state.num_blows,
            state.num_shots,
            state.num_moves,
            state.ammo_mult,
            state.ammo_tval,
            i32::from(state.heavy_wield),
            i32::from(state.heavy_shoot),
            i32::from(state.bless_wield),
        ],
    );
    row(
        case,
        "other",
        [
            state.see_infra,
            state.cur_light,
            i32::from(state.cumber_armor),
            i32::from(p.msp),
            i32::from(p.csp),
            i32::from(p.csp_frac),
            p.upkeep.update as i32,
            p.upkeep.redraw as i32,
            i32::from(p.timed[TMD_FASTCAST as usize]),
        ],
    );
    row(
        case,
        "stats",
        state
            .stat_add
            .into_iter()
            .chain(state.stat_ind)
            .chain(state.stat_use)
            .chain(state.stat_top),
    );
    row(case, "skills", state.skills);
    row(
        case,
        "elements",
        state
            .el_info
            .iter()
            .flat_map(|el| [i32::from(el.res_level), i32::from(el.flags)]),
    );
    row(
        case,
        "flags",
        state.flags.into_iter().chain(state.pflags).map(i32::from),
    );
}

#[test]
fn bonuses_follow_equipment_knowledge_timing_and_the_weapon_override() {
    for case in [
        "actual",
        "known",
        "day",
        "night",
        "town-probe",
        "override",
        "hungry",
        "heavy",
    ] {
        let (mut data, mut p) = fixture();
        let mut game = GameState {
            character_dungeon: true,
            ..GameState::default()
        };
        let mut state = PlayerState::default();
        let update = matches!(case, "day" | "night" | "heavy");
        if !update {
            state.stat_ind[STAT_STR as usize] = 3;
            state.stat_ind[STAT_DEX as usize] = -3;
        }
        let mut candidate = Object {
            tval: TV_DIGGING as u8,
            weight: 270,
            ..Object::default()
        };
        candidate.modifiers[OBJ_MOD_TUNNEL as usize] = 2;
        candidate.modifiers[OBJ_MOD_LIGHT as usize] = 2;
        candidate.modifiers[OBJ_MOD_BLOWS as usize] = 2;
        flag_on(&mut candidate.flags, OF_SIZE, OF_DIG_3);
        let candidate_known = Object::default();
        let weapon_override = (case == "override").then_some((&candidate, Some(&candidate_known)));
        match case {
            "day" | "night" | "town-probe" => {
                p.depth = 0;
                game.character_dungeon = false;
                game.turn = if case == "night" { 100 } else { 99 };
            }
            "hungry" => {
                data.classes.records[0].magic.total_spells = 0;
                p.timed[TMD_FOOD as usize] = 10;
                p.timed[TMD_STUN as usize] = 10;
            }
            "heavy" => {
                p.gear_slots[0].as_mut().unwrap().weight = 570;
                p.gear_slots[1].as_mut().unwrap().weight = 560;
                p.gear_slots[4].as_mut().unwrap().timeout = 0;
                data.shapes.records[0].modifiers[OBJ_MOD_SPEED as usize] = 300;
                p.timed[TMD_FOOD as usize] = 2000;
            }
            _ => (),
        }
        calc_bonuses(
            &data,
            &game,
            weapon_override,
            &mut p,
            &mut state,
            matches!(case, "known" | "override"),
            update,
        );
        report(case, &p, &state);
        assert_eq!(p.timed[TMD_FASTCAST as usize], if update { 0 } else { 8 });
        assert_eq!(
            state.cur_light,
            match case {
                "day" | "heavy" => 0,
                "override" => 4,
                _ => 3,
            }
        );
        if case == "hungry" {
            assert_eq!((p.msp, p.csp, p.csp_frac), (0, 0, 0));
        } else if update {
            assert!(state.cumber_armor);
            assert!(p.msp > 0 && p.msp < 90);
            assert_eq!((p.csp, p.csp_frac), (p.msp, 0));
        } else {
            assert_eq!((p.msp, p.csp, p.csp_frac), (100, 90, 73));
        }
        if case == "override" {
            assert_eq!(p.gear_object(ObjectId(0)).unwrap().tval, TV_HAFTED as u8);
            assert_eq!(data.bodies.slots[1].obj, Some(ObjectId(0)));
        }
        if case == "heavy" {
            assert!(state.heavy_shoot && state.heavy_wield);
            assert_eq!(
                (state.speed, state.num_blows, state.num_shots),
                (199, 100, 10)
            );
        }
    }
}

#[test]
fn daylight_repeats_on_the_loaded_clock() {
    let (data, _) = fixture();
    let results = [0, 99, 100, 199, 200, 299, 300].map(|turn| {
        i32::from(is_daytime(
            &data,
            &GameState {
                turn,
                ..GameState::default()
            },
        ))
    });
    row("clock", "day", results);
    assert_eq!(results, [1, 1, 0, 0, 1, 1, 0]);
}
