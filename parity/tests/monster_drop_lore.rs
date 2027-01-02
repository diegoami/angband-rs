use std::ffi::CString;
use std::fmt::Write;

use angband::base::bitflag::flag_on;
use angband::base::rand::{rand_state_init, Rng};
use angband::base::textblock::{textblock_attrs, textblock_new, textblock_text};
use angband::data::gamedata::{GameData, GameSeeds};
use angband::game::paths::Paths;
use angband::list::mon_race_flags::{RF_ONLY_GOLD, RF_ONLY_ITEM};
use angband::mon::lore::lore_append_drop;
use angband::mon::types::MonsterLore;
use angband::types::misc::RF_SIZE;
use angband_parity::transcript::sha256_hex;

mod common;

#[test]
fn stock_drop_lore_text_colors_and_rng_match_pinned_c() {
    let user = common::TempDir::new("m6-monster-drop-lore");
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
    let (data, _) = GameData::load(&paths, GameSeeds::default()).unwrap();
    let mut expected = include_str!("fixtures/monster-drop-lore.tsv").lines();
    assert_eq!(expected.next(), Some("profile\traces\tsha256"));

    for profile in 0..4 {
        let mut rng = Rng::default();
        rand_state_init(&mut rng, 0x62fa_68ef);
        rng.rand_quick = false;
        let lore = MonsterLore {
            drop_known: profile != 1,
            ..MonsterLore::default()
        };
        let mut records = String::new();
        let mut count = 0;
        for (id, race) in data.monsters.records.iter().enumerate().skip(1) {
            if race.name.is_none() {
                continue;
            }
            let mut known_flags = if profile == 2 {
                [0; RF_SIZE]
            } else {
                race.flags
            };
            if profile == 3 {
                flag_on(&mut known_flags, RF_SIZE, RF_ONLY_ITEM);
                flag_on(&mut known_flags, RF_SIZE, RF_ONLY_GOLD);
            }
            let mut tb = textblock_new();
            lore_append_drop(
                &data.monsters.drops,
                &mut rng,
                Some(&mut tb),
                Some(race),
                Some(&lore),
                &known_flags,
            );
            write!(records, "{profile}\t{id}\t").unwrap();
            let chars = textblock_text(&tb).iter().take_while(|&&ch| ch != 0);
            for ch in chars.clone() {
                write!(records, "{ch:08x}").unwrap();
            }
            records.push('\t');
            for attr in textblock_attrs(&tb).iter().take(chars.count()) {
                write!(records, "{attr:02x}").unwrap();
            }
            writeln!(records, "\t{}", rng.randint0(100_000)).unwrap();
            count += 1;
        }
        let row = format!("{profile}\t{count}\t{}", sha256_hex(records.as_bytes()));
        assert_eq!(expected.next(), Some(row.as_str()));
    }
    assert_eq!(expected.next(), None);
}
