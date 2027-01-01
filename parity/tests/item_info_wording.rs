//! Compare the shared item information wording with pinned C.

mod common;
#[allow(dead_code)] // The shared module also drives the made-object vectors.
#[path = "common/m5_object_vectors.rs"]
mod m5_object_vectors;

use angband::base::file::{file_close, file_open, file_putf, FileMode, FileType, StdHost};
use angband::base::textblock::textblock_to_file;
use angband::base::util::TextHooks;
use angband::obj::curse::lookup_curse;
use angband::obj::info::{object_info, object_info_spoil, OINFO_NONE};
use angband::obj::make::make_fake_artifact;
use angband::obj::pile::object_copy;
use angband::obj::types::{DetachedObject, Object, ObjectLocation};
use angband::types::state::EventBus;
use angband::types::state::VariadicArg::{Signed, Text};
use angband_parity::json::JsonValue;
use common::TempDir;
use m5_object_vectors::{fixture_player, fixture_rng, load_fixture};
use std::ffi::CString;
use std::fs;

#[test]
fn shared_item_info_writes_pinned_c_wording() {
    let user = TempDir::new("item-info-wording");
    let (mut data, mut state) = load_fixture(&user);
    let mut player = fixture_player(&data, "Warrior");
    player.state.speed = 110;
    let mut rng = fixture_rng();
    let mut bus = EventBus::default();
    let path = user.path().join("item-info-wording.txt");
    let filename = CString::new(path.as_os_str().as_encoded_bytes()).unwrap();
    let mut file = file_open(&mut StdHost, &filename, FileMode::Write, FileType::Text).unwrap();

    for (label, name) in [
        (c"strong-slay-and-aim", c"'Ringil'"),
        (c"permanent-curse", c"'Calris'"),
        (c"indirect-brand-and-aim", c"'Paurnimmen'"),
        (c"light-intensity", c"of Galadriel"),
    ] {
        let artifact = data
            .artifacts
            .records
            .iter()
            .find(|artifact| artifact.name.as_deref() == Some(name))
            .expect("stock artifact");
        let mut real = Object::default();
        assert!(make_fake_artifact(
            &data,
            &mut rng,
            &mut state.messages,
            &mut bus,
            &mut real,
            artifact,
        ));
        if label == c"permanent-curse" {
            let curse = usize::try_from(lookup_curse(&data, Some(c"air swing"))).unwrap();
            assert_ne!(real.curses[curse].power, 0);
            real.curses[curse].power = 100;
        }
        let mut known = Object::default();
        object_copy(&mut known, &real);
        let mut pair = Some(DetachedObject {
            real,
            known: Some(known),
        });
        let object = ObjectLocation::Detached(&mut pair);
        assert!(file_putf(
            Some(&mut file),
            c"=== %s ===\n",
            &[Text(label.to_owned())]
        ));
        if label == c"indirect-brand-and-aim" {
            let info = object_info(&mut data, &state, &mut player, &mut rng, object, OINFO_NONE);
            textblock_to_file(&info, &TextHooks::default(), Some(&mut file), 0, 80);
        } else {
            object_info_spoil(
                &mut data,
                &state,
                &mut player,
                &mut rng,
                &mut file,
                object,
                80,
            );
        }
    }
    assert!(file_putf(
        Some(&mut file),
        c"next RNG %d\n",
        &[Signed(i64::from(rng.randint0(1_000_000)))],
    ));
    assert!(file_close(file));
    let reference = JsonValue::parse(include_str!("fixtures/item-info-wording.json")).unwrap();
    let expected: String = reference
        .as_array()
        .unwrap()
        .iter()
        .map(|line| line.as_str().unwrap())
        .collect();
    assert_eq!(fs::read_to_string(path).unwrap(), expected);
}
