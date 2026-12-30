//! Public entry points for object information, with synthetic records.
//! The original statistical cases live in `parity/tests/object_damage_replay.rs`.

#[path = "../common/mod.rs"]
mod common;

use angband::base::bitflag::flag_on;
use angband::base::color::{COLOUR_L_GREEN, COLOUR_L_RED, COLOUR_WHITE};
use angband::base::dice::{dice_new, dice_parse_string};
use angband::base::file::{file_close, file_open, FileMode, FileType, StdHost};
use angband::base::rand::{rand_state_init, Rng};
use angband::base::textblock::{textblock_attrs, textblock_text, Textblock};
use angband::list::effects::EF_HEAL_HP;
use angband::list::equip_slots::{EQUIP_BOW, EQUIP_LIGHT, EQUIP_RING, EQUIP_WEAPON};
use angband::list::object_flags::{OF_FREE_ACT, OF_LIGHT_2, OF_NO_FUEL, OF_TAKES_FUEL};
use angband::list::object_modifiers::{OBJ_MOD_SPEED, OBJ_MOD_TUNNEL};
use angband::list::origins::ORIGIN_FLOOR;
use angband::list::terrain::FEAT_HOME;
use angband::list::tvals::{TV_LIGHT, TV_POTION, TV_RING, TV_SWORD, TV_WAND};
use angband::obj::gear::gear_insert_end;
use angband::obj::info::{
    obj_known_damage, object_info, object_info_chardump, object_info_ego, object_info_spoil,
    OINFO_FAKE, OINFO_NONE,
};
use angband::obj::pile::object_copy;
use angband::obj::types::{
    Activation, ActivationId, Brand, Curse, CurseData, DetachedObject, Effect, EgoItem, EgoItemId,
    ObjProperty, Object, ObjectKind, ObjectLocation, PossItem, PossItemId, Slay, EL_INFO_HATES,
    EL_INFO_IGNORE, OBJ_PROPERTY_FLAG, OBJ_PROPERTY_MOD, OFT_PROT, OF_SIZE, TV_MAX,
};
use angband::player::calcs::track_object;
use angband::player::types::{
    EquipSlot, EquipSlotId, Player, PlayerBody, PlayerClass, PlayerClassId, PlayerRace,
    PlayerRaceId, PlayerState,
};
use angband::types::misc::{ObjectContainer, ObjectId, ObjectKindId, ObjectRef, RandomValue};
use angband::types::projection::Projection;
use angband::types::state::{GameData, GameState};
use angband::types::store::{Store, StoreId};
use common::runner::{suite_main, RunOptions, TestCase, TestResult};
use std::ffi::{CStr, CString};
use std::process::ExitCode;

struct Fixture {
    data: GameData,
    game: GameState,
    player: Player,
    rng: Rng,
}

fn setup(_: &RunOptions) -> Result<Fixture, String> {
    let mut data = GameData::default();
    data.constants.move_energy = 100;
    data.constants.fuel_lamp = 800;
    data.player_races.push(PlayerRace::default());
    data.classes.records.push(PlayerClass {
        max_attacks: 4,
        min_weight: 10,
        att_multiply: 4,
        ..PlayerClass::default()
    });
    data.object_kinds.records = [TV_RING, TV_LIGHT, TV_POTION, TV_SWORD]
        .into_iter()
        .enumerate()
        .map(|(index, tval)| ObjectKind {
            kidx: index as u32,
            tval,
            aware: true,
            name: Some(c"sample".to_owned()),
            ..ObjectKind::default()
        })
        .collect();
    data.bodies.slots = [
        (EQUIP_WEAPON, c"weapon"),
        (EQUIP_BOW, c"shooting"),
        (EQUIP_LIGHT, c"light"),
        (EQUIP_RING, c"ring"),
    ]
    .into_iter()
    .map(|(kind, name)| EquipSlot {
        r#type: kind as u16,
        name: Some(name.to_owned()),
        ..EquipSlot::default()
    })
    .collect();
    let player = Player {
        race: Some(PlayerRaceId(0)),
        r#class: Some(PlayerClassId(0)),
        lev: 1,
        state: PlayerState {
            speed: 110,
            ..PlayerState::default()
        },
        stat_cur: [18; 5],
        stat_max: [18; 5],
        body: PlayerBody {
            slots: Some(EquipSlotId(0)),
            count: 4,
            ..PlayerBody::default()
        },
        obj_k: Some(Box::new(Object::default())),
        ..Player::default()
    };
    let mut rng = Rng::default();
    rand_state_init(&mut rng, 0x518);
    Ok(Fixture {
        data,
        game: GameState::default(),
        player,
        rng,
    })
}

fn teardown(_: &mut Fixture) -> Result<(), String> {
    Ok(())
}

fn object(kind: u32, tval: i32) -> Object {
    Object {
        kind: Some(ObjectKindId(kind)),
        tval: tval as u8,
        number: 1,
        ..Object::default()
    }
}

fn metadata(kind: i32, index: i32, subtype: i32, label: &CStr) -> ObjProperty {
    ObjProperty {
        next: None,
        r#type: kind,
        subtype,
        id_type: 0,
        index,
        power: 0,
        mult: 0,
        type_mult: [0; TV_MAX],
        name: Some(label.to_owned()),
        adjective: None,
        neg_adj: None,
        msg: None,
        desc: Some(label.to_owned()),
    }
}

fn string(block: &Textblock) -> String {
    textblock_text(block)
        .iter()
        .copied()
        .take_while(|&code| code != 0)
        .map(|code| char::from_u32(code as u32).unwrap())
        .collect()
}

fn render(f: &mut Fixture, pair: &mut Option<DetachedObject>, mode: u32) -> Textblock {
    object_info(
        &mut f.data,
        &f.game,
        &mut f.player,
        &mut f.rng,
        ObjectLocation::Detached(pair),
        mode,
    )
}

fn knowledge_and_ego(f: &mut Fixture, _: &RunOptions) -> TestResult {
    f.data.object_kinds.records[0].text = Some(c"Synthetic kind description.".to_owned());
    f.data.object_properties.records = vec![
        metadata(OBJ_PROPERTY_MOD as i32, OBJ_MOD_SPEED, 0, c"movement"),
        metadata(
            OBJ_PROPERTY_FLAG as i32,
            OF_FREE_ACT,
            OFT_PROT as i32,
            c"immobilization",
        ),
    ];
    f.data.projections.push(Projection {
        name: Some(c"abrasion".to_owned()),
        ..Projection::default()
    });
    f.data.egos.records.push(EgoItem {
        poss_items: Some(PossItemId(0)),
        text: Some(c"Synthetic template description.".to_owned()),
        ..EgoItem::default()
    });
    f.data.egos.possible_items.push(PossItem {
        kidx: 0,
        ..PossItem::default()
    });
    f.data.egos.records[0].modifiers[OBJ_MOD_SPEED as usize].base = 2;

    let mut real = object(0, TV_RING);
    real.origin = ORIGIN_FLOOR as u8;
    real.origin_depth = 3;
    real.ego = Some(EgoItemId(0));
    real.modifiers[OBJ_MOD_SPEED as usize] = 2;
    real.el_info[0].res_level = 1;
    real.el_info[0].flags = (EL_INFO_HATES | EL_INFO_IGNORE) as u8;
    flag_on(&mut real.flags, OF_SIZE, OF_FREE_ACT);
    let mut pair = Some(DetachedObject {
        real,
        known: Some(object(1, TV_LIGHT)),
    });
    require!(string(&render(f, &mut pair, OINFO_NONE)) == "\n\nThis item is unidentified.\n");
    let mut known = object(0, TV_RING);
    known.ego = Some(EgoItemId(0));
    known.modifiers[OBJ_MOD_SPEED as usize] = 2;
    known.el_info[0] = pair.as_ref().unwrap().real.el_info[0];
    flag_on(&mut known.flags, OF_SIZE, OF_FREE_ACT);
    pair.as_mut().unwrap().known = Some(known);
    let first = render(f, &mut pair, OINFO_NONE);
    let text = string(&first);
    require!(text.contains("150 feet (level 3)"));
    require!(text.contains("Synthetic kind description.  Synthetic template description."));
    require!(text.contains("+2 movement."));
    let pos = text.find("+2 movement").unwrap();
    require!(textblock_attrs(&first)[pos] == angband::base::color::COLOUR_L_GREEN);
    require!(text.contains("Provides protection from immobilization."));
    require!(text.contains("Cannot be harmed by abrasion."));
    require!(!text.contains("Can be destroyed by abrasion."));
    require!(!text.contains("resistance to abrasion"));
    f.player.obj_k.as_mut().unwrap().el_info[0].res_level = 1;
    let text = string(&render(f, &mut pair, OINFO_FAKE));
    require!(text.contains("Provides resistance to abrasion."));
    require!(text.contains("Affects your movement.") && !text.contains("+2 movement."));
    let text = string(&object_info_ego(
        &mut f.data,
        &f.game,
        &mut f.player,
        &mut f.rng,
        EgoItemId(0),
    ));
    require!(text.contains("Synthetic template description."));
    require!(text.contains("Affects your movement.") && !text.contains("+2 movement."));
    require!(!text.contains("Synthetic kind description."));
    ok!()
}

fn known_effect_and_store(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut dice = dice_new();
    assert!(dice_parse_string(Some(&mut dice), Some(c"12")));
    let dice = f.data.object_kinds.effects.insert_dice(dice);
    let effect = f.data.object_kinds.effects.insert_effect(Effect {
        index: EF_HEAL_HP as u16,
        dice: Some(dice),
        ..Effect::default()
    });
    let mut real = object(2, TV_POTION);
    real.effect = effect;
    real.time = RandomValue {
        base: 5,
        ..RandomValue::default()
    };
    let known = object(2, TV_POTION);
    let mut pair = Some(DetachedObject {
        real,
        known: Some(known),
    });
    let unknown = string(&render(f, &mut pair, OINFO_NONE));
    require!(unknown.contains("Can be drunk."));
    require!(!unknown.contains("turns to recharge"));

    let DetachedObject { mut real, known } = pair.take().unwrap();
    real.known = Some(ObjectId(0));
    f.game.stores.push(Store {
        stock: Some(ObjectId(0)),
        stock_slots: vec![Some(real)],
        known_stock_slots: vec![known],
        ..Store::default()
    });
    let call = |f: &mut Fixture| {
        string(&object_info(
            &mut f.data,
            &f.game,
            &mut f.player,
            &mut f.rng,
            ObjectLocation::Stock {
                store: StoreId(0),
                id: ObjectId(0),
            },
            OINFO_NONE,
        ))
    };
    let stock = call(f);
    require!(stock.contains("When drunk, it "));
    require!(stock.contains("12"));
    require!(stock.contains("Takes 5 turns to recharge."));
    require!(!stock.contains("Your chance of success is"));
    f.game.stores[0].feat = FEAT_HOME;
    let home = call(f);
    require!(home.contains("Can be drunk."));
    require!(!home.contains("turns to recharge"));

    let counter = f.data.activations.effects.insert_effect(Effect {
        index: EF_HEAL_HP as u16,
        ..Effect::default()
    });
    f.data.activations.records.push(Activation {
        effect: counter,
        desc: Some(c"restores the sample counter".to_owned()),
        ..Activation::default()
    });
    let mut device = object(1, TV_LIGHT);
    device.activation = Some(ActivationId(0));
    device.time.base = 5;
    f.player.state.speed = 120;
    let mut activated = Some(DetachedObject {
        real: device,
        known: Some(object(1, TV_LIGHT)),
    });
    let text = string(&render(f, &mut activated, OINFO_NONE));
    require!(text.contains("When used, it restores the sample counter."));
    require!(text.contains("Takes 10 turns to recharge at your current speed."));
    f.player.state.speed = 110;
    ok!()
}

fn curse_and_device_sections(f: &mut Fixture, _: &RunOptions) -> TestResult {
    f.data.curses.records = vec![
        Curse::default(),
        Curse {
            desc: Some(c"repeats a tone".to_owned()),
            ..Curse::default()
        },
        Curse::default(),
    ];
    let curse_kind = f.data.object_kinds.records.len() as u32;
    f.data.object_kinds.records.push(ObjectKind {
        tval: TV_RING,
        kidx: curse_kind,
        aware: true,
        ..ObjectKind::default()
    });
    let mut real = object(curse_kind, TV_RING);
    real.curses = vec![CurseData::default(); 3];
    real.curses[1].power = 100;
    real.curses[2].power = 100;
    let mut known = object(curse_kind, TV_RING);
    known.curses.clone_from(&real.curses);
    let mut pair = Some(DetachedObject {
        real,
        known: Some(known),
    });
    let text = render(f, &mut pair, OINFO_NONE);
    let expected = "It repeats a tone; this curse cannot be removed.\n\n";
    assert_eq!(string(&text), expected);
    let attrs = &textblock_attrs(&text)[..expected.len()];
    let (heading, rest) = attrs.split_at("It ".len());
    let (description, suffix) = rest.split_at("repeats a tone".len());
    require!(heading
        .iter()
        .chain(suffix)
        .all(|&attr| attr == COLOUR_WHITE));
    require!(description.iter().all(|&attr| attr == COLOUR_L_RED));
    let kind = f.data.object_kinds.records.len() as u32;
    f.data.object_kinds.records.push(ObjectKind {
        tval: TV_WAND,
        kidx: kind,
        aware: true,
        ..ObjectKind::default()
    });
    let mut wand = object(kind, TV_WAND);
    wand.effect = f.data.object_kinds.effects.insert_effect(Effect {
        index: EF_HEAL_HP as u16,
        ..Effect::default()
    });
    let mut pair = Some(DetachedObject {
        real: wand,
        known: Some(object(kind, TV_WAND)),
    });
    require!(string(&render(f, &mut pair, OINFO_NONE)) == "Requires a target to use.\n");
    ok!()
}

fn preview_restores_equipment(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let original = gear_insert_end(
        &mut f.player,
        &mut Some(DetachedObject {
            real: object(0, TV_RING),
            known: Some(object(0, TV_RING)),
        }),
    )
    .unwrap();
    f.data.bodies.slots[3].obj = Some(original);
    f.player.upkeep.total_weight = 12;
    f.player.upkeep.redraw = 0x400;
    track_object(
        &mut f.player.upkeep,
        Some(ObjectRef {
            container: ObjectContainer::Gear,
            id: original,
        }),
    );
    let mut real = object(0, TV_RING);
    let mut known = object(0, TV_RING);
    real.modifiers[OBJ_MOD_TUNNEL as usize] = 6;
    known.modifiers[OBJ_MOD_TUNNEL as usize] = 6;
    f.player.obj_k.as_mut().unwrap().modifiers[OBJ_MOD_TUNNEL as usize] = 1;
    let mut candidate = Some(DetachedObject {
        real,
        known: Some(known),
    });
    let snapshot = |arena: &[Option<Object>]| {
        arena
            .iter()
            .map(|slot| {
                slot.as_ref().map(|source| {
                    let mut record = Object::default();
                    object_copy(&mut record, source);
                    record.next = source.next;
                    record.prev = source.prev;
                    record
                })
            })
            .collect::<Vec<_>>()
    };
    let old_real = snapshot(&f.player.gear_slots);
    let old_known = snapshot(&f.player.known_gear_slots);
    let old_slots = f.data.bodies.slots.clone();
    let upkeep = f.player.upkeep.clone();
    let state = f.player.state.clone();
    let before_rng = (
        f.rng.state_i,
        f.rng.state,
        f.rng.rand_quick,
        f.rng.rand_value,
    );
    (f.player.msp, f.player.csp, f.player.csp_frac) = (9, 7, 2);
    let result = string(&render(f, &mut candidate, OINFO_NONE));
    require!(result.contains("With this item equipped, clears rubble in 1.5 turns"));
    require!((f.player.msp, f.player.csp, f.player.csp_frac) == (9, 7, 2));
    require!(old_slots == f.data.bodies.slots);
    require!(old_real == f.player.gear_slots && old_known == f.player.known_gear_slots);
    require!(f.player.gear == Some(original) && f.player.gear_k == Some(ObjectId(0)));
    require!(state == f.player.state && upkeep == f.player.upkeep);
    require!(
        before_rng
            == (
                f.rng.state_i,
                f.rng.state,
                f.rng.rand_quick,
                f.rng.rand_value
            )
    );
    require!(candidate.as_ref().unwrap().real.modifiers[OBJ_MOD_TUNNEL as usize] == 6);
    ok!()
}

fn combat_projection(f: &mut Fixture, _: &RunOptions) -> TestResult {
    f.data.constants.brand_max = 2;
    f.data.constants.slay_max = 3;
    f.data.brands = vec![
        Brand::default(),
        Brand {
            name: Some(c"conductivity".to_owned()),
            multiplier: 3,
            ..Brand::default()
        },
    ];
    f.data.slays = vec![
        Slay::default(),
        Slay {
            name: Some(c"training targets".to_owned()),
            multiplier: 3,
            ..Slay::default()
        },
        Slay {
            name: Some(c"exercise dummies".to_owned()),
            base: Some(c"practice dummy".to_owned()),
            multiplier: 4,
            ..Slay::default()
        },
    ];
    let mut real = object(3, TV_SWORD);
    real.dd = 2;
    real.ds = 4;
    real.weight = 30;
    real.brands = vec![false, true];
    real.slays = vec![false, true, true];
    let mut known = object(3, TV_SWORD);
    object_copy(&mut known, &real);
    let mut pair = Some(DetachedObject {
        real,
        known: Some(known),
    });
    let mut normal = 0;
    let mut brand = [0; 2];
    let mut slay = [0; 3];
    let mut off_weapon = false;
    require!(obj_known_damage(
        &f.data,
        &f.game,
        &mut f.player,
        ObjectLocation::Detached(&mut pair),
        &mut normal,
        &mut brand,
        &mut slay,
        &mut off_weapon,
        false
    ));
    require!(normal > 0 && brand[1] > normal && brand[1] == slay[1]);
    require!(slay[2] > slay[1]);
    require!(!off_weapon);
    let format = |tenths: i32| {
        if tenths % 10 == 0 {
            (tenths / 10).to_string()
        } else {
            format!("{}.{}", tenths / 10, tenths % 10)
        }
    };
    let expected = format!("Average damage per round: {} vs exercise dummies, {} vs training targets and targets without resistance to conductivity, and {} vs. others.",
        format(slay[2]), format(brand[1]), format(normal));
    let block = render(f, &mut pair, OINFO_NONE);
    let text = string(&block);
    let combat = text.find("Combat information:\n").unwrap();
    let damage = text.find(&expected).unwrap();
    let digging = text.find("Clears rubble in ").unwrap();
    require!(combat < damage && damage < digging);
    let group = damage + "Average damage per round: ".len();
    let group_end = group + format(slay[2]).len() + " vs".len();
    require!(textblock_attrs(&block)[group..group_end]
        .iter()
        .all(|&attr| attr == COLOUR_L_GREEN));
    require!(text.contains("blows per round.") || text.contains("blow per round."));
    ok!()
}

fn written_modes(f: &mut Fixture, _: &RunOptions) -> TestResult {
    f.data.object_kinds.records[1].text = Some(c"Synthetic lamp description.".to_owned());
    let mut real = object(1, TV_LIGHT);
    real.origin = ORIGIN_FLOOR as u8;
    real.origin_depth = 3;
    flag_on(&mut real.flags, OF_SIZE, OF_LIGHT_2);
    flag_on(&mut real.flags, OF_SIZE, OF_TAKES_FUEL);
    flag_on(&mut real.flags, OF_SIZE, OF_NO_FUEL);
    let mut known = object(1, TV_LIGHT);
    known.flags = real.flags;
    let mut pair = Some(DetachedObject {
        real,
        known: Some(known),
    });
    let path = std::env::temp_dir().join(format!("object-information-{}", std::process::id()));
    let cpath = CString::new(path.as_os_str().as_encoded_bytes()).unwrap();
    let mut host = StdHost;
    let mut file = file_open(&mut host, &cpath, FileMode::Write, FileType::Text).unwrap();
    object_info_chardump(
        &mut f.data,
        &f.game,
        &mut f.player,
        &mut f.rng,
        &mut file,
        ObjectLocation::Detached(&mut pair),
        2,
        60,
    );
    require!(file_close(file));
    let dump = std::fs::read_to_string(&path).unwrap();
    let mut file = file_open(&mut host, &cpath, FileMode::Write, FileType::Text).unwrap();
    object_info_spoil(
        &mut f.data,
        &f.game,
        &mut f.player,
        &mut f.rng,
        &mut file,
        ObjectLocation::Detached(&mut pair),
        60,
    );
    require!(file_close(file));
    let spoiler = std::fs::read_to_string(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    assert_eq!(dump, "  Found lying on the floor at 150 feet (level 3)\n  \n  Intensity 2 light.  No fuel required.\n  \n");
    assert_eq!(spoiler, "Synthetic lamp description.\n\nIntensity 2 light.  No fuel required.  Refuels compatible\nlights up to 800 turns.\n\n");
    ok!()
}

fn main() -> ExitCode {
    suite_main(
        "object/info entry points",
        setup,
        teardown,
        &[
            TestCase {
                name: "knowledge and ego modes",
                function: knowledge_and_ego,
            },
            TestCase {
                name: "known effect and store membership",
                function: known_effect_and_store,
            },
            TestCase {
                name: "curse and hidden device section boundaries",
                function: curse_and_device_sections,
            },
            TestCase {
                name: "preview restores equipment and player state",
                function: preview_restores_equipment,
            },
            TestCase {
                name: "combat projection with a tied slay and brand",
                function: combat_projection,
            },
            TestCase {
                name: "character dump and spoiler modes",
                function: written_modes,
            },
        ],
    )
}
