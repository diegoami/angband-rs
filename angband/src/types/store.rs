//! Store records (`store.h:28-85` at the pin).

use super::misc::{ObjectId, ObjectKindId, OwnerId};
use super::slots;
use crate::obj::types::Object;
use std::ffi::CString;

/// A slot in the game's store table.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StoreId(pub usize);

/// `struct object_buy` (`store.h:28-32`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ObjectBuy {
    pub next: Option<Box<ObjectBuy>>,
    pub tval: usize,
    pub flag: usize,
}

/// `struct owner` (`store.h:34-39`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Owner {
    pub oidx: u32,
    pub next: Option<Box<Owner>>,
    pub name: Option<CString>,
    pub max_cost: i32,
}

/// `struct store` (`store.h:41-85`). Real and known stock stay separate.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Store {
    pub owners: Option<Box<Owner>>,
    pub owner: Option<OwnerId>,
    pub feat: i32,
    pub stock_num: u8,
    pub stock_size: i16,
    /// Head of the real stock list, a slot of the stock arena of this store (`oidx` stays zero).
    pub stock: Option<ObjectId>,
    /// Head of the known stock list, a slot of the known-stock arena of this store.
    pub stock_k: Option<ObjectId>,
    pub always_size: usize,
    pub always_num: usize,
    pub always_table: Vec<ObjectKindId>,
    pub normal_size: usize,
    pub normal_num: usize,
    pub normal_table: Vec<ObjectKindId>,
    pub buy: Option<Box<ObjectBuy>>,
    pub turnover: i32,
    pub normal_stock_min: i32,
    pub normal_stock_max: i32,
    /// Stable Rust slots with the real stock list headed by `stock`.
    pub stock_slots: Vec<Option<Object>>,
    /// Stable Rust slots with the known stock list headed by `stock_k`.
    pub known_stock_slots: Vec<Option<Object>>,
}

impl Store {
    /// Borrow real stock by its slot in this store's arena.
    pub fn stock_object(&self, id: ObjectId) -> Option<&Object> {
        slots::get(&self.stock_slots, usize::from(id.0))
    }

    /// Borrow a stock item and the known record named by its link.
    /// A dangling link, missing slot, or vacant slot fails the borrow.
    pub fn stock_object_and_known_mut(
        &mut self,
        id: ObjectId,
    ) -> Option<(&mut Object, Option<&mut Object>)> {
        let real = slots::get_mut(&mut self.stock_slots, usize::from(id.0))?;
        let known = match real.known {
            Some(id) => Some(slots::get_mut(
                &mut self.known_stock_slots,
                usize::from(id.0),
            )?),
            None => None,
        };
        Some((real, known))
    }
}

#[cfg(test)]
mod tests {
    use super::{Object, ObjectId, Store, StoreId};
    use crate::obj::types::ObjectLocation;

    #[test]
    fn stock_location_qualifies_the_real_slot_and_its_known_link() {
        let mut stores = [
            Store {
                stock_slots: vec![Some(Object {
                    known: Some(ObjectId(2)),
                    ..Object::default()
                })],
                known_stock_slots: vec![None, None, Some(Object::default())],
                ..Store::default()
            },
            Store {
                stock_slots: vec![Some(Object {
                    known: Some(ObjectId(0)),
                    ..Object::default()
                })],
                known_stock_slots: vec![Some(Object::default())],
                ..Store::default()
            },
        ];

        for (index, number) in [(0, 3), (1, 7)] {
            let location = ObjectLocation::Stock {
                store: StoreId(index),
                id: ObjectId(0),
            };
            let ObjectLocation::Stock { store, id } = location else {
                unreachable!();
            };
            let (real, known) = stores[store.0].stock_object_and_known_mut(id).unwrap();
            let known = known.unwrap();
            real.number = number;
            known.number = number;
            assert_eq!((real.oidx, known.oidx), (0, 0));
        }

        assert_eq!(stores[0].stock_object(ObjectId(0)).unwrap().number, 3);
        assert_eq!(stores[1].stock_object(ObjectId(0)).unwrap().number, 7);
        assert_eq!(stores[0].known_stock_slots[2].as_ref().unwrap().number, 3);
        assert_eq!(stores[1].known_stock_slots[0].as_ref().unwrap().number, 7);
    }

    #[test]
    fn stock_pair_distinguishes_an_absent_known_link_from_a_dangling_one() {
        let mut store = Store {
            stock_slots: vec![Some(Object::default()), None],
            known_stock_slots: vec![None],
            ..Store::default()
        };

        let (real, known) = store.stock_object_and_known_mut(ObjectId(0)).unwrap();
        assert!(known.is_none());
        real.known = Some(ObjectId(0));
        assert!(store.stock_object_and_known_mut(ObjectId(0)).is_none());
        store.stock_slots[0].as_mut().unwrap().known = Some(ObjectId(1));
        assert!(store.stock_object_and_known_mut(ObjectId(0)).is_none());
        for id in [ObjectId(1), ObjectId(2)] {
            assert!(store.stock_object(id).is_none());
            assert!(store.stock_object_and_known_mut(id).is_none());
        }
    }
}
