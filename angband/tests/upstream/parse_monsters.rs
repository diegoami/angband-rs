#[path = "../common/mod.rs"]
mod common;
mod parse_monster_races;

use angband::base::bitflag::flag_on;
use angband::base::color::{Colors, COLOUR_L_GREEN, COLOUR_L_RED, COLOUR_ORANGE, COLOUR_YELLOW};
use angband::base::dice::dice_test_values;
use angband::base::util::{Log, TextHooks};
use angband::data::blow_effects::{cleanup_eff, finish_parse_eff, init_parse_eff, BlowEffectParse};
use angband::data::blow_methods::{
    cleanup_meth, finish_parse_meth, init_parse_meth, BlowMethodTable,
};
use angband::data::monster_spell::{init_parse_mon_spell, MonsterSpellParse};
use angband::data::parser::{parser_parse, parser_priv, Parser, ParserError};
use angband::data::pit::{cleanup_pits, finish_parse_pit, init_parse_pit, PitParse};
use angband::game::event::EventBus;
use angband::game::message::{messages_init, Messages};
use angband::list::effects::{EF_BALL, EF_BREATH, EF_DAMAGE, EF_TIMED_INC};
use angband::list::message::{MSG_MON_HIT, MSG_TELEPORT};
use angband::list::mon_race_flags::{
    RF_KILL_BODY, RF_KILL_WALL, RF_NO_CONF, RF_PASS_WALL, RF_SMART, RF_UNDEAD,
};
use angband::list::mon_spells::{RSF_BLINK, RSF_BR_COLD, RSF_BR_FIRE, RSF_CONF, RSF_SCARE};
use angband::list::object_flags::OF_PROT_BLIND;
use angband::list::player_timed::TMD_CONFUSED;
use angband::list::projections::{PROJ_ACID, PROJ_FIRE, PROJ_MISSILE, PROJ_POIS};
use angband::mon::types::{
    BlowEffect, BlowMethod, BlowMethodId, MonsterBase, MonsterRace, MonsterSpell, MonsterSpellLevel,
};
use angband::obj::types::Effect;
use angband::rules::effects::{EffectLookupContext, EffectStore};
use angband::types::misc::{
    AngbandConstants, MonsterBaseId, MonsterRaceId, PitProfile, RF_SIZE, RSF_SIZE,
};
use common::runner::{suite_main, RunOptions, TestCase, TestResult};
use std::ffi::CStr;
use std::process::ExitCode;
use std::sync::LazyLock;

type MethodParser = Parser<BlowMethodTable>;

struct TestLog;
impl Log for TestLog {}

fn parse<T>(p: &mut Parser<T>, line: &CStr) -> ParserError {
    parser_parse(p, line, &TextHooks::default(), &mut TestLog).expect("parser quit")
}

fn setup_method(_: &RunOptions) -> Result<MethodParser, String> {
    init_parse_meth().ok_or_else(|| "could not initialize blow method parser".to_owned())
}

fn teardown_method(p: &mut MethodParser) -> Result<(), String> {
    let parser = std::mem::replace(p, init_parse_meth().unwrap());
    let mut table = finish_parse_meth(parser, &mut AngbandConstants::default())
        .map_err(|error| format!("blow method finish failed with {error}"))?;
    cleanup_meth(&mut table);
    Ok(())
}

fn method(p: &mut MethodParser) -> &BlowMethod {
    parser_priv(p).unwrap().records.last().unwrap()
}

// src/tests/parse/blowm.c:test_missing_record_header0:31-40.
fn method_missing_header(p: &mut MethodParser, _: &RunOptions) -> TestResult {
    require!(parser_priv(p).unwrap().records.is_empty());
    require!(parse(p, c"act:hits {target}") == ParserError::MissingRecordHeader);
    ok!()
}

// src/tests/parse/blowm.c:test_name0:42-60.
fn method_name(p: &mut MethodParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"name:HIT") == ParserError::None);
    require!(
        *method(p)
            == BlowMethod {
                name: Some(c"HIT".to_owned()),
                ..BlowMethod::default()
            }
    );
    ok!()
}

macro_rules! method_flag_case {
    ($case:ident, $field:ident, $set:literal, $clear:literal) => {
        fn $case(p: &mut MethodParser, _: &RunOptions) -> TestResult {
            require!(parse(p, $set) == ParserError::None);
            require!(method(p).$field);
            require!(parse(p, $clear) == ParserError::None);
            require!(!method(p).$field);
            ok!()
        }
    };
}

// src/tests/parse/blowm.c:test_cut0:62-75.
method_flag_case!(method_cut, cut, c"cut:10", c"cut:0");
// src/tests/parse/blowm.c:test_stun0:77-90.
method_flag_case!(method_stun, stun, c"stun:2", c"stun:0");
// src/tests/parse/blowm.c:test_miss0:92-105.
method_flag_case!(method_miss, miss, c"miss:1", c"miss:0");
// src/tests/parse/blowm.c:test_phys0:107-120.
method_flag_case!(method_phys, phys, c"phys:5", c"phys:0");

// src/tests/parse/blowm.c:test_msg0:122-132.
fn method_msg(p: &mut MethodParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"msg:MON_HIT") == ParserError::None);
    require!(method(p).msgt == MSG_MON_HIT);
    ok!()
}

// src/tests/parse/blowm.c:test_msg_bad0:134-140.
fn method_bad_msg(p: &mut MethodParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"msg:XYZZY") == ParserError::InvalidMessage);
    ok!()
}

// src/tests/parse/blowm.c:test_act0:142-162.
fn method_act(p: &mut MethodParser, _: &RunOptions) -> TestResult {
    let old_count = method(p).num_messages;
    require!(parse(p, c"act:hits {target}") == ParserError::None);
    let first = method(p).messages.unwrap();
    require!(method(p).num_messages == old_count + 1);
    let table = parser_priv(p).unwrap();
    require!(table.messages[first.0].act_msg.as_deref() == Some(c"hits {target}"));

    require!(parse(p, c"act:slaps {target}") == ParserError::None);
    let second = method(p).messages.unwrap();
    require!(method(p).num_messages == old_count + 2);
    let table = parser_priv(p).unwrap();
    require!(table.messages[second.0].act_msg.as_deref() == Some(c"slaps {target}"));
    require!(table.messages[second.0].next == Some(first));
    ok!()
}

// src/tests/parse/blowm.c:test_desc0:164-180.
fn method_desc(p: &mut MethodParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"desc:hit") == ParserError::None);
    require!(method(p).desc.as_deref() == Some(c"hit"));
    require!(parse(p, c"desc: something") == ParserError::None);
    require!(method(p).desc.as_deref() == Some(c"hit something"));
    ok!()
}

fn method_finish(_: &mut MethodParser, options: &RunOptions) -> TestResult {
    let mut p = setup_method(options).unwrap();
    for line in [c"name:first\xFF", c"act:example\xFE", c"name:second"] {
        require!(parse(&mut p, line) == ParserError::None);
    }
    let mut constants = AngbandConstants::default();
    let table = finish_parse_meth(p, &mut constants).unwrap();
    require!(constants.blow_methods_max == 3);
    require!(table.records[0] == BlowMethod::default());
    require!(table.records[1].name.as_deref() == Some(c"second"));
    require!(table.records[1].next == Some(BlowMethodId(2)));
    require!(table.records[2].name.as_deref() == Some(c"first\xFF"));
    require!(table.records[2].next.is_none());
    let message = table.records[2].messages.unwrap();
    require!(table.messages[message.0].act_msg.as_deref() == Some(c"example\xFE"));
    ok!()
}

fn run_blow_methods() -> ExitCode {
    suite_main(
        "parse/blowm",
        setup_method,
        teardown_method,
        &[
            TestCase {
                name: "missing_record_header0",
                function: method_missing_header,
            },
            TestCase {
                name: "name0",
                function: method_name,
            },
            TestCase {
                name: "cut0",
                function: method_cut,
            },
            TestCase {
                name: "stun0",
                function: method_stun,
            },
            TestCase {
                name: "miss0",
                function: method_miss,
            },
            TestCase {
                name: "phys0",
                function: method_phys,
            },
            TestCase {
                name: "msg0",
                function: method_msg,
            },
            TestCase {
                name: "msg_bad0",
                function: method_bad_msg,
            },
            TestCase {
                name: "act0",
                function: method_act,
            },
            TestCase {
                name: "desc0",
                function: method_desc,
            },
            TestCase {
                name: "finish_order_and_bytes",
                function: method_finish,
            },
        ],
    )
}

type BlowEffectParser = Parser<BlowEffectParse<'static>>;
static TEST_COLORS: LazyLock<Colors> = LazyLock::new(Colors::default);

fn setup_effect(_: &RunOptions) -> Result<BlowEffectParser, String> {
    init_parse_eff(&TEST_COLORS).ok_or_else(|| "could not initialize blow effect parser".to_owned())
}

fn teardown_effect(p: &mut BlowEffectParser) -> Result<(), String> {
    let parser = std::mem::replace(p, init_parse_eff(&TEST_COLORS).unwrap());
    let mut table = finish_parse_eff(parser, &mut AngbandConstants::default())
        .map_err(|error| format!("blow effect finish failed with {error}"))?;
    cleanup_eff(&mut table);
    Ok(())
}

fn effect(p: &mut BlowEffectParser) -> &BlowEffect {
    parser_priv(p).unwrap().records.last().unwrap()
}

// src/tests/parse/blowe.c:test_missing_record_header0:33-46.
fn effect_missing_header(p: &mut BlowEffectParser, _: &RunOptions) -> TestResult {
    require!(parser_priv(p).unwrap().records.is_empty());
    for line in [
        c"lore-color-base:Orange",
        c"lore-color-resist:Yellow",
        c"lore-color-immune:Green",
    ] {
        require!(parse(p, line) == ParserError::MissingRecordHeader);
    }
    ok!()
}

// src/tests/parse/blowe.c:test_name0:48-68.
fn effect_name(p: &mut BlowEffectParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"name:HURT") == ParserError::None);
    require!(
        *effect(p)
            == BlowEffect {
                name: Some(c"HURT".to_owned()),
                ..BlowEffect::default()
            }
    );
    ok!()
}

// src/tests/parse/blowe.c:test_power0:70-80.
fn effect_power(p: &mut BlowEffectParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"power:30") == ParserError::None);
    require!(effect(p).power == 30);
    ok!()
}

// src/tests/parse/blowe.c:test_eval0:82-92.
fn effect_eval(p: &mut BlowEffectParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"eval:10") == ParserError::None);
    require!(effect(p).eval == 10);
    ok!()
}

// src/tests/parse/blowe.c:test_desc0:94-110.
fn effect_desc(p: &mut BlowEffectParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"desc:attack") == ParserError::None);
    require!(effect(p).desc.as_deref() == Some(c"attack"));
    require!(parse(p, c"desc: something") == ParserError::None);
    require!(effect(p).desc.as_deref() == Some(c"attack something"));
    ok!()
}

macro_rules! lore_color_case {
    ($case:ident, $field:ident, [$(($line:literal, $color:ident)),+ $(,)?]) => {
        fn $case(p: &mut BlowEffectParser, _: &RunOptions) -> TestResult {
            $(
                require!(parse(p, $line) == ParserError::None);
                require!(effect(p).$field == $color);
            )+
            ok!()
        }
    };
}

// src/tests/parse/blowe.c:test_lore_color_base0:112-128.
lore_color_case!(
    effect_color_base,
    lore_attr,
    [
        (c"lore-color-base:Orange", COLOUR_ORANGE),
        (c"lore-color-base:light red", COLOUR_L_RED),
        (c"lore-color-base:o", COLOUR_ORANGE),
    ]
);
// src/tests/parse/blowe.c:test_lore_color_resist0:130-146.
lore_color_case!(
    effect_color_resist,
    lore_attr_resist,
    [
        (c"lore-color-resist:Yellow", COLOUR_YELLOW),
        (c"lore-color-resist:light green", COLOUR_L_GREEN),
        (c"lore-color-resist:y", COLOUR_YELLOW),
    ]
);
// src/tests/parse/blowe.c:test_lore_color_immune0:148-164.
lore_color_case!(
    effect_color_immune,
    lore_attr_immune,
    [
        (c"lore-color-immune:Light Green", COLOUR_L_GREEN),
        (c"lore-color-immune:light red", COLOUR_L_RED),
        (c"lore-color-immune:G", COLOUR_L_GREEN),
    ]
);

// src/tests/parse/blowe.c:test_effect_type0:166-176.
fn effect_type(p: &mut BlowEffectParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"effect-type:element") == ParserError::None);
    require!(effect(p).effect_type.as_deref() == Some(c"element"));
    ok!()
}

// src/tests/parse/blowe.c:test_effect_type_bad0:178-193.
fn effect_bad_type(p: &mut BlowEffectParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"name:TEST_BAD_EFFECT_TYPE0") == ParserError::None);
    require!(parse(p, c"effect-type:XYZZY") == ParserError::None);
    require!(parse(p, c"resist:POIS") == ParserError::MissingBlowEffType);
    ok!()
}

// src/tests/parse/blowe.c:test_resist0:195-220.
fn effect_resist(p: &mut BlowEffectParser, _: &RunOptions) -> TestResult {
    for (name, category, resist, expected) in [
        (
            c"name:POISON",
            c"effect-type:element",
            c"resist:POIS",
            PROJ_POIS,
        ),
        (
            c"name:BLIND",
            c"effect-type:flag",
            c"resist:PROT_BLIND",
            OF_PROT_BLIND,
        ),
    ] {
        for line in [name, category, resist] {
            require!(parse(p, line) == ParserError::None);
        }
        require!(effect(p).resist == expected);
    }
    ok!()
}

// src/tests/parse/blowe.c:test_resist_bad0:222-248.
fn effect_bad_resist(p: &mut BlowEffectParser, _: &RunOptions) -> TestResult {
    for (name, category) in [
        (c"name:BAD_ELEMENT", c"effect-type:element"),
        (c"name:BAD_FLAG", c"effect-type:flag"),
    ] {
        for line in [name, category, c"resist:XYZZY"] {
            require!(parse(p, line) == ParserError::None);
        }
        require!(effect(p).resist == -1);
    }
    ok!()
}

// src/tests/parse/blowe.c:test_lash_type0:250-260.
fn effect_lash_type(p: &mut BlowEffectParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"lash-type:FIRE") == ParserError::None);
    require!(effect(p).lash_type == PROJ_FIRE);
    ok!()
}

// src/tests/parse/blowe.c:test_lash_type_bad0:262-275.
fn effect_bad_lash_type(p: &mut BlowEffectParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"lash-type:XYZZY") == ParserError::None);
    require!(effect(p).lash_type == PROJ_MISSILE);
    ok!()
}

fn run_blow_effects() -> ExitCode {
    suite_main(
        "parse/blowe",
        setup_effect,
        teardown_effect,
        &[
            TestCase {
                name: "missing_record_header0",
                function: effect_missing_header,
            },
            TestCase {
                name: "name0",
                function: effect_name,
            },
            TestCase {
                name: "power0",
                function: effect_power,
            },
            TestCase {
                name: "eval0",
                function: effect_eval,
            },
            TestCase {
                name: "desc0",
                function: effect_desc,
            },
            TestCase {
                name: "lore_color_base0",
                function: effect_color_base,
            },
            TestCase {
                name: "lore_color_resist0",
                function: effect_color_resist,
            },
            TestCase {
                name: "lore_color_immune0",
                function: effect_color_immune,
            },
            TestCase {
                name: "effect_type0",
                function: effect_type,
            },
            TestCase {
                name: "effect_type_bad0",
                function: effect_bad_type,
            },
            TestCase {
                name: "resist0",
                function: effect_resist,
            },
            TestCase {
                name: "resist_bad0",
                function: effect_bad_resist,
            },
            TestCase {
                name: "lash_type0",
                function: effect_lash_type,
            },
            TestCase {
                name: "lash_type_bad0",
                function: effect_bad_lash_type,
            },
        ],
    )
}

struct SpellFixture {
    messages: Messages,
    events: EventBus,
}

impl SpellFixture {
    fn parser(&mut self) -> Parser<MonsterSpellParse<'_>> {
        init_parse_mon_spell(
            &TEST_COLORS,
            EffectLookupContext {
                shapes: &[],
                summons: &[],
                messages: &mut self.messages,
                event_bus: &mut self.events,
            },
        )
        .expect("spell parser initialized")
    }

    fn record_parser(&mut self) -> Parser<MonsterSpellParse<'_>> {
        let mut p = self.parser();
        assert_eq!(parse(&mut p, c"name:BLINK"), ParserError::None);
        p
    }

    fn level_parser(&mut self) -> Parser<MonsterSpellParse<'_>> {
        let mut p = self.record_parser();
        assert_eq!(parse(&mut p, c"power-cutoff:10"), ParserError::None);
        p
    }
}

fn setup_spell(_: &RunOptions) -> Result<SpellFixture, String> {
    let mut messages = Messages::default();
    messages_init(&mut messages);
    Ok(SpellFixture {
        messages,
        events: EventBus::default(),
    })
}

fn teardown_spell(_: &mut SpellFixture) -> Result<(), String> {
    Ok(())
}

fn spell<'p>(p: &'p mut Parser<MonsterSpellParse<'_>>) -> &'p MonsterSpell {
    parser_priv(p).unwrap().table.records.last().unwrap()
}

fn spell_level<'p>(p: &'p mut Parser<MonsterSpellParse<'_>>) -> &'p MonsterSpellLevel {
    let table = &parser_priv(p).unwrap().table;
    let mut id = table.records.last().unwrap().level.unwrap();
    loop {
        let level = &table.levels[id.0];
        match level.next {
            Some(next) => id = next,
            None => return level,
        }
    }
}

fn spell_tail_effect<'p>(
    p: &'p mut Parser<MonsterSpellParse<'_>>,
) -> (&'p Effect, &'p EffectStore) {
    let table = &parser_priv(p).unwrap().table;
    let mut id = table.records.last().unwrap().effect.unwrap();
    loop {
        let effect = table.effects.effect(id).unwrap();
        match effect.next {
            Some(next) => id = next,
            None => return (effect, &table.effects),
        }
    }
}

// src/tests/parse/mspell.c:test_missing_record0:33-71.
fn spell_missing_record(fixture: &mut SpellFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.parser();
    require!(parser_priv(&mut p).unwrap().table.records.is_empty());
    for line in [
        c"msgt:TELEPORT",
        c"hit:20",
        c"effect:DAMAGE",
        c"effect-yx:10:15",
        c"dice:3+1d35",
        c"expr:D:SPELL_POWER:/ 8 + 1",
        c"power-cutoff:15",
        c"lore:example",
        c"lore-color-base:Orange",
        c"lore-color-resist:Yellow",
        c"lore-color-immune:Light Green",
        c"message-vis:example",
        c"message-invis:example",
        c"message-miss:example",
        c"message-save:example",
    ] {
        require!(parse(&mut p, line) == ParserError::MissingRecordHeader);
    }
    ok!()
}

// src/tests/parse/mspell.c:test_name_bad0:73-79.
fn spell_bad_name(fixture: &mut SpellFixture, _: &RunOptions) -> TestResult {
    require!(parse(&mut fixture.parser(), c"name:XYZZY") == ParserError::InvalidSpellName);
    ok!()
}

// src/tests/parse/mspell.c:test_name0:81-97.
fn spell_name(fixture: &mut SpellFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(i32::from(spell(&mut p).index) == RSF_BLINK);
    require!(*spell_level(&mut p) == MonsterSpellLevel::default());
    ok!()
}

// src/tests/parse/mspell.c:test_msgt0:99-109.
fn spell_msgt(fixture: &mut SpellFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(parse(&mut p, c"msgt:TELEPORT") == ParserError::None);
    require!(spell(&mut p).msgt == MSG_TELEPORT);
    ok!()
}

// src/tests/parse/mspell.c:test_msgt_bad0:111-120.
fn spell_bad_msgt(fixture: &mut SpellFixture, _: &RunOptions) -> TestResult {
    require!(parse(&mut fixture.record_parser(), c"msgt:XYZZY") == ParserError::InvalidMessage);
    ok!()
}

// src/tests/parse/mspell.c:test_hit0:122-132.
fn spell_hit(fixture: &mut SpellFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(parse(&mut p, c"hit:100") == ParserError::None);
    require!(spell(&mut p).hit == 100);
    ok!()
}

// src/tests/parse/mspell.c:test_misplaced_effect_deps0:139-152.
fn spell_misplaced_effect_deps(fixture: &mut SpellFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(spell(&mut p).effect.is_none());
    for line in [
        c"effect-yx:8:7",
        c"dice:5+1d4",
        c"expr:D:SPELL_POWER:* 8 + 20",
    ] {
        require!(parse(&mut p, line) == ParserError::None);
        require!(spell(&mut p).effect.is_none());
    }
    ok!()
}

// src/tests/parse/mspell.c:test_effect0:154-218.
fn spell_effect(fixture: &mut SpellFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    let cases = [
        (c"effect:DAMAGE", EF_DAMAGE, 0, 0, 0),
        (
            c"effect:TIMED_INC:CONFUSED",
            EF_TIMED_INC,
            TMD_CONFUSED,
            0,
            0,
        ),
        (c"effect:BALL:ACID:2", EF_BALL, PROJ_ACID, 2, 0),
        (c"effect:BREATH:FIRE:10:30", EF_BREATH, PROJ_FIRE, 10, 30),
    ];
    for (line, index, subtype, radius, other) in cases {
        require!(parse(&mut p, line) == ParserError::None);
        let (effect, _) = spell_tail_effect(&mut p);
        require!(i32::from(effect.index) == index);
        require!(effect.subtype == subtype && effect.radius == radius && effect.other == other);
        require!(effect.y == 0 && effect.x == 0 && effect.dice.is_none() && effect.msg.is_none());
    }
    let table = &parser_priv(&mut p).unwrap().table;
    let mut next = table.records[0].effect;
    for (_, index, _, _, _) in cases {
        let effect = table.effects.effect(next.unwrap()).unwrap();
        require!(i32::from(effect.index) == index);
        next = effect.next;
    }
    require!(next.is_none());
    ok!()
}

// src/tests/parse/mspell.c:test_effect_bad0:220-236.
fn spell_bad_effect(fixture: &mut SpellFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(parse(&mut p, c"effect:XYZZY") == ParserError::InvalidEffect);
    require!(parse(&mut p, c"effect:CURE:XYZZY") == ParserError::InvalidValue);
    ok!()
}

// src/tests/parse/mspell.c:test_effect_yx0:238-256.
fn spell_effect_yx(fixture: &mut SpellFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    for line in [
        c"effect:DAMAGE",
        c"effect:BREATH:FIRE:10:30",
        c"effect-yx:5:9",
    ] {
        require!(parse(&mut p, line) == ParserError::None);
    }
    let (effect, _) = spell_tail_effect(&mut p);
    require!(effect.y == 5 && effect.x == 9);
    ok!()
}

// src/tests/parse/mspell.c:test_dice0:258-288.
fn spell_dice(fixture: &mut SpellFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    for (line, base, count, sides) in [
        (c"dice:-1", -1, 0, 0),
        (c"dice:8", 8, 0, 0),
        (c"dice:d10", 0, 1, 10),
        (c"dice:-1+d5", -1, 1, 5),
        (c"dice:3+2d7", 3, 2, 7),
    ] {
        require!(parse(&mut p, c"effect:DAMAGE") == ParserError::None);
        require!(parse(&mut p, line) == ParserError::None);
        let (effect, effects) = spell_tail_effect(&mut p);
        let dice = effects.dice(effect.dice.unwrap()).unwrap();
        require!(dice_test_values(dice, base, count, sides, 0));
    }
    ok!()
}

// src/tests/parse/mspell.c:test_dice_bad0:290-313.
fn spell_bad_dice(fixture: &mut SpellFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    require!(parse(&mut p, c"effect:DAMAGE") == ParserError::None);
    require!(parse(&mut p, c"dice:5+d8+d4") == ParserError::InvalidDice);
    ok!()
}

// src/tests/parse/mspell.c:test_expr0:315-342.
fn spell_expr(fixture: &mut SpellFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    for line in [
        c"effect:DAMAGE",
        c"dice:$B+$Dd$S",
        c"expr:B:MAX_SIGHT: ",
        c"expr:D:SPELL_POWER:/ 10 + 1",
        c"expr:S:SPELL_POWER:* 2 + 3",
    ] {
        require!(parse(&mut p, line) == ParserError::None);
    }
    ok!()
}

// src/tests/parse/mspell.c:test_expr_bad0:344-369.
fn spell_bad_expr(fixture: &mut SpellFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.record_parser();
    for line in [c"effect:DAMAGE", c"expr:MAX_SIGHT:B:+ 1", c"dice:$B+$Dd$S"] {
        require!(parse(&mut p, line) == ParserError::None);
    }
    for (line, error) in [
        (
            c"expr:C:SPELL_POWER:* 3 / 2",
            ParserError::UnboundExpression,
        ),
        (
            c"expr:B:MAX_SIGHT:- 40000",
            ParserError::BadExpressionString,
        ),
        (c"expr:D:SPELL_POWER:/ 0", ParserError::BadExpressionString),
        (c"expr:S:MAX_SIGHT:% 2", ParserError::BadExpressionString),
    ] {
        require!(parse(&mut p, line) == error);
    }
    ok!()
}

// src/tests/parse/mspell.c:test_cutoff0:371-392.
fn spell_cutoff(fixture: &mut SpellFixture, _: &RunOptions) -> TestResult {
    let mut p = fixture.level_parser();
    require!(
        *spell_level(&mut p)
            == MonsterSpellLevel {
                power: 10,
                ..MonsterSpellLevel::default()
            }
    );
    ok!()
}

macro_rules! spell_level_case {
    ($case:ident, $field:ident, [$(($line:literal, $value:expr)),+ $(,)?]) => {
        fn $case(fixture: &mut SpellFixture, _: &RunOptions) -> TestResult {
            let mut p = fixture.level_parser();
            $(
                require!(parse(&mut p, $line) == ParserError::None);
                require!(spell_level(&mut p).$field == $value);
            )+
            ok!()
        }
    };
}

// src/tests/parse/mspell.c:test_lore_color0:394-424.
spell_level_case!(
    spell_color,
    lore_attr,
    [
        (c"lore-color-base:Orange", COLOUR_ORANGE),
        (c"lore-color-base:yellow", COLOUR_YELLOW),
        (c"lore-color-base:light red", COLOUR_L_RED),
        (c"lore-color-base:o", COLOUR_ORANGE),
    ]
);
// src/tests/parse/mspell.c:test_lore_color_resist0:426-456.
spell_level_case!(
    spell_color_resist,
    lore_attr_resist,
    [
        (c"lore-color-resist:Yellow", COLOUR_YELLOW),
        (c"lore-color-resist:light green", COLOUR_L_GREEN),
        (c"lore-color-resist:orange", COLOUR_ORANGE),
        (c"lore-color-resist:G", COLOUR_L_GREEN),
    ]
);
// src/tests/parse/mspell.c:test_lore_color_immune0:458-488.
spell_level_case!(
    spell_color_immune,
    lore_attr_immune,
    [
        (c"lore-color-immune:Light Green", COLOUR_L_GREEN),
        (
            c"lore-color-immune:light purple",
            angband::base::color::COLOUR_L_PURPLE
        ),
        (
            c"lore-color-immune:white",
            angband::base::color::COLOUR_WHITE
        ),
        (c"lore-color-immune:u", angband::base::color::COLOUR_UMBER),
    ]
);

macro_rules! spell_text_case {
    ($case:ident, $field:ident, $first:literal => $part:literal, $second:literal => $full:literal) => {
        fn $case(fixture: &mut SpellFixture, _: &RunOptions) -> TestResult {
            let mut p = fixture.level_parser();
            require!(parse(&mut p, $first) == ParserError::None);
            require!(spell_level(&mut p).$field.as_deref() == Some($part));
            require!(parse(&mut p, $second) == ParserError::None);
            require!(spell_level(&mut p).$field.as_deref() == Some($full));
            ok!()
        }
    };
}

// src/tests/parse/mspell.c:test_lore0:490-509.
spell_text_case!(spell_lore, lore_desc, c"lore:clean windows" => c"clean windows", c"lore: expertly" => c"clean windows expertly");
// src/tests/parse/mspell.c:test_message_vis0:511-530.
spell_text_case!(spell_message_vis, message, c"message-vis:${name} cackles" => c"${name} cackles", c"message-vis: evilly." => c"${name} cackles evilly.");
// src/tests/parse/mspell.c:test_message_invis0:532-551.
spell_text_case!(spell_message_invis, blind_message, c"message-invis:Something cackles" => c"Something cackles", c"message-invis: evilly." => c"Something cackles evilly.");
// src/tests/parse/mspell.c:test_message_miss0:553-572.
spell_text_case!(spell_message_miss, miss_message, c"message-miss:${name} gestures" => c"${name} gestures", c"message-miss: but then stumbles." => c"${name} gestures but then stumbles.");
// src/tests/parse/mspell.c:test_message_save0:574-594.
spell_text_case!(spell_message_save, save_message, c"message-save:You duck" => c"You duck", c"message-save: and are shaken but unharmed." => c"You duck and are shaken but unharmed.");

fn run_monster_spells() -> ExitCode {
    suite_main(
        "parse/mspell",
        setup_spell,
        teardown_spell,
        &[
            TestCase {
                name: "missing_record0",
                function: spell_missing_record,
            },
            TestCase {
                name: "name_bad0",
                function: spell_bad_name,
            },
            TestCase {
                name: "name0",
                function: spell_name,
            },
            TestCase {
                name: "msgt0",
                function: spell_msgt,
            },
            TestCase {
                name: "msgt_bad0",
                function: spell_bad_msgt,
            },
            TestCase {
                name: "hit0",
                function: spell_hit,
            },
            TestCase {
                name: "misplaced_effect_deps0",
                function: spell_misplaced_effect_deps,
            },
            TestCase {
                name: "effect0",
                function: spell_effect,
            },
            TestCase {
                name: "effect_bad0",
                function: spell_bad_effect,
            },
            TestCase {
                name: "effect_yx0",
                function: spell_effect_yx,
            },
            TestCase {
                name: "dice0",
                function: spell_dice,
            },
            TestCase {
                name: "dice_bad0",
                function: spell_bad_dice,
            },
            TestCase {
                name: "expr0",
                function: spell_expr,
            },
            TestCase {
                name: "expr_bad0",
                function: spell_bad_expr,
            },
            TestCase {
                name: "cutoff0",
                function: spell_cutoff,
            },
            TestCase {
                name: "lore_color0",
                function: spell_color,
            },
            TestCase {
                name: "lore_color_resist0",
                function: spell_color_resist,
            },
            TestCase {
                name: "lore_color_immune0",
                function: spell_color_immune,
            },
            TestCase {
                name: "lore0",
                function: spell_lore,
            },
            TestCase {
                name: "message_vis0",
                function: spell_message_vis,
            },
            TestCase {
                name: "message_invis0",
                function: spell_message_invis,
            },
            TestCase {
                name: "message_miss0",
                function: spell_message_miss,
            },
            TestCase {
                name: "message_save0",
                function: spell_message_save,
            },
        ],
    )
}

type PitParser = Parser<PitParse<'static>>;

static PIT_BASES: LazyLock<Vec<MonsterBase>> = LazyLock::new(|| {
    [c"ancient dragon", c"ainu", c"ant"]
        .into_iter()
        .enumerate()
        .map(|(index, name)| MonsterBase {
            name: Some(name.to_owned()),
            next: (index < 2).then_some(MonsterBaseId(index as u32 + 1)),
            ..MonsterBase::default()
        })
        .collect()
});

static PIT_RACES: LazyLock<Vec<MonsterRace>> = LazyLock::new(|| {
    [
        None,
        Some(c"cutpurse"),
        Some(c"wimpy gremlin"),
        Some(c"ubergremlin"),
    ]
    .into_iter()
    .enumerate()
    .map(|(index, name)| MonsterRace {
        name: name.map(CStr::to_owned),
        ridx: index as u32,
        next: (index < 3).then_some(MonsterRaceId(index as u32 + 1)),
        ..MonsterRace::default()
    })
    .collect()
});

fn setup_pit(_: &RunOptions) -> Result<PitParser, String> {
    init_parse_pit(&TEST_COLORS, &PIT_BASES, &PIT_RACES)
        .ok_or_else(|| "could not initialize pit parser".to_owned())
}

fn teardown_pit(p: &mut PitParser) -> Result<(), String> {
    let parser = std::mem::replace(
        p,
        init_parse_pit(&TEST_COLORS, &PIT_BASES, &PIT_RACES).unwrap(),
    );
    let mut table = finish_parse_pit(parser, &mut AngbandConstants::default())
        .map_err(|error| format!("pit finish failed with {error}"))?;
    cleanup_pits(&mut table);
    Ok(())
}

fn pit(p: &mut PitParser) -> &mut PitProfile {
    parser_priv(p).unwrap().records.last_mut().unwrap()
}

// src/tests/parse/pit.c:test_missing_record_header0:65-94.
fn pit_missing_header(p: &mut PitParser, _: &RunOptions) -> TestResult {
    require!(parser_priv(p).unwrap().records.is_empty());
    for directive in [
        c"room:1",
        c"alloc:1:25",
        c"obj-rarity:0",
        c"mon-base:ancient dragon",
        c"mon-ban:cutpurse",
        c"color:r",
        c"flags-req:FEMALE",
        c"flags-ban:MALE",
        c"innate-freq:4",
        c"spell-req:BR_FIRE",
        c"spell-ban:BR_COLD",
    ] {
        require!(parse(p, directive) == ParserError::MissingRecordHeader);
    }
    ok!()
}

// src/tests/parse/pit.c:test_name0:96-118.
fn pit_name(p: &mut PitParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"name:Orc") == ParserError::None);
    require!(
        *pit(p)
            == PitProfile {
                name: Some(c"Orc".to_owned()),
                ..PitProfile::default()
            }
    );
    ok!()
}

// src/tests/parse/pit.c:test_room0:120-130.
fn pit_room(p: &mut PitParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"room:1") == ParserError::None);
    require!(pit(p).room_type == 1);
    ok!()
}

// src/tests/parse/pit.c:test_alloc0:132-143.
fn pit_alloc(p: &mut PitParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"alloc:1:25") == ParserError::None);
    let record = pit(p);
    require!(record.ave == 25 && record.rarity == 1);
    ok!()
}

// src/tests/parse/pit.c:test_obj_rarity0:145-155.
fn pit_obj_rarity(p: &mut PitParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"obj-rarity:5") == ParserError::None);
    require!(pit(p).obj_rarity == 5);
    ok!()
}

// src/tests/parse/pit.c:test_mon_base0:157-177.
fn pit_mon_base(p: &mut PitParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"mon-base:ancient dragon") == ParserError::None);
    require!(parse(p, c"mon-base:ant") == ParserError::None);
    let bases = pit(p).bases.as_deref().unwrap();
    require!(bases.base == Some(MonsterBaseId(2)));
    require!(bases.next.as_deref().unwrap().base == Some(MonsterBaseId(0)));
    ok!()
}

// src/tests/parse/pit.c:test_mon_base_bad0:179-186.
fn pit_bad_mon_base(p: &mut PitParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"mon-base:xyzzy") != ParserError::None);
    ok!()
}

// src/tests/parse/pit.c:test_mon_ban0:188-209.
fn pit_mon_ban(p: &mut PitParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"mon-ban:wimpy gremlin") == ParserError::None);
    require!(parse(p, c"mon-ban:ubergremlin") == ParserError::None);
    let monsters = pit(p).forbidden_monsters.as_deref().unwrap();
    require!(monsters.race == Some(MonsterRaceId(3)));
    require!(monsters.next.as_deref().unwrap().race == Some(MonsterRaceId(2)));
    ok!()
}

// src/tests/parse/pit.c:test_mon_ban_bad0:211-227.
fn pit_bad_mon_ban(p: &mut PitParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"mon-ban:xyzzy") == ParserError::None);
    require!(pit(p).forbidden_monsters.as_deref().unwrap().race.is_none());
    ok!()
}

// src/tests/parse/pit.c:test_color0:229-254.
fn pit_color(p: &mut PitParser, _: &RunOptions) -> TestResult {
    for (directive, expected) in [
        (c"color:Light Green", COLOUR_L_GREEN),
        (c"color:light red", COLOUR_L_RED),
        (c"color:y", COLOUR_YELLOW),
    ] {
        require!(parse(p, directive) == ParserError::None);
        require!(pit(p).colors.as_deref().unwrap().color == expected);
    }
    ok!()
}

macro_rules! pit_flag_cases {
    (
        $case:ident, $bad_case:ident, $field:ident, $size:ident,
        [$empty:literal, $one:literal, $many:literal, $bad:literal],
        [$($flag:ident),+]
    ) => {
        fn $case(p: &mut PitParser, _: &RunOptions) -> TestResult {
            pit(p).$field.fill(0);
            require!(parse(p, $empty) == ParserError::None);
            require!(pit(p).$field == [0; $size]);
            require!(parse(p, $one) == ParserError::None);
            require!(parse(p, $many) == ParserError::None);
            let mut expected = [0; $size];
            $(flag_on(&mut expected, $size, $flag);)+
            require!(pit(p).$field == expected);
            ok!()
        }

        fn $bad_case(p: &mut PitParser, _: &RunOptions) -> TestResult {
            require!(parse(p, $bad) == ParserError::InvalidFlag);
            ok!()
        }
    };
}

// src/tests/parse/pit.c:test_flags_req0:256-280,test_flags_req_bad0:282-289.
pit_flag_cases!(
    pit_flags_req,
    pit_bad_flags_req,
    flags,
    RF_SIZE,
    [
        c"flags-req:",
        c"flags-req:UNDEAD",
        c"flags-req:SMART | NO_CONF",
        c"flags-req:XYZZY"
    ],
    [RF_UNDEAD, RF_SMART, RF_NO_CONF]
);
// src/tests/parse/pit.c:test_flags_ban0:291-315,test_flags_ban_bad0:317-324.
pit_flag_cases!(
    pit_flags_ban,
    pit_bad_flags_ban,
    forbidden_flags,
    RF_SIZE,
    [
        c"flags-ban:",
        c"flags-ban:KILL_BODY",
        c"flags-ban:PASS_WALL| KILL_WALL",
        c"flags-ban:XYZZY"
    ],
    [RF_KILL_BODY, RF_PASS_WALL, RF_KILL_WALL]
);
// src/tests/parse/pit.c:test_spell_req0:352-376,test_spell_req_bad0:378-385.
pit_flag_cases!(
    pit_spell_req,
    pit_bad_spell_req,
    spell_flags,
    RSF_SIZE,
    [
        c"spell-req:",
        c"spell-req:BR_FIRE",
        c"spell-req:SCARE | CONF",
        c"spell-req:XYZZY"
    ],
    [RSF_BR_FIRE, RSF_SCARE, RSF_CONF]
);
// src/tests/parse/pit.c:test_spell_ban0:387-411,test_spell_ban_bad0:413-420.
pit_flag_cases!(
    pit_spell_ban,
    pit_bad_spell_ban,
    forbidden_spell_flags,
    RSF_SIZE,
    [
        c"spell-ban:",
        c"spell-ban:BR_COLD",
        c"spell-ban:SCARE | CONF",
        c"spell-ban:XYZZY"
    ],
    [RSF_BR_COLD, RSF_SCARE, RSF_CONF]
);

// src/tests/parse/pit.c:test_innate_freq0:326-337.
fn pit_innate_frequency(p: &mut PitParser, _: &RunOptions) -> TestResult {
    require!(parse(p, c"innate-freq:4") == ParserError::None);
    require!(pit(p).freq_innate == 25);
    ok!()
}

// src/tests/parse/pit.c:test_innate_freq_bad0:339-350.
fn pit_bad_innate_frequency(p: &mut PitParser, _: &RunOptions) -> TestResult {
    for directive in [c"innate-freq:0", c"innate-freq:-1", c"innate-freq:101"] {
        require!(parse(p, directive) == ParserError::InvalidSpellFreq);
    }
    ok!()
}

fn run_pits() -> ExitCode {
    suite_main(
        "parse/pit",
        setup_pit,
        teardown_pit,
        &[
            TestCase {
                name: "missing_record_header0",
                function: pit_missing_header,
            },
            TestCase {
                name: "name0",
                function: pit_name,
            },
            TestCase {
                name: "room0",
                function: pit_room,
            },
            TestCase {
                name: "alloc0",
                function: pit_alloc,
            },
            TestCase {
                name: "obj_rarity0",
                function: pit_obj_rarity,
            },
            TestCase {
                name: "mon_base0",
                function: pit_mon_base,
            },
            TestCase {
                name: "mon_base_bad0",
                function: pit_bad_mon_base,
            },
            TestCase {
                name: "mon_ban0",
                function: pit_mon_ban,
            },
            TestCase {
                name: "mon_ban_bad0",
                function: pit_bad_mon_ban,
            },
            TestCase {
                name: "color0",
                function: pit_color,
            },
            TestCase {
                name: "flags_req0",
                function: pit_flags_req,
            },
            TestCase {
                name: "flags_req_bad0",
                function: pit_bad_flags_req,
            },
            TestCase {
                name: "flags_ban0",
                function: pit_flags_ban,
            },
            TestCase {
                name: "flags_ban_bad0",
                function: pit_bad_flags_ban,
            },
            TestCase {
                name: "innate_freq0",
                function: pit_innate_frequency,
            },
            TestCase {
                name: "innate_freq_bad0",
                function: pit_bad_innate_frequency,
            },
            TestCase {
                name: "spell_req0",
                function: pit_spell_req,
            },
            TestCase {
                name: "spell_req_bad0",
                function: pit_bad_spell_req,
            },
            TestCase {
                name: "spell_ban0",
                function: pit_spell_ban,
            },
            TestCase {
                name: "spell_ban_bad0",
                function: pit_bad_spell_ban,
            },
        ],
    )
}

fn main() -> ExitCode {
    let results = [
        run_blow_methods(),
        run_blow_effects(),
        run_monster_spells(),
        run_pits(),
        parse_monster_races::run(),
    ];
    if results
        .into_iter()
        .all(|status| status == ExitCode::SUCCESS)
    {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
