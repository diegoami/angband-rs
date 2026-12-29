//! The virtual terminal and all interface screens (M10).
//!
//! T1.21 generates/reviews `types`, `term`, `event`, `display`, `input`,
//! `keymap`, `command`, `menu`, `context`, `object`, `equip_cmp`, `knowledge`,
//! `entry`, `mon_list`, `mon_lore`, `obj_list`, `player`, `player_properties`,
//! `birth`, `store`, `spell`, `target`, `effect`, `curse`, `help`, `options`,
//! `prefs`, `visuals`, `map`, `output`, `score`, `history`, `death`, `game`,
//! `init`, `signals`, `wizard` and `spoil`. Their C citations arrive with them.
#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

pub mod birth;
pub mod command;
pub mod context;
pub mod curse;
pub mod death;
pub mod display;
pub mod effect;
pub mod entry;
pub mod equip_cmp;
pub mod event;
pub mod game;
pub mod help;
pub mod history;
pub mod init;
pub mod input;
pub mod keymap;
pub mod knowledge;
pub mod map;
pub mod menu;
pub mod mon_list;
pub mod mon_lore;
pub mod obj_list;
pub mod object;
pub mod options;
pub mod output;
pub mod player;
pub mod player_properties;
pub mod prefs;
pub mod score;
pub mod signals;
pub mod spell;
pub mod spoil;
pub mod store;
pub mod target;
pub mod term;
pub mod terminals;
pub mod types;
pub mod visuals;
pub mod wizard;
