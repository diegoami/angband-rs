#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::datafile::{
    parse_file_quit_not_found, run_parser_with_contextual_finish, FileParseError, FileParserContext,
};
use super::parser::{
    parser_destroy, parser_getint, parser_getstr, parser_getuint, parser_new, parser_priv,
    parser_reg, parser_setpriv, Parser, ParserError,
};
use crate::base::form::{format, FormatBuffer};
use crate::base::util::{plog, string_append, Log, Quit};
use crate::player::types::{HistoryChart, HistoryChartId, HistoryEntry, HistoryEntryId};
use crate::types::misc::Errr;
use crate::types::state::VariadicArg;

/// The owned history graph from `src/init.c:2474-2573`.
#[derive(Default)]
pub struct HistoryTable {
    pub head: Option<HistoryChartId>,
    pub charts: Vec<HistoryChart>,
    pub entries: Vec<HistoryEntry>,
}

fn state(p: &mut Parser<HistoryTable>) -> &mut HistoryTable {
    parser_priv(p).expect("history parser state")
}

// src/init.c:findchart:2476-2482.
pub(super) fn findchart(data: &HistoryTable, index: u32) -> Option<HistoryChartId> {
    let mut next = data.head;
    while let Some(id) = next {
        let chart = &data.charts[id.0 as usize];
        if chart.idx == index {
            return Some(id);
        }
        next = chart.next;
    }
    None
}

/// Load the history graph and report missing successors through the file driver.
pub fn load_history(context: &mut FileParserContext<'_>) -> Result<HistoryTable, FileParseError> {
    run_parser_with_contextual_finish(
        c"history",
        init_parse_history,
        run_parse_history,
        context,
        finish_parse_history,
    )
}

/// Port of `src/init.c:parse_history_chart:2484-2503`.
pub fn parse_history_chart(
    p: &mut Parser<HistoryTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let index = parser_getuint(p, log, c"chart")?;
    let isucc = parser_getint(p, log, c"next")?;
    let roll = parser_getint(p, log, c"roll")?;
    let data = state(p);
    let id = findchart(data, index).unwrap_or_else(|| {
        let id = HistoryChartId(data.charts.len() as u32);
        data.charts.push(HistoryChart {
            idx: index,
            next: data.head,
            entries: None,
        });
        data.head = Some(id);
        id
    });
    let chart = &mut data.charts[id.0 as usize];
    let entry = HistoryEntryId(data.entries.len());
    data.entries.push(HistoryEntry {
        isucc,
        roll,
        next: chart.entries,
        ..HistoryEntry::default()
    });
    chart.entries = Some(entry);
    Ok(ParserError::None)
}
/// Port of `src/init.c:parse_history_phrase:2505-2513`.
pub fn parse_history_phrase(
    p: &mut Parser<HistoryTable>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let data = state(p);
    let Some(head) = data.head else {
        return Ok(ParserError::MissingRecordHeader);
    };
    let entry = data.charts[head.0 as usize]
        .entries
        .expect("head chart has an entry");
    let text = parser_getstr(p, log, c"text")?.to_owned();
    let entry = &mut state(p).entries[entry.0];
    entry.text = string_append(entry.text.take(), Some(&text));
    Ok(ParserError::None)
}
/// Port of `src/init.c:init_parse_history:2515-2521`.
pub fn init_parse_history() -> Option<Parser<HistoryTable>> {
    let mut p = parser_new();
    parser_setpriv(&mut p, Some(HistoryTable::default()));
    parser_reg(
        &mut p,
        c"chart uint chart int next int roll",
        parse_history_chart,
    );
    parser_reg(&mut p, c"phrase str text", parse_history_phrase);
    Some(p)
}
/// Port of `src/init.c:run_parse_history:2523-2525`.
pub fn run_parse_history(
    p: &mut Parser<HistoryTable>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    parse_file_quit_not_found(p, context, c"history")
}
/// Port of `src/init.c:finish_parse_history:2527-2573`.
pub fn finish_parse_history(
    p: Parser<HistoryTable>,
    context: &mut FileParserContext<'_>,
) -> Result<HistoryTable, Errr> {
    let mut p = p;
    let mut data = std::mem::take(state(&mut p));
    let mut next_chart = data.head;
    let mut invalid = false;
    let mut errors = 0;
    let mut buffer = FormatBuffer::default();
    while let Some(chart_id) = next_chart {
        let chart = &mut data.charts[chart_id.0 as usize];
        next_chart = chart.next;
        let mut entries = chart.entries;
        let mut reversed = None;
        while let Some(id) = entries {
            let entry = &mut data.entries[id.0];
            entries = entry.next;
            entry.next = reversed;
            reversed = Some(id);
        }
        chart.entries = reversed;
        entries = reversed;
        while let Some(id) = entries {
            let entry = &data.entries[id.0];
            entries = entry.next;
            let requested = entry.isucc;
            if requested == 0 {
                continue;
            }
            let successor = findchart(&data, requested as u32);
            if let Some(successor) = successor {
                data.entries[id.0].succ = Some(successor);
                continue;
            }
            invalid = true;
            let args = [
                entry
                    .text
                    .clone()
                    .map_or(VariadicArg::Pointer(0), VariadicArg::Text),
                VariadicArg::Signed(i64::from(requested)),
            ];
            let message = format(
                &mut buffer,
                Some(c"No successor found for history entry, '%s': requested successor is %d"),
                &args,
            );
            plog(context.log, message);
            if context.error_limit != 0 {
                if errors >= context.error_limit.saturating_sub(1) {
                    break;
                }
                errors += 1;
            }
        }
    }
    parser_destroy(p);
    if invalid {
        Err(ParserError::InvalidValue as Errr)
    } else {
        Ok(data)
    }
}
/// Port of `src/init.c:cleanup_history:2575-2593`.
pub fn cleanup_history(data: &mut HistoryTable) {
    *data = HistoryTable::default();
}
