#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

/// The unsigned integer typedef in src/guid.h:22.
pub type Guid = u32;

/// Port of `src/guid.c:guid_eq:22-25`.
pub fn guid_eq(a: Guid, b: Guid) -> i32 {
    i32::from(a == b)
}
