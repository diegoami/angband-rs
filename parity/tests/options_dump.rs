mod common;

use angband::base::file::StdHost;
use angband::base::util::{Log, TextHooks};
use angband::data::datafile::FileParserContext;
use angband::data::option::{
    clean_options, init_options, option_desc, option_name, option_set, option_type,
    option_type_name, options_init_cheat, options_init_defaults, options_restore_custom,
    options_save_custom,
};
use angband::list::options::{OPT_CHEAT_HEAR, OPT_NONE, OPT_ROGUE_LIKE_COMMANDS, OPT_SCORE_HEAR};
use angband::player::types::Player;
use angband::types::option::{PlayerOptions, OPT_MAX, OP_INTERFACE};
use angband::ENGINE_PIN;
use angband_parity::json::JsonValue;
use common::{repository_root, TempDir};
use std::ffi::{CStr, CString};
use std::fs;
use std::process::Command;

#[derive(Default)]
struct TestLog(Vec<CString>);

impl Log for TestLog {
    fn plog_aux(&mut self, text: &CStr) -> bool {
        self.0.push(text.to_owned());
        true
    }
}

fn text(value: &CStr) -> JsonValue {
    JsonValue::String(value.to_str().unwrap().to_owned())
}

/// The option records emitted by `engine/frontend/main-oracle.c:dump_options_command:1118-1140`.
#[test]
fn options_dump_matches_the_pinned_oracle() {
    let user = TempDir::new("options-user");
    let user_dir = CString::new(user.path().as_os_str().as_encoded_bytes()).unwrap();
    let mut context = FileParserContext {
        user_dir: &user_dir,
        gamedata_dir: c".",
        text: &TextHooks::default(),
        host: &mut StdHost,
        log: &mut TestLog::default(),
        error_limit: 20,
    };
    let mut defaults = PlayerOptions::default();
    options_init_defaults(&mut context, &mut defaults).unwrap();
    assert_eq!(defaults.delay_factor, 40);
    assert_eq!(defaults.hitpoint_warn, 3);

    let mut dump = String::new();
    for (index, default) in defaults.opt.into_iter().enumerate() {
        let index = index as i32;
        let page = option_type(index);
        let fields = [
            ("record", text(c"option")),
            ("index", JsonValue::Number(index.to_string())),
            ("name", text(option_name(index).unwrap())),
            ("description", text(option_desc(index).unwrap())),
            ("kind", text(option_type_name(page))),
            ("default", JsonValue::Bool(default)),
            ("page", JsonValue::Number(page.to_string())),
        ];
        let entry = JsonValue::Object(
            fields
                .into_iter()
                .map(|(key, value)| (key.to_owned(), value))
                .collect(),
        );
        dump.push_str(&entry.to_compact_string());
        dump.push('\n');
    }
    let root = repository_root();
    assert_eq!(
        dump,
        fs::read_to_string(root.join("parity/reference/data/options.jsonl")).unwrap()
    );
    let candidate = TempDir::new("options-dump");
    fs::write(candidate.path().join("options.jsonl"), dump).unwrap();
    fs::write(
        candidate.path().join("BUILD_ID"),
        format!("impl=rust\nengine_upstream={ENGINE_PIN}\n"),
    )
    .unwrap();
    let check = Command::new(env!("CARGO_BIN_EXE_parity"))
        .args(["check", "--data", "options", "--actual"])
        .arg(candidate.path())
        .current_dir(root)
        .output()
        .unwrap();
    assert!(check.status.success(), "{check:?}");
    let output = String::from_utf8(check.stdout).unwrap();
    assert!(
        output.contains(&format!("data options: {OPT_MAX} records")),
        "{output}"
    );
}

#[test]
fn customized_defaults_round_trip_and_stop_at_the_error_limit() {
    let user = TempDir::new("options-custom");
    let user_dir = CString::new(user.path().as_os_str().as_encoded_bytes()).unwrap();
    let mut opts = PlayerOptions::default();
    let keyset = OPT_ROGUE_LIKE_COMMANDS as usize;
    opts.opt[keyset] = true;
    assert!(options_save_custom(
        &user_dir,
        &mut StdHost,
        &opts,
        OP_INTERFACE
    ));

    let mut log = TestLog::default();
    let mut context = FileParserContext {
        user_dir: &user_dir,
        gamedata_dir: c".",
        text: &TextHooks::default(),
        host: &mut StdHost,
        log: &mut log,
        error_limit: 1,
    };
    let mut restored = PlayerOptions::default();
    assert!(options_restore_custom(&mut context, &mut restored, OP_INTERFACE).unwrap());
    assert_eq!(restored, opts);

    fs::write(
        user.path().join("customized_interface_options.txt"),
        b"option:rogue_like_commands:no   \noption:rogue_like_commands:yes trailing\noption:rogue_like_commands:yes\n",
    )
    .unwrap();
    assert!(options_restore_custom(&mut context, &mut restored, OP_INTERFACE).unwrap());
    assert!(!restored.opt[keyset]);
    assert_eq!(log.0.len(), 1);
    assert!(log.0[0].to_str().unwrap().ends_with("invalid value"));
}

#[test]
fn cheat_options_keep_score_flags_until_reset_and_pages_have_sentinels() {
    let mut player = Player::default();
    let cheat = OPT_CHEAT_HEAR as usize;
    let score = OPT_SCORE_HEAR as usize;
    assert!(option_set(&mut player, option_name(OPT_CHEAT_HEAR), 1));
    assert!(player.opts.opt[cheat] && player.opts.opt[score]);
    assert!(option_set(&mut player, option_name(OPT_CHEAT_HEAR), 0));
    assert!(!player.opts.opt[cheat] && player.opts.opt[score]);
    options_init_cheat(&mut player);
    assert!(!player.opts.opt[cheat] && !player.opts.opt[score]);

    let mut pages = init_options();
    for (page, entries) in pages.iter().enumerate() {
        let (sentinel, entries) = entries.split_last().unwrap();
        assert_eq!(*sentinel, OPT_NONE);
        assert!(entries
            .iter()
            .all(|&index| option_type(index) == page as i32));
        assert!(entries.windows(2).all(|pair| pair[0] < pair[1]));
    }
    clean_options(&mut pages);
    assert!(pages.iter().all(Vec::is_empty));
}
