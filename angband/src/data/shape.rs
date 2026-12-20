#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::datafile::{
    grab_index_and_int, grab_int_value, parse_file_quit_not_found,
    run_parser_with_contextual_finish, FileParseError, FileParserContext,
};
use super::init::grab_effect_data;
use super::p_race::{
    apply_flag_values, split_flag_values, ELEMENT_NAMES, OBJECT_FLAG_NAMES, PLAYER_FLAG_NAMES,
    SKILL_DIGGING, SKILL_DISARM_MAGIC, SKILL_DISARM_PHYS, SKILL_SAVE, SKILL_SEARCH, SKILL_STEALTH,
    SKILL_TO_HIT_MELEE, SKILL_TO_HIT_THROW,
};
use super::parser::{
    parser_destroy, parser_getint, parser_getstr, parser_getsym, parser_hasval, parser_new,
    parser_priv, parser_reg, parser_setpriv, Parser, ParserError,
};
use crate::base::dice::{dice_bind_expression, dice_new, dice_parse_string};
use crate::base::expression::{
    expression_add_operations_cstr, expression_new, expression_set_named_base_value,
};
use crate::base::util::{string_append, Log, Quit};
use crate::obj::types::{DiceId, Effect};
use crate::player::types::{PlayerBlow, PlayerBlowId, PlayerShape, PlayerShapeId, OBJ_MOD_MAX};
use crate::rules::effects::{effect_value_base_by_name, EffectLookupContext, EffectStore};
use crate::types::misc::{AngbandConstants, Bitflag, EffectId, Errr};
use std::ffi::CStr;

/// Player shapes and their owned blow and effect chains.
#[derive(Default)]
pub struct ShapeTable {
    pub records: Vec<PlayerShape>,
    pub shape_max: u16,
    pub blows: Vec<PlayerBlow>,
    pub effects: EffectStore,
}

/// The table being read, with the context for resolving effect subtypes.
pub struct ShapeParse<'a> {
    pub table: ShapeTable,
    pub lookup: Option<EffectLookupContext<'a>>,
}

// src/init.c:obj_mods:118-126.
pub(super) const MODIFIER_NAMES: [Option<&CStr>; OBJ_MOD_MAX + 1] = {
    let mut names = [None; OBJ_MOD_MAX + 1];
    let mut index = 0;
    macro_rules! add_modifier {
        ($name:ident) => {
            names[index] =
                match CStr::from_bytes_with_nul(concat!(stringify!($name), "\0").as_bytes()) {
                    Ok(name) => Some(name),
                    Err(_) => panic!("modifier name contains a null byte"),
                };
            index += 1;
        };
    }
    crate::list_stats_entries!(add_modifier);
    crate::list_object_modifiers_entries!(add_modifier);
    assert!(index == OBJ_MOD_MAX);
    names
};

fn state<'p, 'a>(p: &'p mut Parser<ShapeParse<'a>>) -> &'p mut ShapeParse<'a> {
    parser_priv(p).expect("shape parser state")
}

fn current_shape<'p>(p: &'p mut Parser<ShapeParse<'_>>) -> Option<&'p mut PlayerShape> {
    state(p).table.records.last_mut()
}

fn parse_shape_skill(
    p: &mut Parser<ShapeParse<'_>>,
    log: &mut dyn Log,
    key: &CStr,
    skill: usize,
) -> Result<ParserError, Quit> {
    if current_shape(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let value = parser_getint(p, log, key)?;
    current_shape(p).unwrap().skills[skill] = value;
    Ok(ParserError::None)
}

fn parse_shape_flags(
    p: &mut Parser<ShapeParse<'_>>,
    log: &mut dyn Log,
    names: &[Option<&CStr>],
    field: impl FnOnce(&mut PlayerShape) -> &mut [Bitflag],
) -> Result<ParserError, Quit> {
    if current_shape(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    if !parser_hasval(p, c"flags") {
        return Ok(ParserError::None);
    }
    let text = parser_getstr(p, log, c"flags")?.to_owned();
    Ok(apply_flag_values(
        field(current_shape(p).unwrap()),
        names,
        &text,
    ))
}

fn current_effect(p: &mut Parser<ShapeParse<'_>>) -> Result<Option<EffectId>, ParserError> {
    let table = &state(p).table;
    let shape = table
        .records
        .last()
        .ok_or(ParserError::MissingRecordHeader)?;
    let Some(mut id) = shape.effect else {
        return Ok(None);
    };
    while let Some(next) = table.effects.effect(id).expect("shape effect link").next {
        id = next;
    }
    Ok(Some(id))
}

/// ------------------------------------------------------------------------
/// Initialize player shapechange shapes
/// ------------------------------------------------------------------------
/// Port of `src/init.c:parse_shape_name:3019-3028`.
pub fn parse_shape_name(
    p: &mut Parser<ShapeParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let name = parser_getstr(p, log, c"name")?.to_owned();
    let table = &mut state(p).table;
    let next = table
        .records
        .len()
        .checked_sub(1)
        .map(|id| PlayerShapeId(id as i32));
    let sidx = i32::from(table.shape_max);
    table.shape_max = table.shape_max.wrapping_add(1);
    table.records.push(PlayerShape {
        name: Some(name),
        next,
        sidx,
        ..PlayerShape::default()
    });
    Ok(ParserError::None)
}
/// Port of `src/init.c:parse_shape_combat:3030-3039`.
pub fn parse_shape_combat(
    p: &mut Parser<ShapeParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current_shape(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let to_h = parser_getint(p, log, c"to-h")?;
    let to_d = parser_getint(p, log, c"to-d")?;
    let to_a = parser_getint(p, log, c"to-a")?;
    let shape = current_shape(p).unwrap();
    shape.to_h = to_h;
    shape.to_d = to_d;
    shape.to_a = to_a;
    Ok(ParserError::None)
}
/// Port of `src/init.c:parse_shape_skill_disarm_phys:3041-3047`.
pub fn parse_shape_skill_disarm_phys(
    p: &mut Parser<ShapeParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_shape_skill(p, log, c"disarm", SKILL_DISARM_PHYS)
}
/// Port of `src/init.c:parse_shape_skill_disarm_magic:3049-3055`.
pub fn parse_shape_skill_disarm_magic(
    p: &mut Parser<ShapeParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_shape_skill(p, log, c"disarm", SKILL_DISARM_MAGIC)
}
/// Port of `src/init.c:parse_shape_skill_save:3057-3063`.
pub fn parse_shape_skill_save(
    p: &mut Parser<ShapeParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_shape_skill(p, log, c"save", SKILL_SAVE)
}
/// Port of `src/init.c:parse_shape_skill_stealth:3065-3071`.
pub fn parse_shape_skill_stealth(
    p: &mut Parser<ShapeParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_shape_skill(p, log, c"stealth", SKILL_STEALTH)
}
/// Port of `src/init.c:parse_shape_skill_search:3073-3079`.
pub fn parse_shape_skill_search(
    p: &mut Parser<ShapeParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_shape_skill(p, log, c"search", SKILL_SEARCH)
}
/// Port of `src/init.c:parse_shape_skill_melee:3081-3087`.
pub fn parse_shape_skill_melee(
    p: &mut Parser<ShapeParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_shape_skill(p, log, c"melee", SKILL_TO_HIT_MELEE)
}
/// Port of `src/init.c:parse_shape_skill_throw:3089-3095`.
pub fn parse_shape_skill_throw(
    p: &mut Parser<ShapeParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_shape_skill(p, log, c"throw", SKILL_TO_HIT_THROW)
}
/// Port of `src/init.c:parse_shape_skill_dig:3097-3103`.
pub fn parse_shape_skill_dig(
    p: &mut Parser<ShapeParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_shape_skill(p, log, c"dig", SKILL_DIGGING)
}
/// Port of `src/init.c:parse_shape_obj_flags:3105-3123`.
pub fn parse_shape_obj_flags(
    p: &mut Parser<ShapeParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_shape_flags(p, log, &OBJECT_FLAG_NAMES, |shape| &mut shape.flags)
}
/// Port of `src/init.c:parse_shape_play_flags:3125-3143`.
pub fn parse_shape_play_flags(
    p: &mut Parser<ShapeParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_shape_flags(p, log, &PLAYER_FLAG_NAMES, |shape| &mut shape.pflags)
}
/// Port of `src/init.c:parse_shape_values:3145-3173`.
pub fn parse_shape_values(
    p: &mut Parser<ShapeParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current_shape(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let text = parser_getstr(p, log, c"values")?.to_owned();
    let shape = current_shape(p).unwrap();
    for token in split_flag_values(&text) {
        let modifier = grab_int_value(&mut shape.modifiers, &MODIFIER_NAMES, &token);
        let (mut value, mut index) = (0, 0);
        let resistance =
            grab_index_and_int(&mut value, &mut index, &ELEMENT_NAMES, c"RES_", &token);
        if resistance == ParserError::None {
            shape.el_info[index as usize].res_level = value as i16;
        } else if modifier != ParserError::None {
            return Ok(ParserError::InvalidValue);
        }
    }
    Ok(ParserError::None)
}
/// Port of `src/init.c:parse_shape_effect:3175-3193`.
pub fn parse_shape_effect(
    p: &mut Parser<ShapeParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let previous = match current_effect(p) {
        Ok(id) => id,
        Err(error) => return Ok(error),
    };
    let parse = state(p);
    let Some(id) = parse.table.effects.insert_effect(Effect::default()) else {
        return Ok(ParserError::OutOfBounds);
    };
    if let Some(previous) = previous {
        parse
            .table
            .effects
            .effect_mut(previous)
            .expect("shape effect link")
            .next = Some(id);
    } else {
        parse.table.records.last_mut().unwrap().effect = Some(id);
    }
    let mut lookup = parse.lookup.take().expect("shape effect lookup context");
    let mut effect = Effect::default();
    let result = grab_effect_data(p, &mut effect, &mut lookup, log);
    let parse = state(p);
    parse.lookup = Some(lookup);
    *parse
        .table
        .effects
        .effect_mut(id)
        .expect("new shape effect") = effect;
    result
}
/// Port of `src/init.c:parse_shape_effect_yx:3195-3212`.
pub fn parse_shape_effect_yx(
    p: &mut Parser<ShapeParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let id = match current_effect(p) {
        Ok(Some(id)) => id,
        Ok(None) => return Ok(ParserError::None),
        Err(error) => return Ok(error),
    };
    let y = parser_getint(p, log, c"y")?;
    let x = parser_getint(p, log, c"x")?;
    let effect = state(p)
        .table
        .effects
        .effect_mut(id)
        .expect("shape effect link");
    effect.y = y;
    effect.x = x;
    Ok(ParserError::None)
}
/// Port of `src/init.c:parse_shape_dice:3214-3245`.
pub fn parse_shape_dice(
    p: &mut Parser<ShapeParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let id = match current_effect(p) {
        Ok(Some(id)) => id,
        Ok(None) => return Ok(ParserError::None),
        Err(error) => return Ok(error),
    };
    let text = parser_getstr(p, log, c"dice")?.to_owned();
    Ok(replace_effect_dice(&mut state(p).table.effects, id, &text))
}
/// Port of `src/init.c:parse_shape_expr:3247-3293`.
pub fn parse_shape_expr(
    p: &mut Parser<ShapeParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let id = match current_effect(p) {
        Ok(Some(id)) => id,
        Ok(None) => return Ok(ParserError::None),
        Err(error) => return Ok(error),
    };
    let Some(dice) = state(p)
        .table
        .effects
        .effect(id)
        .expect("shape effect link")
        .dice
    else {
        return Ok(ParserError::None);
    };
    let name = parser_getsym(p, log, c"name")?.to_owned();
    let base = parser_getsym(p, log, c"base")?.to_owned();
    let operations = parser_getstr(p, log, c"expr")?.to_owned();
    Ok(bind_effect_expression(
        &mut state(p).table.effects,
        dice,
        &name,
        &base,
        &operations,
    ))
}
/// Port of `src/init.c:parse_shape_effect_msg:3295-3311`.
pub fn parse_shape_effect_msg(
    p: &mut Parser<ShapeParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let id = match current_effect(p) {
        Ok(Some(id)) => id,
        Ok(None) => return Ok(ParserError::None),
        Err(error) => return Ok(error),
    };
    let text = parser_getstr(p, log, c"text")?.to_owned();
    let message = &mut state(p)
        .table
        .effects
        .effect_mut(id)
        .expect("shape effect link")
        .msg;
    *message = string_append(message.take(), Some(&text));
    Ok(ParserError::None)
}
/// Port of `src/init.c:parse_shape_blow:3313-3326`.
pub fn parse_shape_blow(
    p: &mut Parser<ShapeParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current_shape(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let name = parser_getstr(p, log, c"blow")?.to_owned();
    let table = &mut state(p).table;
    let shape = table.records.last_mut().unwrap();
    let id = PlayerBlowId(table.blows.len());
    table.blows.push(PlayerBlow {
        name: Some(name),
        next: shape.blows,
    });
    shape.blows = Some(id);
    shape.num_blows += 1;
    Ok(ParserError::None)
}
/// Port of `src/init.c:init_parse_shape:3328-3352`.
pub fn init_parse_shape(lookup: EffectLookupContext<'_>) -> Option<Parser<ShapeParse<'_>>> {
    let mut p = parser_new();
    parser_setpriv(
        &mut p,
        Some(ShapeParse {
            table: ShapeTable::default(),
            lookup: Some(lookup),
        }),
    );
    parser_reg(&mut p, c"name str name", parse_shape_name);
    parser_reg(
        &mut p,
        c"combat int to-h int to-d int to-a",
        parse_shape_combat,
    );
    parser_reg(
        &mut p,
        c"skill-disarm-phys int disarm",
        parse_shape_skill_disarm_phys,
    );
    parser_reg(
        &mut p,
        c"skill-disarm-magic int disarm",
        parse_shape_skill_disarm_magic,
    );
    parser_reg(&mut p, c"skill-save int save", parse_shape_skill_save);
    parser_reg(
        &mut p,
        c"skill-stealth int stealth",
        parse_shape_skill_stealth,
    );
    parser_reg(&mut p, c"skill-search int search", parse_shape_skill_search);
    parser_reg(&mut p, c"skill-melee int melee", parse_shape_skill_melee);
    parser_reg(&mut p, c"skill-throw int throw", parse_shape_skill_throw);
    parser_reg(&mut p, c"skill-dig int dig", parse_shape_skill_dig);
    parser_reg(&mut p, c"obj-flags ?str flags", parse_shape_obj_flags);
    parser_reg(&mut p, c"player-flags ?str flags", parse_shape_play_flags);
    parser_reg(&mut p, c"values str values", parse_shape_values);
    parser_reg(
        &mut p,
        c"effect sym eff ?sym type ?int radius ?int other",
        parse_shape_effect,
    );
    parser_reg(&mut p, c"effect-yx int y int x", parse_shape_effect_yx);
    parser_reg(&mut p, c"dice str dice", parse_shape_dice);
    parser_reg(&mut p, c"expr sym name sym base str expr", parse_shape_expr);
    parser_reg(&mut p, c"effect-msg str text", parse_shape_effect_msg);
    parser_reg(&mut p, c"blow str blow", parse_shape_blow);
    Some(p)
}
/// Port of `src/init.c:run_parse_shape:3354-3356`.
pub fn run_parse_shape(
    p: &mut Parser<ShapeParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    parse_file_quit_not_found(p, context, c"shape")
}
/// Port of `src/init.c:finish_parse_shape:3358-3362`.
pub fn finish_parse_shape(
    p: Parser<ShapeParse<'_>>,
    constants: &mut AngbandConstants,
) -> Result<ShapeTable, Errr> {
    let mut p = p;
    let mut table = std::mem::take(&mut state(&mut p).table);
    constants.shape_max = table.shape_max;
    table.records.reverse();
    let len = table.records.len();
    for (index, shape) in table.records.iter_mut().enumerate() {
        shape.next = (index + 1 < len).then_some(PlayerShapeId((index + 1) as i32));
    }
    parser_destroy(p);
    Ok(table)
}
/// Port of `src/init.c:cleanup_shape:3364-3383`.
pub fn cleanup_shape(data: &mut ShapeTable) {
    *data = ShapeTable::default();
}

// src/init.c:parse_shape_dice:3230-3244 and src/player-timed.c:487-511.
pub(super) fn replace_effect_dice(
    effects: &mut EffectStore,
    id: EffectId,
    text: &CStr,
) -> ParserError {
    let mut dice = dice_new();
    if !dice_parse_string(Some(&mut dice), Some(text)) {
        return ParserError::InvalidDice;
    }
    if let Some(dice_id) = effects.effect(id).expect("effect link").dice {
        *effects.dice_mut(dice_id).expect("dice link") = dice;
    } else {
        let dice_id = effects.insert_dice(dice);
        effects.effect_mut(id).expect("effect link").dice = Some(dice_id);
    }
    ParserError::None
}

// src/init.c:parse_shape_expr:3274-3292 and src/player-timed.c:513-548.
pub(super) fn bind_effect_expression(
    effects: &mut EffectStore,
    dice_id: DiceId,
    name: &CStr,
    base: &CStr,
    operations: &CStr,
) -> ParserError {
    let mut expression = expression_new();
    expression_set_named_base_value(&mut expression, effect_value_base_by_name(Some(base)));
    if expression_add_operations_cstr(Some(&mut expression), Some(operations)) < 0 {
        return ParserError::BadExpressionString;
    }
    let dice = effects.dice_mut(dice_id).expect("dice link");
    if dice_bind_expression(dice, name, &expression) < 0 {
        return ParserError::UnboundExpression;
    }
    ParserError::None
}

/// Read the shapes and finalize the constants that count them.
pub fn load_shape(
    lookup: EffectLookupContext<'_>,
    constants: &mut AngbandConstants,
    context: &mut FileParserContext<'_>,
) -> Result<ShapeTable, FileParseError> {
    run_parser_with_contextual_finish(
        c"shape",
        || init_parse_shape(lookup),
        run_parse_shape,
        context,
        |p, _| finish_parse_shape(p, constants),
    )
}
