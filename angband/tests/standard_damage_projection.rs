//! Synthetic checks for standard damage and the pinned C projection.

use angband::base::bitflag::flag_on;
use angband::cave::cave_new;
use angband::list::equip_slots::{EQUIP_BODY_ARMOR, EQUIP_BOW, EQUIP_RING, EQUIP_WEAPON};
use angband::list::kind_flags::KF_SHOOTS_ARROWS;
use angband::list::mon_race_flags::{RF_ANIMAL, RF_EVIL, RF_UNDEAD};
use angband::list::object_modifiers::OBJ_MOD_BLOWS;
use angband::list::player_timed::{TMD_ATT_FIRE, TMD_COUNT};
use angband::list::tvals::{TV_ARROW, TV_BOW, TV_RING, TV_SOFT_ARMOR, TV_SWORD};
use angband::obj::info::obj_known_damage;
use angband::obj::types::{
    Brand, DetachedObject, Object, ObjectKind, ObjectLocation, Slay, KF_SIZE,
};
use angband::player::types::{
    EquipSlot, EquipSlotId, Player, PlayerBody, PlayerClass, PlayerClassId, PlayerRace,
    PlayerRaceId, PlayerState, TimedEffectData, SKILL_TO_HIT_BOW, SKILL_TO_HIT_MELEE,
    SKILL_TO_HIT_THROW,
};
use angband::types::misc::{
    AngbandConstants, CriticalLevel, ObjectContainer, ObjectId, ObjectKindId, ObjectRef,
};
use angband::types::state::{GameData, GameState};
use angband::types::store::{Store, StoreId};

const PROPERTY_COUNT: usize = 5;
const UNTOUCHED: i32 = -777;

fn properties(selected: &[usize]) -> Vec<bool> {
    (0..PROPERTY_COUNT)
        .map(|index| selected.contains(&index))
        .collect()
}

fn constants() -> AngbandConstants {
    AngbandConstants {
        brand_max: PROPERTY_COUNT as u8,
        slay_max: PROPERTY_COUNT as u8,
        day_length: 20,
        m_crit_chance_weight_scl: 1,
        m_crit_chance_toh_scl: 3,
        m_crit_chance_level_scl: 4,
        m_crit_chance_toh_skill_scl: 1,
        m_crit_chance_offset: 11,
        m_crit_chance_range: 1_000,
        m_crit_power_weight_scl: 1,
        m_crit_power_random: 31,
        m_crit_level_head: Some(Box::new(CriticalLevel {
            cutoff: 70,
            mult: 2,
            add: 2,
            next: Some(Box::new(CriticalLevel {
                mult: 3,
                add: 4,
                ..CriticalLevel::default()
            })),
            ..CriticalLevel::default()
        })),
        r_crit_chance_weight_scl: 2,
        r_crit_chance_toh_scl: 3,
        r_crit_chance_level_scl: 4,
        r_crit_chance_launched_toh_skill_scl: 2,
        r_crit_chance_thrown_toh_skill_scl: 1,
        r_crit_chance_offset: 9,
        r_crit_chance_range: 1_000,
        r_crit_power_weight_scl: 1,
        r_crit_power_random: 15,
        r_crit_level_head: Some(Box::new(CriticalLevel {
            cutoff: 20,
            mult: 2,
            add: 1,
            next: Some(Box::new(CriticalLevel {
                mult: 3,
                add: 3,
                ..CriticalLevel::default()
            })),
            ..CriticalLevel::default()
        })),
        ..AngbandConstants::default()
    }
}

fn fixture() -> (GameData, Player) {
    let mut data = GameData {
        constants: constants(),
        ..GameData::default()
    };
    let mut race = PlayerRace::default();
    race.r_skills[SKILL_TO_HIT_MELEE] = 8;
    data.player_races.push(race);
    let mut class = PlayerClass {
        min_weight: 30,
        att_multiply: 4,
        max_attacks: 5,
        ..PlayerClass::default()
    };
    class.c_skills[SKILL_TO_HIT_MELEE] = 23;
    data.classes.records.push(class);
    let mut bow_kind = ObjectKind::default();
    flag_on(&mut bow_kind.kind_flags, KF_SIZE, KF_SHOOTS_ARROWS);
    data.object_kinds.records.push(bow_kind);

    data.brands.push(Brand::default());
    for (name, multiplier) in [(c"pair", 2), (c"pair", 4), (c"other", 3), (c"timed", 5)] {
        data.brands.push(Brand {
            name: Some(name.into()),
            multiplier,
            ..Brand::default()
        });
    }
    data.slays.push(Slay::default());
    for (race_flag, multiplier) in [(RF_ANIMAL, 2), (RF_ANIMAL, 4), (RF_EVIL, 3), (RF_UNDEAD, 5)] {
        data.slays.push(Slay {
            race_flag,
            multiplier,
            ..Slay::default()
        });
    }
    data.timed_effects
        .records
        .resize_with(TMD_COUNT, TimedEffectData::default);
    data.timed_effects.records[TMD_ATT_FIRE as usize].temp_brand = 4;
    data.timed_effects.records[TMD_ATT_FIRE as usize].temp_slay = 4;

    // Keep an unrelated slot ahead of the player's body.
    data.bodies.slots.push(EquipSlot::default());
    for (index, (name, category)) in [
        (c"weapon", EQUIP_WEAPON),
        (c"shooting", EQUIP_BOW),
        (c"ring", EQUIP_RING),
        (c"armor", EQUIP_BODY_ARMOR),
    ]
    .into_iter()
    .enumerate()
    {
        data.bodies.slots.push(EquipSlot {
            name: Some(name.into()),
            r#type: category as u16,
            obj: Some(ObjectId(index as u16)),
            ..EquipSlot::default()
        });
    }
    let mut player = Player {
        race: Some(PlayerRaceId(0)),
        r#class: Some(PlayerClassId(0)),
        body: PlayerBody {
            slots: Some(EquipSlotId(1)),
            count: 4,
            ..PlayerBody::default()
        },
        obj_k: Some(Box::new(Object::default())),
        lev: 18,
        depth: 1,
        stat_cur: [18, 13, 16, 17, 10],
        stat_max: [18, 13, 16, 17, 10],
        msp: 17,
        csp: 13,
        csp_frac: 44,
        state: PlayerState {
            to_h: 13,
            to_d: 80,
            num_blows: 900,
            num_shots: 17,
            ammo_tval: TV_ARROW,
            ammo_mult: 3,
            ..PlayerState::default()
        },
        timed: vec![0; TMD_COUNT],
        gear_slots: vec![
            Some(Object {
                tval: TV_SWORD as u8,
                weight: 150,
                to_d: 9,
                known: Some(ObjectId(3)),
                ..Object::default()
            }),
            Some(Object {
                tval: TV_BOW as u8,
                kind: Some(ObjectKindId(0)),
                weight: 25,
                pval: 4,
                to_d: 11,
                known: Some(ObjectId(2)),
                ..Object::default()
            }),
            Some(Object {
                tval: TV_RING as u8,
                to_h: 2,
                to_d: 4,
                known: Some(ObjectId(1)),
                ..Object::default()
            }),
            Some(Object {
                tval: TV_SOFT_ARMOR as u8,
                to_h: 3,
                to_d: 2,
                known: Some(ObjectId(0)),
                ..Object::default()
            }),
        ],
        known_gear_slots: vec![
            Some(Object {
                to_h: 1,
                to_d: 1,
                ..Object::default()
            }),
            Some(Object {
                to_h: 1,
                to_d: 1,
                ..Object::default()
            }),
            Some(Object {
                to_d: 3,
                brands: properties(&[2]),
                slays: properties(&[2]),
                ..Object::default()
            }),
            Some(Object {
                to_d: 2,
                ..Object::default()
            }),
        ],
        ..Player::default()
    };
    player.state.skills[SKILL_TO_HIT_MELEE] = 38;
    player.state.skills[SKILL_TO_HIT_BOW] = 27;
    player.state.skills[SKILL_TO_HIT_THROW] = 23;
    player.obj_k.as_mut().unwrap().modifiers[OBJ_MOD_BLOWS as usize] = 1;
    (data, player)
}

#[test]
fn standard_projection_reports_effective_properties_and_rounding() {
    for case in [
        "melee",
        "melee-listed",
        "presence-only",
        "temporary-only",
        "launched",
        "thrown",
        "round-below",
        "round-half",
        "round-above",
        "unknown-dice",
    ] {
        let (mut data, mut player) = fixture();
        let game = GameState::default();
        let initial_state = player.state.clone();
        let use_ammo = matches!(
            case,
            "launched" | "thrown" | "round-below" | "round-half" | "round-above"
        );
        let throw = use_ammo && case != "launched";
        let real_tval = if use_ammo { TV_ARROW } else { TV_SWORD } as u8;
        let mut real = Object {
            tval: real_tval,
            weight: if use_ammo { 25 } else { 40 },
            to_h: 9,
            to_d: 15,
            ..Object::default()
        };
        if !use_ammo {
            real.modifiers[OBJ_MOD_BLOWS as usize] = 1;
        }
        let mut known = Object {
            tval: real_tval,
            dd: 3,
            ds: 6,
            to_h: 2,
            to_d: 4,
            brands: properties(&[1]),
            slays: properties(&[1]),
            ..Object::default()
        };
        if matches!(case, "melee" | "melee-listed") {
            for (known_id, property_id) in [(1, 2), (0, 3)] {
                let off_weapon = player.known_gear_slots[known_id].as_mut().unwrap();
                off_weapon.brands = properties(&[property_id]);
                off_weapon.slays = properties(&[property_id]);
            }
            player.timed[TMD_ATT_FIRE as usize] = 1;
        }
        if matches!(case, "presence-only" | "temporary-only") {
            known.brands.clear();
            known.slays.clear();
            if case == "presence-only" {
                player.known_gear_slots[1].as_mut().unwrap().brands = properties(&[]);
            } else {
                player.timed[TMD_ATT_FIRE as usize] = 1;
            }
        }
        if case.starts_with("round-") {
            real.weight = 5;
            known.dd = 1;
            known.ds = 4;
            known.to_d = 0;
            data.constants.r_crit_chance_weight_scl = 0;
            data.constants.r_crit_chance_toh_scl = 0;
            data.constants.r_crit_chance_level_scl = 0;
            data.constants.r_crit_chance_thrown_toh_skill_scl = 0;
            data.constants.r_crit_chance_offset = match case {
                "round-below" => 49,
                "round-half" => 50,
                _ => 51,
            };
            data.constants.r_crit_power_random = 1;
            data.constants.r_crit_level_head = Some(Box::new(CriticalLevel {
                mult: 1,
                add: 1,
                ..CriticalLevel::default()
            }));
        }
        if case == "unknown-dice" {
            known.dd = 0;
        }
        let mut detached;
        let obj = if case == "melee-listed" {
            real.known = Some(ObjectId(4));
            player.gear_slots.push(Some(real));
            player.known_gear_slots.push(Some(known));
            ObjectLocation::Listed(ObjectRef {
                container: ObjectContainer::Gear,
                id: ObjectId(4),
            })
        } else {
            detached = Some(DetachedObject {
                real,
                known: Some(known),
            });
            ObjectLocation::Detached(&mut detached)
        };

        let mut normal = UNTOUCHED;
        let (mut brands, mut slays) = ([UNTOUCHED; PROPERTY_COUNT], [UNTOUCHED; PROPERTY_COUNT]);
        let mut off_weapon = true;
        let has = obj_known_damage(
            &data,
            &game,
            &mut player,
            obj,
            &mut normal,
            &mut brands,
            &mut slays,
            &mut off_weapon,
            throw,
        );
        assert_eq!(player.state, initial_state, "{case}");
        assert_eq!(data.bodies.slots[1].obj, Some(ObjectId(0)), "{case}");
        assert_eq!(player.gear_object(ObjectId(0)).unwrap().to_d, 9, "{case}");
        assert_eq!((player.msp, player.csp, player.csp_frac), (0, 0, 0));
        assert_eq!((brands[0], slays[0]), (UNTOUCHED, UNTOUCHED));
        match case {
            "unknown-dice" => assert_eq!(
                (has, off_weapon, normal, brands, slays),
                (
                    false,
                    true,
                    UNTOUCHED,
                    [UNTOUCHED; PROPERTY_COUNT],
                    [UNTOUCHED; PROPERTY_COUNT]
                )
            ),
            "presence-only" => assert_eq!(
                (has, off_weapon, brands, slays),
                (
                    false,
                    true,
                    [UNTOUCHED; PROPERTY_COUNT],
                    [UNTOUCHED; PROPERTY_COUNT]
                )
            ),
            "round-below" => assert_eq!((normal, brands[1], slays[1]), (50, 150, 150)),
            "round-half" => assert_eq!((normal, brands[1], slays[1]), (50, 150, 151)),
            "round-above" => assert_eq!((normal, brands[1], slays[1]), (51, 151, 151)),
            _ => (),
        }
        print!(
            "damage-case {case} {} {} {normal}",
            u8::from(has),
            u8::from(off_weapon)
        );
        for value in brands.into_iter().chain(slays) {
            print!(" {value}");
        }
        println!(" {} {} {}", player.msp, player.csp, player.csp_frac);
    }
}

#[test]
fn floor_and_stock_use_their_own_linked_known_slot() {
    let (mut data, mut player) = fixture();
    data.constants.r_crit_level_head = None;
    let mut game = GameState::default();
    let cave = cave_new(&data, &mut game, 1, 1).unwrap();
    let remembered = cave_new(&data, &mut game, 1, 1).unwrap();
    game.cave = Some(cave);
    player.cave = Some(remembered);
    let real = || Object {
        tval: TV_ARROW as u8,
        weight: 5,
        known: Some(ObjectId(2)),
        ..Object::default()
    };
    let known = || Object {
        dd: 1,
        ds: 4,
        ..Object::default()
    };
    game.chunk_mut(cave).unwrap().objects = vec![None, Some(real())];
    game.chunk_mut(remembered).unwrap().objects = vec![None, None, Some(known())];
    game.stores.push(Store {
        stock_slots: vec![None, Some(real())],
        known_stock_slots: vec![None, None, Some(known())],
        ..Store::default()
    });
    for location in [
        ObjectLocation::Listed(ObjectRef {
            container: ObjectContainer::Chunk,
            id: ObjectId(1),
        }),
        ObjectLocation::Stock {
            store: StoreId(0),
            id: ObjectId(1),
        },
    ] {
        let mut normal = UNTOUCHED;
        let mut off_weapon = true;
        let has = obj_known_damage(
            &data,
            &game,
            &mut player,
            location,
            &mut normal,
            &mut [],
            &mut [],
            &mut off_weapon,
            true,
        );
        assert_eq!((has, off_weapon, normal), (false, false, 50));
    }
}
