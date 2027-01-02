//! Numeric inventory cases from the pinned `src/tests/player/calc-inventory.c` suite.

use std::{ffi::CString, path::PathBuf};

use angband::base::bitflag::flag_on;
use angband::base::quark::quark_add;
use angband::base::util::Log;
use angband::cave::cave_new;
use angband::data::gamedata::GameSeeds;
use angband::list::object_flags::OF_THROWING;
use angband::list::object_modifiers::OBJ_MOD_TUNNEL;
use angband::list::terrain::{FEAT_FLOOR, FEAT_PERM, FEAT_RUBBLE};
use angband::list::tvals::{TV_DIGGING, TV_SWORD};
use angband::obj::gear::{gear_insert_end, pack_slots_used, slot_by_name, wield_slot};
use angband::obj::types::{DetachedObject, Object, OF_SIZE};
use angband::player::calcs::{calc_bonuses, calc_digging_chances, calc_inventory};
use angband::player::path::find_path;
use angband::player::types::{EquipSlotId, Player, PlayerClassId, PlayerRaceId, PlayerState};
use angband::player::util::player_best_digger;
use angband::types::cave::DIR_E;
use angband::types::misc::{Loc, ObjectId, ObjectKindId};
use angband::types::state::{EventBus, GameData, GameState, Messages, Paths};

#[derive(Debug)]
struct Gear {
    tval: u8,
    sval: u8,
    quantity: u8,
    aware: bool,
    throwing: bool,
    pval: i16,
    equipped: bool,
    inscription: &'static std::ffi::CStr,
}

type Slot = (u8, u8, u8);

struct Case {
    name: &'static str,
    ammo_tval: i32,
    gear: &'static [Gear],
    pack: &'static [Slot],
    quiver: &'static [Slot],
    counts: (i32, i32, i32),
}

fn selected_slots(player: &Player, slots: &[Option<ObjectId>], capacity: usize) -> Vec<Slot> {
    assert_eq!(slots.len(), capacity);
    let mut result: Vec<_> = slots
        .iter()
        .map(|&id| {
            id.map_or((0, 0, 0), |id| {
                let item = player.gear_object(id).expect("a selected item is carried");
                (item.tval, item.sval, item.number)
            })
        })
        .collect();
    while result.last() == Some(&(0, 0, 0)) {
        result.pop();
    }
    result
}

fn load_data() -> (GameData, GameState) {
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../engine/angband/lib/gamedata");
    let paths = Paths {
        gamedata: CString::new(source.as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    GameData::load(&paths, GameSeeds::default()).unwrap()
}

#[test]
fn inventory_calculations_match_the_nine_pinned_cases() {
    let (mut data, mut game) = load_data();
    let mage = data
        .classes
        .records
        .iter()
        .position(|class| class.name.as_deref() == Some(c"Mage"))
        .unwrap();
    assert_eq!(
        (
            data.constants.pack_size,
            data.constants.quiver_size,
            data.constants.quiver_slot_size,
            data.constants.thrown_quiver_mult
        ),
        (23, 10, 40, 5),
    );
    let race = data
        .player_races
        .iter()
        .find(|race| race.ridx == 0)
        .unwrap();
    let body = &data.bodies.bodies[race.body as usize];
    let start = body.slots.unwrap().0;
    let equipment = data.bodies.slots[start..start + usize::from(body.count)].to_vec();
    let slot_base = data.bodies.slots.len();
    let mut messages = Messages::default();
    let mut events = EventBus::default();
    for case in CASES {
        data.bodies.slots.truncate(slot_base);
        data.bodies.slots.extend_from_slice(&equipment);
        let mut player = Player {
            r#class: Some(PlayerClassId(mage as u32)),
            ..Player::default()
        };
        player.body.count = body.count;
        player.body.slots = Some(EquipSlotId(slot_base));
        player.state.ammo_tval = case.ammo_tval;
        for input in case.gear {
            let (index, kind) = data
                .object_kinds
                .records
                .iter_mut()
                .enumerate()
                .find(|(_, kind)| {
                    (kind.tval, kind.sval) == (i32::from(input.tval), i32::from(input.sval))
                })
                .expect("an initialized kind for the numeric fixture");
            kind.aware = input.aware;
            let item = || Object {
                kind: Some(ObjectKindId(index as u32)),
                tval: input.tval,
                sval: input.sval,
                number: input.quantity,
                pval: input.pval,
                ..Object::default()
            };
            let mut real = item();
            if input.throwing {
                flag_on(&mut real.flags, OF_SIZE, OF_THROWING);
            }
            if !input.inscription.is_empty() {
                real.note = quark_add(&mut game.quarks, input.inscription);
            }
            let id = gear_insert_end(
                &mut player,
                &mut Some(DetachedObject {
                    real,
                    known: Some(item()),
                }),
            )
            .unwrap();
            if input.equipped {
                let slot = wield_slot(&data, &player, player.gear_object(id));
                data.bodies.slots[slot_base + usize::try_from(slot).unwrap()].obj = Some(id);
            }
        }
        // calc-inventory.c also checks that a second pass preserves both slot layouts.
        let mut previous = None;
        for pass in 0..2 {
            calc_inventory(&data, &game, &mut messages, &mut events, &mut player);
            assert_eq!(
                selected_slots(&player, &player.upkeep.inven, 24),
                case.pack,
                "{} pass {pass}: pack",
                case.name
            );
            assert_eq!(
                selected_slots(&player, &player.upkeep.quiver, 10),
                case.quiver,
                "{} pass {pass}: quiver",
                case.name
            );
            assert_eq!(
                (
                    player.upkeep.inven_cnt,
                    player.upkeep.quiver_cnt,
                    pack_slots_used(&data, Some(&player))
                ),
                case.counts,
                "{} pass {pass}: counts",
                case.name,
            );
            let slots = (&player.upkeep.inven, &player.upkeep.quiver);
            if let Some((pack, quiver)) = &previous {
                assert_eq!(
                    (pack, quiver),
                    slots,
                    "{}: slot identity changed",
                    case.name
                );
            } else {
                previous = Some((slots.0.clone(), slots.1.clone()));
            }
        }
    }
}

/// Pathfinding half of `src/tests/player/digging.c:test_autoswap_side_effects`.
#[test]
fn digging_preview_preserves_hit_points_mana_and_equipment() {
    struct TestLog;
    impl Log for TestLog {}

    let (mut data, mut game) = load_data();
    let mut player = Player {
        race: Some(PlayerRaceId(0)),
        r#class: Some(PlayerClassId(0)),
        body: data.bodies.bodies[data.player_races[0].body as usize].clone(),
        stat_cur: [18; 5],
        stat_max: [18; 5],
        lev: 5,
        mhp: 48,
        chp: 48,
        msp: 15,
        csp: 15,
        obj_k: Some(Box::new(Object::default())),
        ..Player::default()
    };
    let weapon_slot = player.body.slots.unwrap().0
        + usize::try_from(slot_by_name(&data.bodies.slots, &player, c"weapon")).unwrap();
    let mut insert_weapon = |tval, tunnel| {
        let (index, kind) = data
            .object_kinds
            .records
            .iter()
            .enumerate()
            .find(|(_, kind)| kind.tval == tval)
            .unwrap();
        let kind_id = Some(ObjectKindId(index as u32));
        let tval = u8::try_from(tval).unwrap();
        let sval = u8::try_from(kind.sval).unwrap();
        let item = || {
            let mut item = Object {
                kind: kind_id,
                tval,
                sval,
                number: 1,
                weight: 20,
                ..Object::default()
            };
            item.modifiers[OBJ_MOD_TUNNEL as usize] = tunnel;
            item
        };
        gear_insert_end(
            &mut player,
            &mut Some(DetachedObject {
                real: item(),
                known: Some(item()),
            }),
        )
        .unwrap()
    };
    let weapon = insert_weapon(TV_SWORD, 0);
    let pick = insert_weapon(TV_DIGGING, 4);
    data.bodies.slots[weapon_slot].obj = Some(weapon);
    player.obj_k.as_mut().unwrap().modifiers[OBJ_MOD_TUNNEL as usize] = 1;

    let mut initial = PlayerState::default();
    calc_bonuses(&data, &game, None, &mut player, &mut initial, true, false);
    let mut initial_chances = [0; 5];
    calc_digging_chances(&initial, &mut initial_chances);
    assert_eq!(
        player_best_digger(&data, &game, Some(&mut player), true),
        Some(pick)
    );

    // The digging and pathfinding callers evaluate a replacement weapon.
    // The scratch state must leave the character's resources and gear intact.
    let mut candidate = PlayerState::default();
    let (pick_item, pick_known) = player.gear_object_and_known_mut(pick).unwrap();
    let mut real = Object::default();
    let mut known = Object::default();
    angband::obj::pile::object_copy(&mut real, pick_item);
    angband::obj::pile::object_copy(&mut known, pick_known.unwrap());
    calc_bonuses(
        &data,
        &game,
        Some((&real, Some(&known))),
        &mut player,
        &mut candidate,
        true,
        false,
    );
    let mut chances = [0; 5];
    calc_digging_chances(&candidate, &mut chances);
    assert!(chances[3] > initial_chances[3]);
    assert!(chances[0] > initial_chances[0]);

    // The only route goes through the rubble whose cost uses the digger.
    let known = cave_new(&data, &mut game, 9, 9).unwrap();
    player.cave = Some(known);
    let known = game.chunk_mut(known).unwrap();
    for row in &mut known.squares {
        for square in row {
            square.feat = FEAT_PERM as u8;
        }
    }
    for square in &mut known.squares[4][3..=6] {
        square.feat = FEAT_FLOOR as u8;
    }
    known.squares[4][4].feat = FEAT_RUBBLE as u8;
    let start = Loc { x: 3, y: 4 };
    let end = Loc { x: 6, y: 4 };
    player.grid = start;
    let mut steps = Vec::new();
    assert_eq!(
        find_path(
            &data,
            &game,
            &mut TestLog,
            &mut player,
            start,
            end,
            Some(&mut steps)
        ),
        3
    );
    assert_eq!(steps, [DIR_E as i16; 3]);
    assert_eq!(
        (player.chp, player.chp_frac, player.csp, player.csp_frac),
        (48, 0, 15, 0)
    );
    assert_eq!(data.bodies.slots[weapon_slot].obj, Some(weapon));
    assert_eq!(player.gear_object(pick).unwrap().number, 1);
}

// The C capture records gear, ordered slots, and upkeep counts immediately
// around each calculation in calc-inventory.c. Zero quiver slots are empty.
#[rustfmt::skip]
const CASES: &[Case] = &[
    Case {
        name: "empty",
        ammo_tval: 0,
        gear: &[
        ],
        counts: (0, 0, 0),
        pack: &[],
        quiver: &[],
    },
    Case {
        name: "only_equipped",
        ammo_tval: 3,
        gear: &[
            Gear { tval: 9, sval: 1, quantity: 1, aware: true, throwing: true, pval: 0, equipped: true, inscription: c"" },
            Gear { tval: 5, sval: 2, quantity: 1, aware: true, throwing: false, pval: 2, equipped: true, inscription: c"" },
            Gear { tval: 14, sval: 1, quantity: 1, aware: true, throwing: false, pval: 0, equipped: true, inscription: c"" },
            Gear { tval: 15, sval: 1, quantity: 1, aware: true, throwing: false, pval: 0, equipped: true, inscription: c"" },
            Gear { tval: 16, sval: 2, quantity: 1, aware: true, throwing: false, pval: 0, equipped: true, inscription: c"" },
        ],
        counts: (0, 0, 0),
        pack: &[],
        quiver: &[],
    },
    Case {
        name: "only_pack",
        ammo_tval: 0,
        gear: &[
            Gear { tval: 25, sval: 5, quantity: 3, aware: true, throwing: false, pval: 0, equipped: false, inscription: c"" },
            Gear { tval: 23, sval: 3, quantity: 1, aware: true, throwing: false, pval: 8, equipped: false, inscription: c"" },
            Gear { tval: 28, sval: 2, quantity: 4, aware: true, throwing: false, pval: 0, equipped: false, inscription: c"" },
            Gear { tval: 24, sval: 2, quantity: 2, aware: true, throwing: false, pval: 0, equipped: false, inscription: c"" },
            Gear { tval: 26, sval: 4, quantity: 5, aware: true, throwing: false, pval: 0, equipped: false, inscription: c"" },
            Gear { tval: 30, sval: 1, quantity: 1, aware: true, throwing: false, pval: 0, equipped: false, inscription: c"" },
            Gear { tval: 19, sval: 1, quantity: 6, aware: true, throwing: false, pval: 0, equipped: false, inscription: c"" },
            Gear { tval: 6, sval: 1, quantity: 1, aware: true, throwing: false, pval: 0, equipped: false, inscription: c"" },
            Gear { tval: 27, sval: 1, quantity: 1, aware: true, throwing: true, pval: 7500, equipped: false, inscription: c"" },
            Gear { tval: 22, sval: 3, quantity: 1, aware: true, throwing: false, pval: 11, equipped: false, inscription: c"" },
        ],
        counts: (10, 0, 10),
        pack: &[(30, 1, 1), (28, 2, 4), (27, 1, 1), (26, 4, 5), (25, 5, 3), (24, 2, 2), (23, 3, 1), (22, 3, 1), (19, 1, 6), (6, 1, 1)],
        quiver: &[],
    },
    Case {
        name: "only_quiver",
        ammo_tval: 0,
        gear: &[
            Gear { tval: 4, sval: 1, quantity: 20, aware: true, throwing: false, pval: 0, equipped: false, inscription: c"" },
            Gear { tval: 8, sval: 1, quantity: 1, aware: true, throwing: true, pval: 0, equipped: false, inscription: c"@v1" },
            Gear { tval: 2, sval: 1, quantity: 27, aware: true, throwing: true, pval: 0, equipped: false, inscription: c"" },
            Gear { tval: 3, sval: 1, quantity: 15, aware: true, throwing: false, pval: 0, equipped: false, inscription: c"" },
        ],
        counts: (0, 67, 2),
        pack: &[],
        quiver: &[(4, 1, 20), (8, 1, 1), (3, 1, 15), (2, 1, 27)],
    },
    Case {
        name: "equipped_pack_quiver",
        ammo_tval: 2,
        gear: &[
            Gear { tval: 4, sval: 1, quantity: 10, aware: true, throwing: false, pval: 0, equipped: false, inscription: c"" },
            Gear { tval: 25, sval: 3, quantity: 4, aware: true, throwing: false, pval: 0, equipped: false, inscription: c"" },
            Gear { tval: 16, sval: 2, quantity: 1, aware: false, throwing: false, pval: 0, equipped: true, inscription: c"" },
            Gear { tval: 9, sval: 1, quantity: 1, aware: false, throwing: true, pval: 0, equipped: false, inscription: c"@v2" },
            Gear { tval: 26, sval: 2, quantity: 3, aware: false, throwing: false, pval: 0, equipped: false, inscription: c"" },
            Gear { tval: 3, sval: 2, quantity: 7, aware: true, throwing: false, pval: 0, equipped: false, inscription: c"" },
            Gear { tval: 2, sval: 1, quantity: 13, aware: true, throwing: true, pval: 0, equipped: false, inscription: c"" },
            Gear { tval: 3, sval: 1, quantity: 15, aware: true, throwing: false, pval: 0, equipped: false, inscription: c"" },
            Gear { tval: 32, sval: 1, quantity: 1, aware: false, throwing: false, pval: 0, equipped: false, inscription: c"" },
            Gear { tval: 25, sval: 1, quantity: 3, aware: false, throwing: false, pval: 0, equipped: false, inscription: c"" },
            Gear { tval: 26, sval: 3, quantity: 1, aware: true, throwing: false, pval: 0, equipped: false, inscription: c"" },
            Gear { tval: 31, sval: 1, quantity: 1, aware: false, throwing: false, pval: 0, equipped: false, inscription: c"" },
            Gear { tval: 4, sval: 2, quantity: 5, aware: true, throwing: false, pval: 0, equipped: false, inscription: c"" },
            Gear { tval: 2, sval: 2, quantity: 3, aware: true, throwing: true, pval: 0, equipped: false, inscription: c"" },
            Gear { tval: 30, sval: 1, quantity: 1, aware: false, throwing: false, pval: 0, equipped: false, inscription: c"" },
            Gear { tval: 5, sval: 1, quantity: 1, aware: false, throwing: false, pval: 2, equipped: true, inscription: c"" },
            Gear { tval: 26, sval: 5, quantity: 2, aware: true, throwing: false, pval: 0, equipped: false, inscription: c"" },
        ],
        counts: (8, 58, 10),
        pack: &[(30, 1, 1), (32, 1, 1), (31, 1, 1), (26, 3, 1), (26, 5, 2), (26, 2, 3), (25, 3, 4), (25, 1, 3)],
        quiver: &[(2, 1, 13), (2, 2, 3), (9, 1, 1), (4, 1, 10), (4, 2, 5), (3, 1, 15), (3, 2, 7)],
    },
    Case {
        name: "oversubscribed_quiver",
        ammo_tval: 3,
        gear: &[
            Gear { tval: 2, sval: 2, quantity: 40, aware: true, throwing: true, pval: 0, equipped: false, inscription: c"" },
            Gear { tval: 3, sval: 1, quantity: 40, aware: true, throwing: false, pval: 0, equipped: false, inscription: c"" },
            Gear { tval: 4, sval: 1, quantity: 40, aware: true, throwing: false, pval: 0, equipped: false, inscription: c"" },
            Gear { tval: 3, sval: 1, quantity: 40, aware: true, throwing: false, pval: 0, equipped: false, inscription: c"" },
            Gear { tval: 2, sval: 2, quantity: 40, aware: true, throwing: true, pval: 0, equipped: false, inscription: c"" },
            Gear { tval: 3, sval: 2, quantity: 10, aware: true, throwing: false, pval: 0, equipped: false, inscription: c"" },
            Gear { tval: 5, sval: 2, quantity: 1, aware: true, throwing: false, pval: 2, equipped: true, inscription: c"" },
            Gear { tval: 4, sval: 3, quantity: 7, aware: true, throwing: false, pval: 0, equipped: false, inscription: c"" },
            Gear { tval: 3, sval: 3, quantity: 15, aware: true, throwing: false, pval: 0, equipped: false, inscription: c"" },
            Gear { tval: 4, sval: 1, quantity: 40, aware: true, throwing: false, pval: 0, equipped: false, inscription: c"" },
            Gear { tval: 2, sval: 1, quantity: 25, aware: true, throwing: true, pval: 0, equipped: false, inscription: c"" },
            Gear { tval: 4, sval: 2, quantity: 12, aware: true, throwing: false, pval: 0, equipped: false, inscription: c"" },
            Gear { tval: 2, sval: 3, quantity: 17, aware: true, throwing: true, pval: 0, equipped: false, inscription: c"" },
        ],
        counts: (2, 269, 9),
        pack: &[(2, 2, 40), (2, 3, 17)],
        quiver: &[(3, 1, 40), (3, 1, 40), (3, 2, 10), (3, 3, 15), (4, 1, 40), (4, 1, 40), (4, 2, 12), (4, 3, 7), (2, 1, 25), (2, 2, 40)],
    },
    Case {
        name: "oversubscribed_quiver_slot",
        ammo_tval: 0,
        gear: &[
            Gear { tval: 4, sval: 1, quantity: 10, aware: true, throwing: false, pval: 0, equipped: false, inscription: c"@f0" },
            Gear { tval: 9, sval: 1, quantity: 1, aware: true, throwing: true, pval: 0, equipped: false, inscription: c"@v0" },
            Gear { tval: 3, sval: 2, quantity: 7, aware: true, throwing: false, pval: 0, equipped: false, inscription: c"@f1" },
            Gear { tval: 2, sval: 1, quantity: 13, aware: true, throwing: true, pval: 0, equipped: false, inscription: c"@f1" },
            Gear { tval: 8, sval: 1, quantity: 1, aware: true, throwing: true, pval: 0, equipped: false, inscription: c"@v2" },
            Gear { tval: 3, sval: 1, quantity: 15, aware: true, throwing: false, pval: 0, equipped: false, inscription: c"@f2" },
            Gear { tval: 4, sval: 2, quantity: 5, aware: true, throwing: false, pval: 0, equipped: false, inscription: c"@f3" },
            Gear { tval: 2, sval: 2, quantity: 3, aware: true, throwing: true, pval: 0, equipped: false, inscription: c"@f3" },
        ],
        counts: (1, 58, 3),
        pack: &[(9, 1, 1)],
        quiver: &[(4, 1, 10), (3, 2, 7), (8, 1, 1), (4, 2, 5), (3, 1, 15), (2, 1, 13), (2, 2, 3)],
    },
    Case {
        name: "quiver_split_pile",
        ammo_tval: 0,
        gear: &[
            Gear { tval: 27, sval: 1, quantity: 10, aware: false, throwing: true, pval: 7500, equipped: false, inscription: c"@v1" },
        ],
        counts: (1, 40, 2),
        pack: &[(27, 1, 2)],
        quiver: &[(0, 0, 0), (27, 1, 8)],
    },
    Case {
        name: "equipped_throwing_inscribed",
        ammo_tval: 0,
        gear: &[
            Gear { tval: 9, sval: 1, quantity: 1, aware: true, throwing: true, pval: 0, equipped: true, inscription: c"@v1" },
        ],
        counts: (0, 0, 0),
        pack: &[],
        quiver: &[],
    },
];
