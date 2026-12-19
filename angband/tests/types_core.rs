//! Layout and list pins for T1.10. `scripts/check-types.py` performs the full
//! source-to-source comparison; these tests make the Rust values executable.

use std::mem::size_of;

use angband::list::effects::{EF_MAX, EF_NONE};
use angband::list::mon_message::{MON_MSG_95, MON_MSG_MAX};
use angband::list::mon_race_flags::RF_MAX;
use angband::list::mon_spells::RSF_MAX;
use angband::list::object_flags::{OF_MAX, OF_SUST_STR};
use angband::list::object_modifiers::{OBJ_MOD_MAX, OBJ_MOD_STEALTH, OBJ_MOD_STR};
use angband::list::options::OPT_MAX as C_OPT_MAX;
use angband::list::projections::{PROJ_ACID, PROJ_LIGHT_WEAK, PROJ_MAX};
use angband::list::room_flags::{ROOMF_FEW_ENTRANCES, ROOMF_MAX, ROOMF_NONE};
use angband::types::cave::{DIR_NONE, DIR_TARGET, SQUARE_SIZE, TF_SIZE};
use angband::types::event::{GameEventData, EVENT_END, EVENT_HACK_MAP, N_GAME_EVENTS};
use angband::types::misc::{Loc, MyRational, RandomValue, RF_SIZE, ROOMF_SIZE, RSF_SIZE};
use angband::types::option::{PlayerOptions, OPT_MAX};
use angband::types::projection::{Projection, ProjectionId};
use angband::types::score::HighScore;
use angband::types::trap::OF_SIZE;
use angband::types::trap::TRF_SIZE;

#[test]
fn fixed_capacities_and_scalar_widths_match_the_c() {
    assert_eq!(size_of::<Loc>(), 8);
    assert_eq!(size_of::<RandomValue>(), 16);
    assert_eq!(size_of::<MyRational>(), 8);
    // score.c uses sizeof(high_score), whose declared arrays total 126 bytes.
    assert_eq!(size_of::<HighScore>(), 126);
    assert_eq!(HighScore::default().how.0.len(), 32);
    assert_eq!(PlayerOptions::default().opt.len(), 46);
}

#[test]
fn flag_sets_use_eight_bit_cells_and_the_c_sizes() {
    assert_eq!(SQUARE_SIZE, 3);
    assert_eq!(TF_SIZE, 4);
    assert_eq!(TRF_SIZE, 2);
    assert_eq!(OF_SIZE, 5);
    assert_eq!(RF_SIZE, 11);
    assert_eq!(RSF_SIZE, 12);
    assert_eq!(ROOMF_SIZE, 1);
}

#[test]
fn list_prefixes_offsets_and_sentinels_are_not_renumbered() {
    assert_eq!(EF_NONE, 0);
    assert_eq!(EF_MAX, 113);
    assert_eq!(OF_SUST_STR, 1);
    assert_eq!(OF_MAX, 39);
    assert_eq!(OBJ_MOD_STR, 0);
    assert_eq!(OBJ_MOD_STEALTH, 5);
    assert_eq!(OBJ_MOD_MAX, 16);
    assert_eq!(PROJ_ACID, 0);
    assert_eq!(PROJ_LIGHT_WEAK, 25);
    assert_eq!(PROJ_MAX, 56);
    assert_eq!(ROOMF_NONE, 0);
    assert_eq!(ROOMF_FEW_ENTRANCES, 1);
    assert_eq!(ROOMF_MAX, 2);
    assert_eq!(MON_MSG_95, 55);
    assert_eq!(MON_MSG_MAX, 62);
    assert_eq!(RF_MAX, 85);
    assert_eq!(RSF_MAX, 92);
    assert_eq!(OPT_MAX, 46);
    assert_eq!(C_OPT_MAX, 46);
}

#[test]
fn event_identity_and_empty_payload_are_explicit() {
    assert_eq!(EVENT_HACK_MAP as i32, 64);
    assert_eq!(EVENT_END as i32, 65);
    assert_eq!(N_GAME_EVENTS, 66);
    assert_eq!(GameEventData::default(), GameEventData::None);
    assert_eq!(DIR_TARGET, DIR_NONE);
}

#[test]
fn projection_record_retains_every_c_field_kind() {
    let default = Projection::default();
    assert_eq!(default.index, 0);
    assert_eq!(default.name, None);
    assert_eq!(default.denominator, RandomValue::default());
    assert!(!default.obvious && !default.wake);
    assert_eq!(default.next, None);

    let record = Projection {
        index: 3,
        name: Some(c"cold".to_owned()),
        r#type: Some(c"element".to_owned()),
        desc: Some(c"cold".to_owned()),
        player_desc: Some(c"cold".to_owned()),
        blind_desc: Some(c"cold".to_owned()),
        lash_desc: Some(c"cold".to_owned()),
        numerator: 1,
        denominator: RandomValue {
            base: 3,
            dice: 0,
            sides: 0,
            m_bonus: 0,
        },
        divisor: 3,
        damage_cap: 1600,
        msgt: 0,
        obvious: true,
        wake: false,
        color: 1,
        next: Some(ProjectionId(2)),
    };
    assert_eq!(record.index, 3);
    assert_eq!(record.denominator.base, 3);
    assert_eq!(record.damage_cap, 1600);
    assert_eq!(record.next.unwrap(), ProjectionId(2));
}

thread_local! {
    /// The number of arguments of each entry a list macro handed to `record!`.
    static ARITIES: std::cell::RefCell<Vec<usize>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// The top-level commas of an argument list (nested groups are single token trees).
macro_rules! commas {
    () => { 0usize };
    (,) => { 0usize };
    (, $($rest:tt)*) => { 1usize + commas!($($rest)*) };
    ($first:tt $($rest:tt)*) => { commas!($($rest)*) };
}

macro_rules! record {
    () => {
        ARITIES.with(|arities| arities.borrow_mut().push(0))
    };
    ($($tokens:tt)+) => {
        ARITIES.with(|arities| arities.borrow_mut().push(1 + commas!($($tokens)+)))
    };
}

/// What the Rust list handed to `record!`, in order.
fn rust_arities(expand: fn()) -> Vec<usize> {
    ARITIES.with(|arities| arities.borrow_mut().clear());
    expand();
    ARITIES.with(|arities| arities.borrow().clone())
}

/// The argument count of every `MACRO(...)` entry of a pinned `list-*.h`, in file order.
fn c_arities(header: &str) -> Vec<usize> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../engine/angband/src")
        .join(header);
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    let bytes = text.as_bytes();
    let mut arities = Vec::new();
    let mut i = 0;
    let mut line_start = true;
    while i < bytes.len() {
        // comments
        if bytes[i..].starts_with(b"/*") {
            i += text[i..].find("*/").map_or(bytes.len() - i, |end| end + 2);
            continue;
        }
        if bytes[i..].starts_with(b"//") {
            i += text[i..].find('\n').unwrap_or(bytes.len() - i);
            continue;
        }
        if bytes[i] == b'\n' {
            line_start = true;
            i += 1;
            continue;
        }
        if line_start && (bytes[i] == b' ' || bytes[i] == b'\t') {
            i += 1;
            continue;
        }
        if line_start && bytes[i].is_ascii_uppercase() {
            let mut j = i;
            while j < bytes.len()
                && (bytes[j].is_ascii_uppercase() || bytes[j].is_ascii_digit() || bytes[j] == b'_')
            {
                j += 1;
            }
            if j < bytes.len() && bytes[j] == b'(' {
                // the balanced argument list, strings kept whole
                let (mut depth, mut commas, mut empty, mut k) = (0usize, 0usize, true, j);
                loop {
                    match bytes[k] {
                        b'(' => {
                            depth += 1;
                            if depth > 1 {
                                empty = false;
                            }
                        }
                        b')' => {
                            depth -= 1;
                            if depth == 0 {
                                break;
                            }
                        }
                        b'"' => {
                            empty = false;
                            k += 1;
                            while bytes[k] != b'"' {
                                if bytes[k] == b'\\' {
                                    k += 1;
                                }
                                k += 1;
                            }
                        }
                        b',' if depth == 1 => commas += 1,
                        b' ' | b'\t' | b'\n' | b'\r' => {}
                        _ => empty = false,
                    }
                    k += 1;
                }
                arities.push(if empty { 0 } else { 1 + commas });
                i = k + 1;
                line_start = false;
                continue;
            }
        }
        line_start = false;
        i += 1;
    }
    arities
}

/// The callback the list macros are invoked with: one `record!` per entry.
macro_rules! entry {
    ($($tokens:tt)*) => { record!($($tokens)*) };
}

macro_rules! list_pairs {
    ($($module:ident => $header:literal),* $(,)?) => {
        [$(($header, (|| { angband::$module!(entry); }) as fn())),*]
    };
}

#[test]
fn every_xmacro_has_the_c_entries_with_the_c_argument_counts() {
    // Each Rust list is expanded with every original argument list, as before; now the
    // number of entries and of arguments in each is compared with the pinned header's, so
    // an entry dropped, added or reshaped is a failure here and not only in check-types.py.
    let lists = list_pairs! {
        list_dun_profiles_entries => "list-dun-profiles.h",
        list_effects_entries => "list-effects.h",
        list_elements_entries => "list-elements.h",
        list_equip_slots_entries => "list-equip-slots.h",
        list_history_types_entries => "list-history-types.h",
        list_ignore_types_entries => "list-ignore-types.h",
        list_kind_flags_entries => "list-kind-flags.h",
        list_message_entries => "list-message.h",
        list_mon_message_entries => "list-mon-message.h",
        list_mon_race_flags_entries => "list-mon-race-flags.h",
        list_mon_spells_entries => "list-mon-spells.h",
        list_mon_temp_flags_entries => "list-mon-temp-flags.h",
        list_mon_timed_entries => "list-mon-timed.h",
        list_object_flags_entries => "list-object-flags.h",
        list_object_modifiers_entries => "list-object-modifiers.h",
        list_options_entries => "list-options.h",
        list_origins_entries => "list-origins.h",
        list_parser_errors_entries => "list-parser-errors.h",
        list_player_flags_entries => "list-player-flags.h",
        list_player_timed_entries => "list-player-timed.h",
        list_projections_entries => "list-projections.h",
        list_randart_properties_entries => "list-randart-properties.h",
        list_room_flags_entries => "list-room-flags.h",
        list_rooms_entries => "list-rooms.h",
        list_square_flags_entries => "list-square-flags.h",
        list_stats_entries => "list-stats.h",
        list_terrain_flags_entries => "list-terrain-flags.h",
        list_terrain_entries => "list-terrain.h",
        list_trap_flags_entries => "list-trap-flags.h",
        list_tvals_entries => "list-tvals.h",
        list_ui_entry_renderers_entries => "list-ui-entry-renderers.h",
    };
    assert_eq!(lists.len(), 31);
    for (header, expand) in lists {
        let rust = rust_arities(expand);
        let c = c_arities(header);
        assert!(!c.is_empty(), "{header} has no entries");
        assert_eq!(
            rust, c,
            "{header}: the Rust entries' argument counts differ from the C's"
        );
    }
}

#[test]
fn the_arity_counter_sees_what_a_dropped_or_reshaped_entry_looks_like() {
    // A guard on the counter itself: nested groups and a trailing comma do not add arguments.
    assert_eq!(
        rust_arities(|| {
            record!(a, (b, c), "x,y");
            record!(a,);
            record!();
        }),
        [3, 1, 0]
    );
    let c = c_arities("list-stats.h");
    assert_eq!(c, vec![1; 5]);
    let options = c_arities("list-options.h");
    assert_eq!((options.len(), options.iter().all(|&n| n == 4)), (46, true));
}

// the C expression is written out on purpose, as the oracle for `flag_size`
#[allow(clippy::manual_div_ceil)]
#[test]
fn flag_size_is_the_c_formula_and_not_the_entry_count_formula() {
    use angband::types::misc::flag_size;
    // z-bitflag.h:44 FLAG_SIZE(n) = (n + FLAG_WIDTH - 1) / FLAG_WIDTH, FLAG_WIDTH 8
    for n in 0..=300usize {
        assert_eq!(flag_size(n), (n + 7) / 8, "n = {n}");
    }
    // A list with X_COUNT = 40 entries has X_MAX = 41 in the C enum when the
    // sentinel follows them: sizing from the count gives 5 bytes where the C
    // expression gives 6. This is the length at which the old per-module copies
    // (`OF_COUNT.div_ceil(8)` against `OF_MAX.div_ceil(8)`) would have diverged.
    assert_eq!(flag_size(40), 5);
    assert_eq!(flag_size(41), 6);
    for count in (8..=96usize).step_by(8) {
        assert_ne!(flag_size(count), flag_size(count + 1), "count = {count}");
    }
}

#[test]
fn every_flag_set_size_is_derived_once_from_its_list_max() {
    use angband::list::kind_flags::KF_MAX;
    use angband::list::player_flags::PF_MAX;
    use angband::list::trap_flags::TRF_MAX as LIST_TRF_MAX;
    use angband::types::misc::flag_size;
    // each module's constant is the one definition, not a second formula
    assert_eq!(OF_SIZE, flag_size(OF_MAX as usize));
    assert_eq!(angband::obj::types::OF_SIZE, OF_SIZE);
    assert_eq!(angband::player::types::OF_SIZE, OF_SIZE);
    assert_eq!(angband::mon::types::OF_SIZE, OF_SIZE);
    assert_eq!(angband::types::misc::OF_SIZE, OF_SIZE);
    assert_eq!(RSF_SIZE, flag_size(RSF_MAX as usize));
    assert_eq!(angband::mon::types::RSF_SIZE, RSF_SIZE);
    assert_eq!(RF_SIZE, flag_size(RF_MAX as usize));
    assert_eq!(angband::mon::types::RF_SIZE, RF_SIZE);
    assert_eq!(angband::player::types::PF_SIZE, flag_size(PF_MAX as usize));
    assert_eq!(
        angband::mon::types::PF_SIZE,
        angband::player::types::PF_SIZE
    );
    assert_eq!(TRF_SIZE, flag_size(LIST_TRF_MAX as usize));
    assert_eq!(angband::types::trap::TRF_MAX, LIST_TRF_MAX as usize);
    assert_eq!(angband::obj::types::KF_SIZE, flag_size(KF_MAX as usize));
    // the lists whose MAX and COUNT differ must be sized from MAX: RSF_COUNT is
    // one more than RSF_MAX at the pin
    assert_eq!(angband::list::mon_spells::RSF_COUNT, RSF_MAX as usize + 1);
}

#[test]
fn a_source_refresh_that_moves_a_list_length_moves_the_sizes() {
    // The sizes are functions of the list constants, so a refreshed pin changes
    // them only through check-types.py's list comparison. This pins the values the
    // C has at c14fa18b (z-bitflag.h sizes of the lists above), so that a refresh
    // which changes one fails here and must be reviewed (SPEC §2: the pin moves
    // only on an owner decision).
    assert_eq!(
        (
            SQUARE_SIZE,
            TF_SIZE,
            TRF_SIZE,
            OF_SIZE,
            RF_SIZE,
            RSF_SIZE,
            ROOMF_SIZE
        ),
        (3, 4, 2, 5, 11, 12, 1)
    );
}

#[test]
fn widths_aliases_and_defaults_are_the_c_zero() {
    use angband::player::types::{Player, PY_MAX_LEVEL};
    use angband::types::misc::{Bitflag, Errr, StrBuf, Wchar};
    // T2.29: scripts/check-types.py compares these with the C compiler's values;
    // these are the same facts as executable pins.
    assert_eq!(size_of::<Bitflag>(), 1, "z-bitflag.h: bitflag is a uint8_t");
    assert_eq!(size_of::<Errr>(), 4, "h-basic.h: errr is an int");
    assert_eq!(size_of::<Wchar>(), 4, "the oracle's wchar_t is 32-bit");
    assert_eq!(PY_MAX_LEVEL, 50);
    // a C record is zero-initialised (mem_zalloc); the hand-written Defaults are zero
    assert_eq!(StrBuf::<8>::default().0, [0u8; 8]);
    assert!(PlayerOptions::default().opt.iter().all(|&on| !on));
    let player = Player::default();
    assert_eq!(
        (player.lev, player.hitdie, player.chp, player.au),
        (0, 0, 0, 0)
    );
    assert!(player.player_hp.iter().all(|&hp| hp == 0));
    assert_eq!(player.player_hp.len(), PY_MAX_LEVEL);
    assert!(player.gear.is_none() && player.obj_k.is_none() && player.race.is_none());
    assert_eq!(
        *player.upkeep,
        angband::player::types::PlayerUpkeep::default()
    );
}

/// The variant names of `enum <name>` in `cmd-core.h`, and of the Rust enum of the same
/// meaning, in order.
fn command_enum(name: &str, rust_name: &str) -> (Vec<String>, Vec<String>) {
    let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let c = std::fs::read_to_string(manifest.join("../engine/angband/src/cmd-core.h")).unwrap();
    let start = c.find(&format!("typedef enum {name} {{")).unwrap();
    let end = start + c[start..].find(&format!("}} {name};")).unwrap();
    let body = &c[start..end];
    let mut without_comments = String::new();
    let mut rest = body;
    while let Some(open) = rest.find("/*") {
        without_comments.push_str(&rest[..open]);
        rest = &rest[open + rest[open..].find("*/").unwrap() + 2..];
    }
    without_comments.push_str(rest);
    let c_names = without_comments
        .split(',')
        .filter_map(|entry| {
            entry
                .split_whitespace()
                .find(|word| {
                    !(*word == "typedef" || *word == "enum" || *word == name || *word == "{")
                })
                .map(|word| word.trim_start_matches('{').to_owned())
        })
        .filter(|word| !word.is_empty())
        .collect();
    let rust = std::fs::read_to_string(manifest.join("src/types/cmd.rs")).unwrap();
    let start = rust.find(&format!("pub enum {rust_name} {{")).unwrap();
    let body = &rust[start..start + rust[start..].find("\n}").unwrap()];
    let rust_names = body
        .lines()
        .skip(1)
        .map(str::trim)
        .filter(|line| !line.starts_with('#') && !line.is_empty())
        .map(|line| line.trim_end_matches(',').to_owned())
        .collect();
    (c_names, rust_names)
}

#[test]
fn the_command_identities_the_transcript_hashes_are_the_c_enums() {
    // check-types.py compares each Rust discriminant with the compiler's; this fails on
    // a variant that is missing, as well as on one that moved.
    use angband::types::cmd::{CmdCode, CmdContext};
    for (name, rust_name, count) in [
        ("cmd_code", "CmdCode", 115),
        ("cmd_context", "CmdContext", 5),
    ] {
        let (c, rust) = command_enum(name, rust_name);
        assert_eq!(c.len(), count, "{name}");
        assert_eq!(rust, c, "{rust_name} is not the C's {name}");
    }
    assert_eq!(CmdCode::CMD_NULL as i32, 0);
    assert_eq!(CmdCode::default(), CmdCode::CMD_NULL);
    assert_eq!(CmdCode::CMD_COMMAND_MONSTER as i32, 114);
    assert_eq!(CmdContext::CTX_DEATH as i32, 4);
}
