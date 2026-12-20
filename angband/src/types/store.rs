//! Store records (`store.h:28-85` at the pin).

use super::misc::{ObjectId, ObjectKindId, OwnerId};
use std::ffi::CString;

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
#[derive(Clone, Debug, Default, PartialEq, Eq)]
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
}
