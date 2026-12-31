#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::file::{file_open, file_read, file_skip, AngFile, FileMode, FileType, StdHost};
use crate::base::util::{quit, Log, Quit};
use crate::cave::square::square_in_bounds;
use crate::game::event::event_signal_message;
use crate::game::world::make_noise;
use crate::list::message::MSG_BIRTH;
use crate::obj::knowledge::update_player_object_knowledge;
use crate::player::types::Player;
use crate::types::event::GameEventType;
use crate::types::misc::Loc;
use crate::types::savefile::SaveReader;
use crate::types::state::{
    ChunkList, CommandQueue, EventBus, GameData, GameState, Messages, Paths, Rng, Terminals,
};
use std::ffi::{CStr, CString};

/// Game and terminal state available to the save block decoders.
pub struct SaveLoadContext<'a> {
    pub paths: &'a Paths,
    pub data: &'a mut GameData,
    pub state: &'a mut GameState,
    pub player: &'a mut Player,
    pub chunk_list: &'a mut ChunkList,
    pub rng: &'a mut Rng,
    pub messages: &'a mut Messages,
    pub commands: &'a mut CommandQueue,
    pub terminals: &'a mut Terminals,
}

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

type DecodeSaveBlock<C> = fn(&mut SaveReader, &mut C, &mut dyn Log) -> Result<bool, Quit>;

struct SaveBlockLoader<'a, C> {
    name: &'a CStr,
    version: u32,
    decode: DecodeSaveBlock<C>,
}

/// Pick the first registered decoder with the block's name and version.
/// Port of `src/savefile.c:find_loader:507-521`.
fn find_loader<C>(
    block: &BlockHeader,
    loaders: &[SaveBlockLoader<'_, C>],
) -> Option<DecodeSaveBlock<C>> {
    loaders
        .iter()
        .find(|loader| loader.name == block.name.as_c_str() && loader.version == block.version)
        .map(|loader| loader.decode)
}

/// Read the save and dispatch every complete block to its registered decoder.
/// Port of `src/savefile.c:try_load:555-586`.
fn try_load<C>(
    file: &mut AngFile,
    loaders: &[SaveBlockLoader<'_, C>],
    context: &mut C,
    events: &mut EventBus,
    log: &mut dyn Log,
) -> Result<bool, Quit> {
    if !check_header(file) {
        note(
            events,
            Some(c"Savefile is corrupted -- incorrect file header."),
        );
        return Ok(false);
    }

    let mut reader = SaveReader::default();
    loop {
        let block = match next_blockheader(file) {
            Ok(Some(block)) => block,
            Ok(None) => return Ok(true),
            Err(()) => {
                note(
                    events,
                    Some(c"Savefile is corrupted -- block header mangled."),
                );
                return Ok(false);
            }
        };
        let Some(decode) = find_loader(&block, loaders) else {
            note(events, Some(c"Savefile block can't be read."));
            note(
                events,
                Some(c"Maybe try and load the savefile in an earlier version of Angband."),
            );
            return Ok(false);
        };
        if load_block(file, &block, &mut reader) && decode(&mut reader, context, log)? {
            continue;
        }
        let mut buffer = crate::base::form::FormatBuffer::default();
        let message = crate::base::form::format(
            &mut buffer,
            Some(c"Savefile corrupted - Couldn't load block %s"),
            &[crate::types::state::VariadicArg::Text(block.name)],
        );
        note(events, Some(message));
        return Ok(false);
    }
}

/// Finalize the character after reading and closing an opened savefile.
/// Port of the tail of `src/savefile.c:savefile_load:648-677`.
fn finalize_save_load(
    context: &mut SaveLoadContext<'_>,
    events: &mut EventBus,
    log: &mut dyn Log,
    character_generated: &mut bool,
    cheat_death: bool,
) {
    const NOSCORE_WIZARD: u16 = 0x0002; // src/player.h:95

    if context.player.is_dead && cheat_death {
        context.player.is_dead = false;
        context.player.chp = context.player.mhp;
        context.player.noscore |= NOSCORE_WIZARD;
    }

    if !context.player.is_dead {
        update_player_object_knowledge(
            context.data,
            context.state,
            context.messages,
            events,
            context.player,
        );

        let origin = context.player.noise_grid;
        let falloff = context.player.noise_falloff;
        if context.state.character_dungeon && origin != Loc::default() {
            let cave = context
                .state
                .cave
                .and_then(|id| context.state.chunk_mut(id));
            if let Some(cave) = cave.filter(|chunk| square_in_bounds(chunk, origin)) {
                make_noise(
                    context.data,
                    cave,
                    log,
                    Some(context.player),
                    Some(&origin),
                    Some(&falloff),
                );
            }
        }
    }

    *character_generated = true;
    context.player.upkeep.playing = true;
}

/// Skip an uninterpreted padded payload.
/// Port of `src/savefile.c:skip_block:547-550`.
fn skip_block(file: &mut AngFile, block: &BlockHeader) -> bool {
    i32::try_from(block.padded_size).is_ok_and(|size| file_skip(file, size))
}

/// Read one byte and update the block's position and checksum.
/// Port of `src/savefile.c:sf_get:208-216`.
fn sf_get(reader: &mut SaveReader, log: &mut dyn Log) -> Result<u8, Quit> {
    let codec = &mut reader.codec;
    let Some(&byte) = codec.buffer.get(codec.buffer_pos as usize) else {
        return Err(quit(
            log,
            Some(c"Broken savefile - probably from a development version"),
        ));
    };
    codec.buffer_check = codec.buffer_check.wrapping_add(u32::from(byte));
    codec.buffer_pos += 1;
    Ok(byte)
}

/// Read and account for one byte from the current savefile block.
/// Port of `src/savefile.c:rd_byte:264-267`.
pub fn rd_byte(
    reader: &mut SaveReader,
    log: &mut dyn Log,
    output: Option<&mut u8>,
) -> Result<(), Quit> {
    let byte = sf_get(reader, log)?;
    if let Some(output) = output {
        *output = byte;
    }
    Ok(())
}

/// Discard bytes from the active block through the checked reader.
/// Port of `src/savefile.c:strip_bytes:308-312`.
pub fn strip_bytes(save_reader: &mut SaveReader, log: &mut dyn Log, n: i32) -> Result<(), Quit> {
    // A negative counter continues until the finite block reports a short read.
    // Widen it so decrementing cannot overflow the signed input type.
    let mut remaining = i64::from(n);
    while remaining != 0 {
        rd_byte(save_reader, log, None)?;
        remaining -= 1;
    }
    Ok(())
}

fn read_little_endian(
    reader: &mut SaveReader,
    log: &mut dyn Log,
    width: usize,
    mut write: impl FnMut(u32),
) -> Result<(), Quit> {
    let mut value = 0;
    for offset in 0..width {
        value |= u32::from(sf_get(reader, log)?) << (8 * offset);
        // The C accessors update the destination after every successful byte.
        write(value);
    }
    Ok(())
}

/// Read an unsigned 16-bit value from the active block.
/// Port of `src/savefile.c:rd_u16b:269-273`.
pub fn rd_u16b(
    reader: &mut SaveReader,
    log: &mut dyn Log,
    mut output: Option<&mut u16>,
) -> Result<(), Quit> {
    read_little_endian(reader, log, 2, |value| {
        if let Some(output) = output.as_deref_mut() {
            *output = value as u16;
        }
    })
}

/// Read a signed 16-bit value from the active block.
/// Port of `src/savefile.c:rd_s16b:275-278`.
pub fn rd_s16b(
    reader: &mut SaveReader,
    log: &mut dyn Log,
    mut output: Option<&mut i16>,
) -> Result<(), Quit> {
    read_little_endian(reader, log, 2, |value| {
        if let Some(output) = output.as_deref_mut() {
            *output = value as i16;
        }
    })
}

/// Read an unsigned 32-bit value from the active block.
/// Port of `src/savefile.c:rd_u32b:280-286`.
pub fn rd_u32b(
    reader: &mut SaveReader,
    log: &mut dyn Log,
    mut output: Option<&mut u32>,
) -> Result<(), Quit> {
    read_little_endian(reader, log, 4, |value| {
        if let Some(output) = output.as_deref_mut() {
            *output = value;
        }
    })
}

/// Read a signed 32-bit value from the active block.
/// Port of `src/savefile.c:rd_s32b:288-291`.
pub fn rd_s32b(
    reader: &mut SaveReader,
    log: &mut dyn Log,
    mut output: Option<&mut i32>,
) -> Result<(), Quit> {
    read_little_endian(reader, log, 4, |value| {
        if let Some(output) = output.as_deref_mut() {
            *output = value as i32;
        }
    })
}

/// Consume a delimited string and retain the prefix that fits the destination.
/// Port of `src/savefile.c:rd_string:293-306`.
pub fn rd_string(
    reader: &mut SaveReader,
    log: &mut dyn Log,
    str: &mut [u8],
    max: i32,
) -> Result<(), Quit> {
    let capacity = usize::try_from(max).unwrap_or_default().min(str.len());
    let output = &mut str[..capacity];
    let mut slots = output.iter_mut();
    loop {
        let mut byte = 0;
        rd_byte(reader, log, Some(&mut byte))?;
        if let Some(slot) = slots.next() {
            *slot = byte;
        }
        if byte == 0 {
            break;
        }
    }
    if let Some(last) = output.last_mut() {
        *last = 0;
    }
    Ok(())
}

/// Read a description into the preview's C string capacity.
/// Port of `src/savefile.c:get_desc:590-593`.
fn get_desc(reader: &mut SaveReader) -> Option<&CStr> {
    struct PreviewLog;
    impl Log for PreviewLog {
        fn plog_aux(&mut self, _: &CStr) -> bool {
            true
        }
    }

    let mut text = [0; 120];
    rd_string(reader, &mut PreviewLog, &mut text, 120).ok()?;
    let description = CStr::from_bytes_until_nul(&text).ok()?;
    let buffer = &mut reader.codec.buffer;
    buffer.clear();
    buffer.extend_from_slice(description.to_bytes_with_nul());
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
fn save_read_finalization_matches_pinned_c() {
    use crate::base::bitflag::flag_on;
    use crate::base::file::file_close;
    use crate::base::quark::quarks_init;
    use crate::cave::cave_new;
    use crate::game::event::event_add_handler;
    use crate::list::terrain::{FEAT_FLOOR, FEAT_GRANITE, FEAT_MAX, FEAT_PERM};
    use crate::list::terrain_flags::TF_NO_FLOW;
    use crate::list::tvals::TV_FLASK;
    use crate::obj::types::{Object, ObjectKind, OBJ_NOTICE_ASSESSED};
    use crate::types::cave::{Feature, TF_SIZE};
    use crate::types::event::GameEventData;
    use crate::types::misc::{AngbandConstants, HostDataId, ObjectId, ObjectKindId};
    use std::sync::Mutex;
    use std::time::{SystemTime, UNIX_EPOCH};

    static TRACE: Mutex<String> = Mutex::new(String::new());

    struct TestLog;
    impl Log for TestLog {}

    fn observe_event(
        event: GameEventType,
        data: Option<&mut GameEventData>,
        _: Option<HostDataId>,
    ) {
        let marker = match event {
            GameEventType::EVENT_INITSTATUS => {
                let Some(GameEventData::Message(message)) = data else {
                    panic!("expected a loading message");
                };
                assert_eq!(message.r#type, MSG_BIRTH);
                assert_eq!(
                    message.msg.as_deref(),
                    Some("Savefile is corrupted -- incorrect file header.")
                );
                'B'
            }
            GameEventType::EVENT_INVENTORY => 'I',
            GameEventType::EVENT_EQUIPMENT => 'E',
            _ => panic!("unexpected finalization event {event:?}"),
        };
        TRACE.lock().unwrap().push(marker);
    }

    let mut events = EventBus::default();
    for event in [
        GameEventType::EVENT_INITSTATUS,
        GameEventType::EVENT_INVENTORY,
        GameEventType::EVENT_EQUIPMENT,
    ] {
        event_add_handler(&mut events, event, observe_event, None);
    }
    let mut rows =
        include_str!("../../../../parity/tests/fixtures/save-load-finalization.tsv").lines();
    assert_eq!(
        rows.next(),
        Some("case\tgood_header\tdead_in\tcheat\tdungeon\tcave\torigin_x\torigin_y\tok\tdead\thp\tnoscore\tgenerated\tplaying\tpval\tnoise_x\tnoise_y\tfalloff\tevents\theatmap")
    );
    assert_eq!(rows.clone().count(), 13);
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!("angband-save-finalization-{nonce}"));
    let path_c = CString::new(path.as_os_str().as_encoded_bytes()).unwrap();
    for row in rows {
        let fields: Vec<_> = row.split('\t').collect();
        let [case, good_header, dead_in, cheat, dungeon, with_cave, origin_x, origin_y, ok, dead, hp, noscore, generated, playing, pval, noise_x, noise_y, falloff, trace, heatmap] =
            fields.as_slice()
        else {
            panic!("invalid save finalization fixture row: {row}");
        };
        let origin = Loc {
            x: origin_x.parse().unwrap(),
            y: origin_y.parse().unwrap(),
        };
        let mut data = GameData {
            constants: AngbandConstants {
                ordinary_kind_max: 2,
                level_monster_max: 2,
                max_hearing: 20,
                ..AngbandConstants::default()
            },
            features: vec![Feature::default(); FEAT_MAX as usize],
            ..GameData::default()
        };
        data.object_kinds.records = vec![
            ObjectKind::default(),
            ObjectKind {
                kidx: 1,
                tval: TV_FLASK,
                ..ObjectKind::default()
            },
        ];
        for feat in [FEAT_GRANITE, FEAT_PERM] {
            flag_on(&mut data.features[feat as usize].flags, TF_SIZE, TF_NO_FLOW);
        }
        let mut state = GameState {
            character_dungeon: *dungeon == "1",
            ..GameState::default()
        };
        quarks_init(&mut state.quarks);
        if *with_cave == "1" {
            let id = cave_new(&data, &mut state, 7, 9).unwrap();
            state.cave = Some(id);
            let cave = state.chunk_mut(id).unwrap();
            for (y, row) in cave.squares.iter_mut().enumerate() {
                for (x, square) in row.iter_mut().enumerate() {
                    let edge = x == 0 || y == 0 || x == 8 || y == 6;
                    square.feat = if edge {
                        FEAT_PERM
                    } else if x == 4 && y != 5 {
                        FEAT_GRANITE
                    } else {
                        FEAT_FLOOR
                    } as u8;
                    cave.noise.grids[y][x] = if edge { 77 } else { 88 };
                }
            }
        }
        let kind = Some(ObjectKindId(1));
        let mut player = Player {
            grid: Loc { x: 2, y: 1 },
            noise_grid: origin,
            noise_falloff: 2,
            is_dead: *dead_in == "1",
            mhp: 37,
            chp: if *dead_in == "1" { -3 } else { 12 },
            noscore: 0x0010,
            obj_k: Some(Box::default()),
            gear: Some(ObjectId(0)),
            gear_k: Some(ObjectId(0)),
            gear_slots: vec![Some(Object {
                kind,
                tval: TV_FLASK as u8,
                number: 1,
                pval: 23,
                known: Some(ObjectId(0)),
                ..Object::default()
            })],
            known_gear_slots: vec![Some(Object {
                kind,
                tval: TV_FLASK as u8,
                number: 1,
                pval: 7,
                notice: OBJ_NOTICE_ASSESSED as u8,
                ..Object::default()
            })],
            ..Player::default()
        };
        let mut context = SaveLoadContext {
            paths: &Paths::default(),
            data: &mut data,
            state: &mut state,
            player: &mut player,
            chunk_list: &mut ChunkList::default(),
            rng: &mut Rng::default(),
            messages: &mut Messages::default(),
            commands: &mut CommandQueue::default(),
            terminals: &mut Terminals::default(),
        };
        let mut character_generated = false;
        let mut log = TestLog;
        let header = if *good_header == "1" {
            b"SaveVNLA"
        } else {
            b"Bad!VNLA"
        };
        std::fs::write(&path, header).unwrap();
        let mut file = file_open(&mut StdHost, &path_c, FileMode::Read, FileType::Text).unwrap();
        let read = try_load(&mut file, &[], &mut context, &mut events, &mut log).unwrap();
        assert!(file_close(file));
        std::fs::remove_file(&path).unwrap();
        finalize_save_load(
            &mut context,
            &mut events,
            &mut log,
            &mut character_generated,
            *cheat == "1",
        );

        assert_eq!(read, *ok == "1", "{case}");
        assert_eq!(player.is_dead, *dead == "1", "{case}");
        assert_eq!(player.chp, hp.parse::<i16>().unwrap(), "{case}");
        assert_eq!(player.noscore, noscore.parse::<u16>().unwrap(), "{case}");
        assert_eq!(character_generated, *generated == "1", "{case}");
        assert_eq!(player.upkeep.playing, *playing == "1", "{case}");
        assert_eq!(
            player.known_gear_slots[0].as_ref().unwrap().pval,
            pval.parse::<i16>().unwrap(),
            "{case}"
        );
        assert_eq!(
            player.noise_grid.x,
            noise_x.parse::<i32>().unwrap(),
            "{case}"
        );
        assert_eq!(
            player.noise_grid.y,
            noise_y.parse::<i32>().unwrap(),
            "{case}"
        );
        assert_eq!(
            player.noise_falloff,
            falloff.parse::<u16>().unwrap(),
            "{case}"
        );
        assert_eq!(
            std::mem::take(&mut *TRACE.lock().unwrap()),
            *trace,
            "{case}"
        );
        if let Some(cave) = state.cave.and_then(|id| state.chunk(id)) {
            let expected: Vec<u16> = heatmap
                .split(',')
                .map(|noise| noise.parse().unwrap())
                .collect();
            let actual: Vec<u16> = cave.noise.grids.iter().flatten().copied().collect();
            assert_eq!(actual, expected, "{case}");
        } else {
            assert_eq!(*heatmap, "-", "{case}");
        }
    }
}

#[test]
fn save_block_dispatch_matches_pinned_c() {
    use crate::game::event::event_add_handler;
    use crate::types::event::GameEventData;
    use crate::types::misc::HostDataId;
    use std::fmt::Write;
    use std::sync::Mutex;
    use std::time::{SystemTime, UNIX_EPOCH};

    static TRACE: Mutex<String> = Mutex::new(String::new());

    struct TestLog;
    impl Log for TestLog {
        fn plog_aux(&mut self, _: &CStr) -> bool {
            true
        }
    }

    fn observe_note(event: GameEventType, data: Option<&mut GameEventData>, _: Option<HostDataId>) {
        assert_eq!(event, GameEventType::EVENT_INITSTATUS);
        let Some(GameEventData::Message(message)) = data else {
            panic!("expected a loading message");
        };
        let message = message.msg.as_deref().expect("a loading message has text");
        write!(TRACE.lock().unwrap(), "N{message}|").unwrap();
    }

    fn decode<const ID: u8>(
        reader: &mut SaveReader,
        calls: &mut Vec<u8>,
        log: &mut dyn Log,
    ) -> Result<bool, Quit> {
        calls.push(ID);
        let len = reader.codec.buffer.len();
        let last = reader
            .codec
            .buffer
            .last()
            .map_or(-1, |byte| i32::from(*byte));
        let first = if len == 0 {
            -1
        } else {
            let mut first = 0;
            rd_byte(reader, log, Some(&mut first))?;
            i32::from(first)
        };
        write!(TRACE.lock().unwrap(), "D{ID}:{len}:{first}:{last}|").unwrap();
        Ok(ID != 3)
    }

    let loaders = [
        SaveBlockLoader {
            name: c"data",
            version: 1,
            decode: decode::<1>,
        },
        SaveBlockLoader {
            name: c"data",
            version: 2,
            decode: decode::<2>,
        },
        SaveBlockLoader {
            name: c"data",
            version: 1,
            decode: decode::<3>,
        },
        SaveBlockLoader {
            name: c"reject",
            version: 1,
            decode: decode::<3>,
        },
    ];
    let mut events = EventBus::default();
    event_add_handler(
        &mut events,
        GameEventType::EVENT_INITSTATUS,
        observe_note,
        None,
    );
    let fixture = include_str!("../../../../parity/tests/fixtures/save-block-dispatch.tsv");
    let mut rows = fixture.lines();
    assert_eq!(rows.next(), Some("case\tinput\ttrace"));
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    for row in rows {
        let fields: Vec<_> = row.split('\t').collect();
        let [case, input, expected] = fields.as_slice() else {
            panic!("invalid save block fixture row {row}");
        };
        let data: Vec<_> = (0..input.len())
            .step_by(2)
            .map(|index| u8::from_str_radix(&input[index..index + 2], 16).unwrap())
            .collect();
        let path = std::env::temp_dir().join(format!("angband-save-dispatch-{nonce}-{case}"));
        std::fs::write(&path, data).unwrap();
        let path_c = CString::new(path.as_os_str().as_encoded_bytes()).unwrap();
        let mut file = file_open(&mut StdHost, &path_c, FileMode::Read, FileType::Raw)
            .expect("the synthetic savefile exists");
        let mut calls = Vec::new();
        let result = try_load(&mut file, &loaders, &mut calls, &mut events, &mut TestLog);
        drop(file);
        std::fs::remove_file(path).unwrap();
        let mut trace = std::mem::take(&mut *TRACE.lock().unwrap());
        write!(trace, "R{}", u8::from(result.unwrap())).unwrap();
        assert_eq!(trace, *expected, "{case}");
        assert_eq!(
            calls.len(),
            trace
                .split('|')
                .filter(|item| item.starts_with('D'))
                .count()
        );
    }
}

#[test]
fn save_decoder_matches_c_reads() {
    use crate::types::savefile::SaveCodecState;

    #[derive(Default)]
    struct CaptureLog {
        events: Vec<CString>,
    }
    impl Log for CaptureLog {
        fn quit_aux(&mut self, message: Option<&CStr>) {
            self.events.push(message.unwrap().to_owned());
        }

        fn plog_aux(&mut self, message: &CStr) -> bool {
            self.events.push(message.to_owned());
            true
        }
    }

    fn decode_hex(input: &str) -> Vec<u8> {
        (0..input.len())
            .step_by(2)
            .map(|index| u8::from_str_radix(&input[index..index + 2], 16).unwrap())
            .collect()
    }

    let mut cases = include_str!("../../../../parity/tests/fixtures/save-decoder.tsv").lines();
    assert_eq!(
        cases.next(),
        Some("case\tinput\tmax\tstart\tinitial_check\tstatus\toutput\tposition\tchecksum"),
    );
    for row in cases {
        let fields: Vec<&str> = row.split('\t').collect();
        let [name, input, max, start, initial_check, status, expected, position, checksum] =
            fields.as_slice()
        else {
            panic!("invalid decoder fixture row {row}");
        };
        let buffer = if *input == "-" {
            Vec::new()
        } else {
            decode_hex(input)
        };
        let mut reader = SaveReader {
            codec: SaveCodecState {
                buffer,
                buffer_pos: start.parse().unwrap(),
                buffer_check: initial_check.parse().unwrap(),
            },
            ..SaveReader::default()
        };
        let mut log = CaptureLog::default();
        let mut output = [0xaa; 6];
        let max: i32 = max.parse().unwrap();
        let result = if max == 0 {
            rd_byte(&mut reader, &mut log, Some(&mut output[0]))
        } else {
            rd_string(&mut reader, &mut log, &mut output, max)
        };
        if *status == "broken" {
            let message = c"Broken savefile - probably from a development version";
            assert_eq!(result, Err(Quit::Fatal(message.to_owned())), "{name}");
            assert_eq!(
                log.events,
                [message.to_owned(), message.to_owned()],
                "{name}"
            );
        } else {
            assert_eq!(*status, "ok", "{name}");
            assert_eq!(result, Ok(()), "{name}");
            assert!(log.events.is_empty(), "{name}");
        }
        assert_eq!(output.as_slice(), decode_hex(expected), "{name}");
        assert_eq!(
            reader.codec.buffer_pos,
            position.parse::<u32>().unwrap(),
            "{name}"
        );
        assert_eq!(
            reader.codec.buffer_check,
            checksum.parse::<u32>().unwrap(),
            "{name}"
        );
    }

    let mut reader = SaveReader::default();
    reader.codec.buffer = b"abc\0d\0".to_vec();
    let mut log = CaptureLog::default();
    let mut narrow = [0xff; 2];
    rd_string(&mut reader, &mut log, &mut narrow, 5).unwrap();
    assert_eq!(narrow, *b"a\0");
    rd_string(&mut reader, &mut log, &mut [], 0).unwrap();
    assert_eq!(reader.codec.buffer_pos, 6);
}

#[test]
fn discarded_save_bytes_match_pinned_c() {
    use crate::types::savefile::SaveCodecState;

    #[derive(Default)]
    struct TestLog(Option<CString>);
    impl Log for TestLog {
        fn quit_aux(&mut self, message: Option<&CStr>) {
            self.0 = message.map(CStr::to_owned);
        }

        fn plog_aux(&mut self, _: &CStr) -> bool {
            true
        }
    }

    let mut rows = include_str!("../../../../parity/tests/fixtures/save-byte-discard.tsv").lines();
    assert_eq!(
        rows.next(),
        Some("scenario\tpayload\tstart\tinitial_checksum\tcount\tstatus\tposition\tchecksum")
    );
    assert_eq!(rows.clone().count(), 10);
    for row in rows {
        let fields: Vec<_> = row.split('\t').collect();
        let [case, payload, start, initial_checksum, count, status, position, checksum] =
            fields.as_slice()
        else {
            panic!("invalid discard fixture row {row}");
        };
        let hex = if *payload == "-" { "" } else { payload };
        let buffer = (0..hex.len())
            .step_by(2)
            .map(|index| u8::from_str_radix(&hex[index..index + 2], 16).unwrap())
            .collect();
        let initial = SaveReader {
            codec: SaveCodecState {
                buffer,
                buffer_pos: start.parse().unwrap(),
                buffer_check: initial_checksum.parse().unwrap(),
            },
            ..SaveReader::default()
        };
        let message = c"Broken savefile - probably from a development version";
        let expected = match *status {
            "ok" => Ok(()),
            "broken" => Err(Quit::Fatal(message.to_owned())),
            _ => panic!("unknown discard status {status}"),
        };
        let count: i32 = count.parse().unwrap();
        let mut reader = initial.clone();
        let mut log = TestLog::default();
        assert_eq!(
            strip_bytes(&mut reader, &mut log, count),
            expected,
            "{case}"
        );
        assert_eq!(
            log.0.as_deref(),
            expected.is_err().then_some(message),
            "{case}"
        );
        assert_eq!(
            reader.codec.buffer_pos,
            position.parse::<u32>().unwrap(),
            "{case}"
        );
        assert_eq!(
            reader.codec.buffer_check,
            checksum.parse::<u32>().unwrap(),
            "{case}"
        );
        assert_eq!(reader.codec.buffer, initial.codec.buffer, "{case}");

        if count < 0 {
            // Use the finite negative-count outcome as the Rust boundary check.
            let mut minimum = initial;
            assert_eq!(
                strip_bytes(&mut minimum, &mut TestLog::default(), i32::MIN),
                expected
            );
            assert_eq!(minimum, reader);
        }
    }
}

#[test]
fn save_block_integers_match_pinned_c() {
    use crate::types::savefile::SaveCodecState;

    struct TestLog;
    impl Log for TestLog {
        fn plog_aux(&mut self, _: &CStr) -> bool {
            true
        }
    }

    let mut cases =
        include_str!("../../../../parity/tests/fixtures/save-block-integers.tsv").lines();
    assert_eq!(
        cases.next(),
        Some("kind\tcase\tinput\tstart\tinitial_check\tstatus\toutput\tposition\tchecksum"),
    );
    for row in cases {
        let fields: Vec<&str> = row.split('\t').collect();
        let [kind, _, input, start, initial_check, status, expected, position, checksum] =
            fields.as_slice()
        else {
            panic!("invalid integer fixture row {row}");
        };
        let hex = match *input {
            "-" => "",
            hex => hex,
        };
        let buffer = (0..hex.len())
            .step_by(2)
            .map(|index| u8::from_str_radix(&hex[index..index + 2], 16).unwrap())
            .collect();
        let mut reader = SaveReader {
            codec: SaveCodecState {
                buffer,
                buffer_pos: start.parse().unwrap(),
                buffer_check: initial_check.parse().unwrap(),
            },
            ..SaveReader::default()
        };
        let mut discarded = reader.clone();
        let (result, output) = match *kind {
            "u16" => {
                let mut value = 0xa5a5;
                let result = rd_u16b(&mut reader, &mut TestLog, Some(&mut value));
                (result, i64::from(value))
            }
            "s16" => {
                let mut value = 0xa5a5_u16 as i16;
                let result = rd_s16b(&mut reader, &mut TestLog, Some(&mut value));
                (result, i64::from(value))
            }
            "u32" => {
                let mut value = 0xa5a5_a5a5;
                let result = rd_u32b(&mut reader, &mut TestLog, Some(&mut value));
                (result, i64::from(value))
            }
            "s32" => {
                let mut value = 0xa5a5_a5a5_u32 as i32;
                let result = rd_s32b(&mut reader, &mut TestLog, Some(&mut value));
                (result, i64::from(value))
            }
            _ => panic!("unknown reader {kind}"),
        };
        let discard_result = match *kind {
            "u16" => rd_u16b(&mut discarded, &mut TestLog, None),
            "s16" => rd_s16b(&mut discarded, &mut TestLog, None),
            "u32" => rd_u32b(&mut discarded, &mut TestLog, None),
            "s32" => rd_s32b(&mut discarded, &mut TestLog, None),
            _ => unreachable!("unknown reader {kind}"),
        };
        let expected_result = match *status {
            "broken" => Err(Quit::Fatal(
                c"Broken savefile - probably from a development version".to_owned(),
            )),
            "ok" => Ok(()),
            _ => panic!("unknown status {status}"),
        };
        assert_eq!(result, expected_result, "{row}");
        assert_eq!(discard_result, expected_result, "{row}");
        assert_eq!(output, expected.parse::<i64>().unwrap(), "{row}");
        assert_eq!(
            reader.codec.buffer_pos,
            position.parse::<u32>().unwrap(),
            "{row}"
        );
        assert_eq!(
            reader.codec.buffer_check,
            checksum.parse::<u32>().unwrap(),
            "{row}"
        );
        assert_eq!(discarded, reader, "{row}");
    }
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
/// Rust ownership signature.
/// Port of `src/savefile.c:savefile_load:632-680`.
pub fn savefile_load(
    context: &mut SaveLoadContext<'_>,
    events: &mut EventBus,
    log: &mut dyn Log,
    character_generated: &mut bool,
    path: Option<&CStr>,
    cheat_death: bool,
) -> Result<bool, Quit> {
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
