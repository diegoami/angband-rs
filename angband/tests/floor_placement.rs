//! Synthetic floor placement cases shared with the pinned C fixture.

use angband::base::bitflag::flag_on;
use angband::base::rand::Rng;
use angband::cave::square::square_object;
use angband::cave::{cave_free, cave_new, object_lists_check_integrity};
use angband::game::message::{messages_init, messages_num};
use angband::list::options::OPT_BIRTH_STACKING;
use angband::list::square_flags::{SQUARE_SEEN, SQUARE_VIEW};
use angband::list::terrain::FEAT_FLOOR;
use angband::list::terrain_flags::{TF_FLOOR, TF_LOS, TF_OBJECT};
use angband::list::tvals::{TV_CHEST, TV_WAND};
use angband::obj::pile::{drop_listed_near, drop_near, floor_carry, object_wipe};
use angband::obj::types::{
    ArtifactId, DetachedObject, Object, ObjectBase, ObjectBaseId, ObjectKind, OBJ_NOTICE_IGNORE,
    OBJ_NOTICE_IMAGINED,
};
use angband::player::types::{ChunkId, Player};
use angband::types::cave::{Feature, SQUARE_SIZE, TF_SIZE};
use angband::types::misc::{Loc, ObjectContainer, ObjectId, ObjectKindId, ObjectRef};
use angband::types::state::{EventBus, GameData, GameState, Messages};
use std::fmt::Write;

const SIDE: i32 = 9;
const START: Loc = Loc { x: 4, y: 4 };
const RIGHT: Loc = Loc { x: 5, y: 4 };
const LEFT: Loc = Loc { x: 3, y: 4 };
const FAR: Loc = Loc { x: 7, y: 7 };
const WAND: u32 = 1;
const CHEST: u32 = 2;

struct Floor {
    data: GameData,
    state: GameState,
    actor: Player,
    live: ChunkId,
    known: ChunkId,
    rng: Rng,
    messages: Messages,
    events: EventBus,
}

impl Floor {
    fn new() -> Self {
        let mut data = GameData {
            features: vec![Feature::default(); FEAT_FLOOR as usize + 1],
            ..GameData::default()
        };
        data.constants.floor_size = 2;
        data.constants.ordinary_kind_max = 3;
        data.object_bases.push(ObjectBase {
            max_stack: 20,
            ..ObjectBase::default()
        });
        data.object_kinds.records = vec![
            ObjectKind::default(),
            ObjectKind {
                kidx: WAND,
                tval: TV_WAND,
                base: Some(ObjectBaseId(0)),
                aware: true,
                ..ObjectKind::default()
            },
            ObjectKind {
                kidx: CHEST,
                tval: TV_CHEST,
                name: Some(c"Test Container".into()),
                base: Some(ObjectBaseId(0)),
                aware: true,
                ..ObjectKind::default()
            },
        ];
        for flag in [TF_LOS, TF_OBJECT, TF_FLOOR] {
            flag_on(&mut data.features[FEAT_FLOOR as usize].flags, TF_SIZE, flag);
        }
        let mut state = GameState::default();
        let live = cave_new(&data, &mut state, SIDE, SIDE).unwrap();
        let known = cave_new(&data, &mut state, SIDE, SIDE).unwrap();
        state.cave = Some(live);
        let mut actor = Player {
            cave: Some(known),
            obj_k: Some(Box::default()),
            ..Player::default()
        };
        actor.opts.opt[OPT_BIRTH_STACKING as usize] = true;
        let mut messages = Messages::default();
        messages_init(&mut messages);
        Self {
            data,
            state,
            actor,
            live,
            known,
            rng: Rng::default(),
            messages,
            events: EventBus::default(),
        }
    }

    fn open(&mut self, grid: Loc) {
        self.state.chunk_mut(self.live).unwrap().squares[grid.y as usize][grid.x as usize].feat =
            FEAT_FLOOR as u8;
    }

    fn carry(&mut self, grid: Loc, item: &mut Option<DetachedObject>) -> (bool, bool) {
        let mut note = true;
        let placed = floor_carry(
            &mut self.data,
            &mut self.state,
            &mut self.actor,
            &mut self.rng,
            &mut self.messages,
            &mut self.events,
            self.live,
            grid,
            item,
            Some(&mut note),
        );
        (placed, note)
    }

    fn drop_near(&mut self, item: &mut Option<DetachedObject>, chance: i32, prefer_pile: bool) {
        drop_near(
            &mut self.data,
            &mut self.state,
            &mut self.actor,
            &mut self.rng,
            &mut self.messages,
            &mut self.events,
            self.live,
            item,
            chance,
            START,
            false,
            prefer_pile,
        );
    }

    fn head(&self, grid: Loc) -> Option<ObjectId> {
        square_object(self.state.chunk(self.live).unwrap(), grid)
    }

    fn real(&self, id: u16) -> &Object {
        self.state
            .chunk(self.live)
            .unwrap()
            .object(ObjectId(id))
            .unwrap()
    }

    fn remembered(&self, id: u16) -> &Object {
        self.state
            .chunk(self.known)
            .unwrap()
            .object(ObjectId(id))
            .unwrap()
    }

    fn check(&self) {
        object_lists_check_integrity(&self.state, &self.actor, self.live, Some(self.known));
    }
}

fn item(kind: u32, number: u8, ignored: bool) -> Option<DetachedObject> {
    let tval = if kind == WAND { TV_WAND } else { TV_CHEST } as u8;
    let make = || Object {
        tval,
        kind: Some(ObjectKindId(kind)),
        number,
        pval: if kind == WAND {
            i16::from(number) * 4
        } else {
            0
        },
        held_m_idx: 7,
        ..Object::default()
    };
    let mut known = make();
    known.notice = if ignored { OBJ_NOTICE_IGNORE as u8 } else { 0 };
    Some(DetachedObject {
        real: make(),
        known: Some(known),
    })
}

fn report(case: &str, values: &[i64]) {
    print!("floor-placement {case}");
    for value in values {
        print!(" {value}");
    }
    println!();
}

#[test]
fn floor_carry_places_and_absorbs_detached_pairs() {
    let mut f = Floor::new();
    f.open(START);
    let mut first = item(WAND, 2, false);
    assert_eq!(f.carry(START, &mut first), (true, true));
    assert!(first.is_none());
    assert_eq!(f.head(START), Some(ObjectId(1)));
    let real = f.real(1);
    let known = f.remembered(1);
    assert_eq!(
        (real.grid, real.held_m_idx, real.known),
        (START, 0, Some(ObjectId(1)))
    );
    assert_eq!(
        (known.grid, known.held_m_idx, known.oidx),
        (Loc::default(), 0, 1)
    );
    report(
        "insertion",
        &[
            i64::from(real.oidx),
            i64::from(real.held_m_idx),
            i64::from(known.oidx),
            i64::from(known.held_m_idx),
            i64::from(known.grid.x),
            i64::from(known.grid.y),
            i64::from(f.rng.rand_value),
        ],
    );

    let seen = &mut f.state.chunk_mut(f.live).unwrap().squares[START.y as usize][START.x as usize];
    flag_on(&mut seen.info, SQUARE_SIZE, SQUARE_VIEW);
    flag_on(&mut seen.info, SQUARE_SIZE, SQUARE_SEEN);
    let mut second = item(WAND, 3, false);
    assert_eq!(f.carry(START, &mut second), (true, true));
    assert!(second.is_none());
    let real = f.real(1);
    assert_eq!((real.number, real.pval, real.next), (5, 20, None));
    let remembered = f.remembered(1);
    assert_eq!(remembered.grid, START);
    let memory = f.state.chunk(f.known).unwrap();
    assert_eq!(square_object(memory, START), Some(ObjectId(1)));
    report(
        "absorption",
        &[
            i64::from(real.oidx),
            i64::from(real.number),
            i64::from(real.pval),
            i64::from(remembered.oidx),
            i64::from(remembered.grid.x),
            i64::from(remembered.grid.y),
            i64::from(f.rng.rand_value),
        ],
    );
    f.check();
    cave_free(&mut f.state, Some(&mut f.actor), f.live);
    assert!(f.state.chunk(f.live).is_none());
    assert_ne!(f.remembered(1).notice & OBJ_NOTICE_IMAGINED as u8, 0);
}

#[test]
fn full_floor_replaces_the_oldest_ignored_item_and_keeps_its_memory() {
    let mut f = Floor::new();
    f.open(START);
    for _ in 0..2 {
        let mut ignored = item(CHEST, 1, true);
        assert_eq!(f.carry(START, &mut ignored), (true, false));
        assert!(ignored.is_none());
    }
    f.actor.upkeep.object = Some(ObjectRef {
        container: ObjectContainer::Chunk,
        id: ObjectId(1),
    });
    let mut fresh = item(WAND, 1, false);
    assert_eq!(f.carry(START, &mut fresh), (true, true));
    assert!(fresh.is_none());
    assert_eq!(f.head(START), Some(ObjectId(3)));
    assert_eq!(f.real(3).next, Some(ObjectId(2)));
    assert_eq!(f.real(1).grid, Loc::default());
    assert_eq!((f.real(1).prev, f.real(1).next), (None, None));
    assert!(f.actor.upkeep.object.is_none());
    let imagined = f.remembered(1).notice & OBJ_NOTICE_IMAGINED as u8 != 0;
    assert!(imagined);
    report(
        "eviction",
        &[
            i64::from(f.real(3).oidx),
            i64::from(f.real(3).next.unwrap().0),
            i64::from(f.real(1).grid.x),
            i64::from(f.real(1).grid.y),
            i64::from(imagined),
            i64::from(f.actor.upkeep.object.is_none()),
        ],
    );
    f.check();
}

#[test]
fn failed_insertions_keep_the_caller_and_floor_intact() {
    let mut f = Floor::new();
    f.open(START);
    f.actor.opts.opt[OPT_BIRTH_STACKING as usize] = false;
    assert_eq!(f.carry(START, &mut item(CHEST, 1, false)), (true, true));
    let mut incoming = item(WAND, 2, false);
    assert_eq!(f.carry(START, &mut incoming), (false, true));
    assert_eq!(incoming, item(WAND, 2, false));
    assert_eq!(f.carry(RIGHT, &mut incoming), (false, true));
    assert_eq!(incoming, item(WAND, 2, false));
    report(
        "refused",
        &[
            i64::from(f.head(START).unwrap().0),
            i64::from(incoming.as_ref().unwrap().real.held_m_idx),
            i64::from(f.rng.rand_value),
        ],
    );

    // Force reservation to fail while the only resident has linked memory.
    let live = f.state.chunk_mut(f.live).unwrap();
    live.obj_max = 2;
    live.objects.truncate(2);
    let memory = f.state.chunk_mut(f.known).unwrap();
    memory.obj_max = 2;
    memory.objects[1].as_mut().unwrap().notice |= OBJ_NOTICE_IGNORE as u8;
    assert_eq!(f.carry(START, &mut incoming), (false, true));
    assert_eq!(incoming, item(WAND, 2, false));
    assert_eq!(f.head(START), Some(ObjectId(1)));
    assert_eq!(f.remembered(1).notice, OBJ_NOTICE_IGNORE as u8);
    f.check();
}

#[test]
fn drops_score_piles_break_ties_and_respect_artifacts() {
    for prefer in [false, true] {
        let mut f = Floor::new();
        f.open(START);
        f.open(RIGHT);
        assert_eq!(f.carry(START, &mut item(CHEST, 1, false)), (true, true));
        let mut incoming = item(WAND, 1, false);
        f.drop_near(&mut incoming, 0, prefer);
        assert!(incoming.is_none());
        let grid = if prefer { START } else { RIGHT };
        assert_eq!(f.real(2).grid, grid);
        assert_eq!(f.rng.rand_value, 12_345);
        report(
            if prefer { "prefer-pile" } else { "prefer-open" },
            &[
                i64::from(grid.x),
                i64::from(grid.y),
                i64::from(f.rng.rand_value),
            ],
        );
        f.check();
    }

    let mut f = Floor::new();
    f.open(LEFT);
    f.open(RIGHT);
    let mut incoming = item(WAND, 1, false);
    f.drop_near(&mut incoming, 0, false);
    assert!(incoming.is_none());
    let grid = f.real(1).grid;
    assert_eq!(grid, RIGHT);
    assert_eq!(f.rng.rand_value, 3_554_416_254);
    report(
        "tie",
        &[
            i64::from(grid.x),
            i64::from(grid.y),
            i64::from(f.rng.rand_value),
        ],
    );

    let mut f = Floor::new();
    f.open(START);
    let mut incoming = item(WAND, 1, false);
    f.drop_near(&mut incoming, 100, false);
    assert!(incoming.is_none());
    assert_eq!(f.head(START), None);
    assert_eq!(messages_num(&f.messages), 1);
    assert_eq!(f.rng.rand_value, 12_345);
    report(
        "breakage",
        &[
            i64::from(messages_num(&f.messages)),
            i64::from(f.rng.rand_value),
        ],
    );

    let mut f = Floor::new();
    f.open(FAR);
    let mut artifact = item(WAND, 1, false).unwrap();
    artifact.known = None;
    artifact.real.artifact = Some(ArtifactId(1));
    let mut incoming = Some(artifact);
    f.drop_near(&mut incoming, 100, false);
    assert!(incoming.is_none());
    assert_eq!(f.head(FAR), Some(ObjectId(1)));
    assert_eq!(f.real(1).artifact, Some(ArtifactId(1)));
    assert_eq!(f.rng.rand_value, 3_815_893_988);
    report(
        "artifact",
        &[
            i64::from(FAR.x),
            i64::from(FAR.y),
            i64::from(f.rng.rand_value),
        ],
    );
}

#[test]
fn listed_drops_match_pinned_slot_and_memory() {
    let mut actual = String::new();
    for (scenario, floor, merge, chance) in [
        ("retained", true, false, 0),
        ("absorbed", true, true, 0),
        ("broken", true, false, 100),
        ("blocked", false, false, 0),
    ] {
        let mut f = Floor::new();
        if floor {
            f.open(START);
        }
        if merge {
            assert_eq!(f.carry(START, &mut item(WAND, 1, false)), (true, true));
        }

        let id = ObjectId(2);
        let incoming = item(if merge { WAND } else { CHEST }, 2, false).unwrap();
        let mut real = incoming.real;
        let mut remembered = incoming.known.unwrap();
        real.oidx = id.0;
        real.known = Some(id);
        real.held_m_idx = 0;
        remembered.oidx = id.0;
        f.state.chunk_mut(f.live).unwrap().objects[2] = Some(real);
        f.state.chunk_mut(f.known).unwrap().objects[2] = Some(remembered);
        f.actor.upkeep.object = Some(ObjectRef {
            container: ObjectContainer::Chunk,
            id,
        });

        drop_listed_near(
            &mut f.data,
            &mut f.state,
            &mut f.actor,
            &mut f.rng,
            &mut f.messages,
            &mut f.events,
            f.live,
            id,
            chance,
            START,
            false,
            false,
        );
        let live = f.state.chunk(f.live).unwrap();
        let memory = f.state.chunk(f.known).unwrap();
        let head = f.head(START).and_then(|id| live.object(id));
        let known = memory.object(id);
        let track = f.actor.upkeep.object.map_or(0, |item| item.id.0);
        f.check();
        writeln!(
            &mut actual,
            "floor-placement listed-{scenario} {} {} {} {} {} {} {} {} {} {} {}",
            head.map_or(0, |object| object.oidx),
            head.map_or(0, |object| object.number),
            head.map_or(0, |object| object.pval),
            u8::from(live.object(id).is_some()),
            known.map_or(0, |object| object.oidx),
            known.map_or(0, |object| object.held_m_idx),
            known.map_or(0, |object| object.grid.x),
            known.map_or(0, |object| object.grid.y),
            track,
            messages_num(&f.messages),
            f.rng.rand_value,
        )
        .unwrap();
    }
    assert_eq!(
        actual,
        include_str!("../../parity/tests/fixtures/listed-floor-drops.txt")
    );
}

#[test]
fn monster_death_drops_match_pinned_c() {
    use angband::list::mon_race_flags::RF_UNIQUE;
    use angband::list::mon_temp_flags::MFLAG_VISIBLE;
    use angband::list::origins::{ORIGIN_DROP, ORIGIN_DROP_SPECIAL, ORIGIN_STOLEN};
    use angband::list::tvals::TV_GOLD;
    use angband::mon::types::{Monster, MonsterLore, MonsterRace, MFLAG_SIZE, RF_SIZE};
    use angband::mon::util::{monster_death, MonsterTransition};
    use angband::obj::pile::pile_insert_end;
    use angband::player::types::Quest;
    use angband::types::misc::{MonsterId, MonsterRaceId};
    use angband::types::state::{CommandQueue, Log, Paths, Ui};
    use angband::types::target::Target;

    struct TestHost;
    impl Log for TestHost {}
    impl Ui for TestHost {}

    const VISIBLE: u8 = 1;
    const UNIQUE: u8 = 2;
    const STATS: u8 = 4;
    const MIMIC: u8 = 8;
    const EMPTY: u8 = 16;
    const BLOCKED: u8 = 32;
    const GOLD: u32 = 3;
    const STOLEN_GOLD: u32 = 4;
    const MONSTER: MonsterId = MonsterId(7);
    const RACE: MonsterRaceId = MonsterRaceId(1);

    let mut trace = String::new();
    for (scenario, flags) in [
        ("visible", VISIBLE | MIMIC),
        ("unseen", 0),
        ("stats", STATS),
        ("unique", UNIQUE),
        ("mimic-only", MIMIC | EMPTY),
        ("blocked", VISIBLE | BLOCKED),
    ] {
        let mut f = Floor::new();
        f.data.constants.ordinary_kind_max = 5;
        for (kidx, sval, name) in [
            (GOLD, 0, c"Test Gold"),
            (STOLEN_GOLD, 1, c"Other Test Gold"),
        ] {
            f.data.object_kinds.records.push(ObjectKind {
                kidx,
                tval: TV_GOLD,
                sval,
                name: Some(name.into()),
                base: Some(ObjectBaseId(0)),
                aware: true,
                ..ObjectKind::default()
            });
        }
        f.data.monsters.records = vec![
            MonsterRace::default(),
            MonsterRace {
                ridx: 1,
                ..MonsterRace::default()
            },
        ];
        f.state.lore.records = vec![MonsterLore::default(); 2];
        f.actor.upkeep.monster_race = Some(RACE);
        f.actor.quests.push(Quest {
            level: 7,
            race: Some(RACE),
            max_num: 2,
            ..Quest::default()
        });
        if flags & BLOCKED == 0 {
            for grid in [START, LEFT, RIGHT, Loc { x: 4, y: 3 }, Loc { x: 4, y: 5 }] {
                f.open(grid);
            }
        }
        let mut monster = Monster {
            midx: i32::from(MONSTER.0),
            race: Some(RACE),
            grid: START,
            ..Monster::default()
        };
        if flags & VISIBLE != 0 {
            flag_on(&mut monster.mflag, MFLAG_SIZE, MFLAG_VISIBLE);
        }
        if flags & UNIQUE != 0 {
            monster.original_race = Some(MonsterRaceId(0));
            flag_on(&mut f.data.monsters.records[0].flags, RF_SIZE, RF_UNIQUE);
        }
        let track = |id| {
            Some(ObjectRef {
                container: ObjectContainer::Chunk,
                id,
            })
        };
        f.state.chunk_mut(f.live).unwrap().objects[1] = Some(Object {
            oidx: 1,
            ..Object::default()
        });
        let mut next_slot = 2;
        if flags & MIMIC != 0 {
            let mut mimic = item(CHEST, 1, false);
            mimic.as_mut().unwrap().real.mimicking_m_idx = MONSTER.0;
            assert_eq!(f.carry(START, &mut mimic), (true, true));
            let id = f.head(START).unwrap();
            assert_eq!(id, ObjectId(next_slot));
            monster.mimicked_obj = Some(id);
            f.actor.upkeep.object = track(id);
            next_slot += 1;
        }
        if flags & EMPTY == 0 {
            f.actor.upkeep.object = track(ObjectId(next_slot));
            for (kind, origin) in [
                (WAND, ORIGIN_DROP_SPECIAL),
                (CHEST, ORIGIN_STOLEN),
                (GOLD, ORIGIN_DROP),
                (STOLEN_GOLD, ORIGIN_STOLEN),
            ] {
                let gold = kind == GOLD || kind == STOLEN_GOLD;
                let id = ObjectId(next_slot);
                next_slot += 1;
                let mut pair = item(kind, 1, false).unwrap();
                let mut known = pair.known.take().unwrap();
                for object in [&mut pair.real, &mut known] {
                    object.oidx = id.0;
                    if gold {
                        object.tval = TV_GOLD as u8;
                        object.sval = u8::from(kind == STOLEN_GOLD);
                    }
                }
                pair.real.origin = origin as u8;
                pair.real.known = Some(id);
                let cave = f.state.chunk_mut(f.live).unwrap();
                cave.objects[usize::from(id.0)] = Some(pair.real);
                pile_insert_end(&mut cave.objects, &mut monster.held_obj, id);
                f.state.chunk_mut(f.known).unwrap().objects[usize::from(id.0)] = Some(known);
            }
        }
        let live = f.state.chunk_mut(f.live).unwrap();
        live.depth = 7;
        live.objects[1] = None;
        let index = MONSTER.0 as usize;
        live.monsters.resize(index + 1, None);
        live.monsters[index] = Some(monster);
        live.squares[START.y as usize][START.x as usize].mon = MONSTER.0;

        monster_death(
            &mut MonsterTransition {
                data: &mut f.data,
                player: &mut f.actor,
                rng: &mut f.rng,
                events: &mut f.events,
                state: &mut f.state,
                chunk: f.live,
                monster: MONSTER,
                panel_contains: &|_| true,
                relocate: &mut |_, _, _, _, _, _, _, _| {
                    panic!("death does not relocate the monster")
                },
            },
            &Paths::default(),
            &mut f.messages,
            &mut CommandQueue::default(),
            &mut Target::default(),
            &mut TestHost,
            &mut TestHost,
            flags & STATS != 0,
        );
        f.check();
        let live = f.state.chunk(f.live).unwrap();
        let monster = live.monsters[index].as_ref().unwrap();
        let memory = f.state.chunk(f.known).unwrap();
        let lore = &f.state.lore.records[1];
        writeln!(
            trace,
            "monster-death {scenario} summary {} {} {} {} {} {} {} {} {}",
            u8::from(monster.held_obj.is_none()),
            u8::from(monster.mimicked_obj.is_none()),
            lore.drop_item,
            lore.drop_gold,
            f.actor.upkeep.redraw,
            f.rng.rand_value,
            f.actor.quests[0].cur_num,
            f.actor.upkeep.object.map_or(0, |item| item.id.0),
            messages_num(&f.messages),
        )
        .unwrap();
        for slot in 1..=6 {
            let id = ObjectId(slot);
            let real = live.object(id);
            let known = memory.object(id);
            writeln!(
                trace,
                "monster-death {scenario} slot {slot} {} {} {} {} {} {} {} {} {} {} {}",
                u8::from(real.is_some()),
                real.map_or(0, |object| object.origin),
                real.map_or(0, |object| object.held_m_idx),
                real.map_or(0, |object| object.grid.x),
                real.map_or(0, |object| object.grid.y),
                real.and_then(|object| object.prev).map_or(0, |id| id.0),
                real.and_then(|object| object.next).map_or(0, |id| id.0),
                u8::from(known.is_some()),
                known.map_or(0, |object| object.held_m_idx),
                known.map_or(0, |object| object.grid.x),
                known.map_or(0, |object| object.grid.y),
            )
            .unwrap();
        }
    }
    assert_eq!(
        trace,
        include_str!("../../parity/tests/fixtures/monster-death-drops.txt")
    );
}

#[test]
fn wiping_releases_owned_properties_and_resets_the_record() {
    let mut obj = item(WAND, 2, false).unwrap().real;
    obj.brands = vec![false, true];
    obj.slays = vec![true];
    obj.curses.push(Default::default());
    object_wipe(&mut obj);
    assert_eq!(obj, Object::default());
}
