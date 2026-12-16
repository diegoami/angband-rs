//! Projection records (`project.h:28-45` at the pin).
//!
//! This is the data frame used by projection parsing and the upstream test data.
//! The global C `projections` pointer is not reproduced here; the game owns that
//! table and typed IDs replace record links. No projection behavior is included.

use super::misc::RandomValue;

/// Typed link replacing a C `struct projection *` in the game-owned table.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ProjectionId(pub u32);

/// `struct projection` (`project.h:28-45`), in C declaration order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Projection {
    pub index: i32,
    pub name: Option<String>,
    pub r#type: Option<String>,
    pub desc: Option<String>,
    pub player_desc: Option<String>,
    pub blind_desc: Option<String>,
    pub lash_desc: Option<String>,
    pub numerator: i32,
    pub denominator: RandomValue,
    pub divisor: i32,
    pub damage_cap: i32,
    pub msgt: i32,
    pub obvious: bool,
    pub wake: bool,
    pub color: i32,
    pub next: Option<ProjectionId>,
}
