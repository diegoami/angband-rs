use std::ffi::CString;

use angband::base::bitflag::flag_on;
use angband::base::color::{Colors, COLOUR_RED};
use angband::base::textblock::{textblock_new, textblock_text};
use angband::base::util::TextHooks;
use angband::data::gamedata::{GameData, GameSeeds};
use angband::game::paths::Paths;
use angband::game::wiz::spoil::append_monster_spoiler_header;
use angband::list::mon_race_flags::{RF_QUESTOR, RF_UNIQUE};
use angband::mon::types::MonsterRace;
use angband::types::misc::RF_SIZE;
use angband_parity::transcript::sha256_hex;

mod common;

#[test]
fn extended_monster_headers_match_the_pinned_c_bytes() {
    let user = common::TempDir::new("m6-spoiler-headers");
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

    let mut synthetic = MonsterRace {
        name: Some(c"Fixture".into()),
        speed: 109,
        d_attr: COLOUR_RED,
        d_char: 0x03a9,
        ..MonsterRace::default()
    };
    flag_on(&mut synthetic.flags, RF_SIZE, RF_UNIQUE);
    flag_on(&mut synthetic.flags, RF_SIZE, RF_QUESTOR);
    let invalid = MonsterRace {
        d_char: -1,
        ..synthetic.clone()
    };

    let entries = data
        .monsters
        .records
        .iter()
        .enumerate()
        .skip(1)
        .filter(|(_, race)| race.name.is_some())
        .map(|(index, race)| (index as i32, race))
        .chain([(-1, &synthetic), (-2, &invalid)]);
    let colors = Colors::default();
    let hooks = TextHooks::default();
    let mut rows = include_str!("fixtures/monster-spoiler-headers.tsv").lines();
    assert_eq!(rows.next(), Some("index\tbytes\tsha256"));
    for (index, race) in entries {
        let row = rows.next().expect("missing C header");
        let fields: Vec<_> = row.split('\t').collect();
        let [expected_index, bytes, sha] = fields.as_slice() else {
            panic!("bad C header row {row:?}");
        };
        assert_eq!(index, expected_index.parse::<i32>().unwrap());
        let mut block = textblock_new();
        append_monster_spoiler_header(&mut block, &hooks, &colors, race, index);
        let text: String = textblock_text(&block)
            .iter()
            .copied()
            .take_while(|&ch| ch != 0)
            .map(|ch| char::from_u32(ch as u32).unwrap())
            .collect();
        assert_eq!(
            text.len(),
            bytes.parse::<usize>().unwrap(),
            "{index} {text:?}"
        );
        assert_eq!(sha256_hex(text.as_bytes()), *sha, "{index} {text:?}");
    }
    assert_eq!(rows.next(), None);
}
