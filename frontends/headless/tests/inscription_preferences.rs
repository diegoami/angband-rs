use std::ffi::CString;
use std::fmt::Write;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use angband::base::file::StdHost;
use angband::base::quark::quark_str;
use angband::base::util::{Log, TextHooks};
use angband::game::message::{message_str, messages_init, messages_num};
use angband::game::paths::Paths;
use angband::ui::prefs::{
    process_pref_file, PreferenceVariables, VisualPreferenceContext, VisualPreferences,
};
use angband_headless::stock_birth::{create_stock_character, StockBirth};

struct TestLog;
impl Log for TestLog {}

#[test]
fn autoinscription_preferences_match_the_pinned_c() {
    let user = std::env::temp_dir().join(format!(
        "angband-inscription-preferences-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&user).unwrap();
    let directory = CString::new(user.as_os_str().as_encoded_bytes()).unwrap();
    let paths = Paths {
        gamedata: CString::new(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../engine/angband/lib/gamedata")
                .as_os_str()
                .as_encoded_bytes(),
        )
        .unwrap(),
        user: directory.clone(),
        customize: directory,
        ..Paths::default()
    };
    // The lines of the probe's file.
    std::fs::write(
        user.join("inscribe.prf"),
        "inscribe:potion:Cure Light Wounds:@q1\n\
         inscribe:scroll:Phase Door:!r and more: colons\n\
         inscribe:nothing:Phase Door:x\n\
         inscribe:potion:No Such Potion:x\n\
         ?:[EQU $SYS nobody]\n\
         inscribe:potion:Speed:bypassed\n\
         ?:1\n\
         inscribe:potion:Cure Light Wounds:@q2\n",
    )
    .unwrap();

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
    messages_init(&mut character.messages);
    let mut visuals = VisualPreferences::default();
    let ok = process_pref_file(
        &mut VisualPreferenceContext {
            paths: &paths,
            data: &mut character.data,
            quarks: &mut character.state.quarks,
            visuals: &mut visuals,
            messages: &mut character.messages,
            events: &mut character.events,
            host: &mut StdHost,
            text: &TextHooks::default(),
            variables: PreferenceVariables {
                system: c"headless",
                race: None,
                class: None,
            },
            error_limit: 100,
            windows: None,
        },
        c"inscribe.prf",
        false,
        false,
        &mut TestLog,
    )
    .unwrap();

    let mut actual = format!("{}\n", u8::from(ok));
    let note = |quark| {
        quark_str(&character.state.quarks, quark).map_or("-", |text| text.to_str().unwrap())
    };
    for (index, kind) in character.data.object_kinds.records
        [..usize::from(character.data.constants.k_max)]
        .iter()
        .enumerate()
    {
        if kind.note_aware != 0 || kind.note_unaware != 0 {
            writeln!(
                actual,
                "{index}\t{}\t{}",
                note(kind.note_aware),
                note(kind.note_unaware)
            )
            .unwrap();
        }
    }
    for age in 0..messages_num(&character.messages) {
        let text = message_str(&character.messages, age).to_str().unwrap();
        let text = text.find(" line ").map_or(text, |at| &text[at..]);
        writeln!(actual, "m\t{text}").unwrap();
    }
    assert_eq!(
        actual,
        include_str!("../../../parity/tests/fixtures/inscription-preferences.tsv")
    );
    std::fs::remove_dir_all(user).unwrap();
}
