#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::activation::ActivationTable;
use super::artifact::ArtifactTable;
use super::blow_methods::BlowMethodTable;
use super::body::BodyTable;
use super::chest_trap::ChestTrapTable;
use super::class::ClassTable;
use super::curse::CurseTable;
use super::ego_item::EgoTable;
use super::flavor::FlavorTable;
use super::grafmode::GraphicsModes;
use super::hints::HintList;
use super::history::HistoryTable;
use super::lore::LoreTable;
use super::monster::MonsterTable;
use super::monster_spell::MonsterSpellTable;
use super::object::ObjectKindTable;
use super::object_property::ObjectPropertyTable;
use super::option::OptionPages;
use super::player_property::PlayerPropertyTable;
use super::player_timed::TimedTable;
use super::randname::NameSections;
use super::room_template::RoomTemplates;
use super::shape::ShapeTable;
use super::summon::SummonTable;
use super::trap::TrapTable;
use super::vault::Vaults;
use super::world::WorldLevel;
use crate::base::quark::Quarks;
use crate::game::message::Messages;
use crate::mon::list::MonsterList;
use crate::mon::make::MonsterAllocationEntry;
use crate::mon::msg::MonsterMessageQueue;
use crate::mon::types::{BlowEffect, Monster, MonsterBase, MonsterPain};
use crate::obj::ignore::IgnorePolicy;
use crate::obj::knowledge::Rune;
use crate::obj::list::ObjectList;
use crate::obj::make::{EgoAllocationEntry, KindAllocationRow};
use crate::obj::types::{ArtifactUpkeep, Brand, Object, ObjectBase, Slay};
use crate::player::types::{ChunkId, MagicRealm, PlayerRace, Quest};
use crate::types::cave::{Chunk, Connector, Feature};
use crate::types::misc::{AngbandConstants, CaveProfile, PitProfile};
use crate::types::projection::Projection;
use crate::types::slots;
use crate::types::store::Store;

/// The tables read by the M3 initialization sequence.
#[derive(Default)]
pub struct GameData {
    pub constants: AngbandConstants,
    pub world: Vec<WorldLevel>,
    pub projections: Vec<Projection>,
    pub player_properties: PlayerPropertyTable,
    pub features: Vec<Feature>,
    pub object_bases: Vec<ObjectBase>,
    pub slays: Vec<Slay>,
    pub brands: Vec<Brand>,
    pub monster_pain: Vec<MonsterPain>,
    pub monster_bases: Vec<MonsterBase>,
    pub summons: SummonTable,
    pub curses: CurseTable,
    pub shapes: ShapeTable,
    pub object_kinds: ObjectKindTable,
    pub activations: ActivationTable,
    pub egos: EgoTable,
    pub histories: HistoryTable,
    pub bodies: BodyTable,
    pub player_races: Vec<PlayerRace>,
    pub realms: Vec<MagicRealm>,
    pub classes: ClassTable,
    pub artifacts: ArtifactTable,
    pub object_properties: ObjectPropertyTable,
    pub timed_effects: TimedTable,
    pub blow_methods: BlowMethodTable,
    pub blow_effects: Vec<BlowEffect>,
    pub monster_spells: MonsterSpellTable,
    pub monsters: MonsterTable,
    pub pit_profiles: Vec<PitProfile>,
    pub traps: TrapTable,
    pub chest_traps: ChestTrapTable,
    pub quests: Vec<Quest>,
    pub flavors: FlavorTable,
    pub hints: HintList,
    pub names: NameSections,
    pub cave_profiles: Vec<CaveProfile>,
    pub room_templates: RoomTemplates,
    pub vaults: Vaults,
    pub option_pages: OptionPages,
    pub graphics_modes: GraphicsModes,
}

/// Mutable state owned by one game.
#[derive(Default)]
pub struct GameState {
    pub quarks: Quarks,
    /// Rune records and their autoinscriptions (`obj-knowledge.c:64-65`).
    pub runes: Vec<Rune>,
    /// Effect-chain value retained by `SET_VALUE` until `CLEAR_VALUE`.
    pub effect_value_override: i32,
    /// Days of store turnover not yet applied (`game-world.c:42`).
    pub daycount: u16,
    /// The base a summoning monster's kin must share (`mon-summon.c:31`).
    pub kin_base: Option<crate::types::misc::MonsterBaseId>,
    pub ignore_policy: IgnorePolicy,
    pub messages: Messages,
    pub monster_messages: MonsterMessageQueue,
    pub lore: LoreTable,
    pub artifact_upkeep: Vec<ArtifactUpkeep>,
    /// Kind allocation rows indexed by dungeon depth. Empty before allocation setup.
    pub kind_allocations: Vec<KindAllocationRow>,
    /// Ego allocation rows ordered by minimum depth, then loaded ego index.
    /// Empty before allocation setup (`src/obj-make.c:alloc_init_egos:127-180`).
    pub ego_allocations: Vec<EgoAllocationEntry>,
    /// Race allocation rows in depth and loaded race index order.
    /// Empty before allocation setup (`src/mon-make.c:init_race_allocs:59-137`).
    pub monster_allocations: Vec<MonsterAllocationEntry>,
    pub stores: Vec<Store>,
    /// Every chunk of the game, each in the slot its `ChunkId` names: the level
    /// in play, what the player knows of it (`Player::cave`) and the persisted
    /// levels (the C's `cave`, `player->cave` and `chunk_list`; ARCHITECTURE
    /// §3). A freed chunk leaves an empty slot, so no other id moves
    /// (`cave.c:cave_free`).
    pub chunks: Vec<Option<Chunk<Object, Monster>>>,
    /// Nodes of the level connection lists. A removed node leaves its ID vacant.
    pub connectors: Vec<Option<Connector>>,
    /// `cave` (`cave.c:38`): the chunk of the level in play.
    pub cave: Option<ChunkId>,
    /// `turn` (`game-world.h:35`): the game's turn counter; `cave_new` stamps
    /// a new chunk with it (`cave.c:375`).
    pub turn: i32,
    /// `character_dungeon` (`game-world.c:47`): the character has a dungeon;
    /// `square_set_feat` maintains the character's map only then
    /// (`cave-square.c:1255`).
    pub character_dungeon: bool,
    /// Whether the current character has been saved.
    pub character_saved: bool,
    /// Turns in the current rest (`src/player-util.c:player_turns_rested`).
    pub player_turns_rested: i32,
    /// Whether the next rest request consumes an interruption
    /// (`src/player-util.c:player_rest_disturb`).
    pub player_rest_disturb: bool,
    /// Count requested by the last rest command.
    pub player_resting_repeat_count: i32,
    pub monster_list_subwindow: Option<MonsterList>,
    pub object_list_subwindow: Option<ObjectList>,
    pub seed_flavor: u32,
    pub seed_randart: u32,
    /// Per-game filename prefix for archived data (`src/datafile.c:archive_user_pfx`).
    pub archive_user_prefix: Option<std::ffi::CString>,
}

impl GameState {
    /// The chunk a `ChunkId` names, or `None` if the slot is missing.
    pub fn chunk(&self, c: ChunkId) -> Option<&Chunk<Object, Monster>> {
        slots::get(&self.chunks, c.0)
    }

    /// A mutable borrow of the chunk a `ChunkId` names, or `None` if the slot is missing.
    pub fn chunk_mut(&mut self, c: ChunkId) -> Option<&mut Chunk<Object, Monster>> {
        slots::get_mut(&mut self.chunks, c.0)
    }

    /// Borrow two distinct live chunks together, in the order of the IDs.
    pub(crate) fn chunk_pair_mut(
        &mut self,
        first: ChunkId,
        second: ChunkId,
    ) -> Option<[&mut Chunk<Object, Monster>; 2]> {
        slots::get_pair_mut(&mut self.chunks, first.0, second.0)
    }
}

/// Initial flavor and random-artifact seeds owned by this loaded game.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GameSeeds {
    pub flavor: u32,
    pub randart: u32,
}

impl GameData {
    /// Read the data files from the supplied paths and return their tables and per-game state.
    pub fn load(
        paths: &crate::types::state::Paths,
        seeds: GameSeeds,
    ) -> Result<(Self, GameState), super::datafile::FileParseError> {
        struct LoadLog;
        impl crate::base::util::Log for LoadLog {}

        let mut data = Self::default();
        let mut state = GameState {
            seed_flavor: seeds.flavor,
            seed_randart: seeds.randart,
            ..GameState::default()
        };
        super::init::init_angband(
            paths,
            &mut data,
            &mut crate::types::state::Rng::default(),
            &mut crate::types::state::EventBus::default(),
            &mut state,
            &mut LoadLog,
        )?;
        Ok((data, state))
    }
}
