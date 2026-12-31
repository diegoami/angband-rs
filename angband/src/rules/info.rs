#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::color::{COLOUR_L_GREEN, COLOUR_WHITE};
use crate::base::dice::{dice_random_value_with, Dice};
use crate::base::form::strnfmt;
use crate::base::rand::{damroll, randcalc, randcalc_varies};
use crate::base::textblock::{
    textblock_append, textblock_append_pict, textblock_append_textblock, textblock_new, Textblock,
};
use crate::base::util::{my_strcat, TextHooks};
use crate::data::player_timed::{TMD_FAIL_FLAG_OBJECT, TMD_FAIL_FLAG_RESIST, TMD_FAIL_FLAG_VULN};
use crate::list::effects::*;
use crate::list::object_flags::{OF_NONE, OF_NO_TELEPORT};
use crate::mon::summon::summon_desc;
use crate::obj::properties::lookup_obj_property;
use crate::obj::types::{Effect, OBJ_PROPERTY_STAT};
use crate::player::types::{Player, TimedEffectData, TimedFailure, TimedFailureId};
use crate::rules::effects::{
    effect_definition, effect_desc, EffectChainSource, EffectFormat, EffectRuntime, EffectStore,
};
use crate::types::misc::{Aspect, EffectId, RandomValue};
use crate::types::projection::Projection;
use crate::types::state::{GameData, Rng, VariadicArg};
use std::ffi::{CStr, CString};

/// Kind of a property summarized from an effect chain,
/// from `effects-info.h:effect_object_property_kind:40-51`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectObjectPropertyKind {
    ObjectFlagExact,
    ObjectFlag,
    Resist,
    CureFlag,
    CureResist,
    ConflictFlag,
    ConflictResist,
    ConflictVuln,
    Brand,
    Slay,
}

/// One entry of the ordered property summary, stored in the result vector.
/// The C list node is `effects-info.h:effect_object_property:53-71`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EffectPropertySummary {
    pub idx: i32,
    pub reslevel_min: i32,
    pub reslevel_max: i32,
    pub kind: EffectObjectPropertyKind,
}

// Description queries have a player but do not have a combat target. The
// context-free property query is used when generating artifacts at birth,
// where the starting player level is one (src/player-birth.c:993,1286).
fn effect_value(dice: &Dice, data: &GameData, player: Option<&Player>) -> Option<RandomValue> {
    let mut resolved = true;
    let value = dice_random_value_with(dice, |name| match name.to_bytes() {
        b"PLAYER_LEVEL" => player.map_or(1, |player| i32::from(player.lev)),
        b"MAX_SIGHT" => i32::from(data.constants.max_sight),
        b"DUNGEON_LEVEL" => player.map_or(0, |player| i32::from(player.depth)),
        b"PLAYER_HP" if player.is_some() => i32::from(player.unwrap().chp),
        b"SPELL_POWER" | b"MONSTER_PERCENT_HP_GONE" => 0,
        _ => {
            resolved = false;
            0
        }
    });
    resolved.then_some(value)
}

fn timed_failures<'a>(
    data: &'a GameData,
    timed: &TimedEffectData,
) -> impl Iterator<Item = &'a TimedFailure> {
    let get = |id: TimedFailureId| data.timed_effects.failures.get(id.0);
    std::iter::successors(timed.fail.and_then(get), move |failure| {
        failure.next.and_then(get)
    })
}

// src/effects-info.c:add_to_summaries:847-859.
fn add_to_summaries(
    summaries: &mut Vec<EffectPropertySummary>,
    idx: i32,
    reslevel_min: i32,
    reslevel_max: i32,
    kind: EffectObjectPropertyKind,
) {
    summaries.push(EffectPropertySummary {
        idx,
        reslevel_min,
        reslevel_max,
        kind,
    });
}

// src/effects-info.c:summarize_cure:868-885.
fn summarize_cure(
    data: &GameData,
    timed: &TimedEffectData,
    summaries: &mut Vec<EffectPropertySummary>,
    unsummarized: &mut i32,
) {
    use EffectObjectPropertyKind::*;
    for failure in timed_failures(data, timed) {
        match failure.code {
            TMD_FAIL_FLAG_OBJECT => add_to_summaries(summaries, failure.idx, 0, 0, CureFlag),
            TMD_FAIL_FLAG_RESIST => add_to_summaries(summaries, failure.idx, -1, 0, CureResist),
            _ => *unsummarized += 1,
        }
    }
}

fn summarize_timed_increase(
    data: &GameData,
    timed: &TimedEffectData,
    summaries: &mut Vec<EffectPropertySummary>,
) {
    use EffectObjectPropertyKind::*;
    if timed.oflag_dup != OF_NONE {
        let kind = if timed.oflag_syn {
            ObjectFlagExact
        } else {
            ObjectFlag
        };
        add_to_summaries(summaries, timed.oflag_dup, 0, 0, kind);
    }

    if timed.temp_resist >= 0 {
        let (mut min, mut max) = (-1, 1);
        for failure in
            timed_failures(data, timed).filter(|failure| failure.idx == timed.temp_resist)
        {
            match failure.code {
                TMD_FAIL_FLAG_RESIST => max = 0,
                TMD_FAIL_FLAG_VULN => min = 0,
                _ => (),
            }
        }
        add_to_summaries(summaries, timed.temp_resist, min, max, Resist);
    }

    for failure in timed_failures(data, timed) {
        let (min, max, kind) = match failure.code {
            TMD_FAIL_FLAG_OBJECT => (0, 0, ConflictFlag),
            TMD_FAIL_FLAG_RESIST if failure.idx != timed.temp_resist => (-1, 0, ConflictResist),
            TMD_FAIL_FLAG_VULN if failure.idx != timed.temp_resist => (0, 3, ConflictVuln),
            _ => continue,
        };
        add_to_summaries(summaries, failure.idx, min, max, kind);
    }

    if timed.temp_brand >= 0 {
        add_to_summaries(summaries, timed.temp_brand, 0, 0, Brand);
    }
    if timed.temp_slay >= 0 {
        add_to_summaries(summaries, timed.temp_slay, 0, 0, Slay);
    }
}

/// Summarize the object properties matched by effect-chain operations.
/// Port of `src/effects-info.c:effect_summarize_properties:898-1087`.
pub fn effect_summarize_properties(
    game_data: &GameData,
    rng: &mut Rng,
    store: &EffectStore,
    ef: Option<EffectId>,
    unsummarized_count: Option<&mut i32>,
) -> Vec<EffectPropertySummary> {
    let mut summaries = Vec::new();
    let mut unsummarized = 0;
    let mut remembered_dice = None;
    let mut next = ef;
    while let Some(effect) = next.and_then(|id| store.effect(id)) {
        next = effect.next;
        let index = i32::from(effect.index);
        match index {
            EF_RANDOM | EF_SELECT => (),
            EF_SET_VALUE => remembered_dice = effect.dice,
            EF_CLEAR_VALUE => remembered_dice = None,
            EF_CURE | EF_TIMED_SET | EF_TIMED_INC | EF_TIMED_INC_NO_RES | EF_TIMED_DEC => {
                let Some(timed) = game_data.timed_effects.records.get(effect.subtype as usize)
                else {
                    continue;
                };
                if index == EF_CURE {
                    summarize_cure(game_data, timed, &mut summaries, &mut unsummarized);
                    continue;
                }
                let value = match remembered_dice
                    .or(effect.dice)
                    .and_then(|id| store.dice(id))
                {
                    Some(dice) => effect_value(dice, game_data, None),
                    None => Some(RandomValue::default()),
                };
                let Some(value) = value else {
                    unsummarized += 1;
                    continue;
                };
                let maximum = randcalc(rng, value, 0, Aspect::MAXIMISE);
                match index {
                    EF_TIMED_SET if maximum <= 0 => {
                        summarize_cure(game_data, timed, &mut summaries, &mut unsummarized);
                    }
                    EF_TIMED_DEC if maximum > 0 => {
                        summarize_cure(game_data, timed, &mut summaries, &mut unsummarized);
                    }
                    EF_TIMED_SET | EF_TIMED_INC | EF_TIMED_INC_NO_RES if maximum > 0 => {
                        let before = summaries.len();
                        summarize_timed_increase(game_data, timed, &mut summaries);
                        unsummarized += i32::from(summaries.len() == before);
                    }
                    _ => (),
                }
            }
            EF_TELEPORT | EF_TELEPORT_TO | EF_TELEPORT_LEVEL => add_to_summaries(
                &mut summaries,
                OF_NO_TELEPORT,
                0,
                0,
                EffectObjectPropertyKind::ConflictFlag,
            ),
            _ => unsummarized += 1,
        }
    }
    if let Some(count) = unsummarized_count {
        *count = unsummarized;
    }
    // C prepends each entry to the list.
    summaries.reverse();
    summaries
}

fn text_arg(text: &CStr) -> VariadicArg {
    VariadicArg::Text(text.to_owned())
}

fn formatted_arg(text: String) -> VariadicArg {
    VariadicArg::Text(CString::new(text).expect("formatted text has no NUL"))
}

fn number_arg(number: i32) -> VariadicArg {
    VariadicArg::Signed(i64::from(number))
}

fn format_template<const N: usize>(template: &CStr, arguments: &[VariadicArg]) -> [u8; N] {
    let mut buffer = [0; N];
    strnfmt(&mut buffer, N, Some(template), arguments);
    buffer
}

// src/effects-info.c:format_dice_string:51-73.
fn format_dice_string(value: RandomValue, multiplier: i32) -> VariadicArg {
    let RandomValue {
        base, dice, sides, ..
    } = value;
    let scaled_base = base.wrapping_mul(multiplier);
    let mut text = match (base != 0, dice != 0, multiplier == 1) {
        (_, false, _) => scaled_base.to_string(),
        (true, true, true) => format!("{base}+{dice}d{sides}"),
        (false, true, true) => format!("{dice}d{sides}"),
        (true, true, false) => format!("{scaled_base}+{multiplier}*({dice}d{sides})"),
        (false, true, false) => format!("{multiplier}*({dice}d{sides})"),
    };
    text.truncate(text.len().min(19));
    formatted_arg(text)
}

// src/effects-info.c:append_damage:81-95.
fn append_damage(buffer: &mut [u8], rng: &mut Rng, value: RandomValue, boost: i32) {
    if boost != 0 {
        let suffix = format_template::<64>(
            c", which your device skill increases by %d%%",
            &[number_arg(boost)],
        );
        my_strcat(buffer, buffer_text(&suffix), buffer.len());
    }

    if randcalc_varies(rng, value) || boost > 0 {
        let tenths =
            (100_i32.wrapping_add(boost)).wrapping_mul(randcalc(rng, value, 0, Aspect::AVERAGE))
                / 10;
        let suffix = format_template::<64>(
            c" for an average of %d.%d damage",
            &[number_arg(tenths / 10), number_arg(tenths % 10)],
        );
        my_strcat(buffer, buffer_text(&suffix), buffer.len());
    }
}

fn buffer_text(buffer: &[u8]) -> &CStr {
    CStr::from_bytes_until_nul(buffer).expect("formatter terminates the buffer")
}

// src/effects-info.c:copy_to_textblock_with_coloring:98-109.
fn copy_to_textblock_with_coloring(block: &mut Textblock, text: &CStr) {
    for ch in text.to_string_lossy().chars() {
        let color = if ch.is_ascii_digit() {
            COLOUR_L_GREEN
        } else {
            COLOUR_WHITE
        };
        textblock_append_pict(block, color, ch as i32);
    }
}

fn append_text(block: &mut Textblock, hooks: &TextHooks, text: &CStr) {
    textblock_append(block, hooks, c"%s", &[text_arg(text)]);
}

struct EffectDescription<'a> {
    data: &'a GameData,
    player: &'a Player,
    rng: &'a mut Rng,
    store: &'a EffectStore,
    hooks: TextHooks,
    boost: i32,
}

impl EffectDescription<'_> {
    fn describe_one(&mut self, effect: &Effect, value: RandomValue) -> Option<[u8; 250]> {
        use EffectFormat::*;

        let definition = effect_definition(effect)?;
        let projection = |description: fn(&Projection) -> Option<&CStr>| {
            let record = self.data.projections.get(effect.subtype as usize)?;
            Some(text_arg(description(record).unwrap_or(c"")))
        };
        let player_projection = || projection(|p| p.player_desc.as_deref());
        let ordinary_projection = || projection(|p| p.desc.as_deref());
        let timed = || {
            Some(text_arg(
                self.data
                    .timed_effects
                    .records
                    .get(effect.subtype as usize)?
                    .desc
                    .as_deref()
                    .unwrap_or(c""),
            ))
        };
        let dice = format_dice_string(value, 1);
        let radius = number_arg(effect.radius);
        let arguments = match definition.format {
            EFINFO_NONE => {
                return Some(format_template(c"%s", &[text_arg(definition.description)]))
            }
            EFINFO_DICE => vec![dice],
            EFINFO_HEAL => {
                let minimum = if value.m_bonus != 0 {
                    formatted_arg(format!(" (or {}%, whichever is greater)", value.m_bonus))
                } else {
                    text_arg(c"")
                };
                vec![dice, minimum]
            }
            EFINFO_CONST => vec![number_arg(value.base / 2)],
            EFINFO_FOOD => {
                let label = match effect.subtype {
                    0 => c"feeds you",
                    1 => c"uses enough food value",
                    _ => c"leaves you nourished",
                };
                vec![
                    text_arg(label),
                    format_dice_string(value, i32::from(self.data.constants.food_value)),
                    dice,
                ]
            }
            EFINFO_CURE => vec![timed()?],
            EFINFO_TIMED => vec![timed()?, dice],
            EFINFO_STAT => {
                let property =
                    lookup_obj_property(self.data, OBJ_PROPERTY_STAT as i32, effect.subtype)?;
                vec![text_arg(property.name.as_deref().unwrap_or(c""))]
            }
            EFINFO_SEEN | EFINFO_BOLT | EFINFO_TOUCH => vec![ordinary_projection()?],
            EFINFO_SUMM => vec![text_arg(
                summon_desc(self.data, effect.subtype).unwrap_or(c""),
            )],
            EFINFO_TELE => {
                let target = if effect.subtype == 0 {
                    c"you"
                } else {
                    c"a monster"
                };
                let distance = if value.m_bonus != 0 {
                    text_arg(c"a level-dependent distance")
                } else {
                    formatted_arg(format!("{} grids", value.base))
                };
                vec![text_arg(target), distance]
            }
            EFINFO_QUAKE => vec![radius],
            EFINFO_BALL => vec![player_projection()?, radius, dice],
            EFINFO_SPOT => {
                let inner = if effect.other != 0 {
                    effect.other
                } else {
                    effect.radius
                };
                vec![player_projection()?, radius, number_arg(inner), dice]
            }
            EFINFO_BREATH => vec![player_projection()?, number_arg(effect.other), dice],
            EFINFO_SHORT => {
                let level = i32::from(self.player.lev);
                let reach = effect.radius + level.checked_div(effect.other).unwrap_or(0);
                vec![player_projection()?, number_arg(reach), dice]
            }
            EFINFO_LASH => vec![
                projection(|p| p.lash_desc.as_deref())?,
                number_arg(effect.subtype),
            ],
            EFINFO_BOLTD => vec![ordinary_projection()?, dice],
        };

        let mut buffer = format_template(definition.description, &arguments);
        if matches!(
            definition.format,
            EFINFO_BALL | EFINFO_SPOT | EFINFO_BREATH | EFINFO_BOLTD
        ) {
            let boost = if i32::from(effect.index) == EF_BREATH {
                0
            } else {
                self.boost
            };
            append_damage(&mut buffer, self.rng, value, boost);
        }
        Some(buffer)
    }

    fn dice_value(&self, effect: &Effect) -> Option<RandomValue> {
        let dice = self.store.dice(effect.dice?)?;
        effect_value(dice, self.data, Some(self.player))
    }

    // src/effects-info.c:create_nested_effect_description:122-303.
    fn create_nested_effect_description(
        &mut self,
        mut next: Option<EffectId>,
        count: i32,
        prefix: Option<&CStr>,
        type_prefix: Option<&CStr>,
    ) -> (Option<Textblock>, Option<EffectId>) {
        let mut choices = Vec::new();
        for _ in 0..count {
            let Some((id, effect)) = next.and_then(|id| Some((id, self.store.effect(id)?))) else {
                next = None;
                break;
            };
            next = effect.next;
            if effect_definition(effect).is_some()
                && !matches!(i32::from(effect.index), EF_RANDOM | EF_SELECT)
            {
                choices.push((id, effect));
            }
        }

        let Some(&(_, first)) = choices.first() else {
            return (None, next);
        };

        if let Some(block) = self.describe_breath_choices(&choices, first, prefix, type_prefix) {
            return (Some(block), next);
        }

        let mut block = None::<Textblock>;
        let mut remaining = choices.len();
        let mut added = 0;
        for (id, _) in choices {
            let current_type_prefix = if added == 0 { type_prefix } else { None };
            let Some(choice) = self.describe(Some(id), current_type_prefix, true) else {
                remaining -= 1;
                continue;
            };
            if let Some(block) = &mut block {
                append_text(
                    block,
                    &self.hooks,
                    if added == remaining - 1 {
                        c" or "
                    } else {
                        c", "
                    },
                );
                textblock_append_textblock(block, &choice);
            } else if let Some(prefix) = prefix {
                let mut start = textblock_new();
                append_text(&mut start, &self.hooks, prefix);
                textblock_append_textblock(&mut start, &choice);
                block = Some(start);
            } else {
                block = Some(choice);
            }
            added += 1;
        }
        (block, next)
    }

    fn describe_breath_choices(
        &mut self,
        choices: &[(EffectId, &Effect)],
        first: &Effect,
        prefix: Option<&CStr>,
        type_prefix: Option<&CStr>,
    ) -> Option<Textblock> {
        let definition = effect_definition(first)?;
        if definition.format != EffectFormat::EFINFO_BREATH {
            return None;
        }
        let dice = if first.dice.is_some() {
            Some(self.dice_value(first)?)
        } else {
            None
        };
        let mut elements = [0; 120];
        let count = choices.len();
        for (index, &(_, effect)) in choices.iter().enumerate() {
            if effect.index != first.index
                || effect.other != first.other
                || effect.dice.is_some() != dice.is_some()
                || self.dice_value(effect) != dice
            {
                return None;
            }
            let projection = self
                .data
                .projections
                .get(effect.subtype as usize)?
                .player_desc
                .as_deref()?;
            if index != 0 {
                let separator = if index < count - 1 {
                    c", "
                } else if count > 2 {
                    c", or "
                } else {
                    c" or "
                };
                my_strcat(&mut elements, separator, 120);
            }
            my_strcat(&mut elements, projection, 120);
        }
        let value = dice.unwrap_or_default();
        let mut description = format_template::<200>(
            definition.description,
            &[
                text_arg(buffer_text(&elements)),
                number_arg(first.other),
                format_dice_string(value, 1),
            ],
        );
        let boost = if i32::from(first.index) == EF_BREATH {
            0
        } else {
            self.boost
        };
        append_damage(&mut description, self.rng, value, boost);

        let mut block = textblock_new();
        for text in [prefix, type_prefix].into_iter().flatten() {
            append_text(&mut block, &self.hooks, text);
        }
        copy_to_textblock_with_coloring(&mut block, buffer_text(&description));
        Some(block)
    }

    fn describe(
        &mut self,
        mut next: Option<EffectId>,
        prefix: Option<&CStr>,
        only_first: bool,
    ) -> Option<Textblock> {
        let mut block = None::<Textblock>;
        let mut value = RandomValue::default();
        let mut value_set = false;
        while let Some(effect) = next.and_then(|id| self.store.effect(id)) {
            next = effect.next;
            let index = i32::from(effect.index);
            if index == EF_CLEAR_VALUE {
                value_set = false;
                continue;
            }

            let mut roll = 0;
            if !value_set || index == EF_SET_VALUE {
                if let Some(dice) = effect.dice.and_then(|id| self.store.dice(id)) {
                    let Some(resolved) = effect_value(dice, self.data, Some(self.player)) else {
                        if index == EF_SET_VALUE {
                            value_set = false;
                        } else if only_first {
                            return block;
                        }
                        continue;
                    };
                    value = resolved;
                    roll = value
                        .base
                        .wrapping_add(damroll(self.rng, value.dice, value.sides));
                }
            }
            if index == EF_SET_VALUE {
                value_set = true;
                continue;
            }

            let part = if matches!(index, EF_RANDOM | EF_SELECT) {
                let (part, after) = self.create_nested_effect_description(
                    next,
                    roll,
                    if block.is_none() { prefix } else { None },
                    if index == EF_RANDOM {
                        effect_desc(Some(effect))
                    } else {
                        None
                    },
                );
                next = after;
                part
            } else {
                self.describe_one(effect, value).and_then(|description| {
                    let description = buffer_text(&description);
                    if description.is_empty() {
                        return None;
                    }
                    let mut part = textblock_new();
                    if let Some(prefix) = prefix.filter(|_| block.is_none()) {
                        append_text(&mut part, &self.hooks, prefix);
                    }
                    copy_to_textblock_with_coloring(&mut part, description);
                    Some(part)
                })
            };

            if only_first {
                next = None;
            }
            if let Some(part) = part {
                if let Some(block) = &mut block {
                    append_text(
                        block,
                        &self.hooks,
                        if next.is_some() { c", " } else { c" and " },
                    );
                    textblock_append_textblock(block, &part);
                } else {
                    block = Some(part);
                }
            }
        }
        block
    }
}

/// Render description templates for the requested part of a loaded effect chain.
/// Port of `src/effects-info.c:effect_describe:319-572`.
pub fn effect_describe(
    game_data: &GameData,
    player: &Player,
    rng: &mut Rng,
    store: &EffectStore,
    e: Option<EffectId>,
    prefix: Option<&CStr>,
    dev_skill_boost: i32,
    only_first: bool,
) -> Option<Textblock> {
    EffectDescription {
        data: game_data,
        player,
        rng,
        store,
        hooks: TextHooks::default(),
        boost: dev_skill_boost,
    }
    .describe(e, prefix, only_first)
}

// BEGIN GENERATED SIGNATURE STUBS

/// Fills a buffer with a short description, suitable for use a menu entry, of
/// an effect.
/// \param buf is the buffer to fill.
/// \param max is the maximum number of characters the buffer can hold.
/// \param e is the effect to describe.
/// \return the number of characters written to the buffer; will be zero if
/// the effect is invalid
/// Port of `src/effects-info.c:effect_get_menu_name:583-715`.
pub fn effect_get_menu_name(
    game_data: &crate::types::state::GameData,
    rng: &mut crate::types::state::Rng,
    messages: &mut crate::types::state::Messages,
    event_bus: &mut crate::types::state::EventBus,
    game_state: &mut crate::types::state::GameState,
    buf: &mut [u8],
    max: usize,
    e: Option<&crate::obj::types::Effect>,
) -> usize {
    todo!()
}
/// Returns a pointer to the next effect in the effect stack, skipping over
/// all the sub-effects from random or select effects
/// Rust ownership signature.
/// Port of `src/effects-info.c:effect_next:721-735`.
pub fn effect_next(
    runtime: &mut EffectRuntime<'_, '_>,
    chain: &EffectChainSource<'_>,
    current: Option<EffectId>,
) -> Option<EffectId> {
    use crate::base::dice::dice_random_value_with;
    use crate::base::rand::randcalc;
    use crate::list::effects::{EF_RANDOM, EF_SELECT};
    use crate::rules::effects::live_effect_value_base;
    use crate::types::misc::Aspect;

    let id = current?;
    let (index, next, dice) = {
        let store = match chain {
            EffectChainSource::Loaded(table) => table(runtime.context.data),
            EffectChainSource::Standalone(store) => store,
        };
        let effect = store.effect(id)?;
        let dice = effect.dice.and_then(|dice_id| store.dice(dice_id)).cloned();
        (i32::from(effect.index), effect.next, dice)
    };

    if index == EF_RANDOM || index == EF_SELECT {
        let num_subeffects = match dice {
            Some(dice) => {
                let rv = dice_random_value_with(&dice, |name| {
                    live_effect_value_base(runtime.context, runtime.target, None, name).unwrap_or(0)
                });
                randcalc(runtime.context.rng, rv, 0, Aspect::AVERAGE).max(0)
            }
            None => 0,
        };

        // Skip all the sub-effects, plus one to advance beyond current (`effects-info.c:727-730`).
        let store = match chain {
            EffectChainSource::Loaded(table) => table(runtime.context.data),
            EffectChainSource::Standalone(store) => store,
        };
        let mut cursor = Some(id);
        for _ in 0..num_subeffects.saturating_add(1) {
            let Some(cur_id) = cursor else {
                break;
            };
            cursor = store.effect(cur_id).and_then(|e| e.next);
        }
        cursor
    } else {
        next
    }
}
/// Checks if the effect deals damage, by checking the effect's info string.
/// Random or select effects are considered to deal damage if any sub-effect
/// deals damage.
/// Port of `src/effects-info.c:effect_damages:742-763`.
pub fn effect_damages(
    rng: &mut crate::types::state::Rng,
    effect: Option<&crate::obj::types::Effect>,
) -> bool {
    todo!()
}
/// Calculates the average damage of the effect. Random effects and select
/// effects return an average of all sub-effect averages.
///
/// \param effect is the effect to evaluate.
/// \param shared_dice is the dice set by a prior SET_VALUE effect.  Use
/// NULL if there wasn't a prior SET_VALUE effect to set the dice.
/// Port of `src/effects-info.c:effect_avg_damage:773-797`.
pub fn effect_avg_damage(
    rng: &mut crate::types::state::Rng,
    effect: Option<&crate::obj::types::Effect>,
    shared_dice: Option<&crate::base::dice::Dice>,
) -> i32 {
    todo!()
}
/// Returns the projection of the effect, or an empty string if it has none.
/// Random or select effects only return a projection if all sub-effects have
/// the same projection.
/// Port of `src/effects-info.c:effect_projection:804-841`.
pub fn effect_projection<'a>(
    game_data: &'a crate::types::state::GameData,
    rng: &'a mut crate::types::state::Rng,
    effect: Option<&'a crate::obj::types::Effect>,
) -> Option<&'a std::ffi::CStr> {
    todo!()
}
// END GENERATED SIGNATURE STUBS
