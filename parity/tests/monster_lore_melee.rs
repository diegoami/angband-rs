use std::ffi::CString;

use angband::base::bitflag::flag_setall;
use angband::base::rand::{rand_state_init, Rng};
use angband::base::textblock::{textblock_attrs, textblock_new, textblock_text};
use angband::data::gamedata::{GameData, GameSeeds};
use angband::game::paths::Paths;
use angband::list::stats::STAT_DEX;
use angband::list::tvals::{TV_FOOD, TV_LIGHT, TV_WAND};
use angband::mon::lore::{cheat_monster_lore, lore_append_attack};
use angband::obj::types::{Object, OF_SIZE};
use angband::player::types::{EquipSlot, EquipSlotId, Player, PlayerBody, PlayerState};
use angband::types::misc::ObjectId;
use angband_parity::transcript::sha256_hex;

mod common;

#[test]
fn stock_melee_lore_matches_pinned_c_text_colors_and_rng() {
    let user = common::TempDir::new("m6-monster-lore-melee");
    let paths = Paths {
        gamedata: CString::new(
            common::repository_root()
                .join("engine/angband/lib/gamedata")
                .as_os_str()
                .as_encoded_bytes(),
        )
        .unwrap(),
        user: CString::new(user.path().as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let (mut data, mut state) = GameData::load(&paths, GameSeeds::default()).unwrap();
    let light_slot = data.bodies.slots.len();
    data.bodies.slots.push(EquipSlot {
        name: Some(c"light".into()),
        obj: Some(ObjectId(3)),
        ..EquipSlot::default()
    });
    let mut player = Player {
        body: PlayerBody {
            count: 1,
            slots: Some(EquipSlotId(light_slot)),
            ..PlayerBody::default()
        },
        gear_slots: vec![
            None,
            Some(Object {
                tval: TV_FOOD as u8,
                ..Object::default()
            }),
            Some(Object {
                tval: TV_WAND as u8,
                pval: 4,
                ..Object::default()
            }),
            Some(Object {
                tval: TV_LIGHT as u8,
                ..Object::default()
            }),
        ],
        ..Player::default()
    };
    player
        .upkeep
        .inven
        .resize(usize::from(data.constants.pack_size), None);

    let mut rows = include_str!("fixtures/monster-lore-melee.tsv").lines();
    assert_eq!(rows.next(), Some("race\tprofile\tchars\tsha256\tnext_rng"));
    let mut races = 0;
    for (index, race) in data.monsters.records.iter().enumerate().skip(1) {
        if race.name.is_none() {
            continue;
        }
        races += 1;
        let mut full = state.lore.records[index].clone();
        cheat_monster_lore(&data, &mut state, Some(&mut full), Some(race));
        for profile in 0..4 {
            player.known_state = PlayerState::default();
            player.state.ac = [2, 50, 88, 0][profile];
            player.state.to_a = if profile == 2 { 11 } else { 0 };
            player.lev = if profile == 2 { 50 } else { 1 };
            player.known_state.stat_ind[STAT_DEX as usize] = if profile == 2 { 37 } else { 15 };
            if profile == 2 {
                for (element, info) in player.known_state.el_info.iter_mut().enumerate() {
                    info.res_level = if element < 2 { 3 } else { 1 };
                }
                flag_setall(&mut player.known_state.flags, OF_SIZE);
            }
            player.upkeep.inven[0] = (profile == 0).then_some(ObjectId(1));
            player.upkeep.inven[1] = (profile == 1).then_some(ObjectId(2));
            player.gear_slots[3].as_mut().unwrap().timeout = if profile < 2 { 5000 } else { 0 };

            let mut lore = full.clone();
            for (blow, known) in lore.blow_known.iter_mut().enumerate() {
                *known &= profile == 0 || profile == 2 || (profile == 1 && blow == 0);
            }
            let mut rng = Rng::default();
            rand_state_init(&mut rng, 0xa6e03d15);
            rng.rand_quick = false;
            let mut block = textblock_new();
            lore_append_attack(
                &data,
                &player,
                &mut rng,
                Some(&mut block),
                Some(race),
                Some(&lore),
                &race.flags,
            );

            let chars = textblock_text(&block)
                .iter()
                .position(|&point| point == 0)
                .expect("a terminated lore textblock");
            let mut bytes = Vec::with_capacity(chars * 5);
            for &point in &textblock_text(&block)[..chars] {
                bytes.extend_from_slice(&point.to_be_bytes());
            }
            bytes.extend_from_slice(&textblock_attrs(&block)[..chars]);
            let rendered = format!(
                "{index}\t{profile}\t{chars}\t{}\t{}",
                sha256_hex(&bytes),
                rng.randint0(100_000),
            );
            let expected = rows.next().expect("a pinned C melee row");
            assert_eq!(
                rendered, expected,
                "race {index}, knowledge profile {profile}"
            );
        }
    }
    assert_eq!(races, 623);
    assert_eq!(rows.next(), None);
}
