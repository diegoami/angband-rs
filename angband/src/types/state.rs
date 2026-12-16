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

pub struct OpaqueAngDir;
pub struct OpaqueAngFile;
pub struct OpaqueAspect;
pub struct OpaqueAttackResult;
pub struct OpaqueCachedObjectData;
pub struct OpaqueCachedPlayerData;
pub struct OpaqueChestQuery;
pub struct OpaqueCmdCode;
pub struct OpaqueCmdContext;
pub struct OpaqueCmdInfo;
pub struct OpaqueCommand;
pub struct OpaqueDiceT;
pub struct OpaqueEffectHandlerContextT;
pub struct OpaqueEffectIndex;
pub struct OpaqueEffectObjectProperty;
pub struct OpaqueEgoDesc;
pub struct OpaqueExpressionT;
pub struct OpaqueFileMode;
pub struct OpaqueFileParser;
pub struct OpaqueFileType;
pub struct OpaqueGameEventHandler;
pub struct OpaqueGameModeType;
pub struct OpaqueGridCounterPred;
pub struct OpaqueGridCounts;
pub struct OpaqueGuid;
pub struct OpaqueIgnoreTypeT;
pub struct OpaqueKeycodeT;
pub struct OpaqueKeypress;
pub struct OpaqueLevel;
pub struct OpaqueMeleeEffectHandlerContextT;
pub struct OpaqueMenu;
pub struct OpaqueMenuAction;
pub struct OpaqueMenuIter;
pub struct OpaqueMenuIterId;
pub struct OpaqueMenuRowValidityT;
pub struct OpaqueMonMessages;
pub struct OpaqueMonsterListEntryT;
pub struct OpaqueMonsterListT;
pub struct OpaqueMouseclick;
pub struct OpaqueNeighborCounterPred;
pub struct OpaqueObjectFloorT;
pub struct OpaqueObjectListEntryT;
pub struct OpaqueObjectListT;
pub struct OpaqueObjectStackT;
pub struct OpaqueOinfoDetailT;
pub struct OpaqueParser;
pub struct OpaqueParserError;
pub struct OpaqueParserState;
pub struct OpaquePfdistances;
pub struct OpaquePriorityQueue;
pub struct OpaqueQuarkT;
pub struct OpaqueQueue;
pub struct OpaqueRandnameType;
pub struct OpaqueRandom;
pub struct OpaqueRandomChance;
pub struct OpaqueRegion;
pub struct OpaqueRuneVariety;
pub struct OpaqueSavefileDetails;
pub struct OpaqueSavefileGetter;
pub struct OpaqueSkinId;
pub struct OpaqueSoundHooks;
pub struct OpaqueSource;
pub struct OpaqueTerm;
pub struct OpaqueTextblock;
pub struct OpaqueUiEntry;
pub struct OpaqueUiEntryCombinerFuncs;
pub struct OpaqueUiEntryDetails;
pub struct OpaqueUiEntryIterator;
pub struct OpaqueUiEvent;
