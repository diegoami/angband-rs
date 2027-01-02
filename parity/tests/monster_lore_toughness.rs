use std::ffi::CString;

use angband::base::bitflag::flag_off;
use angband::base::textblock::{textblock_attrs, textblock_new, textblock_text};
use angband::data::gamedata::{GameData, GameSeeds};
use angband::game::paths::Paths;
use angband::list::mon_race_flags::RF_UNIQUE;
use angband::mon::lore::lore_append_toughness;
use angband::obj::types::Object;
use angband::player::types::{EquipSlot, EquipSlotId, Player, PlayerBody, SKILL_TO_HIT_MELEE};
use angband::types::misc::{ObjectId, RF_SIZE};
use angband_parity::transcript::sha256_hex;

mod common;

#[test]
fn stock_toughness_lore_matches_pinned_c_text_and_colors() {
    let user = common::TempDir::new("m6-monster-lore-toughness");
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
    let (mut data, state) = GameData::load(&paths, GameSeeds::default()).unwrap();
    let weapon_slot = data.bodies.slots.len();
    data.bodies.slots.push(EquipSlot {
        name: Some(c"weapon".into()),
        ..EquipSlot::default()
    });
    let mut player = Player {
        body: PlayerBody {
            count: 1,
            slots: Some(EquipSlotId(weapon_slot)),
            ..PlayerBody::default()
        },
        gear_slots: vec![None, Some(Object::default())],
        ..Player::default()
    };
    let mut rows = include_str!("fixtures/monster-lore-toughness.tsv").lines();
    assert_eq!(rows.next(), Some("race\tprofile\tchars\tsha256"));
    let mut races = 0;
    for (index, race) in data.monsters.records.iter().enumerate().skip(1) {
        if race.name.is_none() {
            continue;
        }
        races += 1;
        for profile in 0..4 {
            player.state.skills[SKILL_TO_HIT_MELEE] = [0, 25, 50, 95][profile];
            player.state.to_h = [0, -4, 5, 11][profile];
            player.state.bless_wield = profile == 2;
            player.gear_slots[1].as_mut().unwrap().to_h = if profile == 2 { 6 } else { -5 };
            data.bodies.slots[weapon_slot].obj = (profile >= 2).then_some(ObjectId(1));

            let mut lore = state.lore.records[index].clone();
            lore.armour_known = profile != 0;
            let mut known = race.flags;
            if profile == 3 {
                flag_off(&mut known, RF_SIZE, RF_UNIQUE);
            }
            let mut block = textblock_new();
            lore_append_toughness(
                &data,
                &player,
                Some(&mut block),
                Some(race),
                Some(&lore),
                &known,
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
            let rendered = format!("{index}\t{profile}\t{chars}\t{}", sha256_hex(&bytes));
            let expected = rows.next().expect("a pinned C toughness row");
            assert_eq!(
                rendered, expected,
                "race {index}, knowledge profile {profile}"
            );
        }
    }
    assert_eq!(races, 623);
    assert_eq!(rows.next(), None);
}
