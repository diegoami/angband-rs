use std::ffi::CString;
use std::path::Path;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use angband::base::rand::{rand_state_init, Rng};
use angband::base::textblock::{textblock_attrs, textblock_new, textblock_text};
use angband::base::util::Log;
use angband::game::paths::Paths;
use angband::list::options::{OPT_EFFECTIVE_SPEED, OPT_PURPLE_UNIQUES};
use angband::mon::lore::cheat_monster_lore;
use angband::ui::mon_lore::{lore_description, LoreVisuals};
use angband::ui::prefs::VisualGlyph;
use angband_headless::stock_birth::{create_stock_character, StockBirth};

struct TestLog;
impl Log for TestLog {}

#[test]
fn full_recall_matches_pinned_c_stock_character_text_colors_and_rng() {
    let user = std::env::temp_dir().join(format!(
        "angband-monster-lore-recall-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos(),
    ));
    std::fs::create_dir(&user).unwrap();
    let paths = Paths {
        gamedata: CString::new(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../engine/angband/lib/gamedata")
                .as_os_str()
                .as_encoded_bytes(),
        )
        .unwrap(),
        user: CString::new(user.as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let mut character = create_stock_character(
        &paths,
        StockBirth {
            seed: 17,
            race: 0,
            class: 0,
            name: Some(c"M6Fixture"),
        },
        &mut TestLog,
    )
    .unwrap();
    let (data, state, player) = (&character.data, &mut character.state, &mut character.player);
    let mut graphics: Vec<_> = data
        .monsters
        .records
        .iter()
        .map(|race| VisualGlyph {
            attr: race.d_attr,
            ch: race.d_char,
        })
        .collect();
    let mut observations = Vec::new();
    let mut files = Vec::new();
    let mut races = 0;
    for (index, race) in data.monsters.records.iter().enumerate().skip(1) {
        if race.name.is_none() {
            continue;
        }
        races += 1;
        let original = state.lore.records[index].clone();
        for profile in 0..4 {
            player.opts.opt[OPT_PURPLE_UNIQUES as usize] = profile != 0;
            player.opts.opt[OPT_EFFECTIVE_SPEED as usize] = profile == 3;
            graphics[index] = VisualGlyph {
                attr: if profile == 2 {
                    128 + (index % 16) as u8
                } else {
                    race.d_attr
                },
                ch: if profile > 1 {
                    'Ω' as i32
                } else {
                    race.d_char
                },
            };
            let visuals = LoreVisuals {
                monsters: &graphics,
                tile_width: if profile == 3 { 2 } else { 1 },
                tile_height: 1,
            };
            let mut lore = original.clone();
            if profile == 3 {
                cheat_monster_lore(data, state, Some(&mut lore), Some(race));
            }
            let mut rng = Rng::default();
            rand_state_init(&mut rng, 0x93f1ba2c);
            rng.rand_quick = false;
            let mut block = textblock_new();
            lore_description(
                data,
                state,
                player,
                &mut rng,
                visuals,
                Some(&mut block),
                Some(race),
                Some(&lore),
                profile == 0,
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
            let file = format!("lore-{index}-{profile}");
            std::fs::write(user.join(&file), bytes).unwrap();
            files.push(file);
            observations.push((index, profile, chars, rng.randint0(100_000)));
        }
    }
    assert_eq!(races, 623);
    let output = Command::new("sha256sum")
        .current_dir(&user)
        .args(&files)
        .output()
        .unwrap();
    assert!(output.status.success());
    let mut digests = std::str::from_utf8(&output.stdout).unwrap().lines();
    let mut rows = include_str!("fixtures/monster-lore-recall.tsv").lines();
    assert_eq!(rows.next(), Some("race\tprofile\tchars\tsha256\tnext_rng"));
    for (index, profile, chars, next_rng) in observations {
        let digest = digests.next().unwrap().split_whitespace().next().unwrap();
        let actual = format!("{index}\t{profile}\t{chars}\t{digest}\t{next_rng}");
        let expected = rows.next().expect("a pinned C full recall row");
        assert_eq!(
            actual, expected,
            "race {index}, knowledge profile {profile}"
        );
    }
    assert_eq!(digests.next(), None);
    assert_eq!(rows.next(), None);
    std::fs::remove_dir_all(user).unwrap();
}
