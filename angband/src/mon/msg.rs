#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use std::ffi::CStr;

use crate::base::bitflag::flag_has;
use crate::base::form::strnfmt;
use crate::base::util::{my_strcat, my_strcpy};
use crate::game::message::msgt;
use crate::list::message::{MSG_FLEE, MSG_GENERIC, MSG_KILL, MSG_KILL_KING, MSG_KILL_UNIQUE};
use crate::list::mon_message::{
    MON_MSG_0, MON_MSG_10, MON_MSG_20, MON_MSG_35, MON_MSG_50, MON_MSG_75, MON_MSG_95,
    MON_MSG_COUNT, MON_MSG_DESTROYED, MON_MSG_DIE, MON_MSG_MAX, MON_MSG_UNHARMED,
};
use crate::list::mon_race_flags::{RF_NAME_COMMA, RF_UNIQUE};
use crate::mon::desc::plural_aux;
use crate::mon::predicate::monster_is_obvious;
use crate::mon::types::{Monster, MonsterRace, RF_SIZE};
use crate::mon::util::lookup_monster_base;
use crate::player::types::{ChunkId, Player, PlayerUpkeep};
use crate::types::misc::{MonsterId, MonsterRaceId};
use crate::types::state::{EventBus, GameData, Messages, VariadicArg};

/// `src/player-calcs.h:PN_MON_MESSAGE:30`.
pub(crate) const PN_MON_MESSAGE: u32 = 0x0000_0004;

const MAX_STORED_MON_MSG: usize = 200;
const MAX_STORED_MON_CODES: usize = 400;

/// Pending race messages and duplicate history for one game.
///
/// The queues retain insertion order and are cleared together after a flush.
/// Storage for `src/mon-msg.c:63-66`.
#[derive(Default)]
pub struct MonsterMessageQueue {
    pending: Vec<MonsterRaceMessage>,
    history: Vec<MonsterMessageHistoryEntry>,
}

/// A pending message keyed by race, visibility, code and whether it has damage.
/// Record for `src/mon-msg.c:45-53`.
struct MonsterRaceMessage {
    race: MonsterRaceId,
    offscreen: bool,
    invisible: bool,
    code: i32,
    count: i32,
    delay: MonsterMessageDelay,
    damage: Option<i32>,
}

/// Flush order from `src/mon-msg.c:what_delay:238-245`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum MonsterMessageDelay {
    Immediate,
    Deferred,
    Death,
}

/// The C history compares monster addresses. The chunk and slot identify the
/// same location in the Rust arenas. Record for `src/mon-msg.c:58-61`.
#[derive(Clone, Copy, PartialEq, Eq)]
struct MonsterMessageHistoryEntry {
    chunk: ChunkId,
    monster: MonsterId,
    code: i32,
}

#[test]
fn pending_messages_and_duplicate_history_belong_to_one_game() {
    use crate::types::state::GameState;

    let mut game = GameState::default();
    let other_game = GameState::default();
    game.monster_messages.pending.push(MonsterRaceMessage {
        race: MonsterRaceId(2),
        offscreen: false,
        invisible: false,
        code: 1,
        count: 1,
        delay: MonsterMessageDelay::Immediate,
        damage: Some(0),
    });
    let entry = MonsterMessageHistoryEntry {
        chunk: ChunkId(0),
        monster: MonsterId(1),
        code: 1,
    };
    game.monster_messages.history.push(entry);

    assert!(other_game.monster_messages.pending.is_empty());
    assert!(other_game.monster_messages.history.is_empty());
    assert!(game.monster_messages.history.contains(&entry));
    assert!(!game
        .monster_messages
        .history
        .contains(&MonsterMessageHistoryEntry {
            chunk: ChunkId(1),
            ..entry
        }));
    assert_eq!(game.monster_messages.pending[0].damage, Some(0));
}

/// Select the pain response from the share of pre-hit health remaining.
/// Port of `src/mon-msg.c:get_pain_msg_code:96-116`.
fn get_pain_msg_code(mon: &Monster, damage: i32) -> i32 {
    if damage <= 0 {
        return MON_MSG_UNHARMED;
    }
    let hp = i64::from(mon.hp);
    let remaining = (hp * 100) / (hp + i64::from(damage));
    for (threshold, code) in [
        (95, MON_MSG_95),
        (75, MON_MSG_75),
        (50, MON_MSG_50),
        (35, MON_MSG_35),
        (20, MON_MSG_20),
        (10, MON_MSG_10),
    ] {
        if remaining > threshold {
            return code;
        }
    }
    MON_MSG_0
}

/// Enqueue a response describing a monster's reaction to damage.
/// Port of `src/mon-msg.c:message_pain:123-126`.
pub fn message_pain(
    upkeep: &mut PlayerUpkeep,
    queue: &mut MonsterMessageQueue,
    chunk: ChunkId,
    mon: &Monster,
    in_panel: bool,
    dam: i32,
) {
    add_monster_message(
        upkeep,
        queue,
        chunk,
        mon,
        in_panel,
        get_pain_msg_code(mon, dam),
        false,
    );
}

/// Enqueue a response with the damage amount when a hit inflicted damage.
/// Port of `src/mon-msg.c:message_pain_show_damage:132-141`.
pub fn message_pain_show_damage(
    upkeep: &mut PlayerUpkeep,
    queue: &mut MonsterMessageQueue,
    chunk: ChunkId,
    mon: &Monster,
    in_panel: bool,
    dam: i32,
) {
    queue_monster_message(
        upkeep,
        queue,
        chunk,
        mon,
        in_panel,
        get_pain_msg_code(mon, dam),
        false,
        (dam > 0).then_some(dam),
    );
}

/// Enqueue a new message or stack it on a matching entry.
/// Returns true when it creates a new entry.
/// Port of `src/mon-msg.c:add_monster_message:252-280`.
pub fn add_monster_message(
    upkeep: &mut PlayerUpkeep,
    queue: &mut MonsterMessageQueue,
    chunk: ChunkId,
    mon: &Monster,
    in_panel: bool,
    msg_code: i32,
    delay: bool,
) -> bool {
    queue_monster_message(upkeep, queue, chunk, mon, in_panel, msg_code, delay, None)
}

/// Enqueue or stack a message with numerical damage.
/// Port of `src/mon-msg.c:add_monster_message_show_damage:288-315`.
pub fn add_monster_message_show_damage(
    upkeep: &mut PlayerUpkeep,
    queue: &mut MonsterMessageQueue,
    chunk: ChunkId,
    mon: &Monster,
    in_panel: bool,
    msg_code: i32,
    delay: bool,
    damage: i32,
) -> bool {
    queue_monster_message(
        upkeep,
        queue,
        chunk,
        mon,
        in_panel,
        msg_code,
        delay,
        Some(damage),
    )
}

fn queue_monster_message(
    upkeep: &mut PlayerUpkeep,
    queue: &mut MonsterMessageQueue,
    chunk: ChunkId,
    mon: &Monster,
    in_panel: bool,
    code: i32,
    delay: bool,
    damage: Option<i32>,
) -> bool {
    assert!((0..MON_MSG_MAX).contains(&code));
    let (Some(race), Ok(slot)) = (mon.race, i16::try_from(mon.midx)) else {
        return false;
    };
    let history = MonsterMessageHistoryEntry {
        chunk,
        monster: MonsterId(slot),
        code,
    };
    if queue.history.contains(&history) {
        return false;
    }

    let offscreen = !in_panel;
    let invisible = !monster_is_obvious(Some(mon));
    if let Some(entry) = queue.pending.iter_mut().find(|entry| {
        entry.race == race
            && entry.code == code
            && entry.offscreen == offscreen
            && entry.invisible == invisible
            && entry.damage.is_some() == damage.is_some()
    }) {
        entry.count += 1;
        if let (Some(total), Some(amount)) = (&mut entry.damage, damage) {
            *total = total.saturating_add(amount);
        }
        queue.remember(history);
        return false;
    }

    if queue.pending.len() >= MAX_STORED_MON_MSG {
        return false;
    }
    let delay = match (code, delay) {
        (MON_MSG_DIE | MON_MSG_DESTROYED, _) => MonsterMessageDelay::Death,
        (_, true) => MonsterMessageDelay::Deferred,
        (_, false) => MonsterMessageDelay::Immediate,
    };
    queue.pending.push(MonsterRaceMessage {
        race,
        offscreen,
        invisible,
        code,
        count: 1,
        delay,
        damage,
    });
    queue.remember(history);
    upkeep.notice |= PN_MON_MESSAGE;
    true
}

impl MonsterMessageQueue {
    /// Record the slot and code until the next flush.
    /// Port of `src/mon-msg.c:store_monster:185-194`.
    fn remember(&mut self, entry: MonsterMessageHistoryEntry) {
        if self.history.len() < MAX_STORED_MON_CODES {
            self.history.push(entry);
        }
    }
}

#[derive(Clone, Copy)]
struct MessageTemplate {
    text: &'static str,
    omit_subject: bool,
    kind: u32,
}

const MESSAGE_TEMPLATES: [MessageTemplate; MON_MSG_COUNT] = {
    let mut templates = [MessageTemplate {
        text: "",
        omit_subject: false,
        kind: MSG_GENERIC as u32,
    }; MON_MSG_COUNT];
    let mut i = 0;
    macro_rules! load_template {
        ($name:tt, $kind:ident, $omit:expr, $text:expr) => {
            templates[i] = MessageTemplate {
                text: $text,
                omit_subject: $omit,
                kind: $kind as u32,
            };
            i += 1;
        };
    }
    crate::list_mon_message_entries!(load_template);
    assert!(i == MON_MSG_COUNT);
    templates
};

/// Build the optional subject using the visible race or a generic count.
/// Port of `src/mon-msg.c:get_subject:320-358`.
fn get_subject(buf: &mut [u8], race: &MonsterRace, msg: &MonsterRaceMessage) {
    let capacity = buf.len();
    let unique = flag_has(&race.flags, RF_SIZE, RF_UNIQUE);
    let name = race.name.as_deref().unwrap_or(c"");
    let count = msg.count;
    if msg.invisible {
        if count == 1 {
            my_strcpy(buf, c"It", capacity);
        } else {
            strnfmt(
                buf,
                capacity,
                Some(c"%d monsters"),
                &[VariadicArg::Signed(i64::from(count))],
            );
        }
    } else {
        if unique {
            my_strcpy(buf, name, capacity);
        } else if count == 1 {
            my_strcpy(buf, c"The ", capacity);
            my_strcat(buf, name, capacity);
        } else {
            strnfmt(
                buf,
                capacity,
                Some(c"%d "),
                &[VariadicArg::Signed(i64::from(count))],
            );
            my_strcat(buf, race.plural.as_deref().unwrap_or(name), capacity);
            if race.plural.is_none() {
                plural_aux(buf, capacity);
            }
        }
        if flag_has(&race.flags, RF_SIZE, RF_NAME_COMMA) {
            my_strcat(buf, c",", capacity);
        }
    }
    if msg.offscreen {
        my_strcat(buf, c" (offscreen)", capacity);
    }
    my_strcat(buf, c" ", capacity);
}

fn pain_text<'a>(data: &'a GameData, race: &MonsterRace, code: i32) -> Option<&'a CStr> {
    let index = usize::try_from(code - MON_MSG_95).ok()?;
    let base = data.monster_bases.get(race.base?.0 as usize)?;
    let pain = data.monster_pain.get(usize::from(base.pain?.0))?;
    pain.messages.get(index)?.as_deref()
}

/// Expand bracketed singular and plural choices into a NUL-terminated buffer.
/// Port of `src/mon-msg.c:get_message_text:376-429`.
fn render_template(buf: &mut [u8], source: &[u8], plural: bool) {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Part {
        Literal,
        Singular,
        Plural,
    }

    let Some(limit) = buf.len().checked_sub(1) else {
        return;
    };
    let mut part = Part::Literal;
    let mut pos = 0;
    for &byte in source {
        if pos == limit {
            break;
        }
        let selected = match part {
            Part::Literal => true,
            Part::Singular => !plural,
            Part::Plural => plural,
        };
        match (part, byte) {
            (Part::Literal, b'[') => part = Part::Singular,
            (Part::Singular, b'|') => part = Part::Plural,
            (Part::Singular | Part::Plural, b']') => part = Part::Literal,
            _ if selected => {
                buf[pos] = byte;
                pos += 1;
            }
            _ => {}
        }
    }
    assert!(part == Part::Literal);
    buf[pos] = 0;
}

/// Select the display and sound category of a pending message.
/// Port of `src/mon-msg.c:get_message_type:450-466`.
fn get_message_type(data: &GameData, kind: u32, race: &MonsterRace) -> u32 {
    if kind != MSG_KILL as u32 || !flag_has(&race.flags, RF_SIZE, RF_UNIQUE) {
        return kind;
    }
    let final_base = lookup_monster_base(&data.monster_bases, Some(c"Morgoth"));
    if final_base.is_some() && race.base == final_base {
        MSG_KILL_KING as u32
    } else {
        MSG_KILL_UNIQUE as u32
    }
}

/// Render one pending entry and publish it through the ordinary message log.
/// Port of `src/mon-msg.c:show_message:471-506`.
fn show_message(
    game_data: &GameData,
    player: &Player,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    entry: &MonsterRaceMessage,
) {
    let Some(race) = game_data.monsters.records.get(entry.race.0 as usize) else {
        return;
    };
    let template = MESSAGE_TEMPLATES[entry.code as usize];
    let kind = get_message_type(game_data, template.kind, race);
    let mut subject = [0; 60];
    let mut body = [0; 60];
    if !template.omit_subject {
        get_subject(&mut subject, race, entry);
    }
    let source = if (MON_MSG_95..=MON_MSG_0).contains(&entry.code) {
        pain_text(game_data, race, entry.code).map_or(template.text.as_bytes(), CStr::to_bytes)
    } else {
        template.text.as_bytes()
    };
    render_template(&mut body, source, entry.count > 1);

    let subject = CStr::from_bytes_until_nul(&subject).expect("terminated subject");
    let body = CStr::from_bytes_until_nul(&body).expect("terminated message");
    let mut args = vec![
        VariadicArg::Text(subject.into()),
        VariadicArg::Text(body.into()),
    ];
    let fmt = match entry.damage {
        Some(amount) if entry.count <= 1 => {
            args.push(VariadicArg::Signed(i64::from(amount)));
            c"%s%s (%d)"
        }
        Some(amount) => {
            let count = entry.count;
            let average = amount / count + i32::from(amount % count >= (count + 1) / 2);
            args.push(VariadicArg::Signed(i64::from(average)));
            c"%s%s (average %d)"
        }
        None => c"%s%s",
    };
    msgt(player, messages, event_bus, kind, Some(fmt), &args);
}

/// Flush in delay order, preserving insertion order inside each class.
/// Port of `src/mon-msg.c:show_monster_messages:511-526`.
pub fn show_monster_messages(
    game_data: &GameData,
    player: &Player,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    queue: &mut MonsterMessageQueue,
) {
    for delay in [
        MonsterMessageDelay::Immediate,
        MonsterMessageDelay::Deferred,
        MonsterMessageDelay::Death,
    ] {
        for entry in queue.pending.iter().filter(|entry| entry.delay == delay) {
            show_message(game_data, player, messages, event_bus, entry);
        }
    }
    queue.pending.clear();
    queue.history.clear();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::base::bitflag::flag_on;
    use crate::game::message::{message_str, message_type, messages_init};
    use crate::list::mon_temp_flags::MFLAG_VISIBLE;
    use crate::mon::types::{MonsterBase, MonsterPain, MonsterPainId, MFLAG_SIZE};
    use crate::types::misc::MonsterBaseId;

    fn monster(slot: i32, race: u32) -> Monster {
        let mut mon = Monster {
            midx: slot,
            hp: 100,
            race: Some(MonsterRaceId(race)),
            ..Monster::default()
        };
        flag_on(&mut mon.mflag, MFLAG_SIZE, MFLAG_VISIBLE);
        mon
    }

    #[test]
    fn separate_history_flags_and_damage_preserve_the_first_entry() {
        let mut upkeep = PlayerUpkeep::default();
        let mut queue = MonsterMessageQueue::default();
        let first = monster(1, 0);
        let chunk = ChunkId(0);

        assert!(add_monster_message(
            &mut upkeep,
            &mut queue,
            chunk,
            &first,
            true,
            MON_MSG_50,
            true
        ));
        assert_eq!(upkeep.notice, PN_MON_MESSAGE);
        upkeep.notice = 0;
        assert!(!add_monster_message(
            &mut upkeep,
            &mut queue,
            chunk,
            &first,
            false,
            MON_MSG_50,
            false
        ));
        assert_eq!(queue.pending[0].count, 1);

        // A matching slot in another chunk stacks but does not signal a new entry.
        assert!(!add_monster_message(
            &mut upkeep,
            &mut queue,
            ChunkId(1),
            &first,
            true,
            MON_MSG_50,
            false
        ));
        assert_eq!(queue.pending[0].count, 2);
        assert!(queue.pending[0].delay == MonsterMessageDelay::Deferred);
        assert_eq!(upkeep.notice, 0);

        let second = monster(2, 0);
        assert!(add_monster_message_show_damage(
            &mut upkeep,
            &mut queue,
            chunk,
            &second,
            true,
            MON_MSG_50,
            false,
            0
        ));
        let third = monster(3, 0);
        assert!(add_monster_message(
            &mut upkeep,
            &mut queue,
            chunk,
            &third,
            false,
            MON_MSG_50,
            false
        ));
        let mut fourth = monster(4, 0);
        fourth.mflag.fill(0);
        assert!(add_monster_message(
            &mut upkeep,
            &mut queue,
            chunk,
            &fourth,
            true,
            MON_MSG_50,
            false
        ));

        assert_eq!(queue.pending.len(), 4);
        assert_eq!(queue.history.len(), 5);
        assert_eq!(queue.pending[1].damage, Some(0));
        assert!(queue.pending[2].offscreen);
        assert!(queue.pending[3].invisible);
    }

    #[test]
    fn full_pending_queue_still_stacks_and_history_stops_at_its_bound() {
        let mut upkeep = PlayerUpkeep::default();
        let mut queue = MonsterMessageQueue::default();
        let chunk = ChunkId(0);
        for race in 0..MAX_STORED_MON_MSG as u32 {
            let mon = monster(race as i32 + 1, race);
            assert!(add_monster_message(
                &mut upkeep,
                &mut queue,
                chunk,
                &mon,
                true,
                MON_MSG_50,
                false
            ));
        }

        let overflow = monster(801, MAX_STORED_MON_MSG as u32);
        assert!(!add_monster_message(
            &mut upkeep,
            &mut queue,
            chunk,
            &overflow,
            true,
            MON_MSG_50,
            false
        ));
        assert_eq!(queue.history.len(), MAX_STORED_MON_MSG);

        for race in 0..MAX_STORED_MON_MSG as u32 {
            let mon = monster(race as i32 + 401, race);
            assert!(!add_monster_message(
                &mut upkeep,
                &mut queue,
                chunk,
                &mon,
                true,
                MON_MSG_50,
                false
            ));
        }

        let unrecorded = monster(802, 0);
        for _ in 0..2 {
            assert!(!add_monster_message(
                &mut upkeep,
                &mut queue,
                chunk,
                &unrecorded,
                true,
                MON_MSG_50,
                false
            ));
        }
        assert_eq!(queue.pending.len(), MAX_STORED_MON_MSG);
        assert_eq!(queue.history.len(), MAX_STORED_MON_CODES);
        assert_eq!(queue.pending[0].count, 4);
        assert!(queue.pending[1..].iter().all(|entry| entry.count == 2));
    }

    #[test]
    fn coded_pain_and_damage_totals_use_the_reference_boundaries() {
        let mut upkeep = PlayerUpkeep::default();
        let mut queue = MonsterMessageQueue::default();
        let chunk = ChunkId(0);
        let mon = monster(1, 0);
        for (damage, code) in [
            (0, MON_MSG_UNHARMED),
            (5, MON_MSG_75),
            (33, MON_MSG_50),
            (99, MON_MSG_35),
            (185, MON_MSG_20),
            (399, MON_MSG_10),
            (899, MON_MSG_0),
        ] {
            assert_eq!(get_pain_msg_code(&mon, damage), code);
        }
        message_pain_show_damage(&mut upkeep, &mut queue, chunk, &mon, true, -1);
        assert_eq!(queue.pending[0].damage, None);

        for (race, bound, amount) in [(0, i32::MAX, 1), (1, i32::MIN, -1)] {
            let first = monster(1, race);
            let second = monster(2, race);
            let chunk = ChunkId(race as usize);
            assert!(add_monster_message_show_damage(
                &mut upkeep,
                &mut queue,
                chunk,
                &first,
                true,
                MON_MSG_50,
                false,
                bound
            ));
            assert!(!add_monster_message_show_damage(
                &mut upkeep,
                &mut queue,
                chunk,
                &second,
                true,
                MON_MSG_50,
                false,
                amount
            ));
            assert_eq!(queue.pending.last().unwrap().damage, Some(bound));
        }
    }

    #[test]
    fn flush_expands_synthetic_text_in_delay_order_and_clears_history() {
        let mut game = GameData::default();
        game.monster_bases.push(MonsterBase {
            pain: Some(MonsterPainId(0)),
            ..MonsterBase::default()
        });
        let mut pain = MonsterPain::default();
        pain.messages[0] = Some(c"click[s|].".to_owned());
        pain.messages[6] = Some(c"pulse[s| gently].".to_owned());
        game.monster_pain.push(pain);
        game.monsters.records.push(MonsterRace {
            name: Some(c"spark".to_owned()),
            base: Some(MonsterBaseId(0)),
            ..MonsterRace::default()
        });
        let mut unique = MonsterRace {
            name: Some(c"Practice sentinel".to_owned()),
            base: Some(MonsterBaseId(0)),
            ..MonsterRace::default()
        };
        flag_on(&mut unique.flags, RF_SIZE, RF_UNIQUE);
        game.monsters.records.push(unique);

        let mut queue = MonsterMessageQueue::default();
        let mut player = Player::default();
        let mut messages = Messages::default();
        let mut events = EventBus::default();
        messages_init(&mut messages);
        let chunk = ChunkId(0);
        let death = monster(1, 1);
        let first = monster(2, 0);
        let second = monster(3, 0);
        let mut immediate = monster(4, 0);
        immediate.mflag.fill(0);

        add_monster_message(
            &mut player.upkeep,
            &mut queue,
            chunk,
            &death,
            true,
            MON_MSG_DIE,
            false,
        );
        add_monster_message_show_damage(
            &mut player.upkeep,
            &mut queue,
            chunk,
            &first,
            true,
            MON_MSG_95,
            true,
            6,
        );
        add_monster_message_show_damage(
            &mut player.upkeep,
            &mut queue,
            chunk,
            &second,
            true,
            MON_MSG_95,
            false,
            7,
        );
        add_monster_message(
            &mut player.upkeep,
            &mut queue,
            chunk,
            &immediate,
            false,
            MON_MSG_0,
            false,
        );

        show_monster_messages(&game, &player, &mut messages, &mut events, &mut queue);
        assert_eq!(message_str(&messages, 2), c"It (offscreen) pulses.");
        assert_eq!(message_str(&messages, 1), c"2 sparks click. (average 7)");
        assert_eq!(message_type(&messages, 0), MSG_KILL_UNIQUE as u16);
        assert!(queue.pending.is_empty());
        assert!(queue.history.is_empty());
        assert!(add_monster_message(
            &mut player.upkeep,
            &mut queue,
            chunk,
            &immediate,
            false,
            MON_MSG_0,
            false
        ));
    }
}
