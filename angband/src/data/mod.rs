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
