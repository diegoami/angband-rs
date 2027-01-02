#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::bitflag::flag_has;
use crate::base::form::{format, FormatBuffer};
use crate::base::rand::{rand_range, randcalc, Rng};
use crate::base::util::{quit, Log, Quit};
use crate::data::gamedata::{GameData, GameState};
use crate::game::event::EventBus;
use crate::game::message::{msg, Messages};
use crate::list::object_flags::{OF_BURNS_OUT, OF_NO_FUEL, OF_TAKES_FUEL};
use crate::list::options::OPT_CHEAT_XTRA;
use crate::list::origins::ORIGIN_NONE;
use crate::list::terrain::{FEAT_HOME, FEAT_STORE_BLACK};
use crate::list::tvals::{
    TV_ARROW, TV_BOLT, TV_BOOTS, TV_BOW, TV_CHEST, TV_CLOAK, TV_CROWN, TV_DIGGING, TV_FLASK,
    TV_FOOD, TV_GLOVES, TV_HAFTED, TV_HARD_ARMOR, TV_HELM, TV_LIGHT, TV_MAGIC_BOOK, TV_MUSHROOM,
    TV_NATURE_BOOK, TV_OTHER_BOOK, TV_POLEARM, TV_POTION, TV_PRAYER_BOOK, TV_SCROLL,
    TV_SHADOW_BOOK, TV_SHIELD, TV_SHOT, TV_SOFT_ARMOR, TV_SWORD,
};
use crate::obj::knowledge::{object_set_base_known, player_know_object};
use crate::obj::make::{apply_magic, get_obj_num, object_prep};
use crate::obj::pile::{
    object_delete, object_mergeable, object_origin_combine, object_pile_free, pile_excise,
    pile_insert, OSTACK_STORE,
};
use crate::obj::power::object_value_real;
use crate::obj::tval::{
    tval_can_have_charges, tval_can_have_timeout, tval_is_ammo, tval_is_armor, tval_is_launcher,
    tval_is_light, tval_is_weapon,
};
use crate::obj::types::{DetachedObject, Object, ObjectLocation, OBJ_NOTICE_ASSESSED};
use crate::obj::util::distribute_charges;
use crate::player::types::Player;
use crate::types::misc::{
    Aspect, ObjectContainer, ObjectId, ObjectKindId, ObjectRef, OwnerId, OF_SIZE,
};
use crate::types::slots::{self, LinkCursor};
use crate::types::state::VariadicArg;
use crate::types::store::{Owner, Store, StoreId};

/// ------------------------------------------------------------------------
/// Other init stuff
/// ------------------------------------------------------------------------
/// Port of `src/store.c:store_init:334-338`.
pub fn store_init(
    constants: &crate::types::misc::AngbandConstants,
    lookups: crate::data::store::StoreLookups<'_>,
    context: &mut crate::data::datafile::FileParserContext<'_>,
) -> Result<Vec<crate::types::store::Store>, crate::base::util::Quit> {
    use crate::base::util::quit;
    use crate::data::datafile::FileParseError;
    use crate::data::store::load_stores;
    use crate::game::event::event_signal_message;
    use crate::types::event::GameEventType;
    event_signal_message(
        lookups.event_bus,
        GameEventType::EVENT_INITSTATUS,
        0,
        Some("Initializing stores..."),
    );
    match load_stores(constants, lookups, context) {
        Ok(data) => Ok(data),
        Err(FileParseError::Parse(_)) => Err(quit(context.log, Some(c"Can't initialize stores"))),
        Err(FileParseError::Quit(request)) => Err(request),
    }
}

/// Reset owners and paired stock in store-table order when accepting a birth.
/// Port of `src/store.c:store_reset:340-357`.
pub fn store_reset(
    game_data: &mut GameData,
    game_state: &mut GameState,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    log: &mut dyn Log,
) -> Result<(), Quit> {
    for index in 0..usize::from(game_data.constants.store_max) {
        let store = &mut game_state.stores[index];
        store.stock_num = 0;
        store_shuffle(store, rng, log)?;
        object_pile_free(
            ObjectContainer::KnownStock,
            &mut player.upkeep.object,
            &mut store.known_stock_slots,
            None,
            store.stock_k.take(),
        );
        object_pile_free(
            ObjectContainer::Stock,
            &mut player.upkeep.object,
            &mut store.stock_slots,
            None,
            store.stock.take(),
        );
        if store.feat != FEAT_HOME {
            for _ in 0..10 {
                store_maint(
                    game_data,
                    game_state,
                    player,
                    rng,
                    messages,
                    event_bus,
                    log,
                    StoreId(index),
                )?;
            }
        }
    }
    Ok(())
}

/// Port of `src/store.c:store_is_staple:373-386`.
fn store_is_staple(store: &Store, kind: ObjectKindId) -> bool {
    store.always_table[..store.always_num].contains(&kind)
}

/// Port of `src/store.c:store_can_carry:391-400`.
fn store_can_carry(store: &Store, kind: ObjectKindId) -> bool {
    store.normal_table[..store.normal_num].contains(&kind) || store_is_staple(store, kind)
}

/// Whether selling this item is allowed to reduce the remaining stock.
/// Port of `src/store.c:store_sale_should_reduce_stock:405-413`.
pub fn store_sale_should_reduce_stock(store: &Store, obj: &Object) -> bool {
    obj.artifact.is_some()
        || obj.ego.is_some()
        || (tval_is_weapon(Some(obj)) && (obj.to_h != 0 || obj.to_d != 0))
        || (tval_is_armor(Some(obj)) && obj.to_a != 0)
        || !store_is_staple(store, obj.kind.expect("stock object kind"))
}

/// Port of `src/store.c:mass_roll:680-690`.
fn mass_roll(rng: &mut Rng, times: i32, max: i32) -> i32 {
    (0..times).map(|_| rng.randint0(max)).sum()
}

/// Port of `src/store.c:mass_produce:696-773`.
fn mass_produce(game_data: &GameData, player: &Player, rng: &mut Rng, obj: &mut Object) {
    let cost = object_value_real(game_data, player, obj, 1);
    let mut size = 1;
    match i32::from(obj.tval) {
        TV_FOOD | TV_MUSHROOM | TV_FLASK | TV_LIGHT => {
            if cost <= 5 {
                size += mass_roll(rng, 3, 5);
            }
            if cost <= 20 {
                size += mass_roll(rng, 3, 5);
            }
        }
        TV_POTION | TV_SCROLL => {
            if cost <= 60 {
                size += mass_roll(rng, 3, 5);
            }
            if cost <= 240 {
                size += mass_roll(rng, 1, 5);
            }
        }
        TV_MAGIC_BOOK | TV_PRAYER_BOOK | TV_NATURE_BOOK | TV_SHADOW_BOOK | TV_OTHER_BOOK => {
            if cost <= 50 {
                size += mass_roll(rng, 2, 3);
            }
            if cost <= 500 {
                size += mass_roll(rng, 1, 3);
            }
        }
        TV_SOFT_ARMOR | TV_HARD_ARMOR | TV_SHIELD | TV_GLOVES | TV_BOOTS | TV_CLOAK | TV_HELM
        | TV_CROWN | TV_SWORD | TV_POLEARM | TV_HAFTED | TV_DIGGING | TV_BOW => {
            if obj.ego.is_none() {
                if cost <= 10 {
                    size += mass_roll(rng, 3, 5);
                }
                if cost <= 100 {
                    size += mass_roll(rng, 3, 5);
                }
            }
        }
        TV_SHOT | TV_ARROW | TV_BOLT => {
            size = if cost <= 5 {
                rng.randint1(2) * 20
            } else if cost <= 50 {
                rng.randint1(4) * 10
            } else if cost <= 500 {
                rng.randint1(4) * 5
            } else {
                1
            };
        }
        _ => {}
    }
    obj.number = size.min(stock_stack_limit(game_data, obj)) as u8;
}

fn stock_stack_limit(game_data: &GameData, obj: &Object) -> i32 {
    let kind = &game_data.object_kinds.records[obj.kind.expect("stock object kind").0 as usize];
    game_data.object_bases[kind.base.expect("stock object base").0 as usize].max_stack
}

/// Port of `src/store.c:store_object_absorb:813-826`.
fn store_object_absorb(game_data: &GameData, rng: &mut Rng, old: &mut Object, mut new: Object) {
    let space = (stock_stack_limit(game_data, old) - i32::from(old.number)).max(0);
    let change = space.min(i32::from(new.number));
    distribute_charges(rng, Some(&mut new), Some(old), change, false);
    old.number += change as u8;
    object_origin_combine(game_data, old, &new);
}

/// Take a detached real/known pair and return its destination stock slot.
/// If the pair is rejected, the caller retains it after any stock maintenance.
/// Port of `src/store.c:store_carry:912-986`.
pub fn store_carry(
    game_data: &GameData,
    player: &Player,
    rng: &mut Rng,
    store: &mut Store,
    obj: &mut Option<DetachedObject>,
    maintain: bool,
) -> Option<ObjectId> {
    let incoming = obj.as_mut()?;
    let real = &mut incoming.real;
    if object_value_real(game_data, player, real, 1) <= 0 {
        return None;
    }
    let known = incoming.known.as_mut().expect("stock object known record");
    real.note = 0;
    known.note = 0;

    if tval_is_light(Some(real)) {
        if !flag_has(&real.flags, OF_SIZE, OF_NO_FUEL) {
            if flag_has(&real.flags, OF_SIZE, OF_BURNS_OUT) {
                real.timeout = game_data.constants.fuel_torch as i16;
            } else if flag_has(&real.flags, OF_SIZE, OF_TAKES_FUEL) {
                real.timeout = game_data.constants.default_lamp as i16;
            }
        }
    } else if tval_can_have_timeout(Some(real)) {
        real.timeout = 0;
    } else if tval_is_launcher(Some(real)) {
        known.pval = real.pval;
    } else if tval_can_have_charges(Some(real)) && maintain {
        let kind_id = real.kind.expect("stock object kind");
        if store_can_carry(store, kind_id) {
            let kind = &game_data.object_kinds.records[kind_id.0 as usize];
            let charges = (0..real.number)
                .map(|_| randcalc(rng, kind.charge, 0, Aspect::RANDOMISE))
                .sum::<i32>();
            if charges > i32::from(real.pval) {
                real.pval = charges as i16;
            }
        }
    }

    let target = stock_entries(store).find_map(|(id, stock)| {
        let stock_known = stock
            .known
            .and_then(|id| slots::get(&store.known_stock_slots, usize::from(id.0)));
        object_mergeable(
            game_data,
            player,
            stock,
            stock_known,
            real,
            Some(known),
            OSTACK_STORE,
        )
        .then_some(id)
    });
    if let Some(id) = target {
        let (stock, stock_known) = store
            .stock_object_and_known_mut(id)
            .expect("stock slot pair");
        let incoming = obj.take().expect("incoming pair");
        store_object_absorb(
            game_data,
            rng,
            stock_known.expect("stock object known record"),
            incoming.known.unwrap(),
        );
        store_object_absorb(game_data, rng, stock, incoming.real);
        return Some(id);
    }
    if i16::from(store.stock_num) >= store.stock_size {
        return None;
    }

    let mut incoming = obj.take().expect("incoming pair");
    let known_slot = slots::try_insert(&mut store.known_stock_slots, incoming.known.unwrap())
        .expect("allocate known stock slot");
    let known_id = ObjectId(u16::try_from(known_slot).expect("known stock slot in range"));
    incoming.real.known = Some(known_id);
    let slot =
        slots::try_insert(&mut store.stock_slots, incoming.real).expect("allocate stock slot");
    let id = ObjectId(u16::try_from(slot).expect("stock slot in range"));
    pile_insert(&mut store.stock_slots, &mut store.stock, id);
    pile_insert(&mut store.known_stock_slots, &mut store.stock_k, known_id);
    store.stock_num += 1;
    Some(id)
}

fn stock_entries(store: &Store) -> impl Iterator<Item = (ObjectId, &Object)> {
    let mut cursor = LinkCursor::new(store.stock);
    std::iter::from_fn(move || {
        cursor
            .advance(|id| store.stock_object(id), |obj| obj.next)
            .map(|entry| entry.expect("stock link names an occupied slot"))
    })
}

/// Port of `src/store.c:store_delete:989-1004`.
fn store_delete(store: &mut Store, tracked: &mut Option<ObjectRef>, id: ObjectId, amount: u8) {
    let (real, known) = store
        .stock_object_and_known_mut(id)
        .expect("stock slot pair");
    let known_id = real.known.expect("stock object known slot");
    if real.number > amount {
        real.number -= amount;
        let known = known.expect("stock object known record");
        known.number = known.number.wrapping_sub(amount);
    } else {
        pile_excise(&mut store.stock_slots, &mut store.stock, id);
        object_delete(
            ObjectContainer::Stock,
            tracked,
            &mut store.stock_slots,
            None,
            &mut Some(id),
        );
        pile_excise(&mut store.known_stock_slots, &mut store.stock_k, known_id);
        object_delete(
            ObjectContainer::KnownStock,
            tracked,
            &mut store.known_stock_slots,
            None,
            &mut Some(known_id),
        );
        store.stock_num -= 1;
    }
}

/// Port of `src/store.c:store_find_kind:1011-1025` for the staple fill pass.
fn store_find_kind(store: &Store, kind: ObjectKindId) -> Option<ObjectId> {
    stock_entries(store)
        .find(|(_, obj)| obj.kind == Some(kind) && !store_sale_should_reduce_stock(store, obj))
        .map(|(id, _)| id)
}

/// Port of `src/store.c:store_delete_random:1040-1096` on the reset path.
fn store_delete_random(store: &mut Store, player: &mut Player, rng: &mut Rng) {
    let slot = rng.randint0(i32::from(store.stock_num)) as usize;
    let (id, obj) = stock_entries(store)
        .nth(slot)
        .expect("stock count matches pile");
    let mut amount = i32::from(obj.number);
    debug_assert!(obj.artifact.is_none());
    if amount > 1 {
        if tval_is_ammo(Some(obj)) {
            if rng.randint0(100) >= 50 && amount >= 10 {
                amount = rng.randint1(amount / 5) * 5 + amount % 5;
            }
        } else {
            if rng.randint0(100) < 50 {
                amount = 1;
            } else if rng.randint0(100) < 50 {
                amount = (amount + 1) / 2;
            }
            if tval_can_have_charges(Some(obj)) {
                let obj = slots::get_mut(&mut store.stock_slots, usize::from(id.0)).unwrap();
                let pval = i32::from(obj.pval);
                obj.pval = (pval - amount * pval / i32::from(obj.number)) as i16;
            }
        }
    }
    store_delete(store, &mut player.upkeep.object, id, amount as u8);
}

/// Port of `src/store.c:black_market_ok:1105-1139`.
fn black_market_ok(
    game_data: &GameData,
    game_state: &GameState,
    player: &Player,
    obj: &Object,
) -> bool {
    if obj.ego.is_some() || obj.to_a > 2 || obj.to_h > 1 || obj.to_d > 2 {
        return true;
    }
    if object_value_real(game_data, player, obj, 1) < 10 {
        return false;
    }
    !game_state
        .stores
        .iter()
        .filter(|store| store.feat != FEAT_STORE_BLACK && store.feat != FEAT_HOME)
        .any(|store| stock_entries(store).any(|(_, stock)| stock.kind == obj.kind))
}

/// Port of `src/store.c:store_get_choice:1146-1150`.
fn store_get_choice(store: &Store, rng: &mut Rng) -> ObjectKindId {
    store.normal_table[rng.randint0(store.normal_num as i32) as usize]
}

/// Project the birth player's knowledge onto a detached stock candidate.
fn store_known_candidate(
    game_data: &mut GameData,
    game_state: &mut GameState,
    player: &mut Player,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    real: Object,
) -> Option<DetachedObject> {
    let mut known = Object {
        notice: OBJ_NOTICE_ASSESSED as u8,
        ..Object::default()
    };
    object_set_base_known(
        game_data,
        player.obj_k.as_deref().expect("player object knowledge"),
        &real,
        &mut known,
    );
    known.notice |= OBJ_NOTICE_ASSESSED as u8;
    let mut pair = Some(DetachedObject {
        real,
        known: Some(known),
    });
    player_know_object(
        game_data,
        game_state,
        messages,
        event_bus,
        player,
        ObjectLocation::Detached(&mut pair),
    );
    pair.as_mut()
        .expect("stock pair survives projection")
        .real
        .origin = ORIGIN_NONE as u8;
    pair
}

/// Port of `src/store.c:store_create_random:1156-1255`.
fn store_create_random(
    game_data: &mut GameData,
    game_state: &mut GameState,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    id: StoreId,
) {
    let black_market = game_state.stores[id.0].feat == FEAT_STORE_BLACK;
    let depth = i32::from(player.max_depth);
    let (min_level, max_level) = if black_market {
        (depth + 5, depth + 20)
    } else {
        (
            1,
            i32::from(game_data.constants.store_magic_level) + (depth - 20).max(0),
        )
    };
    for _ in 0..6 {
        let level = rand_range(rng, min_level.min(55), max_level.min(70));
        let kind_id = if black_market {
            get_obj_num(game_data, rng, game_state, level, false, 0)
                .expect("black market allocation")
        } else {
            store_get_choice(&game_state.stores[id.0], rng)
        };
        let kind = &game_data.object_kinds.records[kind_id.0 as usize];
        if kind.tval == TV_CHEST {
            continue;
        }
        let mut real = Object::default();
        object_prep(game_data, rng, &mut real, kind, level, Aspect::RANDOMISE);
        apply_magic(
            game_data, player, rng, messages, event_bus, game_state, &mut real, level, false,
            false, false, false,
        );
        debug_assert!(real.artifact.is_none());
        if (tval_is_weapon(Some(&real)) && (real.to_h < 0 || real.to_d < 0))
            || (tval_is_armor(Some(&real)) && real.to_a < 0)
            || !real.curses.is_empty()
        {
            continue;
        }
        let mut pair =
            store_known_candidate(game_data, game_state, player, messages, event_bus, real);
        let real = &mut pair.as_mut().expect("stock candidate").real;
        if (black_market && !black_market_ok(game_data, game_state, player, real))
            || object_value_real(game_data, player, real, 1) < 1
        {
            continue;
        }
        mass_produce(game_data, player, rng, real);
        if store_carry(
            game_data,
            player,
            rng,
            &mut game_state.stores[id.0],
            &mut pair,
            true,
        )
        .is_some()
        {
            return;
        }
    }
}

/// Port of `src/store.c:store_create_item:1262-1289`.
fn store_create_item(
    game_data: &mut GameData,
    game_state: &mut GameState,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    id: StoreId,
    kind: ObjectKindId,
) -> Option<ObjectId> {
    let mut real = Object::default();
    let kind = &game_data.object_kinds.records[kind.0 as usize];
    object_prep(game_data, rng, &mut real, kind, 0, Aspect::RANDOMISE);
    debug_assert!(real.artifact.is_none());
    let mut pair = store_known_candidate(game_data, game_state, player, messages, event_bus, real);
    store_carry(
        game_data,
        player,
        rng,
        &mut game_state.stores[id.0],
        &mut pair,
        true,
    )
}

/// Port of `src/store.c:store_maint:1294-1417` on the reset path.
fn store_maint(
    game_data: &mut GameData,
    game_state: &mut GameState,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    log: &mut dyn Log,
    id: StoreId,
) -> Result<(), Quit> {
    let store = &game_state.stores[id.0];
    if store.feat == FEAT_STORE_BLACK {
        let mut cursor = LinkCursor::new(store.stock);
        while let Some(entry) = cursor.advance(
            |slot| game_state.stores[id.0].stock_object(slot),
            |obj| obj.next,
        ) {
            let (slot, obj) = entry.expect("stock link names an occupied slot");
            debug_assert!(obj.artifact.is_none());
            if !black_market_ok(game_data, game_state, player, obj) {
                let amount = obj.number;
                store_delete(
                    &mut game_state.stores[id.0],
                    &mut player.upkeep.object,
                    slot,
                    amount,
                );
            }
        }
    }

    let store = &mut game_state.stores[id.0];
    let turnover = store.turnover;
    if turnover != 0 {
        let target = (i32::from(store.stock_num) - rng.randint1(turnover))
            .max(0)
            .min(store.normal_stock_max);
        let mut attempts = 100_000;
        while i32::from(store.stock_num) > target {
            attempts -= 1;
            if attempts == 0 {
                return Err(stock_failure(
                    game_data,
                    store,
                    log,
                    c"Unable to (de-)stock %s. Please report this bug",
                ));
            }
            store_delete_random(store, player, rng);
        }
    } else if store.always_num != 0 && store.stock_num != 0 {
        let sales = rng.randint1(i32::from(store.stock_num));
        for _ in 0..sales {
            store_delete_random(store, player, rng);
        }
    }

    for index in 0..game_state.stores[id.0].always_num {
        let store = &game_state.stores[id.0];
        let kind = store.always_table[index];
        if let Some(slot) = store_find_kind(store, kind).or_else(|| {
            store_create_item(
                game_data, game_state, player, rng, messages, event_bus, id, kind,
            )
        }) {
            let (real, known) = game_state.stores[id.0]
                .stock_object_and_known_mut(slot)
                .expect("stock slot pair");
            let size = stock_stack_limit(game_data, real) as u8;
            real.number = size;
            known.expect("stock object known record").number = size;
        }
    }

    if turnover != 0 {
        let store = &game_state.stores[id.0];
        let always = store.always_num as i32;
        let target = (i32::from(store.stock_num) + rng.randint1(turnover))
            .min(store.normal_stock_max + always)
            .max(store.normal_stock_min + always);
        let mut attempts = 100_000;
        while i32::from(game_state.stores[id.0].stock_num) < target {
            attempts -= 1;
            if attempts == 0 {
                return Err(stock_failure(
                    game_data,
                    &game_state.stores[id.0],
                    log,
                    c"Unable to (re-)stock %s. Please report this bug",
                ));
            }
            store_create_random(game_data, game_state, player, rng, messages, event_bus, id);
        }
    }
    Ok(())
}

fn stock_failure(
    game_data: &GameData,
    store: &Store,
    log: &mut dyn Log,
    message: &std::ffi::CStr,
) -> Quit {
    let feature = &game_data.features[store.feat as usize];
    let name = feature.name.clone().unwrap_or_else(|| {
        format(
            &mut FormatBuffer::default(),
            Some(c"store %d"),
            &[VariadicArg::Signed(i64::from(feature.shopnum))],
        )
        .to_owned()
    });
    let mut buffer = FormatBuffer::default();
    let text = format(&mut buffer, Some(message), &[VariadicArg::Text(name)]);
    quit(log, Some(text))
}

/// Look up an owner within this store.
/// Port of `src/store.c:store_ownerbyidx:1467-1476`.
pub fn store_ownerbyidx<'a>(
    store: &'a Store,
    idx: OwnerId,
    log: &mut dyn Log,
) -> Result<&'a Owner, Quit> {
    let mut owner = store.owners.as_deref();
    while let Some(entry) = owner {
        if entry.oidx == idx.0 {
            return Ok(entry);
        }
        owner = entry.next.as_deref();
    }
    let mut buffer = FormatBuffer::default();
    let text = format(
        &mut buffer,
        Some(c"Bad call to store_ownerbyidx: idx is %d\n"),
        &[VariadicArg::Signed(i64::from(idx.0 as i32))],
    );
    Err(quit(log, Some(text)))
}

/// Port of `src/store.c:store_choose_owner:1478-1488`.
fn store_choose_owner(store: &Store, rng: &mut Rng, log: &mut dyn Log) -> Result<OwnerId, Quit> {
    let owners =
        std::iter::successors(store.owners.as_deref(), |owner| owner.next.as_deref()).count();
    let idx = OwnerId(rng.randint0(owners as i32) as u32);
    store_ownerbyidx(store, idx, log).map(|owner| OwnerId(owner.oidx))
}

/// Select a different owner, keeping each draw if the current owner is drawn.
/// Port of `src/store.c:store_shuffle:1493-1501`.
pub fn store_shuffle(store: &mut Store, rng: &mut Rng, log: &mut dyn Log) -> Result<(), Quit> {
    loop {
        let owner = store_choose_owner(store, rng, log)?;
        if Some(owner) != store.owner {
            store.owner = Some(owner);
            return Ok(());
        }
    }
}

/// Update the stores on the return to town.
/// Port of `src/store.c:store_update:1422-1463`.
pub fn store_update(
    game_data: &mut GameData,
    game_state: &mut GameState,
    player: &mut Player,
    rng: &mut Rng,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    log: &mut dyn Log,
    daycount: &mut u16,
) -> Result<(), Quit> {
    let debug = player.opts.opt[OPT_CHEAT_XTRA as usize];
    if debug {
        msg(messages, event_bus, Some(c"Updating Shops..."), &[]);
    }
    let store_count = usize::from(game_data.constants.store_max);
    while *daycount != 0 {
        *daycount -= 1;
        for index in 0..store_count {
            if game_state.stores[index].feat != FEAT_HOME {
                store_maint(
                    game_data,
                    game_state,
                    player,
                    rng,
                    messages,
                    event_bus,
                    log,
                    StoreId(index),
                )?;
            }
        }
        if rng.one_in_(i32::from(game_data.constants.store_shuffle)) {
            if debug {
                msg(messages, event_bus, Some(c"Shuffling a Shopkeeper..."), &[]);
            }
            let mut shops =
                (0..store_count).filter(|&index| game_state.stores[index].feat != FEAT_HOME);
            let total = shops.clone().count();
            if total > 0 {
                let selected = rng.randint0(total as i32) as usize;
                let index = shops.nth(selected).expect("shop selected by rank");
                store_shuffle(&mut game_state.stores[index], rng, log)?;
            }
        }
    }
    if debug {
        msg(messages, event_bus, Some(c"Done."), &[]);
    }
    Ok(())
}

#[test]
fn scheduled_store_updates_match_pinned_c() {
    use std::fmt::Write as _;

    use crate::base::rand::rand_state_init;
    use crate::game::message::{message_count, message_str, messages_init, messages_num};
    use crate::list::terrain::{FEAT_STORE_ARMOR, FEAT_STORE_GENERAL};

    struct TestLog;
    impl Log for TestLog {}

    let rows = include_str!("../../../parity/tests/fixtures/store-maintenance.tsv");
    let mut count = 0;
    for row in rows.lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let store_count: usize = fields[0].parse().unwrap();
        let days: u16 = fields[1].parse().unwrap();
        let frequency: u16 = fields[2].parse().unwrap();
        let debug = fields[3] == "1";
        let seed: u32 = fields[4].parse().unwrap();
        let mut game_data = GameData::default();
        game_data.constants.store_max = store_count as u16;
        game_data.constants.store_shuffle = frequency;
        let stores = [FEAT_HOME, FEAT_STORE_GENERAL, FEAT_STORE_ARMOR]
            .into_iter()
            .take(store_count)
            .enumerate()
            .map(|(index, feat)| {
                let owners = (0..3).rev().fold(None, |next, oidx| {
                    Some(Box::new(Owner {
                        oidx,
                        next,
                        ..Owner::default()
                    }))
                });
                Store {
                    owners,
                    owner: Some(OwnerId(0)),
                    feat,
                    turnover: 3 + index as i32,
                    ..Store::default()
                }
            })
            .collect();
        let mut game_state = GameState {
            stores,
            ..GameState::default()
        };
        let mut player = Player::default();
        player.opts.opt[OPT_CHEAT_XTRA as usize] = debug;
        let mut rng = Rng::default();
        rand_state_init(&mut rng, seed);
        rng.rand_quick = false;
        let mut messages = Messages::default();
        messages_init(&mut messages);
        let mut days_left = days;
        store_update(
            &mut game_data,
            &mut game_state,
            &mut player,
            &mut rng,
            &mut messages,
            &mut EventBus::default(),
            &mut TestLog,
            &mut days_left,
        )
        .unwrap();
        let next_draw = rng.randint0(1_000_000);
        let mut actual = format!("{days_left}\t{next_draw}");
        for store in &game_state.stores {
            write!(actual, "\t{}", store.owner.unwrap().0).unwrap();
        }
        for age in 0..messages_num(&messages) {
            let repeats = message_count(&messages, age);
            let message = message_str(&messages, age).to_str().unwrap();
            write!(actual, "\t{repeats}:{message}").unwrap();
        }
        assert_eq!(actual, fields[5..].join("\t"), "{row}");
        count += 1;
    }
    assert_eq!(count, 8);
}

// BEGIN GENERATED SIGNATURE STUBS

/// Return the store instance at the given location
/// Port of `src/store.c:store_at:77-83`.
pub fn store_at<'a>(
    game_data: &'a crate::types::state::GameData,
    stores: &'a mut crate::types::state::Stores,
    c: Option<
        &'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
    grid: crate::types::misc::Loc,
) -> Option<&'a mut crate::types::store::Store> {
    todo!()
}
/// Get rid of stores at cleanup. Gets rid of everything.
/// Port of `src/store.c:cleanup_stores:89-121`.
pub fn cleanup_stores(
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    stores: &mut crate::types::state::Stores,
) {
    todo!()
}
/// Determine the price of an object (qty one) in a store.
///
/// store_buying == true  means the shop is buying, player selling
/// == false means the shop is selling, player buying
///
/// This function never lets a shop-keeper lose money in a transaction.
///
/// The "greed" value should exceed 100 when the player is "buying" the
/// object, and should be less than 100 when the player is "selling" it.
///
/// The black market always charges twice as much as it should.
/// Port of `src/store.c:price_item:579-674`.
pub fn price_item(
    game_data: &mut crate::types::state::GameData,
    player: &crate::player::types::Player,
    game_state: &mut crate::types::state::GameState,
    store: Option<&mut crate::types::store::Store>,
    obj: Option<&crate::obj::types::Object>,
    store_buying: bool,
    qty: i32,
) -> i32 {
    todo!()
}
/// Sort the store inventory into an ordered array.
/// Port of `src/store.c:store_stock_list:779-808`.
pub fn store_stock_list(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    game_state: &mut crate::types::state::GameState,
    store: Option<&mut crate::types::store::Store>,
    list: &mut [Option<&mut crate::obj::types::Object>],
    n: i32,
) {
    todo!()
}
/// Check to see if the shop will be carrying too many objects
///
/// Note that the shop, just like a player, will not accept things
/// it cannot hold.  Before, one could "nuke" objects this way, by
/// adding them to a pile which was already full.
/// Port of `src/store.c:store_check_num:836-861`.
pub fn store_check_num(
    game_data: &crate::types::state::GameData,
    player: &crate::player::types::Player,
    store: Option<&mut crate::types::store::Store>,
    obj: Option<&crate::obj::types::Object>,
) -> bool {
    todo!()
}
/// Add an object to the inventory of the Home.
///
/// Also note that it may not correctly "adapt" to "knowledge" becoming
/// known: the player may have to pick stuff up and drop it again.
/// Port of `src/store.c:home_carry:870-894`.
pub fn home_carry(
    paths: &crate::types::state::Paths,
    game_data: &crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    obj: Option<&mut crate::obj::types::Object>,
) {
    todo!()
}
/// Return the quantity of a given item in the pack (include quiver).
/// Port of `src/store.c:find_inven:1515-1644`.
pub fn find_inven(
    player: &crate::player::types::Player,
    obj: Option<&crate::obj::types::Object>,
) -> i32 {
    todo!()
}
/// Buy the item with the given index from the current store's inventory.
/// Port of `src/store.c:do_cmd_buy:1650-1778`.
pub fn do_cmd_buy(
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
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Retrieve the item with the given index from the home's inventory.
/// Port of `src/store.c:do_cmd_retrieve:1783-1852`.
pub fn do_cmd_retrieve(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Determine if the current store will purchase the given object
/// Port of `src/store.c:store_will_buy_tester:1858-1864`.
pub fn store_will_buy_tester(
    game_data: &mut crate::types::state::GameData,
    player: &crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    game_state: &mut crate::types::state::GameState,
    obj: Option<&crate::obj::types::Object>,
) -> bool {
    todo!()
}
/// Sell an item to the current store.
/// Port of `src/store.c:do_cmd_sell:1869-2004`.
pub fn do_cmd_sell(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Stash an item in the home.
/// Port of `src/store.c:do_cmd_stash:2009-2075`.
pub fn do_cmd_stash(
    paths: &crate::types::state::Paths,
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    lore: &mut crate::types::state::Lore,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    command_queue: &mut crate::types::state::CommandQueue,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    ui: &mut dyn crate::types::state::Ui,
    log: &mut dyn crate::types::state::Log,
    cmd: Option<&mut crate::types::state::OpaqueCommand>,
) {
    todo!()
}
/// Port of `src/store.h:free_stores:91-91`.
pub fn free_stores() {
    todo!()
}
// END GENERATED SIGNATURE STUBS
