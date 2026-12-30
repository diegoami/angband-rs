#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::file::{file_open, file_read, file_skip, AngFile, FileMode, FileType, StdHost};
use crate::base::util::Quit;
use crate::game::event::event_signal_message;
use crate::list::message::MSG_BIRTH;
use crate::types::event::GameEventType;
use crate::types::savefile::SaveReader;
use crate::types::state::EventBus;
use std::ffi::{CStr, CString};

/// Tell the UI something about loading the game.
/// Port of `src/savefile.c:note:180-183`.
pub fn note(event_bus: &mut EventBus, message: Option<&CStr>) {
    let message = message.map(CStr::to_string_lossy);
    event_signal_message(
        event_bus,
        GameEventType::EVENT_INITSTATUS,
        MSG_BIRTH,
        message.as_deref(),
    );
}

#[derive(Debug, PartialEq, Eq)]
struct BlockHeader {
    name: CString,
    version: u32,
    padded_size: u32,
}

/// Read and check the save magic and variant identifier.
/// Port of `src/savefile.c:check_header:461-470`.
fn check_header(file: &mut AngFile) -> bool {
    let mut header = [0; 8];
    let length = header.len();
    file_read(file, &mut header, length) == length as i32 && &header == b"SaveVNLA"
}

/// Read a block header, distinguishing clean EOF from a malformed header.
/// Port of `src/savefile.c:next_blockheader:475-502`.
fn next_blockheader(file: &mut AngFile) -> Result<Option<BlockHeader>, ()> {
    let mut header = [0; 28];
    let length = header.len();
    match file_read(file, &mut header, length) {
        0 => return Ok(None),
        count if count == length as i32 && header[15] == 0 => {}
        _ => return Err(()),
    }
    let name = CStr::from_bytes_until_nul(&header[..16])
        .expect("the block name is terminated")
        .to_owned();
    let version = u32::from_le_bytes(header[16..20].try_into().unwrap());
    let size = u32::from_le_bytes(header[20..24].try_into().unwrap());
    let padded_size = size.wrapping_add(3) & !3;
    Ok(Some(BlockHeader {
        name,
        version,
        padded_size,
    }))
}

/// Read one complete padded payload before a decoder can see it.
/// Port of `src/savefile.c:load_block:526-542`.
fn load_block(file: &mut AngFile, block: &BlockHeader, reader: &mut SaveReader) -> bool {
    let codec = &mut reader.codec;
    codec.buffer.clear();
    codec.buffer_pos = 0;
    codec.buffer_check = 0;
    let mut remaining = block.padded_size as usize;
    let mut bytes = [0; 8192];
    while remaining > 0 {
        let count = remaining.min(bytes.len());
        if file_read(file, &mut bytes, count) != count as i32
            || codec.buffer.try_reserve(count).is_err()
        {
            codec.buffer.clear();
            return false;
        }
        codec.buffer.extend_from_slice(&bytes[..count]);
        remaining -= count;
    }
    true
}

/// Skip an uninterpreted padded payload.
/// Port of `src/savefile.c:skip_block:547-550`.
fn skip_block(file: &mut AngFile, block: &BlockHeader) -> bool {
    i32::try_from(block.padded_size).is_ok_and(|size| file_skip(file, size))
}

/// Trim the owned payload to the preview's C string capacity.
/// Port of `src/savefile.c:get_desc:590-593`.
fn get_desc(reader: &mut SaveReader) -> Option<&CStr> {
    let buffer = &mut reader.codec.buffer;
    let length = buffer.iter().position(|&byte| byte == 0)?;
    buffer.truncate(length.min(119) + 1);
    *buffer.last_mut()? = 0;
    CStr::from_bytes_with_nul(buffer).ok()
}

/// Read the description of a saved game with the normal block scanner.
/// Port of `src/savefile.c:savefile_get_description:599-626`.
pub fn savefile_get_description<'a>(
    save_reader: &'a mut SaveReader,
    path: Option<&CStr>,
) -> Option<&'a CStr> {
    let mut file = file_open(&mut StdHost, path?, FileMode::Read, FileType::Text)?;
    if !check_header(&mut file) {
        return Some(c"Invalid savefile");
    }
    while let Ok(Some(block)) = next_blockheader(&mut file) {
        if block.name.as_c_str() == c"description" {
            return Some(if load_block(&mut file, &block, save_reader) {
                get_desc(save_reader).unwrap_or(c"")
            } else {
                c""
            });
        }
        if !skip_block(&mut file, &block) {
            break;
        }
    }
    Some(c"")
}

#[test]
fn saved_game_descriptions_match_pinned_c() {
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn decode_hex(input: &str) -> Vec<u8> {
        (0..input.len())
            .step_by(2)
            .map(|index| u8::from_str_radix(&input[index..index + 2], 16).unwrap())
            .collect()
    }

    let path = std::env::temp_dir().join(format!(
        "angband-save-description-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos(),
    ));
    let c_path = CString::new(path.as_os_str().as_encoded_bytes()).unwrap();
    let mut reader = SaveReader::default();
    let mut rows = include_str!("../../../../parity/tests/fixtures/save-description.tsv").lines();
    assert_eq!(rows.next(), Some("case\tinput\tpreview"));
    let mut seen = 0;
    for row in rows {
        let fields: Vec<_> = row.split('\t').collect();
        let [case, input, expected] = fields.as_slice() else {
            panic!("invalid fixture row {row}");
        };
        if *input != "missing" {
            fs::write(&path, decode_hex(input)).unwrap();
        }
        let expected = expected.strip_prefix("hex:").map(decode_hex);
        let actual = savefile_get_description(&mut reader, Some(&c_path)).map(CStr::to_bytes);
        assert_eq!(actual, expected.as_deref(), "{case}");
        seen += 1;
    }
    assert_eq!(seen, 13);

    let unterminated = b"SaveVNLAdescription\0\0\0\0\0\x01\0\0\0\x04\0\0\0\0\0\0\0abcd";
    fs::write(&path, unterminated).unwrap();
    assert_eq!(
        savefile_get_description(&mut reader, Some(&c_path)),
        Some(c"")
    );

    fs::remove_file(path).unwrap();
}

#[test]
fn headers_and_loading_notice_match_pinned_c() {
    use crate::base::file::{file_open, FileMode, FileType, StdHost};
    use crate::game::event::event_add_handler;
    use crate::types::event::GameEventData;
    use crate::types::misc::HostDataId;
    use std::fs;
    use std::sync::Mutex;
    use std::time::{SystemTime, UNIX_EPOCH};

    static NOTICES: Mutex<Vec<(Option<String>, i32)>> = Mutex::new(Vec::new());
    fn observe_note(event: GameEventType, data: Option<&mut GameEventData>, _: Option<HostDataId>) {
        assert_eq!(event, GameEventType::EVENT_INITSTATUS);
        let Some(GameEventData::Message(message)) = data else {
            panic!("expected a loading message");
        };
        NOTICES
            .lock()
            .unwrap()
            .push((message.msg.clone(), message.r#type));
    }

    let path = std::env::temp_dir().join(format!(
        "angband-save-headers-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos(),
    ));
    let c_path = CString::new(path.as_os_str().as_encoded_bytes()).unwrap();
    let mut bus = EventBus::default();
    event_add_handler(
        &mut bus,
        GameEventType::EVENT_INITSTATUS,
        observe_note,
        None,
    );

    let mut cases = 0;
    let mut rows = include_str!("../../../../parity/tests/fixtures/save-headers.tsv").lines();
    assert_eq!(
        rows.next(),
        Some("kind\tinput\tstatus\tname\tversion\tsize\tnext_byte")
    );
    for row in rows {
        let fields: Vec<&str> = row.split('\t').collect();
        if let ["note", text, expected_type] = fields.as_slice() {
            let text = (*text != "-").then(|| CString::new(*text).unwrap());
            note(&mut bus, text.as_deref());
            let expected = text.map(|value| value.into_string().unwrap());
            let actual = NOTICES.lock().unwrap().pop().unwrap();
            assert_eq!(actual, (expected, expected_type.parse().unwrap()), "{row}");
        } else {
            let [kind, input, expected_status, expected_name, expected_version, expected_size, expected_byte] =
                fields.as_slice()
            else {
                panic!("unexpected header row {row}");
            };
            let bytes: Vec<u8> = if *input == "-" {
                Vec::new()
            } else {
                (0..input.len())
                    .step_by(2)
                    .map(|index| u8::from_str_radix(&input[index..index + 2], 16).unwrap())
                    .collect()
            };
            fs::write(&path, bytes).unwrap();
            let mut file = file_open(&mut StdHost, &c_path, FileMode::Read, FileType::Raw).unwrap();
            let (status, name, version, size) = if *kind == "magic" {
                (i32::from(check_header(&mut file)), CString::default(), 0, 0)
            } else {
                match next_blockheader(&mut file) {
                    Ok(Some(block)) => (0, block.name, block.version, block.padded_size),
                    Ok(None) => (1, CString::default(), 0, 0),
                    Err(()) => (-1, CString::default(), 0, 0),
                }
            };
            let mut next = [0];
            let next_byte = if file_read(&mut file, &mut next, 1) == 1 {
                i32::from(next[0])
            } else {
                -1
            };
            assert_eq!(status, expected_status.parse::<i32>().unwrap(), "{row}");
            let expected_name = if *expected_name == "-" {
                ""
            } else {
                expected_name
            };
            assert_eq!(name.as_bytes(), expected_name.as_bytes(), "{row}");
            assert_eq!(version, expected_version.parse::<u32>().unwrap(), "{row}");
            assert_eq!(size, expected_size.parse::<u32>().unwrap(), "{row}");
            assert_eq!(next_byte, expected_byte.parse::<i32>().unwrap(), "{row}");
        }
        cases += 1;
    }
    assert_eq!(cases, 65);
    fs::remove_file(path).unwrap();
}

// BEGIN GENERATED SIGNATURE STUBS

/// ------------------------------------------------------------------------
/// Accessor functions
/// ------------------------------------------------------------------------
/// Port of `src/savefile.c:wr_byte:224-227`.
pub fn wr_byte(save_writer: &mut crate::types::savefile::SaveWriter, v: u8) {
    todo!()
}
/// Port of `src/savefile.c:wr_u16b:229-233`.
pub fn wr_u16b(save_writer: &mut crate::types::savefile::SaveWriter, v: u16) {
    todo!()
}
/// Port of `src/savefile.c:wr_s16b:235-238`.
pub fn wr_s16b(save_writer: &mut crate::types::savefile::SaveWriter, v: i16) {
    todo!()
}
/// Port of `src/savefile.c:wr_u32b:240-246`.
pub fn wr_u32b(save_writer: &mut crate::types::savefile::SaveWriter, v: u32) {
    todo!()
}
/// Port of `src/savefile.c:wr_s32b:248-251`.
pub fn wr_s32b(save_writer: &mut crate::types::savefile::SaveWriter, v: i32) {
    todo!()
}
/// Port of `src/savefile.c:wr_string:253-261`.
pub fn wr_string(
    save_writer: &mut crate::types::savefile::SaveWriter,
    str: Option<&std::ffi::CStr>,
) {
    todo!()
}
/// Reading bits
/// Rust ownership signature.
/// Port of `src/savefile.c:rd_byte:264-267`.
pub fn rd_byte(
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
    ip: Option<&mut u8>,
) -> Result<(), Quit> {
    todo!()
}
/// Port of `src/savefile.c:rd_u16b:269-273`.
pub fn rd_u16b(
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
    ip: Option<&mut u16>,
) {
    todo!()
}
/// Port of `src/savefile.c:rd_s16b:275-278`.
pub fn rd_s16b(
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
    ip: Option<&mut i16>,
) {
    todo!()
}
/// Port of `src/savefile.c:rd_u32b:280-286`.
pub fn rd_u32b(
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
    ip: Option<&mut u32>,
) {
    todo!()
}
/// Port of `src/savefile.c:rd_s32b:288-291`.
pub fn rd_s32b(
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
    ip: Option<&mut i32>,
) {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/savefile.c:rd_string:293-306`.
pub fn rd_string(
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
    str: &mut [u8],
    max: i32,
) -> Result<(), Quit> {
    todo!()
}
/// Port of `src/savefile.c:strip_bytes:308-312`.
pub fn strip_bytes(
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
    n: i32,
) {
    todo!()
}
/// Port of `src/savefile.c:pad_bytes:314-317`.
pub fn pad_bytes(save_writer: &mut crate::types::savefile::SaveWriter, n: i32) {
    todo!()
}
/// Attempt to save the player in a savefile
/// Port of `src/savefile.c:savefile_save:385-449`.
pub fn savefile_save(
    paths: &crate::types::state::Paths,
    player: &crate::player::types::Player,
    rng: &mut crate::types::state::Rng,
    game_state: &mut crate::types::state::GameState,
    save_writer: &mut crate::types::savefile::SaveWriter,
    path: Option<&std::ffi::CStr>,
) -> bool {
    todo!()
}
/// Load a savefile.
/// Port of `src/savefile.c:savefile_load:632-680`.
pub fn savefile_load(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
    path: Option<&std::ffi::CStr>,
    cheat_death: bool,
) -> bool {
    todo!()
}
/// Fill the given buffer with the panic save equivalent for a savefile.
///
/// \param buf Is the buffer to fill.  The result wil be an empty string if
/// the result can't fit in the given buffer or the savefile name or panic
/// save directory are invalid.
/// \param len Is the maximum number of characters that the buffer can hold.
/// \param path Is the name of the savefile to use.  The storage for that must
/// not overlap buffer.
/// Port of `src/savefile.c:savefile_get_panic_name:693-702`.
pub fn savefile_get_panic_name(
    paths: &crate::types::state::Paths,
    buf: &mut [u8],
    len: usize,
    path: Option<&std::ffi::CStr>,
) {
    todo!()
}
/// Port of `src/savefile.h:rd_monster_groups:104-104`.
pub fn rd_monster_groups() -> i32 {
    todo!()
}
/// Port of `src/savefile.h:wr_randarts:123-123`.
pub fn wr_randarts() {
    todo!()
}
/// Port of `src/savefile.h:wr_monster_groups:130-130`.
pub fn wr_monster_groups() {
    todo!()
}
/// Port of `src/savefile.h:wr_ghost:131-131`.
pub fn wr_ghost() {
    todo!()
}
// END GENERATED SIGNATURE STUBS
