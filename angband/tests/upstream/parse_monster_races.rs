use super::{parse, RunOptions, TestCase, TestResult, TEST_COLORS};
use crate::{ok, require};
use angband::base::bitflag::flag_on;
use angband::base::color::{COLOUR_L_GREEN, COLOUR_L_RED, COLOUR_VIOLET};
use angband::data::monster::{init_parse_monster, MonsterLookups, MonsterParse};
use angband::data::parser::{parser_priv, Parser, ParserError};
use angband::game::event::EventBus;
use angband::game::message::{messages_init, Messages};
use angband::list::mon_race_flags::{RF_MALE, RF_UNAWARE, RF_UNIQUE};
use angband::list::mon_spells::{
    RSF_BA_ACID, RSF_BLINK, RSF_BOULDER, RSF_BR_DARK, RSF_SCARE, RSF_SHRIEK, RSF_SPIT, RSF_S_HOUND,
    RSF_TRAPS, RSF_WOUND,
};
use angband::list::tvals::{TV_CHEST, TV_LIGHT};
use angband::mon::types::{
    BlowEffect, BlowEffectId, BlowMethod, BlowMethodId, MonsterAltmsgType, MonsterBase,
    MonsterGroupRole, MonsterRace,
};
use angband::obj::types::ObjectKind;
use angband::types::misc::{AngbandConstants, MonsterBaseId, ObjectKindId, RF_SIZE, RSF_SIZE};
use std::ffi::CStr;
use std::process::ExitCode;
use std::sync::LazyLock;

static BASES: LazyLock<[MonsterBase; 1]> = LazyLock::new(|| {
    [MonsterBase {
        name: Some(c"townsfolk".to_owned()),
        ..MonsterBase::default()
    }]
});
static METHODS: LazyLock<[BlowMethod; 3]> = LazyLock::new(|| {
    [
        BlowMethod::default(),
        BlowMethod {
            name: Some(c"CLAW".to_owned()),
            next: Some(BlowMethodId(2)),
            ..BlowMethod::default()
        },
        BlowMethod {
            name: Some(c"BITE".to_owned()),
            ..BlowMethod::default()
        },
    ]
});
static EFFECTS: LazyLock<[BlowEffect; 2]> = LazyLock::new(|| {
    [
        BlowEffect {
            name: Some(c"NONE".to_owned()),
            next: Some(BlowEffectId(1)),
            ..BlowEffect::default()
        },
        BlowEffect {
            name: Some(c"FIRE".to_owned()),
            ..BlowEffect::default()
        },
    ]
});
static KINDS: LazyLock<Vec<ObjectKind>> = LazyLock::new(|| {
    let mut kinds = vec![ObjectKind::default()];
    for (name, tval, sval) in [
        (c"& Small wooden chest~", TV_CHEST, 1),
        (c"& Small iron chest~", TV_CHEST, 2),
        (c"& Wooden Torch~", TV_LIGHT, 1),
    ] {
        kinds.push(ObjectKind {
            name: Some(name.to_owned()),
            tval,
            sval,
            kidx: kinds.len() as u32,
            ..ObjectKind::default()
        });
    }
    kinds
});

struct RaceFixture {
    messages: Messages,
    events: EventBus,
}

impl RaceFixture {
    fn parser(&mut self) -> Parser<MonsterParse<'_>> {
        init_parse_monster(
            MonsterLookups {
                bases: &BASES[..],
                kinds: &KINDS,
                methods: &METHODS[..],
                effects: &EFFECTS[..],
                colors: &TEST_COLORS,
                messages: &mut self.messages,
                event_bus: &mut self.events,
            },
            &AngbandConstants {
                max_depth: 128,
                max_sight: 20,
                ..AngbandConstants::default()
            },
        )
        .expect("monster parser initialized")
    }

    fn record_parser(&mut self) -> Parser<MonsterParse<'_>> {
        let mut p = self.parser();
        assert_eq!(
            parse(&mut p, c"name:Example, the visitor"),
            ParserError::None
        );
        p
    }
}

fn setup(_: &RunOptions) -> Result<RaceFixture, String> {
    let mut messages = Messages::default();
    messages_init(&mut messages);
    Ok(RaceFixture {
        messages,
        events: EventBus::default(),
    })
}

fn teardown(_: &mut RaceFixture) -> Result<(), String> {
    Ok(())
}

fn race<'p>(p: &'p mut Parser<MonsterParse<'_>>) -> &'p mut MonsterRace {
    parser_priv(p).unwrap().table.records.last_mut().unwrap()
}

// src/tests/parse/r-info.c:test_missing_header_record0:164-235.
fn missing_header_record0(fixture: &mut RaceFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.parser();
    require!(parser_priv(&mut p).unwrap().table.records.is_empty());
    for line in [
        c"plural:red-hatted elves",
        c"base:townsfolk",
        c"glyph:!",
        c"color:r",
        c"speed:110",
        c"hit-points:3",
        c"light:-2",
        c"hearing:30",
        c"smell:50",
        c"armor-class:36",
        c"sleepiness:45",
        c"depth:15",
        c"rarity:2",
        c"experience:25",
        c"blow:CLAW:FIRE:9d12",
        c"flags:IM_POIS",
        c"flags-off:HURT_COLD",
        c"desc:example",
        c"innate-freq:4",
        c"spell-freq:12",
        c"spell-power:4",
        c"spells:WOUND | SCARE",
        c"message-vis:WOUND:example",
        c"message-invis:WOUND:example",
        c"message-miss:WOUND:example",
        c"drop:chest:small wooden chest:20:1:1",
        c"drop-base:light:5:1:1",
        c"friends:20:1d2:example",
        c"friends-base:20:1d3:townsfolk",
        c"mimic:chest:small wooden chest",
        c"shape:townsfolk",
        c"color-cycle:fancy:crystal",
    ] {
        require!(parse(&mut p, line) == ParserError::MissingRecordHeader);
    }
    ok!()
}

// src/tests/parse/r-info.c:test_name0:237-246.
fn name0(fixture: &mut RaceFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(race(&mut p).name.as_deref() == Some(c"Example, the visitor"));
    ok!()
}

// src/tests/parse/r-info.c:test_plural0:248-266.
fn plural0(fixture: &mut RaceFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(parse(&mut p, c"plural:") == ParserError::None);
    require!(race(&mut p).plural.is_none());
    require!(parse(&mut p, c"plural:red-hatted elves") == ParserError::None);
    require!(race(&mut p).plural.as_deref() == Some(c"red-hatted elves"));
    ok!()
}

// src/tests/parse/r-info.c:test_base0:268-279.
fn base0(fixture: &mut RaceFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(parse(&mut p, c"base:townsfolk") == ParserError::None);
    require!(race(&mut p).base == Some(MonsterBaseId(0)));
    ok!()
}

// src/tests/parse/r-info.c:test_glyph0:290-316.
fn glyph0(fixture: &mut RaceFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    for (line, glyph) in [(c"glyph:!", '!'), (c"glyph:¥", '¥')] {
        require!(parse(&mut p, line) == ParserError::None);
        require!(race(&mut p).d_char == glyph as i32);
    }
    ok!()
}

// src/tests/parse/r-info.c:test_color0:318-336.
fn color0(fixture: &mut RaceFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    for (line, color) in [
        (c"color:v", COLOUR_VIOLET),
        (c"color:Light Green", COLOUR_L_GREEN),
        (c"color:light red", COLOUR_L_RED),
    ] {
        require!(parse(&mut p, line) == ParserError::None);
        require!(race(&mut p).d_attr == color);
    }
    ok!()
}

macro_rules! number_case {
    ($name:ident, $field:ident, $line:literal, $value:literal) => {
        fn $name(fixture: &mut RaceFixture, _: &RunOptions) -> TestResult {
            let mut p = fixture.record_parser();
            require!(parse(&mut p, $line) == ParserError::None);
            require!(race(&mut p).$field == $value);
            ok!()
        }
    };
}

// src/tests/parse/r-info.c:test_speed0:338-347.
number_case!(speed0, speed, c"speed:7", 7);
// src/tests/parse/r-info.c:test_hp0:349-358.
number_case!(hp0, avg_hp, c"hit-points:500", 500);
// src/tests/parse/r-info.c:test_hearing0:360-369.
number_case!(hearing0, hearing, c"hearing:80", 80);
// src/tests/parse/r-info.c:test_smell0:371-380.
number_case!(smell0, smell, c"smell:30", 30);
// src/tests/parse/r-info.c:test_ac0:382-391.
number_case!(ac0, ac, c"armor-class:22", 22);
// src/tests/parse/r-info.c:test_sleep0:393-402.
number_case!(sleep0, sleep, c"sleepiness:3", 3);
// src/tests/parse/r-info.c:test_depth0:404-413.
number_case!(depth0, level, c"depth:42", 42);
// src/tests/parse/r-info.c:test_rarity0:424-433.
number_case!(rarity0, rarity, c"rarity:11", 11);
// src/tests/parse/r-info.c:test_mexp0:435-444.
number_case!(mexp0, mexp, c"experience:4", 4);
// src/tests/parse/r-info.c:test_innate_freq0:600-609.
number_case!(innate_freq0, freq_innate, c"innate-freq:10", 10);
// src/tests/parse/r-info.c:test_spell_freq0:624-633.
number_case!(spell_freq0, freq_spell, c"spell-freq:4", 25);
// src/tests/parse/r-info.c:test_spell_power0:648-658.
number_case!(spell_power0, spell_power, c"spell-power:15", 15);

macro_rules! rejected {
    ($name:ident, [$(($line:literal, $error:ident)),+ $(,)?]) => {
        fn $name(fixture: &mut RaceFixture, _: &RunOptions) -> TestResult {
            let mut p = fixture.record_parser();
            $(require!(parse(&mut p, $line) == ParserError::$error);)+
            ok!()
        }
    };
}

// src/tests/parse/r-info.c:test_base_bad0:281-288,test_depth_bad0:415-422,test_mexp_bad0:446-453.
rejected!(base_bad0, [(c"base:xyzzy", InvalidMonsterBase)]);
rejected!(
    depth_bad0,
    [(c"depth:-1", InvalidValue), (c"depth:129", InvalidValue)]
);
rejected!(
    mexp_bad0,
    [
        (c"experience:-1", InvalidValue),
        (c"experience:16909320", InvalidValue)
    ]
);

macro_rules! blow_case {
    ($name:ident, $line:literal, $method:literal, $count:literal, $sides:literal) => {
        fn $name(fixture: &mut RaceFixture, _: &RunOptions) -> TestResult {
            let mut p = fixture.record_parser();
            require!(parse(&mut p, $line) == ParserError::None);
            let blow = race(&mut p).blow.last().unwrap();
            require!(blow.method == Some(BlowMethodId($method)));
            require!(blow.effect == Some(BlowEffectId(1)));
            require!(blow.dice.dice == $count && blow.dice.sides == $sides);
            ok!()
        }
    };
}

// src/tests/parse/r-info.c:test_blow0:455-473,test_blow1:475-493,test_blow_bad0:495-505.
blow_case!(blow0, c"blow:CLAW:FIRE:9d12", 1, 9, 12);
blow_case!(blow1, c"blow:BITE:FIRE:6d8:0", 2, 6, 8);
rejected!(
    blow_bad0,
    [
        (c"blow:XYZZY", UnrecognisedBlow),
        (c"blow:BITE:XYZZY", InvalidEffect)
    ]
);

fn flags<const N: usize>(ids: &[i32]) -> [u8; N] {
    let mut flags = [0; N];
    for &id in ids {
        flag_on(&mut flags, N, id);
    }
    flags
}

// src/tests/parse/r-info.c:test_flags0:507-535.
fn flags0(fixture: &mut RaceFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(parse(&mut p, c"flags:") == ParserError::None);
    require!(race(&mut p).flags == [0; RF_SIZE]);
    require!(parse(&mut p, c"flags:UNAWARE") == ParserError::None);
    require!(parse(&mut p, c"flags:UNIQUE | MALE") == ParserError::None);
    require!(race(&mut p).flags == flags(&[RF_UNAWARE, RF_UNIQUE, RF_MALE]));
    ok!()
}

// src/tests/parse/r-info.c:test_flags_bad0:537-544.
rejected!(flags_bad0, [(c"flags:XYZZY", InvalidFlag)]);

// src/tests/parse/r-info.c:test_flags_off0:546-576.
fn flags_off0(fixture: &mut RaceFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    let original = flags(&[RF_UNAWARE, RF_UNIQUE, RF_MALE]);
    race(&mut p).flags = original;
    require!(parse(&mut p, c"flags-off:") == ParserError::None);
    require!(race(&mut p).flags == original);
    require!(parse(&mut p, c"flags-off:UNIQUE") == ParserError::None);
    require!(parse(&mut p, c"flags-off:MALE | UNAWARE") == ParserError::None);
    require!(race(&mut p).flags == [0; RF_SIZE]);
    ok!()
}

// src/tests/parse/r-info.c:test_flags_off_bad0:578-585.
rejected!(flags_off_bad0, [(c"flags-off:XYZZY", InvalidFlag)]);

// src/tests/parse/r-info.c:test_desc0:587-598.
fn desc0(fixture: &mut RaceFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(parse(&mut p, c"desc:foo bar ") == ParserError::None);
    require!(parse(&mut p, c"desc: baz") == ParserError::None);
    require!(race(&mut p).text.as_deref() == Some(c"foo bar  baz"));
    ok!()
}

// src/tests/parse/r-info.c:test_innate_freq_bad0:611-622,test_spell_freq_bad0:635-646.
rejected!(
    innate_freq_bad0,
    [
        (c"innate-freq:0", InvalidSpellFreq),
        (c"innate-freq:-2", InvalidSpellFreq),
        (c"innate-freq:101", InvalidSpellFreq),
    ]
);
rejected!(
    spell_freq_bad0,
    [
        (c"spell-freq:0", InvalidSpellFreq),
        (c"spell-freq:-5", InvalidSpellFreq),
        (c"spell-freq:101", InvalidSpellFreq),
    ]
);

// src/tests/parse/r-info.c:test_spells0:660-704.
fn spells0(fixture: &mut RaceFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(parse(&mut p, c"spells:SCARE") == ParserError::None);
    require!(parse(&mut p, c"spells:BR_DARK | S_HOUND") == ParserError::None);
    require!(race(&mut p).spell_flags == flags(&[RSF_SCARE, RSF_BR_DARK, RSF_S_HOUND]));

    race(&mut p).spell_flags = [0; RSF_SIZE];
    race(&mut p).freq_innate = 0;
    require!(parse(&mut p, c"spells:SHRIEK") == ParserError::None);
    require!(race(&mut p).freq_innate != 0);
    require!(race(&mut p).spell_flags == flags(&[RSF_SHRIEK]));

    race(&mut p).spell_flags = [0; RSF_SIZE];
    race(&mut p).freq_spell = 0;
    require!(parse(&mut p, c"spells:BA_ACID") == ParserError::None);
    require!(race(&mut p).freq_spell != 0);
    require!(race(&mut p).spell_flags == flags(&[RSF_BA_ACID]));
    ok!()
}

// src/tests/parse/r-info.c:test_spells_bad0:706-713.
rejected!(spells_bad0, [(c"spells:XYZZY", InvalidFlag)]);

// src/tests/parse/r-info.c:has_alternate_message:151-162.
fn has_message(
    p: &mut Parser<MonsterParse<'_>>,
    index: i32,
    kind: MonsterAltmsgType,
    text: &CStr,
) -> bool {
    let table = &parser_priv(p).unwrap().table;
    let mut next = table.records.last().unwrap().spell_msgs;
    while let Some(id) = next {
        let entry = &table.spell_messages[id.0];
        if i32::from(entry.index) == index
            && entry.msg_type == kind
            && entry.message.as_deref() == Some(text)
        {
            return true;
        }
        next = entry.next;
    }
    false
}

macro_rules! message_case {
    ($name:ident, $kind:ident, $empty:literal => $first:ident, $text:literal => $second:ident, $message:literal) => {
        fn $name(fixture: &mut RaceFixture, _: &RunOptions) -> TestResult {
            let mut p = fixture.record_parser();
            require!(parse(&mut p, $empty) == ParserError::None);
            require!(has_message(&mut p, $first, MonsterAltmsgType::$kind, c""));
            require!(parse(&mut p, $text) == ParserError::None);
            require!(has_message(
                &mut p,
                $second,
                MonsterAltmsgType::$kind,
                $message
            ));
            ok!()
        }
    };
}

// src/tests/parse/r-info.c:test_messagevis0:715-733,test_messagevis_bad0:735-741.
message_case!(messagevis0, MON_ALTMSG_SEEN, c"message-vis:TRAPS" => RSF_TRAPS, c"message-vis:WOUND:{name} curses" => RSF_WOUND, c"{name} curses");
rejected!(
    messagevis_bad0,
    [(c"message-vis:XYZZY:example", InvalidSpellName)]
);
// src/tests/parse/r-info.c:test_messageinvis0:743-761,test_messageinvis_bad0:763-769.
message_case!(messageinvis0, MON_ALTMSG_UNSEEN, c"message-invis:BLINK" => RSF_BLINK, c"message-invis:SHRIEK:Something shouts." => RSF_SHRIEK, c"Something shouts.");
rejected!(
    messageinvis_bad0,
    [(c"message-invis:XYZZY:Something whispers.", InvalidSpellName)]
);
// src/tests/parse/r-info.c:test_messagemiss0:771-790,test_messagemiss_bad0:792-798.
message_case!(messagemiss0, MON_ALTMSG_MISS, c"message-miss:SPIT" => RSF_SPIT, c"message-miss:BOULDER:{name} misses." => RSF_BOULDER, c"{name} misses.");
rejected!(
    messagemiss_bad0,
    [(c"message-miss:XYZZY:example", InvalidSpellName)]
);

// src/tests/parse/r-info.c:test_drop0:800-816.
fn drop0(fixture: &mut RaceFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(parse(&mut p, c"drop:light:wooden torch:10:1:2") == ParserError::None);
    let table = &parser_priv(&mut p).unwrap().table;
    let drop = &table.drops[table.records[0].drops.unwrap().0];
    require!(drop.kind == Some(ObjectKindId(3)));
    require!(drop.percent_chance == 10 && drop.min == 1 && drop.max == 2);
    ok!()
}

// src/tests/parse/r-info.c:test_drop_bad0:818-835.
rejected!(
    drop_bad0,
    [
        (c"drop:xyzzy:small wooden chest:5:1:1", UnrecognisedTval),
        (c"drop:light:xyzzy:10:1:3", UnrecognisedSval),
        (c"drop:light:wooden torch:8:1:100", InvalidItemNumber),
        (c"drop:light:wooden torch:8:100:3", InvalidItemNumber),
        (c"drop:light:wooden torch:8:100:105", InvalidItemNumber),
    ]
);

// src/tests/parse/r-info.c:test_drop_base0:837-852.
fn drop_base0(fixture: &mut RaceFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(parse(&mut p, c"drop-base:light:10:1:2") == ParserError::None);
    let table = &parser_priv(&mut p).unwrap().table;
    let drop = &table.drops[table.records[0].drops.unwrap().0];
    require!(drop.kind.is_none() && drop.tval == TV_LIGHT as u32);
    require!(drop.percent_chance == 10 && drop.min == 1 && drop.max == 2);
    ok!()
}

// src/tests/parse/r-info.c:test_drop_base_bad0:854-868.
rejected!(
    drop_base_bad0,
    [
        (c"drop-base:xyzzy:5:1:4", UnrecognisedTval),
        (c"drop-base:light:10:1:100", InvalidItemNumber),
        (c"drop-base:light:20:101:3", InvalidItemNumber),
        (c"drop-base:light:14:100:108", InvalidItemNumber),
    ]
);

// src/tests/parse/r-info.c:test_friends0:870-910.
fn friends0(fixture: &mut RaceFixture, _: &RunOptions) -> TestResult {
    use MonsterGroupRole::{MON_GROUP_BODYGUARD, MON_GROUP_MEMBER, MON_GROUP_SERVANT};
    let mut p = fixture.record_parser();
    for (line, name, chance, dice, sides, role) in [
        (
            c"friends:15:1d2:example",
            c"example",
            15,
            1,
            2,
            MON_GROUP_MEMBER,
        ),
        (
            c"friends:25:2d1:agent:servant",
            c"agent",
            25,
            2,
            1,
            MON_GROUP_SERVANT,
        ),
        (
            c"friends:75:1d3:guard:bodyguard",
            c"guard",
            75,
            1,
            3,
            MON_GROUP_BODYGUARD,
        ),
    ] {
        require!(parse(&mut p, line) == ParserError::None);
        let table = &parser_priv(&mut p).unwrap().table;
        let friend = &table.friends[table.records[0].friends.unwrap().0];
        require!(friend.name.as_deref() == Some(name) && friend.role == role);
        require!(
            friend.percent_chance == chance
                && friend.number_dice == dice
                && friend.number_side == sides
        );
    }
    ok!()
}

// src/tests/parse/r-info.c:test_friends_bad0:912-920.
rejected!(
    friends_bad0,
    [(c"friends:5:1d2:example:xyzzy", InvalidMonsterRole)]
);

// src/tests/parse/r-info.c:test_friends_base0:922-966.
fn friends_base0(fixture: &mut RaceFixture, _: &RunOptions) -> TestResult {
    use MonsterGroupRole::{MON_GROUP_BODYGUARD, MON_GROUP_MEMBER, MON_GROUP_SERVANT};
    let mut p = fixture.record_parser();
    for (line, chance, sides, role) in [
        (c"friends-base:20:1d3:townsfolk", 20, 3, MON_GROUP_MEMBER),
        (
            c"friends-base:5:1d6:townsfolk:servant",
            5,
            6,
            MON_GROUP_SERVANT,
        ),
        (
            c"friends-base:10:1d2:townsfolk:bodyguard",
            10,
            2,
            MON_GROUP_BODYGUARD,
        ),
    ] {
        require!(parse(&mut p, line) == ParserError::None);
        let table = &parser_priv(&mut p).unwrap().table;
        let friend = &table.friends_bases[table.records[0].friends_base.unwrap().0];
        require!(friend.base == Some(MonsterBaseId(0)) && friend.role == role);
        require!(
            friend.percent_chance == chance
                && friend.number_dice == 1
                && friend.number_side == sides
        );
    }
    ok!()
}

// src/tests/parse/r-info.c:test_friends_base_bad0:968-978.
fn friends_base_bad0(fixture: &mut RaceFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(parse(&mut p, c"friends-base:15:1d2:xyzzy") != ParserError::None);
    require!(
        parse(&mut p, c"friends-base:20:1d3:townsfolk:xyzzy") == ParserError::InvalidMonsterRole
    );
    ok!()
}

// src/tests/parse/r-info.c:test_mimic0:980-994.
fn mimic0(fixture: &mut RaceFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(parse(&mut p, c"mimic:chest:small wooden chest") == ParserError::None);
    let table = &parser_priv(&mut p).unwrap().table;
    let mimic = &table.mimics[table.records[0].mimic_kinds.unwrap().0];
    require!(mimic.kind == Some(ObjectKindId(1)));
    ok!()
}

// src/tests/parse/r-info.c:test_mimic_bad0:996-1006.
rejected!(
    mimic_bad0,
    [
        (c"mimic:xyzzy:wooden torch", UnrecognisedTval),
        (c"mimic:light:xyzzy", UnrecognisedSval),
    ]
);

// src/tests/parse/r-info.c:test_shape0:1008-1039.
fn shape0(fixture: &mut RaceFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    for (line, name, base, count) in [
        (c"shape:townsfolk", c"townsfolk", Some(MonsterBaseId(0)), 1),
        (c"shape:example", c"example", None, 2),
    ] {
        require!(parse(&mut p, line) == ParserError::None);
        let table = &parser_priv(&mut p).unwrap().table;
        let shape = &table.shapes[table.records[0].shapes.unwrap().0];
        require!(shape.name.as_deref() == Some(name) && shape.base == base);
        require!(table.records[0].num_shapes == count);
    }
    ok!()
}

pub(super) fn run() -> ExitCode {
    super::suite_main(
        "parse/r-info",
        setup,
        teardown,
        &[
            TestCase {
                name: "missing_header_record0",
                function: missing_header_record0,
            },
            TestCase {
                name: "name0",
                function: name0,
            },
            TestCase {
                name: "plural0",
                function: plural0,
            },
            TestCase {
                name: "base0",
                function: base0,
            },
            TestCase {
                name: "base_bad0",
                function: base_bad0,
            },
            TestCase {
                name: "color0",
                function: color0,
            },
            TestCase {
                name: "glyph0",
                function: glyph0,
            },
            TestCase {
                name: "speed0",
                function: speed0,
            },
            TestCase {
                name: "hp0",
                function: hp0,
            },
            TestCase {
                name: "hearing0",
                function: hearing0,
            },
            TestCase {
                name: "smell0",
                function: smell0,
            },
            TestCase {
                name: "ac0",
                function: ac0,
            },
            TestCase {
                name: "sleep0",
                function: sleep0,
            },
            TestCase {
                name: "depth0",
                function: depth0,
            },
            TestCase {
                name: "depth_bad0",
                function: depth_bad0,
            },
            TestCase {
                name: "rarity0",
                function: rarity0,
            },
            TestCase {
                name: "mexp0",
                function: mexp0,
            },
            TestCase {
                name: "mexp_bad0",
                function: mexp_bad0,
            },
            TestCase {
                name: "blow0",
                function: blow0,
            },
            TestCase {
                name: "blow1",
                function: blow1,
            },
            TestCase {
                name: "blow_bad0",
                function: blow_bad0,
            },
            TestCase {
                name: "flags0",
                function: flags0,
            },
            TestCase {
                name: "flags_bad0",
                function: flags_bad0,
            },
            TestCase {
                name: "flags_off0",
                function: flags_off0,
            },
            TestCase {
                name: "flags_off_bad0",
                function: flags_off_bad0,
            },
            TestCase {
                name: "desc0",
                function: desc0,
            },
            TestCase {
                name: "innate-freq0",
                function: innate_freq0,
            },
            TestCase {
                name: "innate-freq_bad0",
                function: innate_freq_bad0,
            },
            TestCase {
                name: "spell-freq0",
                function: spell_freq0,
            },
            TestCase {
                name: "spell-freq_bad0",
                function: spell_freq_bad0,
            },
            TestCase {
                name: "spell_power0",
                function: spell_power0,
            },
            TestCase {
                name: "spells0",
                function: spells0,
            },
            TestCase {
                name: "spells_bad0",
                function: spells_bad0,
            },
            TestCase {
                name: "message-vis0",
                function: messagevis0,
            },
            TestCase {
                name: "message-vis-bad0",
                function: messagevis_bad0,
            },
            TestCase {
                name: "message-invis0",
                function: messageinvis0,
            },
            TestCase {
                name: "message-invis-bad0",
                function: messageinvis_bad0,
            },
            TestCase {
                name: "message-miss0",
                function: messagemiss0,
            },
            TestCase {
                name: "message-miss-bad0",
                function: messagemiss_bad0,
            },
            TestCase {
                name: "drop0",
                function: drop0,
            },
            TestCase {
                name: "drop_bad0",
                function: drop_bad0,
            },
            TestCase {
                name: "drop-base0",
                function: drop_base0,
            },
            TestCase {
                name: "drop-base_bad0",
                function: drop_base_bad0,
            },
            TestCase {
                name: "friends0",
                function: friends0,
            },
            TestCase {
                name: "friends_bad0",
                function: friends_bad0,
            },
            TestCase {
                name: "friends-base0",
                function: friends_base0,
            },
            TestCase {
                name: "friends-base_bad0",
                function: friends_base_bad0,
            },
            TestCase {
                name: "mimic0",
                function: mimic0,
            },
            TestCase {
                name: "mimic_bad0",
                function: mimic_bad0,
            },
            TestCase {
                name: "shape0",
                function: shape0,
            },
        ],
    )
}
