//! Explicit state views used by generated M1 signatures.
//!
//! These empty frames are ownership markers, not game implementations or
//! process globals. The real fields arrive with their owning modules; a part
//! that has a home module is re-exported from it (STATE_HOMES, T2.37).

pub trait Ui {
    /// Whether a grid lies in the displayed map panel.
    fn panel_contains(&mut self, _y: u32, _x: u32) -> bool {
        true
    }

    /// Whether the map is visible to the player.
    fn map_is_visible(&mut self) -> bool {
        true
    }

    /// Poll the host during an extended calculation.
    fn check_break(&mut self, _user_event: bool, _messaging: i32) -> bool {
        false
    }
}
pub use crate::base::util::Log;

pub use crate::data::gamedata::GameData;
pub use crate::game::paths::Paths;
/// Saved levels in the order they were stored (`src/gen-chunk.c:38-39`).
/// The chunk arena retains ownership and keeps each ID stable.
#[derive(Default)]
pub struct ChunkList {
    pub(crate) ids: Vec<crate::player::types::ChunkId>,
}
pub struct Dun;
pub struct Stores;
pub struct Lore;
pub struct ArtifactUpkeep;
pub use crate::base::rand::Rng;
pub use crate::data::gamedata::GameState;
pub use crate::game::cmd::core::CommandQueue;
pub use crate::game::event::EventBus;
pub use crate::game::message::Messages;
pub struct Terminals;
pub struct VaList;

#[derive(Clone, Debug, PartialEq)]
pub enum VariadicArg {
    Signed(i64),
    Unsigned(u64),
    Real(f64),
    Text(std::ffi::CString),
    Pointer(usize),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueAttackResult;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueCachedObjectData;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueCachedPlayerData;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueChestQuery;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueCommand;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueEffectHandlerContextT;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueEffectIndex;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueEffectObjectProperty;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueEgoDesc;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueGridCounterPred;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueGridCounts;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueLevel;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueMonMessages;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueNeighborCounterPred;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueObjectFloorT;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueObjectStackT;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueOinfoDetailT;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaquePfdistances;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueSavefileGetter;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueSoundHooks;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueSource;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueUiEntry;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueUiEntryIterator;
