//! Explicit state views used by generated M1 signatures.
//!
//! These empty frames are ownership markers, not game implementations or
//! process globals. The real fields arrive with their owning modules.

pub trait Ui {}
pub trait Log {}

pub struct Paths;
pub struct GameData;
pub struct ChunkList;
pub struct Dun;
pub struct Stores;
pub struct Lore;
pub struct ArtifactUpkeep;
pub struct Rng;
pub struct Messages;
pub struct CommandQueue;
pub struct EventBus;
pub struct GameState;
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
pub struct OpaqueAngDir;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueAngFile;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueAspect;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueAttackResult;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueCachedObjectData;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueCachedPlayerData;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueChestQuery;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueCmdCode;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueCmdContext;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueCommand;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueDiceT;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueEffectHandlerContextT;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueEffectIndex;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueEffectObjectProperty;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueEgoDesc;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueExpressionT;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueFileMode;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueFileParser;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueFileType;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueGridCounterPred;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueGridCounts;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueGuid;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueIgnoreTypeT;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueLevel;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueMeleeEffectHandlerContextT;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueMonMessages;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueMonsterListEntryT;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueMonsterListT;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueNeighborCounterPred;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueObjectFloorT;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueObjectListEntryT;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueObjectListT;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueObjectStackT;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueOinfoDetailT;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueParser;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueParserError;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueParserState;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaquePfdistances;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaquePriorityQueue;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueQuarkT;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueQueue;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueRandnameType;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueRandomChance;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueRuneVariety;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueSavefileGetter;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueSoundHooks;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueSource;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueTextblock;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueUiEntry;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpaqueUiEntryIterator;
