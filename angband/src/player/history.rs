#![allow(clippy::ptr_arg)]
#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::bitflag::{flag_copy, flag_has, flag_off, flag_on};
use crate::base::form::strnfmt;
use crate::base::util::my_strcpy;
use crate::list::history_types::{HIST_ARTIFACT_KNOWN, HIST_ARTIFACT_LOST, HIST_ARTIFACT_UNKNOWN};
use crate::obj::desc::{object_desc, ODESC_BASE, ODESC_PREFIX, ODESC_SPOIL};
use crate::obj::make::make_fake_artifact;
use crate::obj::pile::object_copy;
use crate::obj::types::{Artifact, ArtifactId, Object};
use crate::player::types::{HistoryInfo, Player, PlayerHistory, HIST_SIZE};
use crate::types::misc::Bitflag;
use crate::types::option::PLAYER_NAME_LEN;
use crate::types::state::{EventBus, GameData, GameState, Messages, Rng, VariadicArg};
use std::ffi::{CStr, CString};

// Ledger allocation increments (`src/player-history.c:30-31`).
const HISTORY_LEN_INIT: usize = 20;
const HISTORY_LEN_INCR: usize = 20;

// Start an empty ledger (`src/player-history.c:history_init:36-41`).
fn history_init(h: &mut PlayerHistory) {
    *h = PlayerHistory {
        entries: Vec::with_capacity(HISTORY_LEN_INIT),
        next: 0,
        length: HISTORY_LEN_INIT,
    };
}

// Grow a full ledger (`src/player-history.c:history_realloc:46-51`).
fn history_realloc(h: &mut PlayerHistory) {
    h.entries.reserve_exact(HISTORY_LEN_INCR);
    h.length += HISTORY_LEN_INCR;
}

/// Append an entry with explicit flags, item index, and location and turn values.
/// Port of `src/player-history.c:history_add_full:76-105`.
pub fn history_add_full(
    p: Option<&mut Player>,
    r#type: &mut [Bitflag],
    aidx: i32,
    dlev: i32,
    clev: i32,
    turnno: i32,
    text: Option<&CStr>,
) -> bool {
    let p = p.expect("a history entry requires a player");
    let text = text.expect("a history entry requires text");
    let h = &mut p.hist;
    if h.length == 0 {
        history_init(h);
    } else if h.next == h.length {
        history_realloc(h);
    }

    let mut entry = HistoryInfo {
        dlev: dlev as i16,
        clev: clev as i16,
        a_idx: aidx as u8,
        turn: turnno,
        ..HistoryInfo::default()
    };
    flag_copy(&mut entry.r#type, r#type, HIST_SIZE);
    let text_capacity = entry.event.0.len();
    my_strcpy(&mut entry.event.0, text, text_capacity);
    h.entries.push(entry);
    h.next += 1;
    true
}

/// Append current player metadata with the specified flags and optional item.
/// `src/player-history.c:history_add_with_flags:110-122`.
pub(crate) fn history_add_with_flags(
    p: &mut Player,
    text: &CStr,
    flags: &mut [Bitflag],
    artifact: Option<&Artifact>,
) -> bool {
    let dlev = i32::from(p.depth);
    let clev = i32::from(p.lev);
    let turn = (p.total_energy / 100) as i32;
    let aidx = artifact.map_or(0, |artifact| artifact.aidx as i32);
    history_add_full(Some(p), flags, aidx, dlev, clev, turn, Some(text))
}

/// Append a history entry for the current player with one history flag.
/// Port of `src/player-history.c:history_add:127-134`.
pub fn history_add(p: Option<&mut Player>, text: Option<&CStr>, r#type: i32) -> bool {
    let p = p.expect("a history entry requires a player");
    let text = text.expect("a history entry requires text");
    let mut flags = [0; HIST_SIZE];
    flag_on(&mut flags, HIST_SIZE, r#type);
    history_add_with_flags(p, text, &mut flags, None)
}

/// Reveal the latest history entry for an artifact.
/// `src/player-history.c:history_mark_artifact_known:158-173`.
pub(crate) fn history_mark_artifact_known(h: &mut PlayerHistory, artifact: &Artifact) -> bool {
    let Some(entry) = latest_artifact_entry(h, artifact) else {
        return false;
    };
    flag_off(&mut entry.r#type, HIST_SIZE, HIST_ARTIFACT_UNKNOWN);
    flag_on(&mut entry.r#type, HIST_SIZE, HIST_ARTIFACT_KNOWN);
    true
}

fn latest_artifact_entry<'a>(
    h: &'a mut PlayerHistory,
    artifact: &Artifact,
) -> Option<&'a mut HistoryInfo> {
    h.entries[..h.next]
        .iter_mut()
        .rfind(|entry| u32::from(entry.a_idx) == artifact.aidx)
}

/// Describe the artifact with a temporary object and its fully known record.
/// `src/player-history.c:get_artifact_name:197-215` (static).
fn get_artifact_name(
    game_data: &mut GameData,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &GameState,
    buf: &mut [u8],
    artifact: ArtifactId,
) {
    let mut fake = Object::default();
    let mut known = Object::default();
    make_fake_artifact(
        game_data,
        rng,
        messages,
        event_bus,
        &mut fake,
        &game_data.artifacts.records[artifact.0 as usize],
    );
    object_copy(&mut known, &fake);
    let max = buf.len();
    object_desc(
        game_data,
        game_state,
        buf,
        max,
        Some(&fake),
        Some(&known),
        ODESC_PREFIX | ODESC_BASE | ODESC_SPOIL,
        None,
    );
}

/// Add an artifact to the history log.
///
/// Call this to add an artifact to the history list or make the history
/// entry visible.
/// Rust ownership signature.
/// Port of `src/player-history.c:history_find_artifact:223-241`.
pub fn history_find_artifact(
    game_data: &mut GameData,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &GameState,
    p: &mut Player,
    artifact: ArtifactId,
) {
    let record = game_data
        .artifacts
        .records
        .get(artifact.0 as usize)
        .expect("a loaded artifact");
    if history_mark_artifact_known(&mut p.hist, record) {
        return;
    }

    let mut flags = [0; HIST_SIZE];
    flag_on(&mut flags, HIST_SIZE, HIST_ARTIFACT_KNOWN);
    add_artifact_event(
        game_data,
        rng,
        messages,
        event_bus,
        game_state,
        p,
        artifact,
        c"Found %s",
        &mut flags,
    );
}

fn add_artifact_event(
    game_data: &mut GameData,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &GameState,
    p: &mut Player,
    artifact: ArtifactId,
    template: &CStr,
    flags: &mut [Bitflag],
) {
    let mut o_name = [0; 80];
    let mut text = [0; 80];
    get_artifact_name(
        game_data,
        rng,
        messages,
        event_bus,
        game_state,
        &mut o_name,
        artifact,
    );
    let o_name = CStr::from_bytes_until_nul(&o_name).expect("a terminated artifact description");
    let max = text.len();
    strnfmt(
        &mut text,
        max,
        Some(template),
        &[VariadicArg::Text(o_name.to_owned())],
    );
    let text = CStr::from_bytes_until_nul(&text).expect("a terminated history entry");

    history_add_with_flags(
        p,
        text,
        flags,
        Some(&game_data.artifacts.records[artifact.0 as usize]),
    );
}

#[test]
fn ledger_grows_records_the_player_and_reveals_the_latest_duplicate() {
    use crate::base::bitflag::flag_has;
    use crate::list::history_types::{HIST_ARTIFACT_LOST, HIST_GENERIC, HIST_USER_INPUT};
    use std::ffi::CString;

    fn check_counts(label: &str, h: &PlayerHistory, next: usize, length: usize) {
        println!("history-ledger {label} {} {}", h.next, h.length);
        assert_eq!((h.next, h.length), (next, length), "{label}");
        assert_eq!(h.entries.len(), next);
        assert!(h.entries.capacity() >= length);
    }

    fn check_entry(
        label: &str,
        entry: &HistoryInfo,
        expected_fields: (u8, i16, i16, i32),
        expected_text: &[u8],
    ) {
        let HistoryInfo {
            a_idx,
            dlev,
            clev,
            turn,
            event,
            ..
        } = entry;
        let text = CStr::from_bytes_until_nul(&event.0).unwrap().to_bytes();
        println!(
            "history-ledger {label} {a_idx} {dlev} {clev} {turn} {} {}",
            text.len(),
            text.last().copied().unwrap_or_default()
        );
        assert_eq!((*a_idx, *dlev, *clev, *turn), expected_fields, "{label}");
        assert_eq!(text, expected_text, "{label}");
    }

    let mut player = Player {
        depth: -7,
        lev: 33,
        ..Player::default()
    };
    let mut flags = [0; HIST_SIZE];
    flag_on(&mut flags, HIST_SIZE, HIST_ARTIFACT_UNKNOWN);
    flag_on(&mut flags, HIST_SIZE, HIST_USER_INPUT);
    let mut long_text = [b'x'; 84];
    long_text[78] = b'z';
    long_text[79] = b'q';
    let text = CString::new(long_text).unwrap();
    assert!(history_add_full(
        Some(&mut player),
        &mut flags,
        263,
        65_533,
        65_566,
        -87,
        Some(&text)
    ));
    check_counts("initial", &player.hist, 1, 20);
    check_entry(
        "explicit-fields",
        &player.hist.entries[0],
        (7, -3, 30, -87),
        &long_text[..79],
    );
    assert_eq!(player.hist.entries[0].r#type, flags);

    for turn in 1..40 {
        player.total_energy = turn * 100 + 99;
        assert!(history_add(
            Some(&mut player),
            Some(c"sample"),
            HIST_GENERIC
        ));
        match turn {
            19 => check_counts("initial-full", &player.hist, 20, 20),
            20 => check_counts("first-expansion", &player.hist, 21, 40),
            _ => (),
        }
    }
    check_counts("expanded-full", &player.hist, 40, 40);
    check_entry(
        "current-player",
        &player.hist.entries[39],
        (0, -7, 33, 39),
        b"sample",
    );
    let mut generic = [0; HIST_SIZE];
    flag_on(&mut generic, HIST_SIZE, HIST_GENERIC);
    assert_eq!(player.hist.entries[39].r#type, generic);

    let artifact = Artifact {
        aidx: 7,
        ..Artifact::default()
    };
    flags.fill(0);
    flag_on(&mut flags, HIST_SIZE, HIST_ARTIFACT_UNKNOWN);
    flag_on(&mut flags, HIST_SIZE, HIST_ARTIFACT_LOST);
    player.total_energy = 7_799;
    assert!(history_add_with_flags(
        &mut player,
        c"duplicate",
        &mut flags,
        Some(&artifact)
    ));
    check_counts("second-expansion", &player.hist, 41, 60);
    let different_artifact = Artifact {
        aidx: 263,
        ..Artifact::default()
    };
    assert!(!history_mark_artifact_known(
        &mut player.hist,
        &different_artifact
    ));
    assert!(history_mark_artifact_known(&mut player.hist, &artifact));
    let first = &player.hist.entries[0];
    let latest = &player.hist.entries[40];
    check_entry("current-artifact", latest, (7, -7, 33, 77), b"duplicate");
    let first_unknown = flag_has(&first.r#type, HIST_SIZE, HIST_ARTIFACT_UNKNOWN);
    let latest_unknown = flag_has(&latest.r#type, HIST_SIZE, HIST_ARTIFACT_UNKNOWN);
    let latest_known = flag_has(&latest.r#type, HIST_SIZE, HIST_ARTIFACT_KNOWN);
    let latest_lost = flag_has(&latest.r#type, HIST_SIZE, HIST_ARTIFACT_LOST);
    println!(
        "history-ledger reveal {} {} {} {} {}",
        u8::from(first_unknown),
        u8::from(latest_unknown),
        u8::from(latest_known),
        u8::from(latest_lost),
        player.hist.next
    );
    assert!(first_unknown && !latest_unknown && latest_known && latest_lost);
    assert_eq!(player.hist.next, 41);
}

/// Clear any existing history.
/// Port of `src/player-history.c:history_clear:56-67`.
pub fn history_clear(p: Option<&mut Player>) {
    p.expect("the player whose history is cleared").hist = PlayerHistory::default();
}

/// Whether any entry records the artifact as known.
/// Port of `src/player-history.c:history_is_artifact_known:139-153`.
pub fn history_is_artifact_known(p: Option<&mut Player>, artifact: Option<&Artifact>) -> bool {
    let p = p.expect("the player whose history is queried");
    let artifact = artifact.expect("the artifact being queried");
    history_entries(p).iter().rev().any(|entry| {
        flag_has(&entry.r#type, HIST_SIZE, HIST_ARTIFACT_KNOWN)
            && u32::from(entry.a_idx) == artifact.aidx
    })
}

/// Mark the latest matching entry as lost, or append an unknown lost entry.
/// Port of `src/player-history.c:history_lose_artifact:246-266`.
pub fn history_lose_artifact(
    game_data: &mut GameData,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    game_state: &mut GameState,
    p: Option<&mut Player>,
    artifact: Option<&Artifact>,
) {
    let p = p.expect("the player whose history records the loss");
    let artifact = artifact.expect("the lost artifact");
    if let Some(entry) = latest_artifact_entry(&mut p.hist, artifact) {
        flag_on(&mut entry.r#type, HIST_SIZE, HIST_ARTIFACT_LOST);
        return;
    }
    let mut flags = [0; HIST_SIZE];
    flag_on(&mut flags, HIST_SIZE, HIST_ARTIFACT_UNKNOWN);
    flag_on(&mut flags, HIST_SIZE, HIST_ARTIFACT_LOST);
    add_artifact_event(
        game_data,
        rng,
        messages,
        event_bus,
        game_state,
        p,
        ArtifactId(artifact.aidx),
        c"Missed %s",
        &mut flags,
    );
}

/// Reveal unknown artifacts for the final character dump.
/// Port of `src/player-history.c:history_unmask_unknown:272-283`.
pub fn history_unmask_unknown(p: Option<&mut Player>) {
    let h = &mut p.expect("the player whose history is revealed").hist;
    for entry in h.entries[..h.next].iter_mut().rev() {
        if flag_has(&entry.r#type, HIST_SIZE, HIST_ARTIFACT_UNKNOWN) {
            flag_off(&mut entry.r#type, HIST_SIZE, HIST_ARTIFACT_UNKNOWN);
            flag_on(&mut entry.r#type, HIST_SIZE, HIST_ARTIFACT_KNOWN);
        }
    }
}

/// Borrow the populated history entries in insertion order.
/// Port of `src/player-history.c:history_get_list:288-294`.
pub fn history_entries(p: &Player) -> &[HistoryInfo] {
    &p.hist.entries[..p.hist.next]
}

/// Replace the caller's copy with the currently populated history entries.
/// Port of `src/player-history.c:history_get_list:288-294`.
pub fn history_get_list(p: Option<&mut Player>, list: &mut Vec<HistoryInfo>) -> usize {
    let entries = history_entries(p.expect("the player whose history is listed"));
    list.clear();
    list.extend_from_slice(entries);
    entries.len()
}

/// Format a note with the original default capacity and return owned text.
/// Port of `src/player-history.c:history_expand_user_input:316-335`.
pub fn expand_history_note(note: &CStr, p: &Player, use_prefix: bool) -> CString {
    let mut buf = [0; PLAYER_NAME_LEN + 86];
    write_history_note(note, p, &mut buf, use_prefix).to_owned()
}

/// Format a note in the caller's buffer and return a view of the written text.
/// Use [`expand_history_note`] for an owned result without a supplied buffer.
/// Port of `src/player-history.c:history_expand_user_input:316-335`.
pub fn history_expand_user_input<'a>(
    _game_state: &'a mut GameState,
    note: Option<&'a CStr>,
    p: Option<&'a Player>,
    buf: Option<&'a mut [u8]>,
    len: usize,
    use_prefix: bool,
) -> Option<&'a CStr> {
    let buf = buf?;
    let note = note?;
    let p = p?;
    let limit = buf.len().min(len);
    (limit > 0).then(|| write_history_note(note, p, &mut buf[..limit], use_prefix))
}

fn write_history_note<'a>(
    note: &CStr,
    p: &Player,
    buf: &'a mut [u8],
    use_prefix: bool,
) -> &'a CStr {
    let prefix = VariadicArg::Text(if use_prefix { c"-- " } else { c"" }.to_owned());
    let name = CStr::from_bytes_until_nul(&p.full_name.0).expect("a terminated player name");
    let bytes = note.to_bytes_with_nul();
    let speech = bytes.strip_prefix(b"/say ");
    let action = bytes.strip_prefix(b"/me");
    let max = buf.len();
    if let Some(speech) = speech {
        let text = CStr::from_bytes_with_nul(speech).expect("a terminated note suffix");
        strnfmt(
            buf,
            max,
            Some(c"%s%s says: \"%s\""),
            &[
                prefix,
                VariadicArg::Text(name.to_owned()),
                VariadicArg::Text(text.to_owned()),
            ],
        );
    } else if let Some(action) = action {
        let text = CStr::from_bytes_with_nul(action).expect("a terminated note suffix");
        strnfmt(
            buf,
            max,
            Some(c"%s%s%s"),
            &[
                prefix,
                VariadicArg::Text(name.to_owned()),
                VariadicArg::Text(text.to_owned()),
            ],
        );
    } else {
        strnfmt(
            buf,
            max,
            Some(c"%sNote: %s"),
            &[prefix, VariadicArg::Text(note.to_owned())],
        );
    }
    CStr::from_bytes_until_nul(buf).expect("a terminated formatted note")
}
