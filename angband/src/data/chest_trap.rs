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
    parser_destroy, parser_getint, parser_getstr, parser_getsym, parser_new, parser_priv,
    parser_reg, parser_setpriv, Parser, ParserError,
};
use crate::base::dice::{dice_bind_expression, dice_new, dice_parse_string};
use crate::base::expression::{
    expression_add_operations_cstr, expression_new, expression_set_named_base_value,
};
use crate::base::util::{string_append, Log, Quit};
use crate::obj::types::{ChestTrap, ChestTrapId, Effect};
use crate::rules::effects::{effect_value_base_by_name, EffectLookupContext, EffectStore};
use crate::types::misc::{EffectId, Errr};
use std::ffi::CString;

/// The chest-trap records and their owned effect chains.
#[derive(Default)]
pub struct ChestTrapTable {
    pub records: Vec<ChestTrap>,
    pub effects: EffectStore,
}

/// The trap table being loaded and the context for effect subtype names.
pub struct ChestTrapParse<'a> {
    pub table: ChestTrapTable,
    pub lookup: Option<EffectLookupContext<'a>>,
}

fn state<'p, 'a>(p: &'p mut Parser<ChestTrapParse<'a>>) -> &'p mut ChestTrapParse<'a> {
    parser_priv(p).expect("chest trap parser state")
}

fn current_trap<'p>(p: &'p mut Parser<ChestTrapParse<'_>>) -> Option<&'p mut ChestTrap> {
    state(p).table.records.last_mut()
}

fn current_effect(p: &mut Parser<ChestTrapParse<'_>>) -> Result<Option<EffectId>, ParserError> {
    let table = &state(p).table;
    let trap = table
        .records
        .last()
        .ok_or(ParserError::MissingRecordHeader)?;
    let Some(mut id) = trap.effect else {
        return Ok(None);
    };
    while let Some(next) = table
        .effects
        .effect(id)
        .expect("chest trap effect link")
        .next
    {
        id = next;
    }
    Ok(Some(id))
}

fn set_trap_flag(
    p: &mut Parser<ChestTrapParse<'_>>,
    log: &mut dyn Log,
    field: impl FnOnce(&mut ChestTrap) -> &mut bool,
) -> Result<ParserError, Quit> {
    if current_trap(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    if parser_getint(p, log, c"val")? != 0 {
        *field(current_trap(p).unwrap()) = true;
    }
    Ok(ParserError::None)
}

fn append_trap_text(
    p: &mut Parser<ChestTrapParse<'_>>,
    log: &mut dyn Log,
    field: impl FnOnce(&mut ChestTrap) -> &mut Option<CString>,
) -> Result<ParserError, Quit> {
    if current_trap(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let text = parser_getstr(p, log, c"text")?.to_owned();
    let destination = field(current_trap(p).unwrap());
    *destination = string_append(destination.take(), Some(&text));
    Ok(ParserError::None)
}

/// ------------------------------------------------------------------------
/// Parsing functions for chest_trap.txt and chest.txt
/// ------------------------------------------------------------------------
/// Port of `src/obj-chest.c:parse_chest_trap_name:59-76`.
pub fn parse_chest_trap_name(
    p: &mut Parser<ChestTrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let name = parser_getstr(p, log, c"name")?.to_owned();
    let records = &mut state(p).table.records;
    let id = ChestTrapId(records.len());
    let pval = if let Some(previous) = records.last_mut() {
        previous.next = Some(id);
        previous.pval.wrapping_mul(2)
    } else {
        1
    };
    records.push(ChestTrap {
        name: Some(name),
        pval,
        ..ChestTrap::default()
    });
    Ok(ParserError::None)
}
/// Port of `src/obj-chest.c:parse_chest_trap_code:78-87`.
pub fn parse_chest_trap_code(
    p: &mut Parser<ChestTrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let code = parser_getstr(p, log, c"code")?.to_owned();
    let Some(trap) = current_trap(p) else {
        return Ok(ParserError::MissingRecordHeader);
    };
    trap.code = Some(code);
    Ok(ParserError::None)
}
/// Port of `src/obj-chest.c:parse_chest_trap_level:89-97`.
pub fn parse_chest_trap_level(
    p: &mut Parser<ChestTrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current_trap(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let level = parser_getint(p, log, c"level")?;
    current_trap(p).unwrap().level = level;
    Ok(ParserError::None)
}
/// Port of `src/obj-chest.c:parse_chest_trap_effect:99-118`.
pub fn parse_chest_trap_effect(
    p: &mut Parser<ChestTrapParse<'_>>,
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
            .expect("chest trap effect link")
            .next = Some(id);
    } else {
        parse.table.records.last_mut().unwrap().effect = Some(id);
    }
    let mut lookup = parse.lookup.take().expect("chest trap effect context");
    let mut effect = Effect::default();
    let result = grab_effect_data(p, &mut effect, &mut lookup, log);
    let parse = state(p);
    parse.lookup = Some(lookup);
    *parse
        .table
        .effects
        .effect_mut(id)
        .expect("new chest trap effect") = effect;
    result
}
/// Port of `src/obj-chest.c:parse_chest_trap_dice:120-151`.
pub fn parse_chest_trap_dice(
    p: &mut Parser<ChestTrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let id = match current_effect(p) {
        Ok(Some(id)) => id,
        Ok(None) => return Ok(ParserError::None),
        Err(error) => return Ok(error),
    };
    let mut dice = dice_new();
    if !dice_parse_string(Some(&mut dice), Some(parser_getstr(p, log, c"dice")?)) {
        return Ok(ParserError::InvalidDice);
    }
    let effects = &mut state(p).table.effects;
    if let Some(existing) = effects.effect(id).expect("chest trap effect link").dice {
        *effects.dice_mut(existing).expect("chest trap dice link") = dice;
    } else {
        let dice_id = effects.insert_dice(dice);
        effects.effect_mut(id).expect("chest trap effect link").dice = Some(dice_id);
    }
    Ok(ParserError::None)
}
/// Port of `src/obj-chest.c:parse_chest_trap_expr:153-196`.
pub fn parse_chest_trap_expr(
    p: &mut Parser<ChestTrapParse<'_>>,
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
        .expect("chest trap effect link")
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
        .dice_mut(dice)
        .expect("chest trap dice link");
    if dice_bind_expression(dice, &name, &expression) < 0 {
        return Ok(ParserError::UnboundExpression);
    }
    Ok(ParserError::None)
}
/// Port of `src/obj-chest.c:parse_chest_trap_destroy:198-209`.
pub fn parse_chest_trap_destroy(
    p: &mut Parser<ChestTrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    set_trap_flag(p, log, |trap| &mut trap.destroy)
}
/// Port of `src/obj-chest.c:parse_chest_trap_magic:211-222`.
pub fn parse_chest_trap_magic(
    p: &mut Parser<ChestTrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    set_trap_flag(p, log, |trap| &mut trap.magic)
}
/// Port of `src/obj-chest.c:parse_chest_trap_msg:224-231`.
pub fn parse_chest_trap_msg(
    p: &mut Parser<ChestTrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    append_trap_text(p, log, |trap| &mut trap.msg)
}
/// Port of `src/obj-chest.c:parse_chest_trap_msg_death:233-240`.
pub fn parse_chest_trap_msg_death(
    p: &mut Parser<ChestTrapParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    append_trap_text(p, log, |trap| &mut trap.msg_death)
}
/// Port of `src/obj-chest.c:init_parse_chest_trap:242-256`.
pub fn init_parse_chest_trap(
    lookup: EffectLookupContext<'_>,
) -> Option<Parser<ChestTrapParse<'_>>> {
    let mut p = parser_new();
    parser_setpriv(
        &mut p,
        Some(ChestTrapParse {
            table: ChestTrapTable::default(),
            lookup: Some(lookup),
        }),
    );
    parser_reg(&mut p, c"name str name", parse_chest_trap_name);
    parser_reg(&mut p, c"code str code", parse_chest_trap_code);
    parser_reg(&mut p, c"level int level", parse_chest_trap_level);
    parser_reg(
        &mut p,
        c"effect sym eff ?sym type ?int radius ?int other",
        parse_chest_trap_effect,
    );
    parser_reg(&mut p, c"dice str dice", parse_chest_trap_dice);
    parser_reg(
        &mut p,
        c"expr sym name sym base str expr",
        parse_chest_trap_expr,
    );
    parser_reg(&mut p, c"destroy int val", parse_chest_trap_destroy);
    parser_reg(&mut p, c"magic int val", parse_chest_trap_magic);
    parser_reg(&mut p, c"msg str text", parse_chest_trap_msg);
    parser_reg(&mut p, c"msg-death str text", parse_chest_trap_msg_death);
    Some(p)
}
/// Port of `src/obj-chest.c:run_parse_chest_trap:258-260`.
pub fn run_parse_chest_trap(
    p: &mut Parser<ChestTrapParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    parse_file_quit_not_found(p, context, c"chest_trap")
}
/// Port of `src/obj-chest.c:finish_parse_chest_trap:262-265`.
pub fn finish_parse_chest_trap(p: Parser<ChestTrapParse<'_>>) -> Result<ChestTrapTable, Errr> {
    let mut p = p;
    let table = std::mem::take(&mut state(&mut p).table);
    parser_destroy(p);
    Ok(table)
}
/// Port of `src/obj-chest.c:cleanup_chest_trap:267-280`.
pub fn cleanup_chest_trap(data: &mut ChestTrapTable) {
    *data = ChestTrapTable::default();
}

/// Read chest traps and their effect chains using the loaded subtype tables.
pub fn load_chest_trap(
    lookup: EffectLookupContext<'_>,
    context: &mut FileParserContext<'_>,
) -> Result<ChestTrapTable, FileParseError> {
    run_parser_with_contextual_finish(
        c"chest_trap",
        || init_parse_chest_trap(lookup),
        run_parse_chest_trap,
        context,
        |p, _| finish_parse_chest_trap(p),
    )
}
