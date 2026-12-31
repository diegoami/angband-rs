#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::savefile::{note, rd_byte, rd_s16b, rd_string, rd_u16b, rd_u32b, strip_bytes};
use crate::base::rand::{Rng, RAND_DEG};
use crate::base::util::{Log, Quit};
use crate::data::option::option_set;
use crate::game::message::{message_add, Messages};
use crate::player::spell::player_spells_init;
use crate::player::types::Player;
use crate::types::savefile::SaveReader;
use crate::types::state::{EventBus, GameData, Terminals};
use std::ffi::{CStr, CString};

/// Restore the saved RNG state and consume its compatibility words.
/// Port of `src/load.c:rd_randomizer:388-418`.
pub fn rd_randomizer(
    rng: &mut Rng,
    save_reader: &mut SaveReader,
    log: &mut dyn Log,
) -> Result<(), Quit> {
    rd_u32b(save_reader, log, Some(&mut rng.rand_value))?;
    rd_u32b(save_reader, log, Some(&mut rng.state_i))?;
    rng.state_i %= RAND_DEG as u32;

    for _ in 0..3 {
        rd_u32b(save_reader, log, None)?;
    }
    for word in &mut rng.state {
        rd_u32b(save_reader, log, Some(word))?;
    }
    for _ in RAND_DEG..59 {
        rd_u32b(save_reader, log, None)?;
    }

    rng.rand_quick = false;
    Ok(())
}

/// Restore the numeric settings, primary terminal sidebar, and named options.
/// Port of `src/load.c:rd_options:424-466`.
pub fn rd_options(
    player: &mut Player,
    save_reader: &mut SaveReader,
    terminals: &mut Terminals,
    log: &mut dyn Log,
) -> Result<(), Quit> {
    // Sidebar mode constants from src/ui-term.h:251-254.
    const SIDEBAR_LEFT: u8 = 0;
    const SIDEBAR_MAX: u8 = 3;

    rd_byte(save_reader, log, Some(&mut player.opts.delay_factor))?;
    rd_byte(save_reader, log, Some(&mut player.opts.hitpoint_warn))?;
    rd_byte(save_reader, log, Some(&mut player.opts.lazymove_delay))?;

    let mut value = 0;
    if let Some(primary) = terminals.windows[0].as_deref_mut() {
        rd_byte(save_reader, log, Some(&mut value))?;
        let mode = if value < SIDEBAR_MAX {
            value
        } else {
            SIDEBAR_LEFT
        };
        primary.sidebar_mode = i32::from(mode);
    } else {
        strip_bytes(save_reader, log, 1)?;
    }

    let mut name = [0; 40];
    let name_capacity = name.len() as i32;
    loop {
        rd_string(save_reader, log, &mut name, name_capacity)?;
        let name =
            CStr::from_bytes_until_nul(&name).expect("the reader terminates the option name");
        if name.is_empty() {
            return Ok(());
        }
        rd_byte(save_reader, log, Some(&mut value))?;
        option_set(player, Some(name), i32::from(value != 0));
    }
}

/// Append the saved messages in their encoded order through the live buffer.
/// Port of `src/load.c:rd_messages:471-495`.
pub fn rd_messages(
    messages: &mut Messages,
    save_reader: &mut SaveReader,
    log: &mut dyn Log,
) -> Result<(), Quit> {
    let mut count = 0;
    rd_s16b(save_reader, log, Some(&mut count))?;

    let mut text = [0; 128];
    for _ in 0..count {
        let mut kind = 0;
        rd_string(save_reader, log, &mut text, 128)?;
        rd_u16b(save_reader, log, Some(&mut kind))?;
        let message = CStr::from_bytes_until_nul(&text).expect("the reader terminates the message");
        message_add(messages, message, kind);
    }
    Ok(())
}

/// Restore the saved hitpoint progression up to the encoded level count.
/// Port of `src/load.c:rd_player_hp:1082-1099`.
pub fn rd_player_hp(
    player: &mut Player,
    event_bus: &mut EventBus,
    save_reader: &mut SaveReader,
    log: &mut dyn Log,
) -> Result<bool, Quit> {
    let mut count = 0;
    rd_u16b(save_reader, log, Some(&mut count))?;
    let count = usize::from(count);
    if count > player.player_hp.len() {
        let message = CString::new(format!("Too many ({count}) hitpoint entries!"))
            .expect("a hitpoint count contains no NUL");
        note(event_bus, Some(&message));
        return Ok(false);
    }

    for hitpoints in &mut player.player_hp[..count] {
        rd_s16b(save_reader, log, Some(hitpoints))?;
    }
    Ok(true)
}

/// Initialize the class spell arrays and restore the saved flags and order.
/// Port of `src/load.c:rd_player_spells:1105-1132`.
pub fn rd_player_spells(
    game_data: &GameData,
    player: &mut Player,
    event_bus: &mut EventBus,
    save_reader: &mut SaveReader,
    log: &mut dyn Log,
) -> Result<bool, Quit> {
    let mut count = 0;
    rd_u16b(save_reader, log, Some(&mut count))?;
    let total = player
        .r#class
        .and_then(|id| game_data.classes.records.get(id.0 as usize))
        .map_or(0, |class| class.magic.total_spells);
    if i32::from(count) > total {
        let message = CString::new(format!("Too many player spells ({count})."))
            .expect("a spell count contains no NUL");
        note(event_bus, Some(&message));
        return Ok(false);
    }

    player_spells_init(game_data, player);
    let count = usize::from(count);
    for flag in &mut player.spell_flags[..count] {
        rd_byte(save_reader, log, Some(flag))?;
    }
    for spell in &mut player.spell_order[..count] {
        rd_byte(save_reader, log, Some(spell))?;
    }
    Ok(true)
}

#[test]
fn saved_rng_and_message_blocks_match_the_pinned_c_decoders() {
    use crate::game::message::{
        message_count, message_str, message_type, messages_init, messages_num,
    };
    use crate::types::savefile::SaveCodecState;
    use std::fmt::Write;

    struct CaptureLog;

    impl Log for CaptureLog {
        fn plog_aux(&mut self, _: &CStr) -> bool {
            true
        }
    }

    fn restore_rng(reader: &mut SaveReader) -> (Result<(), Quit>, String) {
        let mut rng = Rng::default();
        rng.rand_value = 0xdead_beef;
        rng.state_i = 17;
        rng.state = std::array::from_fn(|index| 0xa5a5_0000 + index as u32);

        let result = rd_randomizer(&mut rng, reader, &mut CaptureLog);
        let mut state = format!(
            "{},{:08x},{}",
            u8::from(rng.rand_quick),
            rng.rand_value,
            rng.state_i
        );
        for word in rng.state {
            write!(state, ",{word:08x}").unwrap();
        }
        if result.is_ok() {
            let first = rng.randint0(100_003);
            let second = rng.randint0(97);
            write!(state, "/{first},{second}").unwrap();
        }
        (result, state)
    }

    fn restore_messages(reader: &mut SaveReader) -> (Result<(), Quit>, String) {
        let mut messages = Messages::default();
        messages_init(&mut messages);
        message_add(&mut messages, c"existing", 2);

        let result = rd_messages(&mut messages, reader, &mut CaptureLog);
        let mut state = String::new();
        for age in 0..messages_num(&messages) {
            if age > 0 {
                state.push(',');
            }
            write!(
                state,
                "{}:{}:",
                message_type(&messages, age),
                message_count(&messages, age)
            )
            .unwrap();
            for byte in message_str(&messages, age).to_bytes() {
                write!(state, "{byte:02x}").unwrap();
            }
        }
        (result, state)
    }

    let mut rows =
        include_str!("../../../../parity/tests/fixtures/saved-rng-and-messages.tsv").lines();
    assert_eq!(
        rows.next(),
        Some("block\tcase\tinput\tresult\tposition\tchecksum\tstate")
    );

    for row in rows {
        let fields: Vec<_> = row.split('\t').collect();
        let [block, case, input, result, position, checksum, state] = fields.as_slice() else {
            panic!("invalid save-block fixture row: {row}");
        };
        let buffer = (0..input.len())
            .step_by(2)
            .map(|index| u8::from_str_radix(&input[index..index + 2], 16).unwrap())
            .collect();
        let mut reader = SaveReader {
            codec: SaveCodecState {
                buffer,
                buffer_pos: 0,
                buffer_check: u32::MAX - 100,
            },
            ..SaveReader::default()
        };
        let (actual_result, actual_state) = match *block {
            "rng" => restore_rng(&mut reader),
            "messages" => restore_messages(&mut reader),
            _ => panic!("unknown save-block fixture kind {block}"),
        };
        let expected_result = match *result {
            "ok" => Ok(()),
            "broken" => Err(Quit::Fatal(
                c"Broken savefile - probably from a development version".to_owned(),
            )),
            _ => panic!("unknown save-block fixture result {result}"),
        };
        assert_eq!(actual_result, expected_result, "{block}/{case}");
        assert_eq!(
            reader.codec.buffer_pos,
            position.parse::<u32>().unwrap(),
            "{block}/{case}"
        );
        assert_eq!(
            reader.codec.buffer_check,
            checksum.parse::<u32>().unwrap(),
            "{block}/{case}"
        );
        assert_eq!(actual_state, *state, "{block}/{case}");
    }
}

/// Reset the loaded quest definitions and overlay the saved levels and progress.
/// Port of `src/load.c:rd_quests:623-645`.
pub fn rd_quests(
    game_data: &crate::types::state::GameData,
    player: &mut Player,
    event_bus: &mut crate::types::state::EventBus,
    save_reader: &mut SaveReader,
    log: &mut dyn Log,
) -> Result<bool, Quit> {
    let mut count = 0;
    rd_u16b(save_reader, log, Some(&mut count))?;
    let count = usize::from(count);
    // The parser records the number of loaded definitions in quest_max.
    if count > game_data.quests.len() {
        let message = std::ffi::CString::new(format!("Too many ({count}) quests!"))
            .expect("a quest count contains no NUL");
        super::savefile::note(event_bus, Some(&message));
        return Ok(false);
    }

    crate::player::quest::player_quests_reset(game_data, player);
    for quest in &mut player.quests[..count] {
        let mut progress = 0;
        rd_byte(save_reader, log, Some(&mut quest.level))?;
        rd_u16b(save_reader, log, Some(&mut progress))?;
        quest.cur_num = i32::from(progress);
    }
    Ok(true)
}

/// Port of `src/load.c:rd_object_memory:548-619`.
pub fn rd_object_memory(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    event_bus: &mut crate::types::state::EventBus,
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
) -> Result<bool, crate::base::util::Quit> {
    use crate::obj::ignore::{kind_ignore_when_aware, kind_ignore_when_unaware};
    use crate::obj::types::{ELEM_MAX, OBJ_MOD_MAX, OF_SIZE};

    // Object Memory (`load.c:553-558`).
    let mut count = 0;
    rd_u16b(save_reader, log, Some(&mut count))?;
    if count > game_data.constants.k_max {
        let message = CString::new(format!("Too many ({count}) object kinds!"))
            .expect("an object kind count contains no NUL");
        note(event_bus, Some(&message));
        return Ok(false);
    }

    // Object flags (`load.c:560-565`).
    let mut flag_bytes = 0;
    rd_byte(save_reader, log, Some(&mut flag_bytes))?;
    save_reader.object_memory.flag_bytes = flag_bytes;
    if usize::from(flag_bytes) > OF_SIZE {
        let message = CString::new(format!("Too many ({flag_bytes}) object flags!"))
            .expect("an object flag count contains no NUL");
        note(event_bus, Some(&message));
        return Ok(false);
    }

    // Object modifiers (`load.c:567-573`).
    let mut modifiers = 0;
    rd_byte(save_reader, log, Some(&mut modifiers))?;
    save_reader.object_memory.modifiers = modifiers;
    if usize::from(modifiers) > OBJ_MOD_MAX {
        let message = CString::new(format!("Too many ({modifiers}) object modifiers allowed!"))
            .expect("an object modifier count contains no NUL");
        note(event_bus, Some(&message));
        return Ok(false);
    }

    // Elements (`load.c:575-580`).
    let mut elements = 0;
    rd_byte(save_reader, log, Some(&mut elements))?;
    save_reader.object_memory.elements = elements;
    if usize::from(elements) > ELEM_MAX {
        let message = CString::new(format!("Too many ({elements}) elements allowed!"))
            .expect("an element count contains no NUL");
        note(event_bus, Some(&message));
        return Ok(false);
    }

    // Brands (`load.c:582-587`).
    let mut brands = 0;
    rd_byte(save_reader, log, Some(&mut brands))?;
    save_reader.object_memory.brands = brands;
    if brands > game_data.constants.brand_max {
        let message = CString::new(format!("Too many ({brands}) brands allowed!"))
            .expect("a brand count contains no NUL");
        note(event_bus, Some(&message));
        return Ok(false);
    }

    // Slays (`load.c:589-594`).
    let mut slays = 0;
    rd_byte(save_reader, log, Some(&mut slays))?;
    save_reader.object_memory.slays = slays;
    if slays > game_data.constants.slay_max {
        let message = CString::new(format!("Too many ({slays}) slays allowed!"))
            .expect("a slay count contains no NUL");
        note(event_bus, Some(&message));
        return Ok(false);
    }

    // Curses (`load.c:596-601`).
    let mut curses = 0;
    rd_byte(save_reader, log, Some(&mut curses))?;
    save_reader.object_memory.curses = curses;
    if curses > game_data.constants.curse_max {
        let message = CString::new(format!("Too many ({curses}) curses allowed!"))
            .expect("a curse count contains no NUL");
        note(event_bus, Some(&message));
        return Ok(false);
    }

    // Read the kind knowledge (`load.c:603-616`).
    let count = usize::from(count);
    for kind in &mut game_data.object_kinds.records[..count] {
        let mut flags = 0;
        rd_byte(save_reader, log, Some(&mut flags))?;

        kind.aware = (flags & 0x01) != 0;
        kind.tried = (flags & 0x02) != 0;
        kind.everseen = (flags & 0x08) != 0;

        if (flags & 0x04) != 0 {
            kind_ignore_when_aware(player, Some(kind));
        }
        if (flags & 0x10) != 0 {
            kind_ignore_when_unaware(player, Some(kind));
        }
    }

    Ok(true)
}

/// Port of `src/load.c:rd_artifacts:1052-1078`.
pub fn rd_artifacts(
    game_data: &crate::types::state::GameData,
    artifact_upkeep: &mut [crate::obj::types::ArtifactUpkeep],
    event_bus: &mut crate::types::state::EventBus,
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
) -> Result<bool, crate::base::util::Quit> {
    // Load the Artifacts (`load.c:1057-1062`).
    let mut count = 0;
    rd_u16b(save_reader, log, Some(&mut count))?;
    if count > game_data.constants.a_max {
        let message = CString::new(format!("Too many ({count}) artifacts!"))
            .expect("an artifact count contains no NUL");
        note(event_bus, Some(&message));
        return Ok(false);
    }

    // Read the artifact flags (`load.c:1064-1075`).
    let count = usize::from(count);
    for entry in &mut artifact_upkeep[..count] {
        let mut byte = 0;
        rd_byte(save_reader, log, Some(&mut byte))?;
        entry.created = byte != 0;
        rd_byte(save_reader, log, Some(&mut byte))?;
        entry.seen = byte != 0;
        rd_byte(save_reader, log, Some(&mut byte))?;
        entry.everseen = byte != 0;
        rd_byte(save_reader, log, Some(&mut byte))?;
    }

    Ok(true)
}

/// Port of `src/load.c:rd_monster_memory:500-545`.
pub fn rd_monster_memory(
    game_data: &mut crate::types::state::GameData,
    lore: &mut crate::data::lore::LoreTable,
    event_bus: &mut crate::types::state::EventBus,
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
) -> Result<bool, crate::base::util::Quit> {
    use crate::base::bitflag::flag_has;
    use crate::list::mon_race_flags::RF_UNIQUE;
    use crate::mon::types::{MFLAG_SIZE, RF_SIZE};
    use crate::mon::util::lookup_monster;

    // Monster temporary flags (`load.c:506-513`).
    let mut mflag_size = 0;
    rd_byte(save_reader, log, Some(&mut mflag_size))?;
    save_reader.mflag_size = mflag_size;

    // Incompatible save files.
    if usize::from(mflag_size) > MFLAG_SIZE {
        let message = CString::new(format!("Too many ({mflag_size}) monster temporary flags!"))
            .expect("a monster flag count contains no NUL");
        note(event_bus, Some(&message));
        return Ok(false);
    }

    // Reset maximum numbers per level (`load.c:515-521`).
    let limit = usize::from(game_data.constants.r_max).min(game_data.monsters.records.len());
    for race in game_data.monsters.records.iter_mut().take(limit).skip(1) {
        race.max_num = 100;
        if flag_has(&race.flags, RF_SIZE, RF_UNIQUE) {
            race.max_num = 1;
        }
    }

    let mut buf = [0u8; 128];
    let max = buf.len() as i32;
    rd_string(save_reader, log, &mut buf, max)?;
    while std::ffi::CStr::from_bytes_until_nul(&buf).ok() != Some(c"No more monsters") {
        let name = std::ffi::CStr::from_bytes_until_nul(&buf).ok();
        let ridx = lookup_monster(&game_data.monsters.records, name).map(|r| r.ridx as usize);

        // Get the kill and theft counts, skip if monster invalid (`load.c:527-530`).
        // Reproduces C behavior where `!race` skips reading the next name string.
        let mut nkill = 0;
        let mut ntheft = 0;
        rd_u16b(save_reader, log, Some(&mut nkill))?;
        rd_u16b(save_reader, log, Some(&mut ntheft))?;
        let Some(ridx) = ridx else {
            continue;
        };

        // Store the kill count, ensure dead uniques stay dead (`load.c:532-535`).
        if let Some(entry) = lore.records.get_mut(ridx) {
            entry.pkills = nkill;
            entry.thefts = ntheft;
        }
        if let Some(race) = game_data.monsters.records.get_mut(ridx) {
            if flag_has(&race.flags, RF_SIZE, RF_UNIQUE) && nkill != 0 {
                race.max_num = 0;
            }
        }

        // Look for the next monster (`load.c:540-541`).
        rd_string(save_reader, log, &mut buf, max)?;
    }

    Ok(true)
}

// BEGIN GENERATED SIGNATURE STUBS

/// Read an object.
/// Port of `src/load.c:rd_item:99-253`.
pub fn rd_item<'a>(
    game_data: &'a mut crate::types::state::GameData,
    player: &'a mut crate::player::types::Player,
    messages: &'a mut crate::types::state::Messages,
    event_bus: &'a mut crate::types::state::EventBus,
    game_state: &'a mut crate::types::state::GameState,
    save_reader: &'a mut crate::types::savefile::SaveReader,
    log: &'a mut dyn crate::types::state::Log,
) -> Option<&'a mut crate::obj::types::Object> {
    todo!()
}
/// Read the player information
/// Port of `src/load.c:rd_player:651-856`.
pub fn rd_player(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
) -> i32 {
    todo!()
}
/// Read ignore and autoinscription submenu for all known objects
/// Port of `src/load.c:rd_ignore:862-964`.
pub fn rd_ignore(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
) -> i32 {
    todo!()
}
/// Port of `src/load.c:rd_misc:967-1050`.
pub fn rd_misc(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
) -> i32 {
    todo!()
}
/// Read the player gear - wrapper functions
/// Port of `src/load.c:rd_gear:1183-1206`.
pub fn rd_gear(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
) -> i32 {
    todo!()
}
/// Read the stores - wrapper functions
/// Port of `src/load.c:rd_stores:1283-1283`.
pub fn rd_stores(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
) -> i32 {
    todo!()
}
/// Port of `src/load.c:rd_dungeon:1524-1572`.
pub fn rd_dungeon(
    paths: &crate::types::state::Paths,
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
) -> i32 {
    todo!()
}
/// Read the objects - wrapper functions
/// Port of `src/load.c:rd_objects:1578-1586`.
pub fn rd_objects(
    paths: &crate::types::state::Paths,
    player: &crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    game_state: &mut crate::types::state::GameState,
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
) -> i32 {
    todo!()
}
/// Read the monster list - wrapper functions
/// Port of `src/load.c:rd_monsters:1591-1622`.
pub fn rd_monsters(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    save_reader: &mut crate::types::savefile::SaveReader,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
) -> i32 {
    todo!()
}
/// Read the traps - wrapper functions
/// Port of `src/load.c:rd_traps:1627-1634`.
pub fn rd_traps(
    game_data: &mut crate::types::state::GameData,
    player: &crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    game_state: &mut crate::types::state::GameState,
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
) -> i32 {
    todo!()
}
/// Read the chunk list
/// Port of `src/load.c:rd_chunks:1639-1728`.
pub fn rd_chunks(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    chunk_list: &mut crate::types::state::ChunkList,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    artifact_upkeep: &mut crate::types::state::ArtifactUpkeep,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    save_reader: &mut crate::types::savefile::SaveReader,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
) -> i32 {
    todo!()
}
/// Rust ownership signature.
/// Port of `src/load.c:rd_history:1731-1777`.
pub fn rd_history(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    event_bus: &mut crate::types::state::EventBus,
    save_reader: &mut crate::types::savefile::SaveReader,
    log: &mut dyn crate::types::state::Log,
) -> Result<bool, crate::base::util::Quit> {
    todo!()
}
/// For blocks that don't need loading anymore.
/// Port of `src/load.c:rd_null:1782-1784`.
pub fn rd_null() -> i32 {
    todo!()
}
// END GENERATED SIGNATURE STUBS
