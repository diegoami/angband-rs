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
    parser_destroy, parser_getstr, parser_getuint, parser_new, parser_priv, parser_reg,
    parser_setpriv, Parser, ParserError,
};
use crate::base::util::{Log, Quit};
use crate::mon::types::MonsterRace;
use crate::mon::util::lookup_monster;
use crate::player::types::{Quest, QuestId};
use crate::types::misc::Errr;
use crate::types::misc::{AngbandConstants, MonsterRaceId};

/// Quest records under construction and their previously loaded races.
pub struct QuestParse<'a> {
    pub records: Vec<Quest>,
    pub races: &'a [MonsterRace],
}

fn state<'p, 'a>(p: &'p mut Parser<QuestParse<'a>>) -> &'p mut QuestParse<'a> {
    parser_priv(p).expect("quest parser state")
}

/// Parsing functions for quest.txt
/// Port of `src/player-quest.c:parse_quest_name:36-46`.
pub fn parse_quest_name(
    p: &mut Parser<QuestParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let name = parser_getstr(p, log, c"name")?.to_owned();
    let records = &mut state(p).records;
    let next = records.len().checked_sub(1).map(QuestId);
    records.push(Quest {
        name: Some(name),
        next,
        ..Quest::default()
    });
    Ok(ParserError::None)
}
/// Port of `src/player-quest.c:parse_quest_level:48-54`.
pub fn parse_quest_level(
    p: &mut Parser<QuestParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let level = parser_getuint(p, log, c"level")? as u8;
    state(p).records.last_mut().expect("quest header").level = level;
    Ok(ParserError::None)
}
/// Port of `src/player-quest.c:parse_quest_race:56-66`.
pub fn parse_quest_race(
    p: &mut Parser<QuestParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let name = parser_getstr(p, log, c"race")?.to_owned();
    let parse = state(p);
    let quest = parse.records.last_mut().expect("quest header");
    quest.race = lookup_monster(parse.races, Some(&name)).map(|race| MonsterRaceId(race.ridx));
    Ok(if quest.race.is_some() {
        ParserError::None
    } else {
        ParserError::InvalidMonster
    })
}
/// Port of `src/player-quest.c:parse_quest_number:68-74`.
pub fn parse_quest_number(
    p: &mut Parser<QuestParse<'_>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let number = parser_getuint(p, log, c"number")? as i32;
    state(p).records.last_mut().expect("quest header").max_num = number;
    Ok(ParserError::None)
}
/// Port of `src/player-quest.c:init_parse_quest:76-84`.
pub fn init_parse_quest(races: &[MonsterRace]) -> Option<Parser<QuestParse<'_>>> {
    let mut p = parser_new();
    parser_setpriv(
        &mut p,
        Some(QuestParse {
            records: Vec::new(),
            races,
        }),
    );
    parser_reg(&mut p, c"name str name", parse_quest_name);
    parser_reg(&mut p, c"level uint level", parse_quest_level);
    parser_reg(&mut p, c"race str race", parse_quest_race);
    parser_reg(&mut p, c"number uint number", parse_quest_number);
    Some(p)
}
/// Port of `src/player-quest.c:run_parse_quest:86-88`.
pub fn run_parse_quest(
    p: &mut Parser<QuestParse<'_>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    parse_file_quit_not_found(p, context, c"quest")
}
/// Port of `src/player-quest.c:finish_parse_quest:90-119`.
pub fn finish_parse_quest(
    p: Parser<QuestParse<'_>>,
    constants: &mut AngbandConstants,
) -> Result<Vec<Quest>, Errr> {
    let mut p = p;
    let mut records = std::mem::take(&mut state(&mut p).records);
    let count = records.len();
    constants.quest_max = count as u16;
    for (index, quest) in records.iter_mut().enumerate() {
        quest.index = index as u8;
        quest.next = (index + 1 < count).then_some(QuestId(index + 1));
    }
    parser_destroy(p);
    Ok(records)
}
/// Port of `src/player-quest.c:cleanup_quest:121-127`.
pub fn cleanup_quest(data: &mut Vec<Quest>) {
    data.clear();
}

/// Read quests with the loaded monster table and update the quest count.
pub fn load_quest(
    races: &[MonsterRace],
    constants: &mut AngbandConstants,
    context: &mut FileParserContext<'_>,
) -> Result<Vec<Quest>, FileParseError> {
    run_parser_with_contextual_finish(
        c"quest",
        || init_parse_quest(races),
        run_parse_quest,
        context,
        |p, _| finish_parse_quest(p, constants),
    )
}
