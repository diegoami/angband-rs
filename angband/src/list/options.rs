//!
//! \file list-options.h
//! \brief options
//!
//! Currently, if there are more than 21 of any option type, the later ones
//! will be ignored
//! Cheat options need to be followed by corresponding score options
//!
//!
//! The `OP` entries and their argument order match the C at the pin.
//! The index constants use the C consumer's prefix and any fixed offset.

/// Number of `OP` entries in `list-options.h`.
pub const OPT_COUNT: usize = 46;

/// Invoke a macro on every C entry, in file order and with the same arguments.
#[macro_export]
macro_rules! list_options_entries {
    ($m:ident) => {
        $m!(none, "", SPECIAL, false);
        $m!(
            rogue_like_commands,
            "Use the roguelike command keyset",
            INTERFACE,
            false
        );
        $m!(
            autoexplore_commands,
            "Use autoexplore commands",
            INTERFACE,
            false
        );
        $m!(use_sound, "Use sound", INTERFACE, false);
        $m!(
            show_damage,
            "Show damage player deals to monsters",
            INTERFACE,
            false
        );
        $m!(
            use_old_target,
            "Use old target by default",
            INTERFACE,
            false
        );
        $m!(pickup_always, "Always pickup items", INTERFACE, false);
        $m!(
            pickup_inven,
            "Always pickup items matching inventory",
            INTERFACE,
            true
        );
        $m!(
            show_flavors,
            "Show flavors in object descriptions",
            INTERFACE,
            false
        );
        $m!(show_target, "Highlight target with cursor", INTERFACE, true);
        $m!(
            highlight_player,
            "Highlight player with cursor between turns",
            INTERFACE,
            false
        );
        $m!(
            disturb_near,
            "Disturb whenever viewable monster moves",
            INTERFACE,
            true
        );
        $m!(solid_walls, "Show walls as solid blocks", INTERFACE, false);
        $m!(
            hybrid_walls,
            "Show walls with shaded background",
            INTERFACE,
            false
        );
        $m!(
            view_yellow_light,
            "Color: Illuminate torchlight in yellow",
            INTERFACE,
            false
        );
        $m!(
            animate_flicker,
            "Color: Shimmer multi-colored things",
            INTERFACE,
            false
        );
        $m!(center_player, "Center map continuously", INTERFACE, false);
        $m!(
            purple_uniques,
            "Color: Show unique monsters in purple",
            INTERFACE,
            false
        );
        $m!(
            auto_more,
            "Automatically clear '-more-' prompts",
            INTERFACE,
            false
        );
        $m!(
            hp_changes_color,
            "Color: Player color indicates % hit points",
            INTERFACE,
            true
        );
        $m!(
            mouse_movement,
            "Allow mouse clicks to move the player",
            INTERFACE,
            true
        );
        $m!(
            notify_recharge,
            "Notify on object recharge",
            INTERFACE,
            false
        );
        $m!(
            effective_speed,
            "Show effective speed as multiplier",
            INTERFACE,
            false
        );
        $m!(
            cheat_hear,
            "Cheat: Peek into monster creation",
            CHEAT,
            false
        );
        $m!(
            score_hear,
            "Score: Peek into monster creation",
            SCORE,
            false
        );
        $m!(
            cheat_room,
            "Cheat: Peek into dungeon creation",
            CHEAT,
            false
        );
        $m!(
            score_room,
            "Score: Peek into dungeon creation",
            SCORE,
            false
        );
        $m!(cheat_xtra, "Cheat: Peek into something else", CHEAT, false);
        $m!(score_xtra, "Score: Peek into something else", SCORE, false);
        $m!(
            cheat_live,
            "Cheat: Allow player to avoid death",
            CHEAT,
            false
        );
        $m!(
            score_live,
            "Score: Allow player to avoid death",
            SCORE,
            false
        );
        $m!(
            birth_randarts,
            "Generate a new, random artifact set",
            BIRTH,
            false
        );
        $m!(
            birth_connect_stairs,
            "Generate connected stairs",
            BIRTH,
            true
        );
        $m!(
            birth_force_descend,
            "Force player descent (never make up stairs)",
            BIRTH,
            false
        );
        $m!(
            birth_no_recall,
            "Word of Recall has no effect",
            BIRTH,
            false
        );
        $m!(
            birth_no_artifacts,
            "Restrict creation of artifacts",
            BIRTH,
            false
        );
        $m!(birth_stacking, "Stack objects on the floor", BIRTH, true);
        $m!(
            birth_lose_arts,
            "Lose artifacts when leaving level",
            BIRTH,
            false
        );
        $m!(birth_feelings, "Show level feelings", BIRTH, true);
        $m!(
            birth_no_selling,
            "Increase gold drops but disable selling",
            BIRTH,
            true
        );
        $m!(
            birth_start_kit,
            "Start with a kit of useful gear",
            BIRTH,
            true
        );
        $m!(
            birth_ai_learn,
            "Monsters learn from their mistakes",
            BIRTH,
            true
        );
        $m!(birth_know_runes, "Know all runes on birth", BIRTH, false);
        $m!(
            birth_know_flavors,
            "Know all flavors on birth",
            BIRTH,
            false
        );
        $m!(
            birth_levels_persist,
            "Persistent levels (experimental)",
            BIRTH,
            false
        );
        $m!(
            birth_percent_damage,
            "To-damage is a percentage of dice (experimental)",
            BIRTH,
            false
        );
    };
}

/// C `OPT` value 0 from `list-options.h` (including any enum prefix).
pub const OPT_NONE: i32 = 0;
/// C `OPT` value 1 from `list-options.h` (including any enum prefix).
pub const OPT_ROGUE_LIKE_COMMANDS: i32 = 1;
/// C `OPT` value 2 from `list-options.h` (including any enum prefix).
pub const OPT_AUTOEXPLORE_COMMANDS: i32 = 2;
/// C `OPT` value 3 from `list-options.h` (including any enum prefix).
pub const OPT_USE_SOUND: i32 = 3;
/// C `OPT` value 4 from `list-options.h` (including any enum prefix).
pub const OPT_SHOW_DAMAGE: i32 = 4;
/// C `OPT` value 5 from `list-options.h` (including any enum prefix).
pub const OPT_USE_OLD_TARGET: i32 = 5;
/// C `OPT` value 6 from `list-options.h` (including any enum prefix).
pub const OPT_PICKUP_ALWAYS: i32 = 6;
/// C `OPT` value 7 from `list-options.h` (including any enum prefix).
pub const OPT_PICKUP_INVEN: i32 = 7;
/// C `OPT` value 8 from `list-options.h` (including any enum prefix).
pub const OPT_SHOW_FLAVORS: i32 = 8;
/// C `OPT` value 9 from `list-options.h` (including any enum prefix).
pub const OPT_SHOW_TARGET: i32 = 9;
/// C `OPT` value 10 from `list-options.h` (including any enum prefix).
pub const OPT_HIGHLIGHT_PLAYER: i32 = 10;
/// C `OPT` value 11 from `list-options.h` (including any enum prefix).
pub const OPT_DISTURB_NEAR: i32 = 11;
/// C `OPT` value 12 from `list-options.h` (including any enum prefix).
pub const OPT_SOLID_WALLS: i32 = 12;
/// C `OPT` value 13 from `list-options.h` (including any enum prefix).
pub const OPT_HYBRID_WALLS: i32 = 13;
/// C `OPT` value 14 from `list-options.h` (including any enum prefix).
pub const OPT_VIEW_YELLOW_LIGHT: i32 = 14;
/// C `OPT` value 15 from `list-options.h` (including any enum prefix).
pub const OPT_ANIMATE_FLICKER: i32 = 15;
/// C `OPT` value 16 from `list-options.h` (including any enum prefix).
pub const OPT_CENTER_PLAYER: i32 = 16;
/// C `OPT` value 17 from `list-options.h` (including any enum prefix).
pub const OPT_PURPLE_UNIQUES: i32 = 17;
/// C `OPT` value 18 from `list-options.h` (including any enum prefix).
pub const OPT_AUTO_MORE: i32 = 18;
/// C `OPT` value 19 from `list-options.h` (including any enum prefix).
pub const OPT_HP_CHANGES_COLOR: i32 = 19;
/// C `OPT` value 20 from `list-options.h` (including any enum prefix).
pub const OPT_MOUSE_MOVEMENT: i32 = 20;
/// C `OPT` value 21 from `list-options.h` (including any enum prefix).
pub const OPT_NOTIFY_RECHARGE: i32 = 21;
/// C `OPT` value 22 from `list-options.h` (including any enum prefix).
pub const OPT_EFFECTIVE_SPEED: i32 = 22;
/// C `OPT` value 23 from `list-options.h` (including any enum prefix).
pub const OPT_CHEAT_HEAR: i32 = 23;
/// C `OPT` value 24 from `list-options.h` (including any enum prefix).
pub const OPT_SCORE_HEAR: i32 = 24;
/// C `OPT` value 25 from `list-options.h` (including any enum prefix).
pub const OPT_CHEAT_ROOM: i32 = 25;
/// C `OPT` value 26 from `list-options.h` (including any enum prefix).
pub const OPT_SCORE_ROOM: i32 = 26;
/// C `OPT` value 27 from `list-options.h` (including any enum prefix).
pub const OPT_CHEAT_XTRA: i32 = 27;
/// C `OPT` value 28 from `list-options.h` (including any enum prefix).
pub const OPT_SCORE_XTRA: i32 = 28;
/// C `OPT` value 29 from `list-options.h` (including any enum prefix).
pub const OPT_CHEAT_LIVE: i32 = 29;
/// C `OPT` value 30 from `list-options.h` (including any enum prefix).
pub const OPT_SCORE_LIVE: i32 = 30;
/// C `OPT` value 31 from `list-options.h` (including any enum prefix).
pub const OPT_BIRTH_RANDARTS: i32 = 31;
/// C `OPT` value 32 from `list-options.h` (including any enum prefix).
pub const OPT_BIRTH_CONNECT_STAIRS: i32 = 32;
/// C `OPT` value 33 from `list-options.h` (including any enum prefix).
pub const OPT_BIRTH_FORCE_DESCEND: i32 = 33;
/// C `OPT` value 34 from `list-options.h` (including any enum prefix).
pub const OPT_BIRTH_NO_RECALL: i32 = 34;
/// C `OPT` value 35 from `list-options.h` (including any enum prefix).
pub const OPT_BIRTH_NO_ARTIFACTS: i32 = 35;
/// C `OPT` value 36 from `list-options.h` (including any enum prefix).
pub const OPT_BIRTH_STACKING: i32 = 36;
/// C `OPT` value 37 from `list-options.h` (including any enum prefix).
pub const OPT_BIRTH_LOSE_ARTS: i32 = 37;
/// C `OPT` value 38 from `list-options.h` (including any enum prefix).
pub const OPT_BIRTH_FEELINGS: i32 = 38;
/// C `OPT` value 39 from `list-options.h` (including any enum prefix).
pub const OPT_BIRTH_NO_SELLING: i32 = 39;
/// C `OPT` value 40 from `list-options.h` (including any enum prefix).
pub const OPT_BIRTH_START_KIT: i32 = 40;
/// C `OPT` value 41 from `list-options.h` (including any enum prefix).
pub const OPT_BIRTH_AI_LEARN: i32 = 41;
/// C `OPT` value 42 from `list-options.h` (including any enum prefix).
pub const OPT_BIRTH_KNOW_RUNES: i32 = 42;
/// C `OPT` value 43 from `list-options.h` (including any enum prefix).
pub const OPT_BIRTH_KNOW_FLAVORS: i32 = 43;
/// C `OPT` value 44 from `list-options.h` (including any enum prefix).
pub const OPT_BIRTH_LEVELS_PERSIST: i32 = 44;
/// C `OPT` value 45 from `list-options.h` (including any enum prefix).
pub const OPT_BIRTH_PERCENT_DAMAGE: i32 = 45;
pub const OPT_MAX: i32 = 46;
