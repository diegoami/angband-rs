//!
//! \file list-tvals.h
//! \brief List of object base types
//!
//!
//! The `TV` entries and their argument order match the C at the pin.
//! The index constants use the C consumer's prefix and any fixed offset.

/// Number of `TV` entries in `list-tvals.h`.
pub const TV_COUNT: usize = 36;

/// Invoke a macro on every C entry, in file order and with the same arguments.
#[macro_export]
macro_rules! list_tvals_entries {
    ($m:ident) => {
        $m!(NULL, "none");
        $m!(CHEST, "chest");
        $m!(SHOT, "shot");
        $m!(ARROW, "arrow");
        $m!(BOLT, "bolt");
        $m!(BOW, "bow");
        $m!(DIGGING, "digger");
        $m!(HAFTED, "hafted");
        $m!(POLEARM, "polearm");
        $m!(SWORD, "sword");
        $m!(BOOTS, "boots");
        $m!(GLOVES, "gloves");
        $m!(HELM, "helm");
        $m!(CROWN, "crown");
        $m!(SHIELD, "shield");
        $m!(CLOAK, "cloak");
        $m!(SOFT_ARMOR, "soft armor");
        $m!(HARD_ARMOR, "hard armor");
        $m!(DRAG_ARMOR, "dragon armor");
        $m!(LIGHT, "light");
        $m!(AMULET, "amulet");
        $m!(RING, "ring");
        $m!(STAFF, "staff");
        $m!(WAND, "wand");
        $m!(ROD, "rod");
        $m!(SCROLL, "scroll");
        $m!(POTION, "potion");
        $m!(FLASK, "flask");
        $m!(FOOD, "food");
        $m!(MUSHROOM, "mushroom");
        $m!(MAGIC_BOOK, "magic book");
        $m!(PRAYER_BOOK, "prayer book");
        $m!(NATURE_BOOK, "nature book");
        $m!(SHADOW_BOOK, "shadow book");
        $m!(OTHER_BOOK, "other book");
        $m!(GOLD, "gold");
    };
}

/// C `TV` value 0 from `list-tvals.h` (including any enum prefix).
pub const TV_NULL: i32 = 0;
/// C `TV` value 1 from `list-tvals.h` (including any enum prefix).
pub const TV_CHEST: i32 = 1;
/// C `TV` value 2 from `list-tvals.h` (including any enum prefix).
pub const TV_SHOT: i32 = 2;
/// C `TV` value 3 from `list-tvals.h` (including any enum prefix).
pub const TV_ARROW: i32 = 3;
/// C `TV` value 4 from `list-tvals.h` (including any enum prefix).
pub const TV_BOLT: i32 = 4;
/// C `TV` value 5 from `list-tvals.h` (including any enum prefix).
pub const TV_BOW: i32 = 5;
/// C `TV` value 6 from `list-tvals.h` (including any enum prefix).
pub const TV_DIGGING: i32 = 6;
/// C `TV` value 7 from `list-tvals.h` (including any enum prefix).
pub const TV_HAFTED: i32 = 7;
/// C `TV` value 8 from `list-tvals.h` (including any enum prefix).
pub const TV_POLEARM: i32 = 8;
/// C `TV` value 9 from `list-tvals.h` (including any enum prefix).
pub const TV_SWORD: i32 = 9;
/// C `TV` value 10 from `list-tvals.h` (including any enum prefix).
pub const TV_BOOTS: i32 = 10;
/// C `TV` value 11 from `list-tvals.h` (including any enum prefix).
pub const TV_GLOVES: i32 = 11;
/// C `TV` value 12 from `list-tvals.h` (including any enum prefix).
pub const TV_HELM: i32 = 12;
/// C `TV` value 13 from `list-tvals.h` (including any enum prefix).
pub const TV_CROWN: i32 = 13;
/// C `TV` value 14 from `list-tvals.h` (including any enum prefix).
pub const TV_SHIELD: i32 = 14;
/// C `TV` value 15 from `list-tvals.h` (including any enum prefix).
pub const TV_CLOAK: i32 = 15;
/// C `TV` value 16 from `list-tvals.h` (including any enum prefix).
pub const TV_SOFT_ARMOR: i32 = 16;
/// C `TV` value 17 from `list-tvals.h` (including any enum prefix).
pub const TV_HARD_ARMOR: i32 = 17;
/// C `TV` value 18 from `list-tvals.h` (including any enum prefix).
pub const TV_DRAG_ARMOR: i32 = 18;
/// C `TV` value 19 from `list-tvals.h` (including any enum prefix).
pub const TV_LIGHT: i32 = 19;
/// C `TV` value 20 from `list-tvals.h` (including any enum prefix).
pub const TV_AMULET: i32 = 20;
/// C `TV` value 21 from `list-tvals.h` (including any enum prefix).
pub const TV_RING: i32 = 21;
/// C `TV` value 22 from `list-tvals.h` (including any enum prefix).
pub const TV_STAFF: i32 = 22;
/// C `TV` value 23 from `list-tvals.h` (including any enum prefix).
pub const TV_WAND: i32 = 23;
/// C `TV` value 24 from `list-tvals.h` (including any enum prefix).
pub const TV_ROD: i32 = 24;
/// C `TV` value 25 from `list-tvals.h` (including any enum prefix).
pub const TV_SCROLL: i32 = 25;
/// C `TV` value 26 from `list-tvals.h` (including any enum prefix).
pub const TV_POTION: i32 = 26;
/// C `TV` value 27 from `list-tvals.h` (including any enum prefix).
pub const TV_FLASK: i32 = 27;
/// C `TV` value 28 from `list-tvals.h` (including any enum prefix).
pub const TV_FOOD: i32 = 28;
/// C `TV` value 29 from `list-tvals.h` (including any enum prefix).
pub const TV_MUSHROOM: i32 = 29;
/// C `TV` value 30 from `list-tvals.h` (including any enum prefix).
pub const TV_MAGIC_BOOK: i32 = 30;
/// C `TV` value 31 from `list-tvals.h` (including any enum prefix).
pub const TV_PRAYER_BOOK: i32 = 31;
/// C `TV` value 32 from `list-tvals.h` (including any enum prefix).
pub const TV_NATURE_BOOK: i32 = 32;
/// C `TV` value 33 from `list-tvals.h` (including any enum prefix).
pub const TV_SHADOW_BOOK: i32 = 33;
/// C `TV` value 34 from `list-tvals.h` (including any enum prefix).
pub const TV_OTHER_BOOK: i32 = 34;
/// C `TV` value 35 from `list-tvals.h` (including any enum prefix).
pub const TV_GOLD: i32 = 35;
pub const TV_MAX: i32 = 36;
