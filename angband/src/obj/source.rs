//! Typed origins for effects and projections.

#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::obj::types::ChestTrapId;
use crate::types::misc::{MonsterId, ObjectRef};
use crate::types::trap::Trap;

/// One arm of the source tag and union in `source.h`.
/// A listed object uses its container and slot. The trap borrow is scoped to
/// the operation using it, since traps live in an owning linked list.
pub enum EffectSource<'a> {
    None,
    Trap(Option<&'a Trap>),
    Monster(MonsterId),
    Player,
    Object(Option<ObjectRef>),
    ChestTrap(Option<ChestTrapId>),
}

/// A source without an originating entity.
/// Port of `src/source.c:source_none:21-26`.
pub fn source_none() -> EffectSource<'static> {
    EffectSource::None
}

/// A source from the trap list, borrowing the trap for the effect.
/// Port of `src/source.c:source_trap:28-34`.
pub fn source_trap(trap: Option<&Trap>) -> EffectSource<'_> {
    EffectSource::Trap(trap)
}

/// A source identified by its monster slot.
/// Port of `src/source.c:source_monster:36-42`.
pub fn source_monster(who: MonsterId) -> EffectSource<'static> {
    EffectSource::Monster(who)
}

/// A source from the player.
/// Port of `src/source.c:source_player:44-49`.
pub fn source_player() -> EffectSource<'static> {
    EffectSource::Player
}

/// A source from an object identified by its container and slot.
/// Port of `src/source.c:source_object:51-57`.
pub fn source_object(object: Option<ObjectRef>) -> EffectSource<'static> {
    EffectSource::Object(object)
}

/// A source identified by its chest-trap entry.
/// Port of `src/source.c:source_chest_trap:59-65`.
pub fn source_chest_trap(chest_trap: Option<ChestTrapId>) -> EffectSource<'static> {
    EffectSource::ChestTrap(chest_trap)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::misc::{Loc, ObjectContainer, ObjectId, TRF_SIZE};

    #[test]
    fn none_player_and_monster_have_distinct_sources() {
        assert!(matches!(source_none(), EffectSource::None));
        assert!(matches!(source_player(), EffectSource::Player));
        assert!(matches!(
            source_monster(MonsterId(7)),
            EffectSource::Monster(MonsterId(7))
        ));
    }

    #[test]
    fn a_trap_source_borrows_the_original_trap() {
        let trap = Trap {
            t_idx: 1,
            kind: None,
            next: None,
            grid: Loc::default(),
            power: 0,
            timeout: 0,
            flags: [0; TRF_SIZE],
        };
        assert!(matches!(
            source_trap(Some(&trap)),
            EffectSource::Trap(Some(source)) if std::ptr::eq(source, &trap)
        ));
    }

    #[test]
    fn object_and_chest_trap_sources_preserve_their_ids() {
        for container in [ObjectContainer::Chunk, ObjectContainer::Gear] {
            let object_ref = ObjectRef {
                container,
                id: ObjectId(1),
            };
            assert!(matches!(
                source_object(Some(object_ref)),
                EffectSource::Object(Some(source)) if source == object_ref
            ));
        }
        assert!(matches!(
            source_chest_trap(Some(ChestTrapId(1))),
            EffectSource::ChestTrap(Some(ChestTrapId(1)))
        ));
    }

    #[test]
    fn absent_payloads_keep_the_source_tag() {
        assert!(matches!(source_trap(None), EffectSource::Trap(None)));
        assert!(matches!(source_object(None), EffectSource::Object(None)));
        assert!(matches!(
            source_chest_trap(None),
            EffectSource::ChestTrap(None)
        ));
    }
}
