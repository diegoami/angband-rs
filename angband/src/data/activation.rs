#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::datafile::{
    parse_file_quit_not_found, run_parser_with_contextual_finish, FileParseError, FileParserContext,
};
use super::init::grab_effect_data;
use super::parser::{
    parser_destroy, parser_getint, parser_getstr, parser_getsym, parser_getuint, parser_new,
    parser_priv, parser_reg, parser_setpriv, Parser, ParserError,
};
use crate::base::dice::{dice_bind_expression, dice_new, dice_parse_string};
use crate::base::expression::{
    expression_add_operations_cstr, expression_new, expression_set_named_base_value,
};
use crate::base::util::{string_append, Log, Quit};
use crate::obj::types::{Activation, ActivationId, Effect};
use crate::rules::effects::{effect_value_base_by_name, EffectLookupContext, EffectStore};
use crate::types::misc::{AngbandConstants, EffectId, Errr};

/// The loaded activations and their owned effect and dice records
/// (`src/obj-init.c:1648-1689`).
#[derive(Default)]
pub struct ActivationTable {
    pub records: Vec<Activation>,
    pub effects: EffectStore,
}

/// The table under construction and the context for resolving effect names.
pub struct ActivationParse<'a> {
    pub table: ActivationTable,
    // The effect hook takes this while reading the directive fields.
    lookup: Option<EffectLookupContext<'a>>,
}

fn state<'p, 'a>(p: &'p mut Parser<ActivationParse<'a>>) -> &'p mut ActivationParse<'a> {
    parser_priv(p).expect("activation parser state")
}

fn last_effect(table: &ActivationTable) -> Option<EffectId> {
    let mut id = table.records.last()?.effect?;
    while let Some(next) = table
        .effects
        .effect(id)
        .expect("activation effect link")
        .next
    {
        id = next;
    }
    Some(id)
}

/// Port of `src/obj-init.c:parse_act_name:1447-1457`.
pub fn parse_act_name(
    p: &mut Parser<ActivationParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let name = parser_getstr(p, log, c"name")?.to_owned();
    let records = &mut state(p).table.records;
    let next = records
        .len()
        .checked_sub(1)
        .map(|index| ActivationId(index as i32));
    records.push(Activation {
        name: Some(name),
        next,
        ..Activation::default()
    });
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_act_aim:1459-1469`.
pub fn parse_act_aim(
    p: &mut Parser<ActivationParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let aim = parser_getuint(p, log, c"aim")? != 0;
    state(p).table.records.last_mut().unwrap().aim = aim;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_act_level:1471-1479`.
pub fn parse_act_level(
    p: &mut Parser<ActivationParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let level = parser_getint(p, log, c"level")?;
    state(p).table.records.last_mut().unwrap().level = level;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_act_power:1481-1489`.
pub fn parse_act_power(
    p: &mut Parser<ActivationParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let power = parser_getuint(p, log, c"power")? as i32;
    state(p).table.records.last_mut().unwrap().power = power;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_act_effect:1491-1509`.
pub fn parse_act_effect(
    p: &mut Parser<ActivationParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let parse = state(p);
    if parse.table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let previous = last_effect(&parse.table);
    let Some(id) = parse.table.effects.insert_effect(Effect::default()) else {
        return Ok(ParserError::OutOfBounds);
    };
    if let Some(previous) = previous {
        parse
            .table
            .effects
            .effect_mut(previous)
            .expect("activation effect link")
            .next = Some(id);
    } else {
        parse.table.records.last_mut().unwrap().effect = Some(id);
    }
    let mut lookup = parse
        .lookup
        .take()
        .expect("activation effect lookup context");
    let mut effect = Effect::default();
    let result = grab_effect_data(p, &mut effect, &mut lookup, log);
    let parse = state(p);
    parse.lookup = Some(lookup);
    *parse
        .table
        .effects
        .effect_mut(id)
        .expect("new activation effect") = effect;
    result
}

/// Port of `src/obj-init.c:parse_act_effect_yx:1511-1527`.
pub fn parse_act_effect_yx(
    p: &mut Parser<ActivationParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let table = &state(p).table;
    if table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let Some(id) = last_effect(table) else {
        return Ok(ParserError::None);
    };
    let y = parser_getint(p, log, c"y")?;
    let x = parser_getint(p, log, c"x")?;
    let effect = state(p)
        .table
        .effects
        .effect_mut(id)
        .expect("activation effect link");
    effect.y = y;
    effect.x = x;
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_act_dice:1529-1559`.
pub fn parse_act_dice(
    p: &mut Parser<ActivationParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let table = &state(p).table;
    if table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let Some(id) = last_effect(table) else {
        return Ok(ParserError::None);
    };
    let mut dice = dice_new();
    if !dice_parse_string(Some(&mut dice), Some(parser_getstr(p, log, c"dice")?)) {
        return Ok(ParserError::InvalidDice);
    }
    let effects = &mut state(p).table.effects;
    if let Some(dice_id) = effects.effect(id).expect("activation effect link").dice {
        *effects.dice_mut(dice_id).expect("activation dice link") = dice;
    } else {
        let dice_id = effects.insert_dice(dice);
        effects.effect_mut(id).expect("activation effect link").dice = Some(dice_id);
    }
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_act_expr:1561-1605`.
pub fn parse_act_expr(
    p: &mut Parser<ActivationParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let table = &state(p).table;
    if table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let Some(id) = last_effect(table) else {
        return Ok(ParserError::None);
    };
    let Some(dice_id) = table
        .effects
        .effect(id)
        .expect("activation effect link")
        .dice
    else {
        return Ok(ParserError::None);
    };

    let name = parser_getsym(p, log, c"name")?.to_owned();
    let base = parser_getsym(p, log, c"base")?;
    let operations = parser_getstr(p, log, c"expr")?;
    let mut expression = expression_new();
    expression_set_named_base_value(&mut expression, effect_value_base_by_name(Some(base)));
    if expression_add_operations_cstr(Some(&mut expression), Some(operations)) < 0 {
        return Ok(ParserError::BadExpressionString);
    }
    let dice = state(p)
        .table
        .effects
        .dice_mut(dice_id)
        .expect("activation dice link");
    if dice_bind_expression(dice, &name, &expression) < 0 {
        return Ok(ParserError::UnboundExpression);
    }
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_act_msg:1607-1615`.
pub fn parse_act_msg(
    p: &mut Parser<ActivationParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let text = parser_getstr(p, log, c"msg")?.to_owned();
    let activation = state(p).table.records.last_mut().unwrap();
    activation.message = string_append(activation.message.take(), Some(&text));
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:parse_act_desc:1618-1626`.
pub fn parse_act_desc(
    p: &mut Parser<ActivationParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if state(p).table.records.is_empty() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let text = parser_getstr(p, log, c"desc")?.to_owned();
    let activation = state(p).table.records.last_mut().unwrap();
    activation.desc = string_append(activation.desc.take(), Some(&text));
    Ok(ParserError::None)
}

/// Port of `src/obj-init.c:init_parse_act:1628-1642`.
pub fn init_parse_act(lookup: EffectLookupContext<'_>) -> Option<Parser<ActivationParse<'_>>> {
    let mut p = parser_new();
    parser_setpriv(
        &mut p,
        Some(ActivationParse {
            table: ActivationTable::default(),
            lookup: Some(lookup),
        }),
    );
    parser_reg(&mut p, c"name str name", parse_act_name);
    parser_reg(&mut p, c"aim uint aim", parse_act_aim);
    parser_reg(&mut p, c"level int level", parse_act_level);
    parser_reg(&mut p, c"power uint power", parse_act_power);
    parser_reg(
        &mut p,
        c"effect sym eff ?sym type ?int radius ?int other",
        parse_act_effect,
    );
    parser_reg(&mut p, c"effect-yx int y int x", parse_act_effect_yx);
    parser_reg(&mut p, c"dice str dice", parse_act_dice);
    parser_reg(&mut p, c"expr sym name sym base str expr", parse_act_expr);
    parser_reg(&mut p, c"msg str msg", parse_act_msg);
    parser_reg(&mut p, c"desc str desc", parse_act_desc);
    Some(p)
}

/// Port of `src/obj-init.c:run_parse_act:1644-1646`.
pub fn run_parse_act(
    p: &mut Parser<ActivationParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    parse_file_quit_not_found(p, context, c"activation")
}

/// Port of `src/obj-init.c:finish_parse_act:1648-1677`.
pub fn finish_parse_act(
    p: Parser<ActivationParse<'_>>,
    constants: &mut AngbandConstants,
) -> Result<ActivationTable, Errr> {
    let mut p = p;
    let mut table = std::mem::take(&mut state(&mut p).table);
    table.records.reverse();
    table.records.insert(0, Activation::default());
    let last = table.records.len() - 1;
    for (index, activation) in table.records.iter_mut().enumerate().skip(1) {
        activation.index = index as i32;
        activation.next = (index < last).then(|| ActivationId(index as i32 + 1));
    }
    constants.act_max = table.records.len() as u16;
    parser_destroy(p);
    Ok(table)
}

/// Port of `src/obj-init.c:cleanup_act:1679-1689`.
pub fn cleanup_act(table: &mut ActivationTable) {
    *table = ActivationTable::default();
}

/// Read activations and their owned effect chains.
pub fn load_activation(
    lookup: EffectLookupContext<'_>,
    constants: &mut AngbandConstants,
    context: &mut FileParserContext<'_>,
) -> Result<ActivationTable, FileParseError> {
    run_parser_with_contextual_finish(
        c"activation",
        || init_parse_act(lookup),
        run_parse_act,
        context,
        |p, _| finish_parse_act(p, constants),
    )
}
