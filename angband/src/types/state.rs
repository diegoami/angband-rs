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

    /// Edit a buffer containing the frontend prompt's default value.
    fn get_string(
        &mut self,
        _prompt: Option<&std::ffi::CStr>,
        _buf: &mut [u8],
        _len: usize,
    ) -> bool {
        false
    }

    /// Ask for a quantity in the frontend.
    fn get_quantity(&mut self, _prompt: Option<&std::ffi::CStr>, _max: i32) -> i32 {
        0
    }

    /// Ask for yes or no in the frontend.
    fn get_check(&mut self, _prompt: Option<&std::ffi::CStr>) -> bool {
        false
    }

    /// Ask for a movement direction in the frontend.
    fn get_rep_dir(&mut self, _dir: Option<&mut i32>, _allow_none: bool) -> bool {
        false
    }

    /// Ask for an aiming direction in the frontend.
    fn get_aim_dir(&mut self, _dir: Option<&mut i32>) -> bool {
        false
    }

    /// Choose an effect from the supplied list, or return `None` when no chooser is available.
    fn get_effect_from_list(
        &mut self,
        _prompt: Option<&std::ffi::CStr>,
        _effects: &crate::rules::effects::EffectStore,
        _first: Option<crate::types::misc::EffectId>,
        _count: i32,
        _allow_random: bool,
    ) -> Option<i32> {
        None
    }

    /// Return a frontend-specific debug response, or let the engine ask.
    fn confirm_debug(&mut self) -> Option<bool> {
        None
    }

    /// Browse the supplied ability list in the frontend.
    fn view_abilities(
        &mut self,
        _abilities: &mut [crate::player::types::PlayerAbility],
        _num_abilities: i32,
    ) {
    }
}
pub use crate::base::util::Log;

pub use crate::data::gamedata::GameData;
pub use crate::game::paths::Paths;
pub use crate::gen::ChunkList;
pub struct Dun;
pub struct Stores;
pub struct Lore;
pub struct ArtifactUpkeep;
pub use crate::base::rand::Rng;
pub use crate::data::gamedata::GameState;
pub use crate::game::cmd::core::CommandQueue;
pub use crate::game::event::EventBus;
pub use crate::game::message::Messages;
pub use crate::ui::terminals::Terminals;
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
