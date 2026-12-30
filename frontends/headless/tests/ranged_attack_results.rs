use std::cell::RefCell;
use std::ffi::{CStr, CString};
use std::fmt::Write;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use angband::base::bitflag::{flag_off, flag_on};
use angband::base::rand::rand_state_init;
use angband::base::util::Log;
use angband::cave::square::{square_set_feat, square_set_mon, square_set_obj};
use angband::cave::{cave_new, list_object};
use angband::game::event::event_add_handler;
use angband::game::message::{
    message_count, message_str, message_type, messages_init, messages_num,
};
use angband::game::paths::Paths;
use angband::list::mon_race_flags::RF_NEVER_MOVE;
use angband::list::mon_temp_flags::{MFLAG_CAMOUFLAGE, MFLAG_VISIBLE};
use angband::list::mon_timed::MON_TMD_STUN;
use angband::list::object_flags::OF_EXPLODE;
use angband::list::options::OPT_BIRTH_PERCENT_DAMAGE;
use angband::list::terrain::FEAT_FLOOR;
use angband::list::tvals::{TV_ARROW, TV_BOW, TV_FLASK, TV_SWORD};
use angband::mon::types::{Monster, MFLAG_SIZE, RF_SIZE};
use angband::mon::util::lookup_monster;
use angband::obj::gear::{gear_insert_end, slot_by_name};
use angband::obj::knowledge::object_set_base_known;
use angband::obj::make::object_prep;
use angband::obj::types::{DetachedObject, Object, OBJ_NOTICE_ASSESSED, OF_SIZE};
use angband::obj::util::lookup_sval;
use angband::player::attack::{make_ranged_shot, make_ranged_throw};
use angband::player::timed::PlayerTimedContext;
use angband::player::types::{ChunkId, SKILL_TO_HIT_BOW, SKILL_TO_HIT_THROW};
use angband::rules::project::projectable;
use angband::types::event::GameEventType::{EVENT_EQUIPMENT, EVENT_INVENTORY, EVENT_MESSAGE};
use angband::types::event::{GameEventData, GameEventType};
use angband::types::misc::{Aspect, HostDataId, Loc, MonsterRaceId, ObjectContainer, ObjectRef};
use angband::types::state::GameData;
use angband_headless::stock_birth::{create_stock_character, StockBirth, StockCharacter};

// Match the pinned C fixture's setup profiles.
const PERCENT: u32 = 1;
const FLOOR: u32 = 2;
const THROW: u32 = 4;
const FLASK: u32 = 8;
const NO_EXPLOSION: u32 = 16;
const UNSEEN: u32 = 32;
const CAMOUFLAGE: u32 = 64;
const LOW_HIT: u32 = 128;
const CRITICAL: u32 = 256;
const NO_MODIFIERS: u32 = 512;
const FIRE_HOUND: u32 = 1024;
const KNOWN: u32 = 2048;
const PLAIN: u32 = 4096;
const DEBUFF: u32 = 8192;
const SLAY_MISSILE: u32 = 16384;

const ORIGIN: Loc = Loc { x: 1, y: 1 };
const AIM: Loc = Loc { x: 8, y: 4 };

struct TestLog;
impl Log for TestLog {}

thread_local! {
    static OBSERVED_EVENTS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn observe_event(event: GameEventType, data: Option<&mut GameEventData>, _: Option<HostDataId>) {
    let text = match event {
        EVENT_MESSAGE => {
            let Some(GameEventData::Message(message)) = data else {
                panic!("a message event has a payload");
            };
            format!("{}:{}", message.r#type, message.msg.as_deref().unwrap())
        }
        EVENT_INVENTORY => "I".into(),
        EVENT_EQUIPMENT => "E".into(),
        _ => panic!("unexpected observed event {event:?}"),
    };
    OBSERVED_EVENTS.with_borrow_mut(|events| events.push(text));
}

fn set_modifiers(data: &GameData, item: &mut Object, brand: &CStr, slay: &CStr) {
    let brand = data
        .brands
        .iter()
        .position(|row| row.code.as_deref() == Some(brand))
        .unwrap();
    let slay = data
        .slays
        .iter()
        .position(|row| row.code.as_deref() == Some(slay))
        .unwrap();
    item.brands.resize(data.brands.len(), false);
    item.slays.resize(data.slays.len(), false);
    item.brands[brand] = true;
    item.slays[slay] = true;
}

fn make_item(character: &mut StockCharacter, tval: i32, name: &CStr) -> DetachedObject {
    let data = &character.data;
    let kinds = &data.object_kinds.records;
    let sval = lookup_sval(kinds, tval, Some(name));
    let kind = kinds
        .iter()
        .find(|kind| kind.tval == tval && kind.sval == sval)
        .unwrap();
    let mut real = Object::default();
    object_prep(
        data,
        &mut character.rng,
        &mut real,
        kind,
        0,
        Aspect::MAXIMISE,
    );
    let mut known = Object::default();
    object_set_base_known(
        data,
        character.player.obj_k.as_deref().unwrap(),
        &real,
        &mut known,
    );
    known.notice |= OBJ_NOTICE_ASSESSED as u8;
    DetachedObject {
        real,
        known: Some(known),
    }
}

fn set_up_ray(character: &mut StockCharacter, profile: u32) -> (ChunkId, MonsterRaceId) {
    let StockCharacter {
        data,
        state,
        player,
        rng,
        messages,
        events,
        ..
    } = character;
    let active = cave_new(data, state, 7, 12).unwrap();
    let remembered = cave_new(data, state, 7, 12).unwrap();
    state.cave = Some(active);
    player.cave = Some(remembered);
    player.grid = ORIGIN;
    for level in [active, remembered] {
        for y in 1..6 {
            for x in 1..11 {
                square_set_feat(
                    data,
                    player,
                    rng,
                    messages,
                    events,
                    state,
                    level,
                    Loc { x, y },
                    FEAT_FLOOR,
                );
            }
        }
    }
    let race_name = if profile & FIRE_HOUND != 0 {
        c"fire hound"
    } else {
        c"orc captain"
    };
    let race = MonsterRaceId(
        lookup_monster(&data.monsters.records, Some(race_name))
            .unwrap()
            .ridx,
    );
    let mut monster = Monster {
        midx: 1,
        race: Some(race),
        grid: AIM,
        ..Monster::default()
    };
    if profile & UNSEEN == 0 {
        flag_on(&mut monster.mflag, MFLAG_SIZE, MFLAG_VISIBLE);
    }
    if profile & CAMOUFLAGE != 0 {
        flag_on(&mut monster.mflag, MFLAG_SIZE, MFLAG_CAMOUFLAGE);
    }
    if profile & DEBUFF != 0 {
        monster.m_timed[MON_TMD_STUN as usize] = 4;
    }
    let level = state.chunk_mut(active).unwrap();
    level.monsters[1] = Some(monster);
    level.mon_max = 2;
    level.mon_cnt = 1;
    square_set_mon(level, AIM, 1);
    assert!(projectable(data, state, player, active, ORIGIN, AIM, 0));
    player.upkeep.monster_race = Some(race);
    flag_on(
        &mut state.lore.records[race.0 as usize].flags,
        RF_SIZE,
        RF_NEVER_MOVE,
    );
    (active, race)
}

fn list_missile(
    character: &mut StockCharacter,
    cave: ChunkId,
    mut item: DetachedObject,
    floor: bool,
) -> ObjectRef {
    if !floor {
        let id = gear_insert_end(&mut character.player, &mut Some(item)).unwrap();
        return ObjectRef {
            container: ObjectContainer::Gear,
            id,
        };
    }
    let player = &character.player;
    let state = &mut character.state;
    let mut known = item.known.take().unwrap();
    item.real.grid = ORIGIN;
    known.grid = ORIGIN;
    let id = list_object(state, player, cave, &mut Some(item.real)).unwrap();
    let level = state.chunk_mut(cave).unwrap();
    level.objects[usize::from(id.0)].as_mut().unwrap().known = Some(id);
    square_set_obj(level, ORIGIN, Some(id));
    known.oidx = id.0;
    let memory = state.chunk_mut(player.cave.unwrap()).unwrap();
    memory.objects[usize::from(id.0)] = Some(known);
    square_set_obj(memory, ORIGIN, Some(id));
    ObjectRef {
        container: ObjectContainer::Chunk,
        id,
    }
}

fn observed_known(character: &StockCharacter, cave: ChunkId, object: ObjectRef) -> &Object {
    match object.container {
        ObjectContainer::Chunk => {
            let real = character
                .state
                .chunk(cave)
                .unwrap()
                .object(object.id)
                .unwrap();
            character
                .state
                .chunk(character.player.cave.unwrap())
                .unwrap()
                .object(real.known.unwrap())
                .unwrap()
        }
        ObjectContainer::Gear => {
            let id = character
                .player
                .gear_object(object.id)
                .unwrap()
                .known
                .unwrap();
            character.player.known_gear_slots[usize::from(id.0)]
                .as_ref()
                .unwrap()
        }
        _ => panic!("unexpected fixture object container"),
    }
}

fn record_known(output: &mut String, data: &GameData, item: &Object) {
    write!(output, "\t{},{}", item.to_h, item.to_d).unwrap();
    for (separator, count, bits) in [
        (':', data.brands.len(), &item.brands),
        ('/', data.slays.len(), &item.slays),
    ] {
        output.push(separator);
        output.extend((0..count).map(|i| if bits.get(i) == Some(&true) { '1' } else { '0' }));
    }
}

fn run_attack(paths: &Paths, profile: u32, seed: u32) -> String {
    let mut character = create_stock_character(
        paths,
        StockBirth {
            seed: 17,
            race: 0,
            class: 0,
            name: Some(c"M6Fixture"),
        },
        &mut TestLog,
    )
    .unwrap();
    let (active, race) = set_up_ray(&mut character, profile);

    let mut bow = make_item(&mut character, TV_BOW, c"Short Bow");
    bow.real.to_h = -3;
    bow.real.to_d = 6;
    let (tval, name) = if profile & FLASK != 0 {
        (TV_FLASK, c"Flask of oil")
    } else if profile & THROW != 0 && profile & PLAIN == 0 {
        (TV_SWORD, c"Dagger")
    } else {
        (TV_ARROW, c"Arrow")
    };
    let mut missile = make_item(&mut character, tval, name);
    missile.real.to_h = 4;
    missile.real.to_d = 2;
    if profile & NO_EXPLOSION != 0 {
        flag_off(&mut missile.real.flags, OF_SIZE, OF_EXPLODE);
    }
    if profile & NO_MODIFIERS == 0 {
        set_modifiers(&character.data, &mut bow.real, c"COLD_2", c"ORC_3");
        if profile & SLAY_MISSILE != 0 {
            set_modifiers(&character.data, &mut missile.real, c"FIRE_2", c"ORC_3");
        } else {
            set_modifiers(&character.data, &mut missile.real, c"FIRE_3", c"EVIL_2");
        }
    }
    let launcher = list_missile(&mut character, active, bow, false);
    let player = &character.player;
    let shooting = slot_by_name(&character.data.bodies.slots, player, c"shooting") as usize;
    let slot = player.body.slots.unwrap().0 + shooting;
    character.data.bodies.slots[slot].obj = Some(launcher.id);
    let missile = list_missile(&mut character, active, missile, profile & FLOOR != 0);

    let StockCharacter {
        data,
        state,
        player,
        rng,
        commands,
        events,
        messages,
    } = &mut character;
    player.lev = 25;
    player.state.to_h = if profile & CRITICAL != 0 { 2600 } else { 18 };
    player.state.to_d = 8;
    player.state.skills[SKILL_TO_HIT_BOW] = if profile & LOW_HIT != 0 { -300 } else { 120 };
    player.state.skills[SKILL_TO_HIT_THROW] = if profile & LOW_HIT != 0 { -300 } else { 140 };
    player.state.ammo_mult = 3;
    player.opts.opt[OPT_BIRTH_PERCENT_DAMAGE as usize] = profile & PERCENT != 0;
    player.upkeep.redraw = 0x80;
    player.upkeep.notice = 0;
    player.upkeep.update = 0;
    let learned = player.obj_k.as_deref_mut().unwrap();
    learned.to_h = i16::from(profile & KNOWN != 0);
    learned.to_d = learned.to_h;
    if profile & KNOWN != 0 {
        set_modifiers(data, learned, c"FIRE_2", c"EVIL_2");
        set_modifiers(data, learned, c"FIRE_3", c"ORC_3");
    }
    for event in [EVENT_MESSAGE, EVENT_INVENTORY, EVENT_EQUIPMENT] {
        event_add_handler(events, event, observe_event, None);
    }
    messages_init(messages);
    rng.state_i = 0;
    rand_state_init(rng, seed);
    rng.rand_quick = false;
    let mut context = PlayerTimedContext {
        data,
        state,
        player,
        rng,
        commands,
        events,
    };
    let result = if profile & THROW != 0 {
        make_ranged_throw(&mut context, messages, missile, AIM)
    } else {
        make_ranged_shot(&mut context, messages, missile, AIM)
    };

    let verb = CStr::from_bytes_until_nul(&result.hit_verb.0)
        .unwrap()
        .to_str()
        .unwrap();
    let mut output = format!(
        "{},{},{}:{verb}",
        u8::from(result.success),
        result.damage,
        result.message_type
    );
    let next_first = rng.randint0(100_000);
    let next_second = rng.randint0(100_000);
    let data = &character.data;
    record_known(
        &mut output,
        data,
        character.player.obj_k.as_deref().unwrap(),
    );
    record_known(
        &mut output,
        data,
        observed_known(&character, active, launcher),
    );
    record_known(
        &mut output,
        data,
        observed_known(&character, active, missile),
    );
    output.push('\t');
    for flag in character.state.lore.records[race.0 as usize].flags {
        write!(output, "{flag:02x}").unwrap();
    }
    let upkeep = &character.player.upkeep;
    write!(
        output,
        "\t{}\t{}\t{}\t{next_first},{next_second}\t",
        upkeep.redraw, upkeep.notice, upkeep.update
    )
    .unwrap();
    let messages = &character.messages;
    let count = messages_num(messages);
    if count == 0 {
        output.push('-');
    }
    for age in 0..count {
        if age != 0 {
            output.push(';');
        }
        write!(
            output,
            "{}:{}:{}",
            message_type(messages, age),
            message_count(messages, age),
            message_str(messages, age).to_str().unwrap()
        )
        .unwrap();
    }
    output.push('\t');
    let events = OBSERVED_EVENTS.with_borrow_mut(std::mem::take);
    if events.is_empty() {
        output.push('-');
    } else {
        output.push_str(&events.join(";"));
    }
    output
}

#[test]
fn live_ranged_callbacks_match_pinned_c_on_stock_data() {
    let user = std::env::temp_dir().join(format!(
        "angband-ranged-attack-results-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&user).unwrap();
    let gamedata = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine/angband/lib/gamedata");
    let paths = Paths {
        gamedata: CString::new(gamedata.as_os_str().as_encoded_bytes()).unwrap(),
        user: CString::new(user.as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let fixture = include_str!("../../../parity/tests/fixtures/ranged-attack-results.tsv");
    assert_eq!(fixture.lines().skip(1).count(), 32);
    for row in fixture.lines().skip(1) {
        let fields: Vec<_> = row.splitn(4, '\t').collect();
        let [case, profile, seed, expected] = fields.as_slice() else {
            panic!("invalid row {row}")
        };
        let observed = run_attack(&paths, profile.parse().unwrap(), seed.parse().unwrap());
        assert_eq!(observed, *expected, "fixture {case}");
    }
    std::fs::remove_dir_all(user).unwrap();
}
