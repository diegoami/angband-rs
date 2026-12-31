use std::cell::RefCell;

use super::{
    learn_brand_slay_from_launch, learn_brand_slay_from_melee, learn_brand_slay_from_throw,
};
use crate::base::bitflag::flag_on;
use crate::cave::{cave_new, list_object};
use crate::game::event::event_add_handler;
use crate::game::message::{messages_init, messages_num};
use crate::list::mon_race_flags::{
    RF_EVIL, RF_HURT_COLD, RF_HURT_FIRE, RF_IM_ACID, RF_IM_COLD, RF_IM_ELEC, RF_IM_FIRE,
    RF_NEVER_MOVE, RF_ORC, RF_TROLL, RF_UNDEAD,
};
use crate::list::mon_temp_flags::{MFLAG_CAMOUFLAGE, MFLAG_VISIBLE};
use crate::list::player_timed::TMD_FAST;
use crate::list::tvals::{TV_ARROW, TV_BOW, TV_FLASK, TV_HELM, TV_SWORD};
use crate::mon::types::{Monster, MonsterBase, MonsterLore, MonsterRace, MFLAG_SIZE, RF_SIZE};
use crate::obj::gear::gear_insert_end;
use crate::obj::knowledge::init_rune;
use crate::obj::types::{
    Brand, DetachedObject, Object, ObjectKind, ObjectLocation, Slay, OBJ_NOTICE_ASSESSED,
};
use crate::player::types::{ChunkId, EquipSlot, EquipSlotId, Player, PlayerBody, TimedEffectData};
use crate::types::event::GameEventType::{EVENT_EQUIPMENT, EVENT_INVENTORY, EVENT_MESSAGE};
use crate::types::event::{GameEventData, GameEventType};
use crate::types::misc::{
    HostDataId, MonsterBaseId, MonsterId, MonsterRaceId, ObjectContainer, ObjectId, ObjectKindId,
    ObjectRef,
};
use crate::types::state::{EventBus, GameData, GameState, Messages};

// Profile bits and data tables correspond to parity/tests/fixtures/brand-slay-learning.c.
const SEEN: u32 = 1;
const TRACKED: u32 = 2;
const TIMED: u32 = 4;
const COLD_IMMUNE: u32 = 8;
const NOT_ORC: u32 = 16;
const KNOW_COLD_ORC: u32 = 32;
const ACID_IMMUNE: u32 = 64;
const KNOW_ACID: u32 = 128;
const NOT_DRAGON: u32 = 256;
const NOT_EVIL: u32 = 512;
const KNOW_EVIL: u32 = 1024;
const CAMOUFLAGED: u32 = 2048;
const REPEAT: u32 = 4096;
const COMPLETE_LORE: u32 = 8192;
const ELEC_IMMUNE: u32 = 16384;
const KNOW_ELEC: u32 = 32768;

const RACE: MonsterRaceId = MonsterRaceId(1);
const TARGET: MonsterId = MonsterId(1);
const ITEMS: [(i32, usize, usize); 7] = [
    (TV_SWORD, 3, 4),
    (TV_SWORD, 4, 5),
    (TV_BOW, 5, 5),
    (TV_HELM, 2, 2),
    (TV_ARROW, 4, 3),
    (TV_FLASK, 6, 6),
    (TV_ARROW, 4, 3),
];

thread_local! {
    static OBSERVED_EVENTS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn observe_event(event: GameEventType, data: Option<&mut GameEventData>, _: Option<HostDataId>) {
    let text = match event {
        EVENT_MESSAGE => {
            let Some(GameEventData::Message(message)) = data else {
                panic!("a message event has a message payload");
            };
            format!("M{}:{}", message.r#type, message.msg.as_deref().unwrap())
        }
        EVENT_INVENTORY => "I".into(),
        EVENT_EQUIPMENT => "E".into(),
        _ => panic!("unexpected observed event {event:?}"),
    };
    OBSERVED_EVENTS.with_borrow_mut(|events| events.push(text));
}

fn fixture_data(profile: u32) -> GameData {
    let mut data = GameData::default();
    data.constants.level_monster_max = 2;
    data.constants.ordinary_kind_max = ITEMS.len() as u16;
    data.brands = [
        (None, 0, 0),
        (Some(c"fire"), RF_IM_FIRE, RF_HURT_FIRE),
        (Some(c"frost"), RF_IM_COLD, RF_HURT_COLD),
        (Some(c"fire"), RF_IM_FIRE, RF_HURT_FIRE),
        (Some(c"acid"), RF_IM_ACID, 0),
        (Some(c"lightning"), RF_IM_ELEC, 0),
        (Some(c"force"), 0, 0),
    ]
    .map(|(name, resist_flag, vuln_flag)| Brand {
        name: name.map(|name| name.to_owned()),
        resist_flag,
        vuln_flag,
        ..Brand::default()
    })
    .into();
    data.slays = [
        (None, 0, None),
        (Some(c"orcs"), RF_ORC, None),
        (Some(c"trolls"), RF_TROLL, None),
        (Some(c"dragons"), 0, Some(c"fixture dragon")),
        (Some(c"strong orc slay"), RF_ORC, None),
        (Some(c"undead"), RF_UNDEAD, None),
        (Some(c"evil"), RF_EVIL, None),
    ]
    .map(|(name, race_flag, base)| Slay {
        name: name.map(|name| name.to_owned()),
        base: base.map(|name| name.to_owned()),
        race_flag,
        ..Slay::default()
    })
    .into();

    let mut race = MonsterRace {
        ridx: RACE.0,
        base: Some(MonsterBaseId(u32::from(profile & NOT_DRAGON != 0))),
        ..MonsterRace::default()
    };
    let incomplete = profile & COMPLETE_LORE == 0;
    for (enabled, flag) in [
        (profile & NOT_EVIL == 0, RF_EVIL),
        (incomplete && profile & NOT_ORC == 0, RF_ORC),
        (incomplete, RF_TROLL),
        (incomplete, RF_UNDEAD),
        (incomplete, RF_HURT_FIRE),
        (profile & COLD_IMMUNE != 0, RF_IM_COLD),
        (profile & ACID_IMMUNE != 0, RF_IM_ACID),
        (profile & ELEC_IMMUNE != 0, RF_IM_ELEC),
    ] {
        if enabled {
            flag_on(&mut race.flags, RF_SIZE, flag);
        }
    }
    data.monsters.records = vec![MonsterRace::default(), race];
    data.monster_bases = [c"fixture dragon", c"fixture other"]
        .map(|name| MonsterBase {
            name: Some(name.to_owned()),
            ..MonsterBase::default()
        })
        .into();
    data.timed_effects.records = vec![TimedEffectData {
        temp_brand: 5,
        temp_slay: 6,
        ..TimedEffectData::default()
    }];
    data.object_kinds.records = ITEMS
        .iter()
        .enumerate()
        .map(|(kidx, &(tval, _, _))| ObjectKind {
            name: Some(c"fixture item".to_owned()),
            tval,
            kidx: kidx as u32,
            ..ObjectKind::default()
        })
        .collect();
    data
}

fn fixture_player(profile: u32, chunk: ChunkId) -> Player {
    let mut learned = Object {
        brands: vec![false; 7],
        slays: vec![false; 7],
        ..Object::default()
    };
    learned.brands[2] = profile & KNOW_COLD_ORC != 0;
    learned.slays[1] = learned.brands[2];
    learned.slays[4] = learned.brands[2];
    learned.brands[4] = profile & KNOW_ACID != 0;
    learned.brands[5] = profile & KNOW_ELEC != 0;
    learned.slays[6] = profile & KNOW_EVIL != 0;
    let mut player = Player {
        timed: vec![0; 1],
        body: PlayerBody {
            count: 4,
            slots: Some(EquipSlotId(0)),
            ..PlayerBody::default()
        },
        cave: Some(chunk),
        obj_k: Some(Box::new(learned)),
        ..Player::default()
    };
    if profile & TIMED != 0 {
        player.timed[TMD_FAST as usize] = 4;
    }
    player.upkeep.monster_race = (profile & TRACKED != 0).then_some(RACE);
    player.upkeep.redraw = 0x80;
    player
}

fn fixture_item(index: usize) -> DetachedObject {
    let (tval, brand, slay) = ITEMS[index];
    let tval = u8::try_from(tval).unwrap();
    let kind = Some(ObjectKindId(index as u32));
    let mut real = Object {
        kind,
        tval,
        number: 1,
        brands: vec![false; 7],
        slays: vec![false; 7],
        ..Object::default()
    };
    real.brands[brand] = true;
    real.slays[slay] = true;
    DetachedObject {
        real,
        known: Some(Object {
            kind,
            tval,
            number: 1,
            notice: OBJ_NOTICE_ASSESSED as u8,
            ..Object::default()
        }),
    }
}

fn place_floor_item(
    state: &mut GameState,
    active: ChunkId,
    player: &Player,
    item: DetachedObject,
) -> ObjectId {
    let mut real = Some(item.real);
    let mut known = item.known.unwrap();
    let id = list_object(state, player, active, &mut real).unwrap();
    let slot = usize::from(id.0);
    let real = state.chunk_mut(active).unwrap().objects[slot]
        .as_mut()
        .unwrap();
    real.known = Some(id);
    known.oidx = id.0;
    state.chunk_mut(player.cave.unwrap()).unwrap().objects[slot] = Some(known);
    id
}

fn listed(container: ObjectContainer, id: ObjectId) -> ObjectLocation<'static> {
    ObjectLocation::Listed(ObjectRef { container, id })
}

fn known_mask(item: &Object) -> String {
    let mask = |flags: &[bool]| {
        if flags.is_empty() {
            "-".into()
        } else {
            let bits = flags
                .iter()
                .enumerate()
                .fold(0u8, |bits, (i, &set)| bits | (u8::from(set) << i));
            format!("{bits:02x}")
        }
    };
    format!("{}/{}", mask(&item.brands), mask(&item.slays))
}

#[test]
fn live_attacks_match_the_pinned_c_brand_slay_learning() {
    const FIXTURE: &str = include_str!("../../../../parity/tests/fixtures/brand-slay-learning.tsv");
    assert_eq!(FIXTURE.lines().skip(1).count(), 20);
    for row in FIXTURE.lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let [case, attack, profile, expected_events, learned, lore, all_known, redraw, message_count, expected_items @ ..] =
            fields.as_slice()
        else {
            panic!("bad fixture row {row}");
        };
        assert_eq!(expected_items.len(), ITEMS.len(), "{case}");
        let profile: u32 = profile.parse().unwrap();
        let mut data = fixture_data(profile);
        let mut state = GameState {
            runes: init_rune(&data),
            ..GameState::default()
        };
        let mut remembered = MonsterLore::default();
        flag_on(&mut remembered.flags, RF_SIZE, RF_NEVER_MOVE);
        if profile & COMPLETE_LORE != 0 {
            remembered.armour_known = true;
            remembered.drop_known = true;
            remembered.sleep_known = true;
        }
        state.lore.records = vec![MonsterLore::default(), remembered];

        let active = cave_new(&data, &mut state, 1, 1).unwrap();
        state.cave = Some(active);
        let known = cave_new(&data, &mut state, 1, 1).unwrap();
        let mut player = fixture_player(profile, known);
        let mut target = Monster {
            race: Some(RACE),
            midx: i32::from(TARGET.0),
            ..Monster::default()
        };
        if profile & SEEN != 0 {
            flag_on(&mut target.mflag, MFLAG_SIZE, MFLAG_VISIBLE);
        }
        if profile & CAMOUFLAGED != 0 {
            flag_on(&mut target.mflag, MFLAG_SIZE, MFLAG_CAMOUFLAGE);
        }
        state.chunk_mut(active).unwrap().monsters[TARGET.0 as usize] = Some(target);

        let gear: Vec<_> = (0..4)
            .map(|index| gear_insert_end(&mut player, &mut Some(fixture_item(index))).unwrap())
            .collect();
        data.bodies.slots = gear
            .iter()
            .map(|&id| EquipSlot {
                obj: Some(id),
                ..EquipSlot::default()
            })
            .collect();
        let arrow = place_floor_item(&mut state, active, &player, fixture_item(4));
        let thrown = place_floor_item(&mut state, active, &player, fixture_item(5));
        let mut detached = Some(fixture_item(6));

        let mut messages = Messages::default();
        messages_init(&mut messages);
        let mut events = EventBus::default();
        for event in [EVENT_MESSAGE, EVENT_INVENTORY, EVENT_EQUIPMENT] {
            event_add_handler(&mut events, event, observe_event, None);
        }
        for _ in 0..(1 + u32::from(profile & REPEAT != 0)) {
            match *attack {
                "0" | "1" => learn_brand_slay_from_melee(
                    &mut data,
                    &mut state,
                    &mut messages,
                    &mut events,
                    &mut player,
                    (*attack == "0").then(|| listed(ObjectContainer::Gear, gear[0])),
                    active,
                    TARGET,
                ),
                "2" | "3" => {
                    let missile = if *attack == "2" {
                        listed(ObjectContainer::Chunk, arrow)
                    } else {
                        ObjectLocation::Detached(&mut detached)
                    };
                    learn_brand_slay_from_launch(
                        &mut data,
                        &mut state,
                        &mut messages,
                        &mut events,
                        &mut player,
                        missile,
                        listed(ObjectContainer::Gear, gear[2]),
                        active,
                        TARGET,
                    );
                }
                "4" | "5" => {
                    let missile = if *attack == "4" {
                        listed(ObjectContainer::Chunk, thrown)
                    } else {
                        ObjectLocation::Detached(&mut detached)
                    };
                    learn_brand_slay_from_throw(
                        &mut data,
                        &mut state,
                        &mut messages,
                        &mut events,
                        &mut player,
                        missile,
                        active,
                        TARGET,
                    );
                }
                _ => panic!("unknown fixture attack: {attack}"),
            }
        }

        let observed = OBSERVED_EVENTS.with_borrow_mut(std::mem::take).join(";");
        assert_eq!(observed, *expected_events, "{case} events");
        assert_eq!(
            messages_num(&messages).to_string(),
            *message_count,
            "{case}"
        );
        assert_eq!(
            known_mask(player.obj_k.as_deref().unwrap()),
            *learned,
            "{case} runes"
        );
        let observed_lore = &state.lore.records[RACE.0 as usize];
        let flags: String = observed_lore
            .flags
            .iter()
            .map(|flag| format!("{flag:02x}"))
            .collect();
        assert_eq!(flags, *lore, "{case} lore flags");
        assert_eq!(
            observed_lore.all_known,
            *all_known == "1",
            "{case} lore completeness"
        );
        assert_eq!(player.upkeep.redraw.to_string(), *redraw, "{case} redraw");

        let mut actual_items: Vec<_> = gear
            .iter()
            .map(|&id| {
                let known_id = player.gear_object(id).unwrap().known.unwrap();
                known_mask(
                    player.known_gear_slots[usize::from(known_id.0)]
                        .as_ref()
                        .unwrap(),
                )
            })
            .collect();
        let known_floor = state.chunk(known).unwrap();
        actual_items.extend([arrow, thrown].map(|id| known_mask(known_floor.object(id).unwrap())));
        actual_items.push(known_mask(
            detached.as_ref().unwrap().known.as_ref().unwrap(),
        ));
        assert_eq!(actual_items, expected_items, "{case} item knowledge");
    }
}
