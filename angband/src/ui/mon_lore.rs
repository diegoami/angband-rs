#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

/// Frontend visuals used by monster recall.
#[derive(Clone, Copy)]
pub struct LoreVisuals<'a> {
    /// Alternate glyphs indexed by monster race.
    pub monsters: &'a [crate::ui::prefs::VisualGlyph],
    pub tile_width: u8,
    pub tile_height: u8,
}

impl Default for LoreVisuals<'_> {
    fn default() -> Self {
        Self {
            monsters: &[],
            tile_width: 1,
            tile_height: 1,
        }
    }
}

/// Place a monster recall title into a textblock.
///
/// If graphics are turned on, this appends the title with the appropriate tile.
/// Note: if the title is the only thing in the textblock, make sure to append a
/// newline so that the textui stuff works properly.
///
/// \param tb is the textblock we are placing the title into.
/// \param race is the monster race we are describing.
/// Port of `src/ui-mon-lore.c:lore_title:38-76`.
pub fn lore_title(
    player: &crate::player::types::Player,
    visuals: LoreVisuals<'_>,
    tb: Option<&mut crate::base::textblock::Textblock>,
    race: Option<&crate::mon::types::MonsterRace>,
) {
    use crate::base::bitflag::flag_has;
    use crate::base::color::COLOUR_VIOLET;
    use crate::base::textblock::{textblock_append, textblock_append_pict};
    use crate::base::util::TextHooks;
    use crate::list::mon_race_flags::RF_UNIQUE;
    use crate::list::options::OPT_PURPLE_UNIQUES;
    use crate::types::misc::RF_SIZE;
    use crate::types::state::VariadicArg;
    use crate::ui::prefs::VisualGlyph;

    let (Some(tb), Some(race)) = (tb, race) else {
        return;
    };
    let hooks = TextHooks::default();
    let mut standard = VisualGlyph {
        attr: race.d_attr,
        ch: race.d_char,
    };
    let mut optional = visuals
        .monsters
        .get(race.ridx as usize)
        .copied()
        .unwrap_or(standard);
    if !flag_has(&race.flags, RF_SIZE, RF_UNIQUE) {
        textblock_append(tb, &hooks, c"The ", &[]);
    } else if player.opts.opt[OPT_PURPLE_UNIQUES as usize] {
        standard.attr = COLOUR_VIOLET;
        if optional.attr & 0x80 == 0 {
            optional.attr = COLOUR_VIOLET;
        }
    }

    let name = race.name.as_deref().unwrap_or(c"");
    textblock_append(tb, &hooks, c"%s", &[VariadicArg::Text(name.into())]);
    let append_glyph = |tb: &mut _, glyph: VisualGlyph| {
        textblock_append(tb, &hooks, c" ('", &[]);
        textblock_append_pict(tb, glyph.attr, glyph.ch);
        textblock_append(tb, &hooks, c"')", &[]);
    };
    append_glyph(tb, standard);
    if optional != standard && visuals.tile_width == 1 && visuals.tile_height == 1 {
        append_glyph(tb, optional);
    }
}

// BEGIN GENERATED SIGNATURE STUBS

/// Place a full monster recall description (with title) into a textblock, with
/// or without spoilers.
///
/// \param tb is the textblock we are placing the description into.
/// \param race is the monster race we are describing.
/// \param original_lore is the known information about the monster race.
/// \param spoilers indicates what information is used; `true` will display full
/// information without subjective information and monster flavor,
/// while `false` only shows what the player knows.
/// Rust ownership signature.
/// Port of `src/ui-mon-lore.c:lore_description:89-151`.
pub fn lore_description(
    game_data: &crate::types::state::GameData,
    game_state: &mut crate::types::state::GameState,
    player: &crate::player::types::Player,
    rng: &mut crate::types::state::Rng,
    visuals: LoreVisuals<'_>,
    tb: Option<&mut crate::base::textblock::Textblock>,
    race: Option<&crate::mon::types::MonsterRace>,
    original_lore: Option<&crate::mon::types::MonsterLore>,
    spoilers: bool,
) {
    todo!()
}
/// Display monster recall modally and wait for a keypress.
///
/// This is intended to be called when the main window is active (hence the
/// message flushing).
///
/// \param race is the monster race we are describing.
/// \param lore is the known information about the monster race.
/// Port of `src/ui-mon-lore.c:lore_show_interactive:162-174`.
pub fn lore_show_interactive(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    target: &mut crate::types::target::Target,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    ui: &mut dyn crate::types::state::Ui,
    race: Option<&crate::mon::types::MonsterRace>,
    lore: Option<&crate::mon::types::MonsterLore>,
) {
    todo!()
}
/// Display monster recall statically.
///
/// This is intended to be called in a subwindow, since it clears the entire
/// window before drawing, and has no interactivity.
///
/// \param race is the monster race we are describing.
/// \param lore is the known information about the monster race.
/// Port of `src/ui-mon-lore.c:lore_show_subwindow:185-200`.
pub fn lore_show_subwindow(
    game_data: &mut crate::types::state::GameData,
    player: &mut crate::player::types::Player,
    chunk: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    stores: &mut crate::types::state::Stores,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    terminals: &mut crate::types::state::Terminals,
    race: Option<&crate::mon::types::MonsterRace>,
    lore: Option<&crate::mon::types::MonsterLore>,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
