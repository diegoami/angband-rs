//! Parsers, gamedata tables, options and `GameData` (M3).
//!
//! The generated leaves are `activation`, `artifact`, `blow_effects`,
//! `blow_methods`, `body`, `brand`, `chest_trap`, `class`, `constants`, `curse`,
//! `datafile`, `dungeon_profile`, `ego_item`, `flavor`, `gamedata`, `grafmode`,
//! `guid`, `hints`, `history`, `init`, `monster`, `monster_base`,
//! `monster_spell`, `names`, `object`, `object_base`, `object_property`,
//! `option`, `p_race`, `pain`, `parser`, `pit`, `player_property`,
//! `player_timed`, `projection`, `quest`, `randname`, `realm`, `room_template`,
//! `shape`, `slay`, `store`, `summon`, `terrain`, `trap`, `vault` and `world`.
//! The owner declared D5's parser exception in #146: each registered data file's
//! parser is the same-named child here. Declarations and C citations arrive with
//! the generator-owned files, not as hand-written stubs.
#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

pub mod activation;
pub mod artifact;
pub mod blow_effects;
pub mod blow_methods;
pub mod body;
pub mod brand;
pub mod chest_trap;
pub mod class;
pub mod constants;
pub mod curse;
pub mod datafile;
pub mod dungeon_profile;
pub mod ego_item;
pub mod flavor;
pub mod gamedata;
pub mod grafmode;
pub mod guid;
pub mod hints;
pub mod history;
pub mod init;
pub mod lore;
pub mod monster;
pub mod monster_base;
pub mod monster_spell;
pub mod names;
pub mod object;
pub mod object_base;
pub mod object_property;
pub mod option;
pub mod p_race;
pub mod pain;
pub mod parser;
pub mod pit;
pub mod player_property;
pub mod player_timed;
pub mod projection;
pub mod quest;
pub mod randname;
pub mod realm;
pub mod room_template;
pub mod shape;
pub mod slay;
pub mod store;
pub mod summon;
pub mod terrain;
pub mod trap;
pub mod vault;
pub mod world;
