//! The pinned player/combine-pack, player/inven-carry-num and player/inven-wield suites.

#[path = "../common/mod.rs"]
mod common;

use angband::base::quark::quark_add;
use angband::base::rand::{rand_state_init, Rng};
use angband::cave::cave_new;
use angband::cave::square::{
    square_isobjectholding, square_object, square_set_feat, square_set_mon,
};
use angband::data::gamedata::{GameData, GameSeeds, GameState};
use angband::game::message::messages_init;
use angband::list::options::OPT_BIRTH_STACKING;
use angband::list::origins::{
    ORIGIN_BIRTH, ORIGIN_CHEST, ORIGIN_FLOOR, ORIGIN_MIXED, ORIGIN_STORE,
};
use angband::list::player_timed::TMD_COUNT;
use angband::list::terrain::{FEAT_FLOOR, FEAT_PERM};
use angband::list::tvals::*;
use angband::obj::curse::curses_are_equal;
use angband::obj::gear::{
    combine_pack, gear_insert_end, gear_object_for_use, inven_carry, inven_carry_num,
    inven_carry_okay, inven_drop, inven_takeoff, inven_wield, object_is_carried,
    object_is_equipped, pack_is_full, pack_slots_used, slot_object, wield_slot,
};
use angband::obj::knowledge::{
    object_flavor_aware, object_flavor_is_aware, object_set_base_known, object_touch,
    update_player_object_knowledge,
};
use angband::obj::make::{make_gold, object_prep};
use angband::obj::pile::{floor_carry, floor_object_for_use, object_copy};
use angband::obj::tval::{tval_is_armor, tval_is_jewelry, tval_is_light, tval_is_weapon};
use angband::obj::types::{DetachedObject, Object, ObjectLocation, EL_INFO_HATES, EL_INFO_IGNORE};
use angband::obj::util::{lookup_kind, object_weight_one};
use angband::player::calcs::{calc_inventory, track_object, tracked_object_is};
use angband::player::types::{Player, PlayerClassId, PlayerRaceId};
use angband::types::misc::{Aspect, Loc, ObjectContainer, ObjectId, ObjectKindId, ObjectRef};
use angband::types::state::{CommandQueue, EventBus, Messages, Paths, Ui};
use common::runner::{suite_main, RunOptions, TestCase, TestResult};
use std::ffi::{CStr, CString};
use std::path::PathBuf;
use std::process::ExitCode;

const CENTER: Loc = Loc { x: 5, y: 5 };

struct TestUi;
impl Ui for TestUi {}

struct Fixture {
    data: GameData,
    state: GameState,
    p: Player,
    rng: Rng,
    messages: Messages,
    events: EventBus,
    commands: CommandQueue,
    ui: TestUi,
    user: PathBuf,
    next_marker: u8,
}

#[derive(Clone, Copy)]
struct Item {
    slot: ObjectRef,
    marker: u8,
}

fn gear_ref(id: ObjectId) -> ObjectRef {
    ObjectRef {
        container: ObjectContainer::Gear,
        id,
    }
}

fn floor_ref(id: ObjectId) -> ObjectRef {
    ObjectRef {
        container: ObjectContainer::Chunk,
        id,
    }
}

fn setup_fixture(label: &str, level: bool) -> Result<Fixture, String> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../engine/angband/lib/gamedata");
    let user = std::env::temp_dir().join(format!(
        "angband-player-gear-{}-{label}",
        std::process::id()
    ));
    std::fs::create_dir_all(&user).map_err(|error| error.to_string())?;
    let paths = Paths {
        gamedata: CString::new(root.as_os_str().as_encoded_bytes()).unwrap(),
        user: CString::new(user.as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let (mut data, mut state) = GameData::load(
        &paths,
        GameSeeds {
            flavor: 1,
            randart: 0,
        },
    )
    .map_err(|error| format!("{error:?}"))?;
    let race = data
        .player_races
        .iter()
        .position(|race| race.ridx == 0)
        .unwrap();
    let class = data
        .classes
        .records
        .iter()
        .position(|class| class.cidx == 0)
        .unwrap();
    let body = data.bodies.bodies[data.player_races[race].body as usize].clone();
    let mut p = Player {
        race: Some(PlayerRaceId(race as u32)),
        r#class: Some(PlayerClassId(class as u32)),
        body,
        lev: 1,
        grid: CENTER,
        obj_k: Some(Box::new(Object {
            dd: 1,
            ds: 1,
            ac: 1,
            ..Object::default()
        })),
        timed: vec![0; TMD_COUNT],
        ..Player::default()
    };
    p.opts.opt[OPT_BIRTH_STACKING as usize] = true;
    let mut rng = Rng::default();
    rand_state_init(&mut rng, 0xc14f_a18b);
    rng.rand_quick = false;
    let mut messages = Messages::default();
    messages_init(&mut messages);
    let mut events = EventBus::default();
    if level {
        let c = cave_new(&data, &mut state, 11, 11).unwrap();
        p.cave = cave_new(&data, &mut state, 11, 11);
        state.cave = Some(c);
        for y in 0..11 {
            for x in 0..11 {
                let feat = if x == 0 || y == 0 || x == 10 || y == 10 {
                    FEAT_PERM
                } else {
                    FEAT_FLOOR
                };
                square_set_feat(
                    &mut data,
                    &mut p,
                    &mut rng,
                    &mut messages,
                    &mut events,
                    &mut state,
                    c,
                    Loc { x, y },
                    feat,
                );
            }
        }
        let live = state.chunk_mut(c).unwrap();
        square_set_mon(live, CENTER, -1);
        assert!(square_isobjectholding(&data, live, CENTER));
        assert!(square_object(live, CENTER).is_none());
        state.character_dungeon = true;
    }
    Ok(Fixture {
        data,
        state,
        p,
        rng,
        messages,
        events,
        commands: CommandQueue::default(),
        ui: TestUi,
        user,
        next_marker: 0,
    })
}

fn setup_combine(_: &RunOptions) -> Result<Fixture, String> {
    setup_fixture("combine", true)
}

fn setup_wield(_: &RunOptions) -> Result<Fixture, String> {
    setup_fixture("wield", true)
}

fn teardown(f: &mut Fixture) -> Result<(), String> {
    std::fs::remove_dir_all(&f.user).map_err(|error| error.to_string())
}

impl Fixture {
    fn setup_object(&mut self, tval: i32, sval: i32, num: u8) -> Option<DetachedObject> {
        let kind = lookup_kind(
            &self.data.object_kinds.records,
            &mut self.messages,
            &mut self.events,
            tval,
            sval,
        )?;
        let mut real = Object::default();
        object_prep(
            &self.data,
            &mut self.rng,
            &mut real,
            kind,
            0,
            Aspect::RANDOMISE,
        );
        real.number = num;
        Some(self.assess(real))
    }

    fn assess(&mut self, real: Object) -> DetachedObject {
        let mut remembered = Object::default();
        object_set_base_known(
            &self.data,
            self.p.obj_k.as_deref().unwrap(),
            &real,
            &mut remembered,
        );
        let mut pair = Some(DetachedObject {
            real,
            known: Some(remembered),
        });
        object_touch(
            &mut self.data,
            &mut self.state,
            &mut self.rng,
            &mut self.messages,
            &mut self.events,
            &mut self.p,
            ObjectLocation::Detached(&mut pair),
        );
        pair.unwrap()
    }

    fn inventory(&mut self) {
        calc_inventory(
            &self.data,
            &self.state,
            &mut self.messages,
            &mut self.events,
            &mut self.p,
        );
    }

    fn used(&self) -> i32 {
        pack_slots_used(&self.data, Some(&self.p))
    }

    fn gear_order(&self) -> Vec<ObjectId> {
        let mut order = Vec::new();
        let mut next = self.p.gear;
        while let Some(id) = next {
            order.push(id);
            next = self.p.gear_object(id).unwrap().next;
        }
        order
    }

    fn body_has(&self, id: ObjectId) -> bool {
        object_is_equipped(&self.data.bodies.slots, &self.p.body, id)
    }

    fn gear_slot(&self, id: ObjectId) -> i32 {
        wield_slot(&self.data, &self.p, self.p.gear_object(id))
    }

    fn wield(&mut self, obj: ObjectRef, slot: i32) {
        inven_wield(
            &mut self.data,
            &mut self.state,
            &mut self.p,
            &mut self.rng,
            &mut self.messages,
            &mut self.commands,
            &mut self.events,
            &mut self.ui,
            obj,
            slot,
        );
    }

    fn takeoff(&mut self, obj: ObjectId) {
        inven_takeoff(
            &mut self.data,
            &mut self.state,
            &mut self.p,
            &mut self.rng,
            &mut self.messages,
            &mut self.events,
            obj,
        );
    }

    fn combine(&mut self) {
        combine_pack(
            &mut self.data,
            &mut self.state,
            &mut self.messages,
            &mut self.commands,
            &mut self.events,
            &mut self.p,
        );
    }

    fn empty_gear(&mut self, include_equipment: bool, two_passes: bool) -> bool {
        let mut passes = 0..1;
        if two_passes {
            passes = 0..2;
        }
        for pass in passes {
            let mut next = self.p.gear;
            while let Some(id) = next {
                let obj = self.p.gear_object(id).unwrap();
                next = obj.next;
                let num = i32::from(obj.number);
                if self.body_has(id) {
                    if !include_equipment || (two_passes && pass == 0) {
                        continue;
                    }
                    self.takeoff(id);
                }
                let mut none_left = false;
                gear_object_for_use(
                    &mut self.data,
                    &mut self.state,
                    &mut self.commands,
                    &mut self.messages,
                    &mut self.events,
                    &mut self.p,
                    id,
                    num,
                    false,
                    &mut none_left,
                );
                if !none_left {
                    return false;
                }
            }
        }
        true
    }

    fn clear_wield_gear(&mut self) -> bool {
        self.empty_gear(true, true)
            && self.used() == 0
            && self.p.upkeep.equip_cnt == 0
            && self.p.upkeep.total_weight == 0
    }

    fn floor_head(&self) -> Option<ObjectId> {
        square_object(
            self.state.chunk(self.state.cave.unwrap()).unwrap(),
            self.p.grid,
        )
    }

    fn clear_floor(&mut self) -> bool {
        while let Some(id) = self.floor_head() {
            let num = i32::from(
                self.state
                    .chunk(self.state.cave.unwrap())
                    .unwrap()
                    .object(id)
                    .unwrap()
                    .number,
            );
            let mut none_left = false;
            floor_object_for_use(
                &mut self.data,
                &mut self.state,
                &mut self.commands,
                &mut self.messages,
                &mut self.events,
                &mut self.p,
                id,
                num,
                false,
                &mut none_left,
            );
            if !none_left {
                return false;
            }
        }
        true
    }

    fn fill_pack(&mut self) -> bool {
        let mut slots_used = self.used();
        while slots_used < i32::from(self.data.constants.pack_size) {
            let Some(mut item) = self.setup_object(TV_POTION, 1, 1) else {
                return false;
            };
            let note = CString::new(slots_used.to_string()).unwrap();
            item.real.note = quark_add(&mut self.state.quarks, &note);
            let weight = i32::from(object_weight_one(&self.data, Some(&item.real)));
            let Some(id) = gear_insert_end(&mut self.p, &mut Some(item)) else {
                return false;
            };
            if !object_is_carried(&self.p, gear_ref(id)) {
                return false;
            }
            self.p.upkeep.total_weight += weight;
            slots_used += 1;
        }
        true
    }

    // Origin depth is unused by these wield assertions. A fixture-local marker
    // preserves item identity when a whole item receives an ID in another arena.
    fn marked(&mut self, tval: i32, sval: i32, num: u8) -> Option<DetachedObject> {
        let mut pair = self.setup_object(tval, sval, num)?;
        self.next_marker = self.next_marker.checked_add(1).unwrap();
        pair.real.origin_depth = self.next_marker;
        Some(pair)
    }

    fn insert_wield_gear(&mut self, pair: DetachedObject) -> Item {
        let marker = pair.real.origin_depth;
        let id = gear_insert_end(&mut self.p, &mut Some(pair)).expect("an available gear slot");
        Item {
            slot: gear_ref(id),
            marker,
        }
    }

    fn place_floor(&mut self, pair: DetachedObject) -> Option<Item> {
        let marker = pair.real.origin_depth;
        let c = self.state.cave.unwrap();
        let grid = self.p.grid;
        let mut note = false;
        if !floor_carry(
            &mut self.data,
            &mut self.state,
            &mut self.p,
            &mut self.rng,
            &mut self.messages,
            &mut self.events,
            c,
            grid,
            &mut Some(pair),
            Some(&mut note),
        ) {
            return None;
        }
        Some(Item {
            slot: floor_ref(self.floor_head()?),
            marker,
        })
    }

    fn raw_item(&self, slot: ObjectRef) -> Option<&Object> {
        match slot.container {
            ObjectContainer::Gear => self.p.gear_object(slot.id),
            ObjectContainer::Chunk => self.state.chunk(self.state.cave?)?.object(slot.id),
            _ => None,
        }
    }

    fn locate(&self, item: Item) -> Option<ObjectRef> {
        if self
            .raw_item(item.slot)
            .is_some_and(|obj| obj.origin_depth == item.marker)
        {
            return Some(item.slot);
        }
        self.gear_order()
            .into_iter()
            .map(gear_ref)
            .chain(self.floor_head().map(floor_ref))
            .find(|&slot| {
                self.raw_item(slot)
                    .is_some_and(|obj| obj.origin_depth == item.marker)
            })
    }

    fn carried(&self, item: Item) -> bool {
        self.locate(item)
            .is_some_and(|slot| object_is_carried(&self.p, slot))
    }

    fn equipped(&self, item: Item) -> bool {
        self.locate(item)
            .is_some_and(|slot| slot.container == ObjectContainer::Gear && self.body_has(slot.id))
    }

    fn number(&self, item: Item) -> u8 {
        self.raw_item(self.locate(item).unwrap()).unwrap().number
    }

    fn weight(&self, item: Item) -> i32 {
        i32::from(object_weight_one(
            &self.data,
            self.locate(item).and_then(|slot| self.raw_item(slot)),
        ))
    }

    fn slot(&self, item: Item) -> i32 {
        wield_slot(
            &self.data,
            &self.p,
            self.locate(item).and_then(|slot| self.raw_item(slot)),
        )
    }

    fn slot_item(&self, slot: i32) -> Item {
        let id = slot_object(&self.data.bodies.slots, &self.p, slot).expect("an equipped item");
        Item {
            slot: gear_ref(id),
            marker: self.p.gear_object(id).unwrap().origin_depth,
        }
    }

    fn same_item(&self, left: Item, right: Item) -> bool {
        self.locate(left)
            .is_some_and(|ref1| self.locate(right) == Some(ref1))
    }

    fn floor_is(&self, item: Item) -> bool {
        self.floor_head()
            .is_some_and(|id| self.locate(item) == Some(floor_ref(id)))
    }

    fn wear(&mut self, item: Item, slot: i32) {
        self.wield(self.locate(item).expect("the carried or floor item"), slot);
    }

    // src/tests/player/inven-wield.c:check_similar:149-185.
    fn similar(&self, first: Item, second: Item) -> bool {
        let right = self.locate(second).and_then(|slot| self.raw_item(slot));
        let Some(left) = self.locate(first).and_then(|slot| self.raw_item(slot)) else {
            return right.is_none();
        };
        let Some(right) = right else {
            return false;
        };
        let element_flags = (EL_INFO_HATES | EL_INFO_IGNORE) as u8;
        if left.kind != right.kind
            || left.flags != right.flags
            || left
                .el_info
                .iter()
                .zip(&right.el_info)
                .any(|(left, right)| {
                    left.res_level != right.res_level
                        || left.flags & element_flags != right.flags & element_flags
                })
        {
            return false;
        }
        let target = Some(left);
        if (tval_is_weapon(target)
            || tval_is_armor(target)
            || tval_is_jewelry(target)
            || tval_is_light(target))
            && ((
                left.ac,
                left.dd,
                left.ds,
                left.to_h,
                left.to_d,
                left.to_a,
                left.modifiers,
                left.ego,
            ) != (
                right.ac,
                right.dd,
                right.ds,
                right.to_h,
                right.to_d,
                right.to_a,
                right.modifiers,
                right.ego,
            ) || !curses_are_equal(&self.data, Some(left), Some(right)))
        {
            return false;
        }
        left.note == 0 || right.note == 0 || left.note == right.note
    }
}

#[derive(Clone, Copy)]
struct GearSpec {
    tval: i32,
    sval: i32,
    number: u8,
    origin: u8,
    depth: u8,
    equipped: bool,
}

const fn gear(
    tval: i32,
    sval: i32,
    number: u8,
    origin: i32,
    depth: u8,
    equipped: bool,
) -> GearSpec {
    GearSpec {
        tval,
        sval,
        number,
        origin: origin as u8,
        depth,
        equipped,
    }
}

// src/tests/player/combine-pack.c:populate_gear:96-134.
fn populate_gear(f: &mut Fixture, items: &[(GearSpec, &CStr)]) -> bool {
    for &(spec, note) in items {
        let Some(mut item) = f.setup_object(spec.tval, spec.sval, spec.number) else {
            return false;
        };
        item.real.origin = spec.origin;
        item.real.origin_depth = spec.depth;
        if !note.to_bytes().is_empty() {
            item.real.note = quark_add(&mut f.state.quarks, note);
        }
        // The C fixture uses object_learn_on_use to establish awareness. These
        // checks exercise awareness and remembered fields, not use or XP.
        if !object_flavor_is_aware(&f.data, &item.real) {
            let effect = item.real.effect;
            let mut item_state = Some(item);
            object_flavor_aware(
                &mut f.data,
                &mut f.state,
                &mut f.events,
                &mut f.p,
                ObjectLocation::Detached(&mut item_state),
            );
            item = item_state.unwrap();
            item.known.as_mut().unwrap().effect = effect;
            update_player_object_knowledge(
                &mut f.data,
                &mut f.state,
                &mut f.messages,
                &mut f.events,
                &mut f.p,
            );
        }
        let Some(id) = gear_insert_end(&mut f.p, &mut Some(item)) else {
            return false;
        };
        if !object_is_carried(&f.p, gear_ref(id)) {
            return false;
        }
        if spec.equipped {
            f.wield(gear_ref(id), f.gear_slot(id));
            if !f.body_has(id) {
                return false;
            }
        }
    }
    true
}

// src/tests/player/combine-pack.c:verify_gear:137-170.
fn verify_gear(f: &Fixture, items: &[GearSpec]) -> bool {
    let order = f.gear_order();
    order.len() == items.len()
        && order.into_iter().zip(items).all(|(id, spec)| {
            let obj = f.p.gear_object(id).unwrap();
            let kind = f
                .data
                .object_kinds
                .records
                .iter()
                .find(|kind| (kind.tval, kind.sval) == (spec.tval, spec.sval))
                .map(|kind| ObjectKindId(kind.kidx));
            obj.kind == kind
                && obj.number == spec.number
                && obj.origin == spec.origin
                && (i32::from(obj.origin) == ORIGIN_MIXED || obj.origin_depth == spec.depth)
                && f.body_has(id) == spec.equipped
        })
}

// src/tests/player/combine-pack.c:verify_stability:176-204.
fn verify_stability(f: &mut Fixture) -> bool {
    let old = f.gear_order();
    f.combine();
    old.starts_with(&f.gear_order())
}

fn combine_empty(f: &mut Fixture, _: &RunOptions) -> TestResult {
    require!(f.empty_gear(true, false));
    f.combine();
    require!(verify_gear(f, &[]));
    require!(verify_stability(f));
    ok!()
}

fn combine_only_equipped(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let expected = [
        gear(TV_SWORD, 1, 1, ORIGIN_BIRTH, 0, true),
        gear(TV_BOW, 2, 1, ORIGIN_FLOOR, 5, true),
        gear(TV_SHIELD, 1, 1, ORIGIN_STORE, 0, true),
        gear(TV_CLOAK, 1, 1, ORIGIN_FLOOR, 1, true),
        gear(TV_SOFT_ARMOR, 2, 1, ORIGIN_BIRTH, 0, true),
    ];
    require!(f.empty_gear(true, false));
    require!(populate_gear(f, &expected.map(|spec| (spec, c""))));
    f.combine();
    require!(verify_gear(f, &expected));
    require!(verify_stability(f));
    ok!()
}

fn combine_mixed(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let input = [
        (gear(TV_MAGIC_BOOK, 1, 1, ORIGIN_BIRTH, 0, false), c"=g3"),
        (gear(TV_SCROLL, 5, 3, ORIGIN_FLOOR, 3, false), c""),
        (gear(TV_WAND, 3, 1, ORIGIN_CHEST, 4, false), c""),
        (gear(TV_SWORD, 1, 1, ORIGIN_BIRTH, 0, true), c""),
        (gear(TV_ARROW, 1, 38, ORIGIN_BIRTH, 0, false), c""),
        (gear(TV_FOOD, 2, 4, ORIGIN_STORE, 0, false), c""),
        (gear(TV_SCROLL, 5, 4, ORIGIN_STORE, 0, false), c""),
        (gear(TV_FOOD, 2, 1, ORIGIN_STORE, 0, false), c""),
        (gear(TV_MAGIC_BOOK, 1, 1, ORIGIN_STORE, 0, false), c"@m1"),
        (gear(TV_ARROW, 1, 6, ORIGIN_STORE, 0, false), c""),
        (gear(TV_SWORD, 1, 1, ORIGIN_FLOOR, 1, false), c""),
    ];
    let expected = [
        gear(TV_MAGIC_BOOK, 1, 1, ORIGIN_BIRTH, 0, false),
        gear(TV_SCROLL, 5, 7, ORIGIN_MIXED, 0, false),
        gear(TV_WAND, 3, 1, ORIGIN_CHEST, 4, false),
        gear(TV_SWORD, 1, 1, ORIGIN_BIRTH, 0, true),
        gear(TV_ARROW, 1, 40, ORIGIN_MIXED, 0, false),
        gear(TV_FOOD, 2, 5, ORIGIN_STORE, 0, false),
        gear(TV_MAGIC_BOOK, 1, 1, ORIGIN_STORE, 0, false),
        gear(TV_ARROW, 1, 4, ORIGIN_STORE, 0, false),
        gear(TV_SWORD, 1, 1, ORIGIN_FLOOR, 1, false),
    ];
    require!(f.empty_gear(true, false));
    require!(populate_gear(f, &input));
    f.combine();
    require!(verify_gear(f, &expected));
    require!(verify_stability(f));
    ok!()
}

fn combine_partial_quiver(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let expected = [
        gear(TV_ARROW, 1, 40, ORIGIN_STORE, 0, false),
        gear(TV_ARROW, 1, 40, ORIGIN_FLOOR, 1, false),
        gear(TV_ARROW, 1, 40, ORIGIN_FLOOR, 2, false),
        gear(TV_ARROW, 1, 40, ORIGIN_FLOOR, 3, false),
        gear(TV_ARROW, 1, 40, ORIGIN_FLOOR, 4, false),
        gear(TV_ARROW, 1, 40, ORIGIN_FLOOR, 5, false),
        gear(TV_ARROW, 1, 40, ORIGIN_FLOOR, 6, false),
        gear(TV_ARROW, 1, 40, ORIGIN_FLOOR, 7, false),
        gear(TV_ARROW, 1, 40, ORIGIN_FLOOR, 8, false),
        gear(TV_SWORD, 1, 8, ORIGIN_FLOOR, 9, false),
        gear(TV_SWORD, 1, 40, ORIGIN_FLOOR, 10, false),
    ];
    let mut input = expected.map(|spec| (spec, c""));
    input[9].1 = c"@v9";
    require!(f.empty_gear(true, false));
    require!(populate_gear(f, &input));
    f.inventory();
    f.combine();
    require!(verify_gear(f, &expected));
    require!(verify_stability(f));
    ok!()
}

#[repr(usize)]
#[derive(Clone, Copy)]
enum Sample {
    Torch,
    Arrow,
    Shot,
    Flask,
    InscribedFlask,
    InscribedFlaskAlt,
    Treasure,
}

struct CarryFixture {
    gear: Fixture,
    samples: [DetachedObject; 7],
}

fn setup_carry(_: &RunOptions) -> Result<CarryFixture, String> {
    let mut gear = setup_fixture("carry", false)?;
    gear.data.constants.pack_size = 5;
    gear.data.constants.quiver_size = 3;
    let torch = gear.setup_object(TV_LIGHT, 1, 1).unwrap();
    let arrow = gear.setup_object(TV_ARROW, 1, 1).unwrap();
    let shot = gear.setup_object(TV_SHOT, 1, 1).unwrap();
    let flask = gear.setup_object(TV_FLASK, 1, 1).unwrap();
    let mut inscribed = gear.setup_object(TV_FLASK, 1, 1).unwrap();
    let mut alternate = gear.setup_object(TV_FLASK, 1, 1).unwrap();
    inscribed.real.note = quark_add(&mut gear.state.quarks, c"@v2");
    alternate.real.note = quark_add(&mut gear.state.quarks, c"@v0");
    let gold = make_gold(
        &gear.data,
        &gear.p,
        &mut gear.rng,
        &mut gear.messages,
        &mut gear.events,
        1,
        Some(c"any"),
    );
    let treasure = gear.assess(gold);
    Ok(CarryFixture {
        gear,
        samples: [torch, arrow, shot, flask, inscribed, alternate, treasure],
    })
}

fn teardown_carry(f: &mut CarryFixture) -> Result<(), String> {
    teardown(&mut f.gear)
}

fn copy_sample(source: &DetachedObject, qty: i32) -> DetachedObject {
    let mut real = Object::default();
    object_copy(&mut real, &source.real);
    real.number = qty as u8;
    let known = source.known.as_ref().map(|src| {
        let mut copy = Object::default();
        object_copy(&mut copy, src);
        copy.number = real.number;
        copy
    });
    DetachedObject { real, known }
}

impl CarryFixture {
    // src/tests/player/inven-carry-num.c:fill_pack_quiver:142-290.
    fn fill(&mut self, n_pack: i32, n_arrow: i32, n_shot: i32, n_flask: i32) -> bool {
        let f = &mut self.gear;
        if !f.empty_gear(false, false) {
            return false;
        }
        for i in 0..n_pack {
            if pack_is_full(&f.data, &f.p) {
                return false;
            }
            let mut item = copy_sample(&self.samples[Sample::Torch as usize], 1);
            let note = CString::new(format!("dummy{i}")).unwrap();
            item.real.note = quark_add(&mut f.state.quarks, &note);
            if !Self::carry(f, item) {
                return false;
            }
        }

        let size = i32::from(f.data.constants.quiver_slot_size);
        let thrown = i32::from(f.data.constants.thrown_quiver_mult);
        let mut qslot = 0;
        for (sample, mut count) in [
            (Sample::Arrow, n_arrow),
            (Sample::Shot, n_shot),
            (Sample::Flask, n_flask),
        ] {
            while count > 0 {
                if pack_is_full(&f.data, &f.p) {
                    return false;
                }
                let marked = matches!(sample, Sample::Flask);
                let number = count.min(if marked { size / thrown } else { size });
                let mut item = copy_sample(&self.samples[sample as usize], number);
                if marked {
                    if qslot >= f.data.constants.quiver_size {
                        return false;
                    }
                    let note = CString::new(format!("@v{qslot}")).unwrap();
                    item.real.note = quark_add(&mut f.state.quarks, &note);
                    if let Some(known) = item.known.as_mut() {
                        known.note = item.real.note;
                    }
                }
                if !Self::carry(f, item) {
                    return false;
                }
                count -= number;
                qslot += 1;
            }
        }
        true
    }

    fn carry(f: &mut Fixture, item: DetachedObject) -> bool {
        let Some(id) = inven_carry(
            &mut f.data,
            &mut f.state,
            &mut f.messages,
            &mut f.events,
            &mut f.p,
            &mut Some(item),
            false,
            false,
        ) else {
            return false;
        };
        f.inventory();
        object_is_carried(&f.p, gear_ref(id)) && !f.body_has(id)
    }

    // src/tests/player/inven-carry-num.c:perform_one_test:293-313.
    fn check(&mut self, sample: Sample, count: i32, expected: i32) -> bool {
        let f = &mut self.gear;
        let item = &mut self.samples[sample as usize];
        let number = item.real.number;
        item.real.number = count as u8;
        let actual = inven_carry_num(
            &f.data,
            &f.state.quarks,
            &mut f.messages,
            &mut f.events,
            &f.p,
            &item.real,
            item.known.as_ref(),
        );
        let okay = inven_carry_okay(
            &f.data,
            &f.state.quarks,
            &mut f.messages,
            &mut f.events,
            &f.p,
            &item.real,
            item.known.as_ref(),
        );
        item.real.number = number;
        actual == expected && okay == (expected > 0)
    }
}

// src/tests/player/inven-carry-num.c:315.
fn test_carry_num_empty_pack_empty_quiver(f: &mut CarryFixture, _: &RunOptions) -> TestResult {
    let size = i32::from(f.gear.data.constants.quiver_slot_size);
    require!(f.fill(0, 0, 0, 0));
    require!(f.check(Sample::Torch, 3, 3));
    require!(f.check(Sample::Arrow, size, size));
    require!(f.check(Sample::Shot, size, size));
    require!(f.check(Sample::Flask, size, size));
    require!(f.check(Sample::InscribedFlask, size, size));
    require!(f.check(Sample::Treasure, 10, 10));
    ok!()
}

// src/tests/player/inven-carry-num.c:331.
fn test_carry_num_partial_pack_empty_quiver(f: &mut CarryFixture, _: &RunOptions) -> TestResult {
    let pack = i32::from(f.gear.data.constants.pack_size);
    let size = i32::from(f.gear.data.constants.quiver_slot_size);
    let thrown = i32::from(f.gear.data.constants.thrown_quiver_mult);
    require!(f.fill(pack - 1, 0, 0, 0));
    require!(f.check(Sample::Torch, 3, 3));
    require!(f.check(Sample::Arrow, size, size));
    require!(f.check(Sample::Shot, size, size));
    require!(f.check(Sample::Flask, size, size));
    require!(f.check(Sample::InscribedFlask, size, size / thrown));
    require!(f.check(Sample::Treasure, 8, 8));
    ok!()
}

// src/tests/player/inven-carry-num.c:353.
fn test_carry_num_full_pack_empty_quiver(f: &mut CarryFixture, _: &RunOptions) -> TestResult {
    let pack = i32::from(f.gear.data.constants.pack_size);
    let size = i32::from(f.gear.data.constants.quiver_slot_size);
    require!(f.fill(pack, 0, 0, 0));
    require!(f.check(Sample::Torch, 3, 3));
    require!(f.check(Sample::Arrow, size, 0));
    require!(f.check(Sample::Shot, size, 0));
    require!(f.check(Sample::Flask, size, 0));
    require!(f.check(Sample::InscribedFlask, size, 0));
    require!(f.check(Sample::Treasure, 15, 15));
    ok!()
}

// src/tests/player/inven-carry-num.c:371.
fn test_carry_num_empty_pack_partial_quiver(f: &mut CarryFixture, _: &RunOptions) -> TestResult {
    let size = i32::from(f.gear.data.constants.quiver_slot_size);
    let thrown = i32::from(f.gear.data.constants.thrown_quiver_mult);
    let n_arrow_miss = 8;
    let n_shot_miss = 9;
    let n_flask_miss = 2;
    require!(f.fill(0, size - n_arrow_miss, size - n_shot_miss, 0));
    require!(f.check(Sample::Torch, 3, 3));
    require!(f.check(Sample::Arrow, size, size));
    require!(f.check(Sample::Shot, size, size));
    require!(f.check(Sample::Flask, size, size));
    require!(f.check(Sample::InscribedFlask, size, size));
    require!(f.check(Sample::Treasure, 3, 3));
    require!(f.fill(
        0,
        size - n_arrow_miss,
        0,
        (size - thrown * n_flask_miss) / thrown
    ));
    require!(f.check(Sample::Torch, 3, 3));
    require!(f.check(Sample::Arrow, size, size));
    require!(f.check(Sample::Shot, size, size));
    require!(f.check(Sample::Flask, size, size));
    require!(f.check(Sample::InscribedFlask, size, size));
    require!(f.check(Sample::Treasure, 30, 30));
    require!(f.fill(
        0,
        0,
        size - n_shot_miss,
        (size - thrown * n_flask_miss) / thrown
    ));
    require!(f.check(Sample::Torch, 3, 3));
    require!(f.check(Sample::Arrow, size, size));
    require!(f.check(Sample::Shot, size, size));
    require!(f.check(Sample::Flask, size, size));
    require!(f.check(Sample::InscribedFlask, size, size));
    require!(f.check(Sample::Treasure, 1, 1));
    require!(f.fill(
        0,
        size - n_arrow_miss,
        size - n_shot_miss,
        (size - thrown * n_flask_miss) / thrown
    ));
    require!(f.check(Sample::Torch, 3, 3));
    require!(f.check(Sample::Arrow, size, size));
    require!(f.check(Sample::Shot, size, size));
    require!(f.check(Sample::Flask, size, size));
    require!(f.check(Sample::InscribedFlask, size, size));
    require!(f.check(Sample::Treasure, 25, 25));
    ok!()
}

// src/tests/player/inven-carry-num.c:480.
fn test_carry_num_partial_pack_partial_quiver(f: &mut CarryFixture, _: &RunOptions) -> TestResult {
    let pack = i32::from(f.gear.data.constants.pack_size);
    let size = i32::from(f.gear.data.constants.quiver_slot_size);
    let thrown = i32::from(f.gear.data.constants.thrown_quiver_mult);
    let n_arrow_miss = 9;
    let n_shot_miss = 8;
    let n_flask_miss = 1;
    require!(f.fill(pack - 3, size - n_arrow_miss, size - n_shot_miss, 0));
    require!(f.check(Sample::Torch, 3, 3));
    require!(f.check(Sample::Arrow, size, size));
    require!(f.check(Sample::Shot, size, size));
    require!(f.check(Sample::Flask, size, size));
    require!(f.check(Sample::InscribedFlask, size, size / thrown));
    require!(f.check(Sample::Treasure, 13, 13));
    require!(f.fill(
        pack - 3,
        size - n_arrow_miss,
        0,
        (size - thrown * n_flask_miss) / thrown
    ));
    require!(f.check(Sample::Torch, 3, 3));
    require!(f.check(Sample::Arrow, size, size));
    require!(f.check(Sample::Shot, size, size));
    require!(f.check(Sample::Flask, size, size));
    require!(f.check(Sample::InscribedFlask, size, size / thrown));
    require!(f.check(Sample::Treasure, 6, 6));
    require!(f.fill(
        pack - 3,
        0,
        size - n_shot_miss,
        (size - thrown * n_flask_miss) / thrown
    ));
    require!(f.check(Sample::Torch, 3, 3));
    require!(f.check(Sample::Arrow, size, size));
    require!(f.check(Sample::Shot, size, size));
    require!(f.check(Sample::Flask, size, size));
    require!(f.check(Sample::InscribedFlask, size, size / thrown));
    require!(f.check(Sample::Treasure, 21, 21));
    require!(f.fill(
        pack - 4,
        size - n_arrow_miss,
        size - n_shot_miss,
        (size - thrown * n_flask_miss) / thrown
    ));
    require!(f.check(Sample::Torch, 3, 3));
    require!(f.check(Sample::Arrow, size, size));
    require!(f.check(Sample::Shot, size, size));
    require!(f.check(Sample::Flask, size, size));
    require!(f.check(Sample::InscribedFlask, size, size));
    require!(f.check(Sample::Treasure, 9, 9));
    ok!()
}

// src/tests/player/inven-carry-num.c:582.
fn test_carry_num_full_pack_partial_quiver(f: &mut CarryFixture, _: &RunOptions) -> TestResult {
    let pack = i32::from(f.gear.data.constants.pack_size);
    let size = i32::from(f.gear.data.constants.quiver_slot_size);
    let thrown = i32::from(f.gear.data.constants.thrown_quiver_mult);
    let n_arrow_miss = 5;
    let n_shot_miss = 4;
    let n_flask_miss = 3;
    require!(f.fill(pack - 2, size - n_arrow_miss, size - n_shot_miss, 0));
    require!(f.check(Sample::Torch, 3, 3));
    require!(f.check(Sample::Arrow, size, n_arrow_miss + n_shot_miss));
    require!(f.check(Sample::Shot, size, n_arrow_miss + n_shot_miss));
    require!(f.check(Sample::Flask, size, 0));
    require!(f.check(
        Sample::InscribedFlask,
        size,
        (n_arrow_miss + n_shot_miss) / thrown
    ));
    require!(f.check(Sample::Treasure, 2, 2));
    require!(f.fill(
        pack - 2,
        size - n_arrow_miss,
        0,
        (size - thrown * n_flask_miss) / thrown
    ));
    require!(f.check(Sample::Torch, 3, 3));
    require!(f.check(Sample::Arrow, size, n_arrow_miss + thrown * n_flask_miss));
    require!(f.check(Sample::Shot, size, n_arrow_miss + thrown * n_flask_miss));
    require!(f.check(Sample::Flask, size, n_flask_miss));
    require!(f.check(
        Sample::InscribedFlask,
        size,
        n_arrow_miss / thrown + n_flask_miss
    ));
    require!(f.check(Sample::Treasure, 41, 41));
    require!(f.fill(
        pack - 2,
        0,
        size - n_shot_miss,
        (size - thrown * n_flask_miss) / thrown
    ));
    require!(f.check(Sample::Torch, 3, 3));
    require!(f.check(Sample::Arrow, size, n_shot_miss + n_flask_miss * thrown));
    require!(f.check(Sample::Shot, size, n_shot_miss + n_flask_miss * thrown));
    require!(f.check(Sample::Flask, size, n_flask_miss));
    require!(f.check(
        Sample::InscribedFlask,
        size,
        n_shot_miss / thrown + n_flask_miss
    ));
    require!(f.check(Sample::Treasure, 50, 50));
    require!(f.fill(
        pack - 3,
        size - n_arrow_miss,
        size - n_shot_miss,
        (size - thrown * n_flask_miss) / thrown
    ));
    require!(f.check(Sample::Torch, 3, 3));
    require!(f.check(Sample::Arrow, size, n_arrow_miss));
    require!(f.check(Sample::Shot, size, n_shot_miss));
    require!(f.check(Sample::Flask, size, n_flask_miss));
    require!(f.check(Sample::InscribedFlask, size, n_flask_miss));
    require!(f.check(Sample::Treasure, 5, 5));
    ok!()
}

// src/tests/player/inven-carry-num.c:669.
fn test_carry_num_empty_pack_full_quiver(f: &mut CarryFixture, _: &RunOptions) -> TestResult {
    let size = i32::from(f.gear.data.constants.quiver_slot_size);
    let thrown = i32::from(f.gear.data.constants.thrown_quiver_mult);
    require!(f.fill(0, size, size, size / thrown));
    require!(f.check(Sample::Torch, 3, 3));
    require!(f.check(Sample::Arrow, size, size));
    require!(f.check(Sample::Shot, size, size));
    require!(f.check(Sample::Flask, size, size));
    require!(f.check(Sample::InscribedFlask, size, size));
    require!(f.check(Sample::Treasure, 17, 17));
    ok!()
}

// src/tests/player/inven-carry-num.c:687.
fn test_carry_num_partial_pack_full_quiver(f: &mut CarryFixture, _: &RunOptions) -> TestResult {
    let pack = i32::from(f.gear.data.constants.pack_size);
    let size = i32::from(f.gear.data.constants.quiver_slot_size);
    let thrown = i32::from(f.gear.data.constants.thrown_quiver_mult);
    require!(f.fill(pack - 4, size, size, size / thrown));
    require!(f.check(Sample::Torch, 3, 3));
    require!(f.check(Sample::Arrow, size, size));
    require!(f.check(Sample::Shot, size, size));
    require!(f.check(Sample::Flask, size, size));
    require!(f.check(Sample::InscribedFlask, size, size));
    require!(f.check(Sample::Treasure, 36, 36));
    ok!()
}

// src/tests/player/inven-carry-num.c:706.
fn test_carry_num_full_pack_full_quiver(f: &mut CarryFixture, _: &RunOptions) -> TestResult {
    let pack = i32::from(f.gear.data.constants.pack_size);
    let size = i32::from(f.gear.data.constants.quiver_slot_size);
    let thrown = i32::from(f.gear.data.constants.thrown_quiver_mult);
    require!(f.fill(pack - 3, size, size, size / thrown));
    require!(f.check(Sample::Torch, 3, 3));
    require!(f.check(Sample::Arrow, size, 0));
    require!(f.check(Sample::Shot, size, 0));
    require!(f.check(Sample::Flask, size, 0));
    require!(f.check(Sample::InscribedFlask, size, 0));
    require!(f.check(Sample::Treasure, 24, 24));
    ok!()
}

// src/tests/player/inven-carry-num.c:728.
fn test_carry_num_wobbly_case_0(f: &mut CarryFixture, _: &RunOptions) -> TestResult {
    let pack = i32::from(f.gear.data.constants.pack_size);
    let size = i32::from(f.gear.data.constants.quiver_slot_size);
    let thrown = i32::from(f.gear.data.constants.thrown_quiver_mult);
    require!(f.fill(pack - 3, size + 5, 0, 0));
    require!(f.check(Sample::InscribedFlaskAlt, size, size / thrown));
    ok!()
}

// src/tests/player/inven-wield.c:217.
fn test_inven_wield_pack_single_empty(f: &mut Fixture, _: &RunOptions) -> TestResult {
    require!(f.clear_wield_gear());
    let obj = f.marked(TV_CLOAK, 1, 1);
    require!(obj.is_some());
    let obj = f.insert_wield_gear(obj.unwrap());
    require!(f.carried(obj));
    f.p.upkeep.total_weight += f.weight(obj);
    let old_weight = f.p.upkeep.total_weight;
    let old_slots = f.used();
    let slot = f.slot(obj);
    f.wear(obj, slot);
    require!(f.equipped(obj));
    require!(f.carried(obj));
    require!(f.number(obj) == 1);
    require!(f.same_item(obj, f.slot_item(slot)));
    require!(f.p.upkeep.equip_cnt == 1);
    require!(old_weight == f.p.upkeep.total_weight);
    require!(f.used() == old_slots - 1);
    ok!()
}

// src/tests/player/inven-wield.c:243.
fn test_inven_wield_pack_stack_empty(f: &mut Fixture, _: &RunOptions) -> TestResult {
    require!(f.clear_wield_gear());
    let obj = f.marked(TV_LIGHT, 1, 3);
    require!(obj.is_some());
    let obj = f.insert_wield_gear(obj.unwrap());
    require!(f.carried(obj));
    f.p.upkeep.total_weight += i32::from(f.number(obj)) * f.weight(obj);
    let old_weight = f.p.upkeep.total_weight;
    let old_slots = f.used();
    let slot = f.slot(obj);
    f.wear(obj, slot);
    require!(!f.equipped(obj));
    require!(f.carried(obj));
    require!(f.number(obj) == 2);
    let split = f.slot_item(slot);
    require!(f.equipped(split));
    require!(f.carried(split));
    require!(f.similar(obj, split));
    require!(f.number(split) == 1);
    require!(f.p.upkeep.equip_cnt == 1);
    require!(old_weight == f.p.upkeep.total_weight);
    require!(f.used() == old_slots);
    ok!()
}

// src/tests/player/inven-wield.c:275.
fn test_inven_wield_pack_single_filled(f: &mut Fixture, _: &RunOptions) -> TestResult {
    require!(f.clear_wield_gear());
    let obj1 = f.marked(TV_SHIELD, 1, 1);
    require!(obj1.is_some());
    let obj1 = f.insert_wield_gear(obj1.unwrap());
    require!(f.carried(obj1));
    f.p.upkeep.total_weight += f.weight(obj1);
    let slot = f.slot(obj1);
    f.wear(obj1, slot);
    let obj2 = f.marked(TV_SHIELD, 2, 1);
    require!(obj2.is_some());
    let obj2 = f.insert_wield_gear(obj2.unwrap());
    require!(f.carried(obj2));
    f.p.upkeep.total_weight += f.weight(obj2);
    let old_weight = f.p.upkeep.total_weight;
    let old_slots = f.used();
    f.wear(obj2, slot);
    require!(f.equipped(obj2));
    require!(f.carried(obj2));
    require!(f.number(obj2) == 1);
    require!(f.same_item(obj2, f.slot_item(slot)));
    require!(!f.equipped(obj1));
    require!(f.carried(obj1));
    require!(f.p.upkeep.equip_cnt == 1);
    require!(old_weight == f.p.upkeep.total_weight);
    require!(f.used() == old_slots);
    ok!()
}

// src/tests/player/inven-wield.c:310.
fn test_inven_wield_pack_stack_filled(f: &mut Fixture, _: &RunOptions) -> TestResult {
    require!(f.clear_wield_gear());
    let obj1 = f.marked(TV_GLOVES, 1, 1);
    require!(obj1.is_some());
    let obj1 = f.insert_wield_gear(obj1.unwrap());
    require!(f.carried(obj1));
    f.p.upkeep.total_weight += f.weight(obj1);
    let slot = f.slot(obj1);
    f.wear(obj1, slot);
    let obj2 = f.marked(TV_GLOVES, 2, 2);
    require!(obj2.is_some());
    let obj2 = f.insert_wield_gear(obj2.unwrap());
    require!(f.carried(obj2));
    f.p.upkeep.total_weight += i32::from(f.number(obj2)) * f.weight(obj2);
    let old_weight = f.p.upkeep.total_weight;
    let old_slots = f.used();
    f.wear(obj2, slot);
    require!(!f.equipped(obj2));
    require!(f.carried(obj2));
    require!(f.number(obj2) == 1);
    let split = f.slot_item(slot);
    require!(f.equipped(split));
    require!(f.carried(split));
    require!(f.similar(obj2, split));
    require!(f.number(split) == 1);
    require!(f.p.upkeep.equip_cnt == 1);
    require!(old_weight == f.p.upkeep.total_weight);
    require!(f.used() == old_slots + 1);
    ok!()
}

// src/tests/player/inven-wield.c:349.
fn test_inven_wield_floor_single_empty(f: &mut Fixture, _: &RunOptions) -> TestResult {
    require!(f.clear_wield_gear());
    require!(f.clear_floor());
    let obj = f.marked(TV_BOOTS, 1, 1);
    require!(obj.is_some());
    let obj = f.place_floor(obj.unwrap());
    require!(obj.is_some());
    let obj = obj.unwrap();
    let old_weight = f.p.upkeep.total_weight;
    let old_slots = f.used();
    let slot = f.slot(obj);
    f.wear(obj, slot);
    require!(f.equipped(obj));
    require!(f.carried(obj));
    require!(f.same_item(obj, f.slot_item(slot)));
    require!(f.number(obj) == 1);
    require!(f.p.upkeep.equip_cnt == 1);
    require!(old_weight + f.weight(obj) == f.p.upkeep.total_weight);
    require!(f.used() == old_slots);
    require!(f.floor_head().is_none());
    ok!()
}

// src/tests/player/inven-wield.c:378.
fn test_inven_wield_floor_stack_empty(f: &mut Fixture, _: &RunOptions) -> TestResult {
    require!(f.clear_wield_gear());
    require!(f.clear_floor());
    let obj = f.marked(TV_CROWN, 1, 4);
    require!(obj.is_some());
    let obj = f.place_floor(obj.unwrap());
    require!(obj.is_some());
    let obj = obj.unwrap();
    let old_weight = f.p.upkeep.total_weight;
    let old_slots = f.used();
    let slot = f.slot(obj);
    f.wear(obj, slot);
    require!(!f.equipped(obj));
    require!(!f.carried(obj));
    require!(f.number(obj) == 3);
    let split = f.slot_item(slot);
    require!(f.equipped(split));
    require!(f.carried(split));
    require!(f.similar(obj, split));
    require!(f.number(split) == 1);
    require!(f.p.upkeep.equip_cnt == 1);
    require!(old_weight + f.weight(split) == f.p.upkeep.total_weight);
    require!(f.used() == old_slots);
    require!(f.floor_is(obj));
    ok!()
}

// src/tests/player/inven-wield.c:412.
fn test_inven_wield_floor_single_filled(f: &mut Fixture, _: &RunOptions) -> TestResult {
    require!(f.clear_wield_gear());
    require!(f.clear_floor());
    let obj1 = f.marked(TV_AMULET, 1, 1);
    require!(obj1.is_some());
    let obj1 = f.insert_wield_gear(obj1.unwrap());
    require!(f.carried(obj1));
    f.p.upkeep.total_weight += f.weight(obj1);
    let slot = f.slot(obj1);
    f.wear(obj1, slot);
    let old_weight = f.p.upkeep.total_weight;
    let old_slots = f.used();
    let obj2 = f.marked(TV_AMULET, 2, 1);
    require!(obj2.is_some());
    let obj2 = f.place_floor(obj2.unwrap());
    require!(obj2.is_some());
    let obj2 = obj2.unwrap();
    f.wear(obj2, slot);
    require!(f.equipped(obj2));
    require!(f.carried(obj2));
    require!(f.number(obj2) == 1);
    require!(f.same_item(obj2, f.slot_item(slot)));
    require!(!f.equipped(obj1));
    require!(f.carried(obj1));
    require!(f.p.upkeep.equip_cnt == 1);
    require!(old_weight + f.weight(obj2) == f.p.upkeep.total_weight);
    require!(f.used() == old_slots + 1);
    require!(f.floor_head().is_none());
    ok!()
}

// src/tests/player/inven-wield.c:450.
fn test_inven_wield_floor_stack_filled(f: &mut Fixture, _: &RunOptions) -> TestResult {
    require!(f.clear_wield_gear());
    require!(f.clear_floor());
    let obj1 = f.marked(TV_DIGGING, 1, 1);
    require!(obj1.is_some());
    let obj1 = f.insert_wield_gear(obj1.unwrap());
    require!(f.carried(obj1));
    f.p.upkeep.total_weight += f.weight(obj1);
    let slot = f.slot(obj1);
    f.wear(obj1, slot);
    let old_weight = f.p.upkeep.total_weight;
    let old_slots = f.used();
    let obj2 = f.marked(TV_HAFTED, 1, 3);
    require!(obj2.is_some());
    let obj2 = f.place_floor(obj2.unwrap());
    require!(obj2.is_some());
    let obj2 = obj2.unwrap();
    require!(f.slot(obj2) == slot);
    f.wear(obj2, slot);
    require!(!f.equipped(obj2));
    require!(!f.carried(obj2));
    require!(f.number(obj2) == 2);
    let split = f.slot_item(slot);
    require!(f.equipped(split));
    require!(f.carried(split));
    require!(f.similar(obj2, split));
    require!(f.number(split) == 1);
    require!(!f.equipped(obj1));
    require!(f.carried(obj1));
    require!(f.p.upkeep.equip_cnt == 1);
    require!(old_weight + f.weight(obj2) == f.p.upkeep.total_weight);
    require!(f.used() == old_slots + 1);
    require!(f.floor_is(obj2));
    ok!()
}

// src/tests/player/inven-wield.c:495.
fn test_inven_wield_pack_full_no_overflow(f: &mut Fixture, _: &RunOptions) -> TestResult {
    require!(f.clear_wield_gear());
    require!(f.clear_floor());
    let obj1 = f.marked(TV_SOFT_ARMOR, 1, 1);
    require!(obj1.is_some());
    let obj1 = f.insert_wield_gear(obj1.unwrap());
    require!(f.carried(obj1));
    f.p.upkeep.total_weight += f.weight(obj1);
    let slot = f.slot(obj1);
    f.wear(obj1, slot);
    let obj2 = f.marked(TV_HARD_ARMOR, 1, 1);
    require!(obj2.is_some());
    let obj2 = f.insert_wield_gear(obj2.unwrap());
    require!(f.carried(obj2));
    f.p.upkeep.total_weight += f.weight(obj2);
    require!(f.fill_pack());
    let old_weight = f.p.upkeep.total_weight;
    let old_slots = f.used();
    require!(f.slot(obj2) == slot);
    f.wear(obj2, slot);
    require!(f.equipped(obj2));
    require!(f.carried(obj2));
    require!(f.number(obj2) == 1);
    require!(f.same_item(obj2, f.slot_item(slot)));
    require!(!f.equipped(obj1));
    require!(f.carried(obj1));
    require!(f.p.upkeep.equip_cnt == 1);
    require!(old_weight == f.p.upkeep.total_weight);
    require!(f.used() == old_slots);
    require!(f.floor_head().is_none());
    ok!()
}

// src/tests/player/inven-wield.c:534.
fn test_inven_wield_pack_full_overflow(f: &mut Fixture, _: &RunOptions) -> TestResult {
    require!(f.clear_wield_gear());
    require!(f.clear_floor());
    let obj1 = f.marked(TV_HELM, 1, 1);
    require!(obj1.is_some());
    let obj1 = f.insert_wield_gear(obj1.unwrap());
    require!(f.carried(obj1));
    f.p.upkeep.total_weight += f.weight(obj1);
    let slot = f.slot(obj1);
    f.wear(obj1, slot);
    let obj2 = f.marked(TV_HELM, 2, 3);
    require!(obj2.is_some());
    let obj2 = f.insert_wield_gear(obj2.unwrap());
    require!(f.carried(obj2));
    f.p.upkeep.total_weight += i32::from(f.number(obj2)) * f.weight(obj2);
    require!(f.fill_pack());
    let old_weight = f.p.upkeep.total_weight;
    let old_slots = f.used();
    require!(f.slot(obj2) == slot);
    f.wear(obj2, slot);
    require!(!f.equipped(obj2));
    require!(f.carried(obj2));
    require!(f.number(obj2) == 2);
    let split = f.slot_item(slot);
    require!(f.equipped(split));
    require!(f.carried(split));
    require!(f.similar(obj2, split));
    require!(f.number(split) == 1);
    require!(!f.equipped(obj1));
    require!(!f.carried(obj1));
    require!(f.p.upkeep.equip_cnt == 1);
    require!(old_weight - f.weight(obj1) == f.p.upkeep.total_weight);
    require!(f.used() == old_slots);
    require!(f.floor_is(obj1));
    ok!()
}

// src/tests/player/inven-wield.c:580.
fn test_inven_wield_floor_full_overflow(f: &mut Fixture, _: &RunOptions) -> TestResult {
    require!(f.clear_wield_gear());
    require!(f.clear_floor());
    let obj1 = f.marked(TV_BOW, 1, 1);
    require!(obj1.is_some());
    let obj1 = f.insert_wield_gear(obj1.unwrap());
    require!(f.carried(obj1));
    f.p.upkeep.total_weight += f.weight(obj1);
    let slot = f.slot(obj1);
    f.wear(obj1, slot);
    require!(f.fill_pack());
    let old_weight = f.p.upkeep.total_weight;
    let old_slots = f.used();
    let obj2 = f.marked(TV_BOW, 2, 1);
    require!(obj2.is_some());
    let obj2 = f.place_floor(obj2.unwrap());
    require!(obj2.is_some());
    let obj2 = obj2.unwrap();
    require!(f.slot(obj2) == slot);
    f.wear(obj2, slot);
    require!(f.equipped(obj2));
    require!(f.carried(obj2));
    require!(f.number(obj2) == 1);
    require!(f.same_item(f.slot_item(slot), obj2));
    require!(!f.equipped(obj1));
    require!(!f.carried(obj1));
    require!(f.p.upkeep.equip_cnt == 1);
    require!(old_weight - f.weight(obj1) + f.weight(obj2) == f.p.upkeep.total_weight);
    require!(f.used() == old_slots);
    require!(f.floor_is(obj1));
    ok!()
}

// src/tests/player/inven-wield.c:620.
fn test_inven_wield_ring_none(f: &mut Fixture, _: &RunOptions) -> TestResult {
    require!(f.clear_wield_gear());
    let obj = f.marked(TV_RING, 1, 1);
    require!(obj.is_some());
    let obj = f.insert_wield_gear(obj.unwrap());
    require!(f.carried(obj));
    f.p.upkeep.total_weight += f.weight(obj);
    let old_weight = f.p.upkeep.total_weight;
    let old_slots = f.used();
    let slot = f.slot(obj);
    f.wear(obj, slot);
    require!(f.equipped(obj));
    require!(f.carried(obj));
    require!(f.number(obj) == 1);
    require!(f.same_item(f.slot_item(slot), obj));
    require!(f.p.upkeep.equip_cnt == 1);
    require!(old_weight == f.p.upkeep.total_weight);
    require!(f.used() == old_slots - 1);
    ok!()
}

// src/tests/player/inven-wield.c:646.
fn test_inven_wield_ring_one(f: &mut Fixture, _: &RunOptions) -> TestResult {
    require!(f.clear_wield_gear());
    let obj1 = f.marked(TV_RING, 1, 1);
    require!(obj1.is_some());
    let obj1 = f.insert_wield_gear(obj1.unwrap());
    require!(f.carried(obj1));
    f.p.upkeep.total_weight += f.weight(obj1);
    let slot1 = f.slot(obj1);
    f.wear(obj1, slot1);
    let obj2 = f.marked(TV_RING, 2, 1);
    require!(obj2.is_some());
    let obj2 = f.insert_wield_gear(obj2.unwrap());
    require!(f.carried(obj2));
    f.p.upkeep.total_weight += f.weight(obj2);
    let old_weight = f.p.upkeep.total_weight;
    let old_slots = f.used();
    let slot2 = f.slot(obj2);
    require!(slot2 != slot1);
    f.wear(obj2, slot2);
    require!(f.equipped(obj2));
    require!(f.carried(obj2));
    require!(f.number(obj2) == 1);
    require!(f.same_item(f.slot_item(slot2), obj2));
    require!(f.equipped(obj1));
    require!(f.carried(obj1));
    require!(f.number(obj1) == 1);
    require!(f.same_item(f.slot_item(slot1), obj1));
    require!(f.p.upkeep.equip_cnt == 2);
    require!(old_weight == f.p.upkeep.total_weight);
    require!(f.used() == old_slots - 1);
    ok!()
}

// src/tests/player/inven-wield.c:687.
fn test_inven_wield_ring_two(f: &mut Fixture, _: &RunOptions) -> TestResult {
    require!(f.clear_wield_gear());
    let obj1 = f.marked(TV_RING, 1, 1);
    require!(obj1.is_some());
    let obj1 = f.insert_wield_gear(obj1.unwrap());
    require!(f.carried(obj1));
    f.p.upkeep.total_weight += f.weight(obj1);
    let slot1 = f.slot(obj1);
    f.wear(obj1, slot1);
    let obj2 = f.marked(TV_RING, 2, 1);
    require!(obj2.is_some());
    let obj2 = f.insert_wield_gear(obj2.unwrap());
    require!(f.carried(obj2));
    f.p.upkeep.total_weight += f.weight(obj2);
    let slot2 = f.slot(obj2);
    require!(slot2 != slot1);
    f.wear(obj2, slot2);
    let obj3 = f.marked(TV_RING, 3, 1);
    require!(obj3.is_some());
    let obj3 = f.insert_wield_gear(obj3.unwrap());
    require!(f.carried(obj3));
    f.p.upkeep.total_weight += f.weight(obj3);
    let old_weight = f.p.upkeep.total_weight;
    let old_slots = f.used();
    f.wear(obj3, slot1);
    require!(f.equipped(obj3));
    require!(f.carried(obj3));
    require!(f.number(obj3) == 1);
    require!(f.same_item(f.slot_item(slot1), obj3));
    require!(f.equipped(obj2));
    require!(f.carried(obj2));
    require!(f.number(obj2) == 1);
    require!(f.same_item(f.slot_item(slot2), obj2));
    require!(!f.equipped(obj1));
    require!(f.carried(obj1));
    require!(f.p.upkeep.equip_cnt == 2);
    require!(old_weight == f.p.upkeep.total_weight);
    require!(f.used() == old_slots);
    f.wear(obj1, slot2);
    require!(f.equipped(obj1));
    require!(f.carried(obj1));
    require!(f.number(obj1) == 1);
    require!(f.same_item(f.slot_item(slot2), obj1));
    require!(f.equipped(obj3));
    require!(f.carried(obj3));
    require!(f.number(obj3) == 1);
    require!(f.same_item(f.slot_item(slot1), obj3));
    require!(!f.equipped(obj2));
    require!(f.carried(obj2));
    require!(f.p.upkeep.equip_cnt == 2);
    require!(old_weight == f.p.upkeep.total_weight);
    require!(f.used() == old_slots);
    ok!()
}

fn setup_transfer(_: &RunOptions) -> Result<Fixture, String> {
    setup_fixture("transfer", true)
}

fn carry_and_drop_stack(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut first = f.setup_object(TV_POTION, 1, 2);
    let w = i32::from(object_weight_one(
        &f.data,
        first.as_ref().map(|pair| &pair.real),
    ));
    let id = inven_carry(
        &mut f.data,
        &mut f.state,
        &mut f.messages,
        &mut f.events,
        &mut f.p,
        &mut first,
        false,
        false,
    )
    .expect("the first carried stack");
    let mut second = f.setup_object(TV_POTION, 1, 2);
    let merged = inven_carry(
        &mut f.data,
        &mut f.state,
        &mut f.messages,
        &mut f.events,
        &mut f.p,
        &mut second,
        true,
        false,
    );
    require!(first.is_none() && second.is_none() && merged == Some(id));
    require!(f.gear_order() == [id]);
    require!(f.p.upkeep.total_weight == 4 * w);
    let (real, known) = f.p.gear_object_and_known_mut(id).unwrap();
    require!(real.number == 4 && known.unwrap().number == 4);
    track_object(&mut f.p.upkeep, Some(gear_ref(id)));

    inven_drop(
        &mut f.data,
        &mut f.state,
        &mut f.p,
        &mut f.rng,
        &mut f.messages,
        &mut f.commands,
        &mut f.events,
        id,
        2,
    );
    let (real, known) = f.p.gear_object_and_known_mut(id).unwrap();
    require!(real.number == 2 && known.unwrap().number == 2);
    require!(f.p.upkeep.total_weight == 2 * w);
    require!(tracked_object_is(&f.p.upkeep, gear_ref(id)));
    let c = f.state.cave.unwrap();
    let floor_id = f.floor_head().expect("the dropped portion");
    let floor = f.state.chunk(c).unwrap().object(floor_id).unwrap();
    require!(floor.number == 2 && floor.next.is_none());
    let memory = f.state.chunk(f.p.cave.unwrap()).unwrap();
    require!(memory.object(floor.known.unwrap()).is_some());

    inven_drop(
        &mut f.data,
        &mut f.state,
        &mut f.p,
        &mut f.rng,
        &mut f.messages,
        &mut f.commands,
        &mut f.events,
        id,
        10,
    );
    require!(f.p.gear.is_none() && f.p.gear_k.is_none());
    require!(f.p.upkeep.total_weight == 0);
    require!(!tracked_object_is(&f.p.upkeep, gear_ref(id)));
    require!(f.floor_head() == Some(floor_id));
    let floor = f.state.chunk(c).unwrap().object(floor_id).unwrap();
    require!(floor.number == 4 && floor.next.is_none());
    ok!()
}

fn main() -> ExitCode {
    let combine = suite_main(
        "player/combine-pack",
        setup_combine,
        teardown,
        &[
            TestCase {
                name: "combine_pack empty",
                function: combine_empty,
            },
            TestCase {
                name: "combine_pack only equipped",
                function: combine_only_equipped,
            },
            TestCase {
                name: "combine_pack mixed",
                function: combine_mixed,
            },
            TestCase {
                name: "combine_pack 4.2.3 assertion",
                function: combine_partial_quiver,
            },
        ],
    );
    let carry = suite_main(
        "player/inven-carry-num",
        setup_carry,
        teardown_carry,
        &[
            TestCase {
                name: "carry num empty/empty",
                function: test_carry_num_empty_pack_empty_quiver,
            },
            TestCase {
                name: "carry num partial/empty",
                function: test_carry_num_partial_pack_empty_quiver,
            },
            TestCase {
                name: "carry num full/empty",
                function: test_carry_num_full_pack_empty_quiver,
            },
            TestCase {
                name: "carry num empty/partial",
                function: test_carry_num_empty_pack_partial_quiver,
            },
            TestCase {
                name: "carry num partial/partial",
                function: test_carry_num_partial_pack_partial_quiver,
            },
            TestCase {
                name: "carry num full/partial",
                function: test_carry_num_full_pack_partial_quiver,
            },
            TestCase {
                name: "carry num empty/full",
                function: test_carry_num_empty_pack_full_quiver,
            },
            TestCase {
                name: "carry num partial/full",
                function: test_carry_num_partial_pack_full_quiver,
            },
            TestCase {
                name: "carry num full/full",
                function: test_carry_num_full_pack_full_quiver,
            },
            TestCase {
                name: "carry num wobbly's case 0",
                function: test_carry_num_wobbly_case_0,
            },
        ],
    );
    let wield = suite_main(
        "player/inven-wield",
        setup_wield,
        teardown,
        &[
            TestCase {
                name: "inven_wield pack/single/empty slot",
                function: test_inven_wield_pack_single_empty,
            },
            TestCase {
                name: "inven_wield pack/stack/empty slot",
                function: test_inven_wield_pack_stack_empty,
            },
            TestCase {
                name: "inven_wield pack/single/filled slot",
                function: test_inven_wield_pack_single_filled,
            },
            TestCase {
                name: "inven_wield pack/stack/filled slot",
                function: test_inven_wield_pack_stack_filled,
            },
            TestCase {
                name: "inven_wield floor/single/empty slot",
                function: test_inven_wield_floor_single_empty,
            },
            TestCase {
                name: "inven_wield floor/stack/empty slot",
                function: test_inven_wield_floor_stack_empty,
            },
            TestCase {
                name: "inven_wield floor/single/filled slot",
                function: test_inven_wield_floor_single_filled,
            },
            TestCase {
                name: "inven_wield floor/stack/filled slot",
                function: test_inven_wield_floor_stack_filled,
            },
            TestCase {
                name: "inven_wield pack/full pack/no overflow",
                function: test_inven_wield_pack_full_no_overflow,
            },
            TestCase {
                name: "inven_wield pack/full pack/overflow",
                function: test_inven_wield_pack_full_overflow,
            },
            TestCase {
                name: "inven_wield floor/full pack/overflow",
                function: test_inven_wield_floor_full_overflow,
            },
            TestCase {
                name: "inven_wield ring none carried",
                function: test_inven_wield_ring_none,
            },
            TestCase {
                name: "inven_wield ring one carried",
                function: test_inven_wield_ring_one,
            },
            TestCase {
                name: "inven_wield ring two carried",
                function: test_inven_wield_ring_two,
            },
        ],
    );
    let transfer = suite_main(
        "player/gear transfers",
        setup_transfer,
        teardown,
        &[TestCase {
            name: "carry absorption and partial/whole drop",
            function: carry_and_drop_stack,
        }],
    );
    if [combine, carry, wield, transfer]
        .into_iter()
        .all(|result| result == ExitCode::SUCCESS)
    {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
