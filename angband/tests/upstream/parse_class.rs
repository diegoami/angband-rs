#[path = "../common/mod.rs"]
mod common;

use angband::base::bitflag::flag_on;
use angband::base::color::{Colors, COLOUR_L_GREEN, COLOUR_L_RED, COLOUR_RED, COLOUR_YELLOW};
use angband::base::dice::dice_test_values;
use angband::base::util::{Log, TextHooks};
use angband::data::class::{init_parse_class, ClassLookups, ClassParse};
use angband::data::object_base::ObjectBaseTable;
use angband::data::option::option_name;
use angband::data::parser::{parser_parse, parser_priv, Parser, ParserError};
use angband::game::message::messages_init;
use angband::list::effects::{EF_BALL, EF_BOLT_OR_BEAM, EF_LIGHT_AREA, EF_SHORT_BEAM};
use angband::list::object_flags::{OF_FEATHER, OF_IMPAIR_HP, OF_SEE_INVIS};
use angband::list::player_flags::{PF_BLESS_WEAPON, PF_CHOOSE_SPELLS, PF_ZERO_FAIL};
use angband::list::projections::{PROJ_COLD, PROJ_ELEC, PROJ_FIRE};
use angband::list::tvals::{TV_LIGHT, TV_MAGIC_BOOK, TV_SWORD};
use angband::obj::types::{Effect, ObjectBase, ObjectBaseId, ObjectKind};
use angband::player::types::{
    ClassBook, ClassSpell, MagicRealm, MagicRealmId, PlayerClass, StartItem,
};
use angband::rules::effects::EffectLookupContext;
use angband::types::misc::{AngbandConstants, OF_SIZE, PF_SIZE};
use angband::types::state::{EventBus, Messages};
use common::runner::{suite_main, RunOptions, TestCase, TestFunction, TestResult};
use std::ffi::{CStr, CString};
use std::process::ExitCode;

struct TestLog;
impl Log for TestLog {}

struct Fixture {
    bases: ObjectBaseTable,
    kinds: Vec<ObjectKind>,
    realms: [MagicRealm; 1],
    constants: AngbandConstants,
    colors: Colors,
    messages: Messages,
    events: EventBus,
}

fn setup(_: &RunOptions) -> Result<Fixture, String> {
    let mut messages = Messages::default();
    messages_init(&mut messages);
    Ok(Fixture {
        bases: std::array::from_fn(|index| ObjectBase {
            tval: index as i32,
            ..ObjectBase::default()
        }),
        kinds: Vec::new(),
        realms: [MagicRealm {
            name: Some(c"arcane".to_owned()),
            ..MagicRealm::default()
        }],
        constants: AngbandConstants::default(),
        colors: Colors::default(),
        messages,
        events: EventBus::default(),
    })
}

type ClassParser<'a> = Parser<ClassParse<'a>>;

impl Fixture {
    fn parser(&mut self) -> ClassParser<'_> {
        self.kinds = vec![ObjectKind::default()];
        for (name, tval, sval) in [
            (c"& Wooden Torch~", TV_LIGHT, 1),
            (c"& Lantern~", TV_LIGHT, 2),
            (c"& Rapier~", TV_SWORD, 1),
        ] {
            self.kinds.push(ObjectKind {
                name: Some(name.to_owned()),
                tval,
                sval,
                base: Some(ObjectBaseId(tval)),
                kidx: self.kinds.len() as u32,
                ..ObjectKind::default()
            });
        }
        self.bases[TV_LIGHT as usize].num_svals = 2;
        self.bases[TV_SWORD as usize].num_svals = 1;
        self.bases[TV_MAGIC_BOOK as usize].num_svals = 0;
        self.constants.k_max = self.kinds.len() as u16;
        self.constants.ordinary_kind_max = self.constants.k_max;
        init_parse_class(
            ClassLookups {
                constants: &mut self.constants,
                object_bases: &mut self.bases,
                object_kinds: &mut self.kinds,
                realms: &self.realms,
                colors: &self.colors,
            },
            EffectLookupContext {
                shapes: &[],
                summons: &[],
                messages: &mut self.messages,
                event_bus: &mut self.events,
            },
        )
        .expect("class parser")
    }

    fn class(&mut self) -> ClassParser<'_> {
        let mut p = self.parser();
        assert_eq!(parse(&mut p, c"name:Example Class"), ParserError::None);
        p
    }

    fn magic(&mut self) -> ClassParser<'_> {
        let mut p = self.class();
        assert_eq!(parse(&mut p, c"magic:4:400:3"), ParserError::None);
        p
    }

    fn book(&mut self) -> ClassParser<'_> {
        let mut p = self.magic();
        assert_eq!(
            parse(&mut p, c"book:magic book:town:[First Spells]:2:arcane"),
            ParserError::None
        );
        p
    }

    fn spell(&mut self) -> ClassParser<'_> {
        let mut p = self.book();
        assert_eq!(
            parse(&mut p, c"spell:Example Spell:1:2:26:4"),
            ParserError::None
        );
        p
    }
}

fn parse(p: &mut ClassParser<'_>, line: &CStr) -> ParserError {
    parser_parse(p, line, &TextHooks::default(), &mut TestLog).expect("parser quit")
}

fn state<'p, 'a>(p: &'p mut ClassParser<'a>) -> &'p mut ClassParse<'a> {
    parser_priv(p).expect("class parser state")
}

fn class<'p>(p: &'p mut ClassParser<'_>) -> &'p PlayerClass {
    state(p).table.records.last().expect("class")
}

fn book<'p>(p: &'p mut ClassParser<'_>) -> &'p ClassBook {
    class(p).magic.books.last().expect("class book")
}

fn spell<'p>(p: &'p mut ClassParser<'_>) -> &'p ClassSpell {
    book(p).spells.last().expect("class spell")
}

fn tail<'p>(p: &'p mut ClassParser<'_>) -> &'p Effect {
    let mut id = spell(p).effect.expect("spell effect");
    let effects = &state(p).table.effects;
    loop {
        let effect = effects.effect(id).expect("effect link");
        if let Some(next) = effect.next {
            id = next;
        } else {
            return effect;
        }
    }
}

fn kind<'p>(p: &'p mut ClassParser<'_>) -> &'p ObjectKind {
    let current = book(p);
    let key = (current.tval, current.sval);
    state(p)
        .lookups
        .object_kinds
        .iter()
        .find(|k| (k.tval, k.sval) == key)
        .expect("book kind")
}

fn item<'p>(p: &'p mut ClassParser<'_>) -> &'p StartItem {
    let index = class(p).start_items.expect("starting item").0;
    &state(p).table.start_items[index]
}

fn check(
    f: &mut Fixture,
    line: &CStr,
    check: impl FnOnce(&PlayerClass) -> TestResult,
) -> TestResult {
    let mut p = f.class();
    require!(parse(&mut p, line) == ParserError::None);
    check(class(&mut p))
}

fn check_skill(f: &mut Fixture, line: &CStr, index: usize, expected: (i32, i32)) -> TestResult {
    check(f, line, |c| {
        require!((c.c_skills[index], c.x_skills[index]) == expected);
        ok!()
    })
}

fn check_lines(p: &mut ClassParser<'_>, lines: &[&CStr], expected: ParserError) -> TestResult {
    for line in lines {
        require!(parse(p, line) == expected);
    }
    ok!()
}

fn missing_record_header(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = f.parser();
    require!(state(&mut p).table.records.is_empty());
    check_lines(
        &mut p,
        &[
            c"stats:0:1:-3:3:-1",
            c"skill-disarm-phys:45:20",
            c"skill-disarm-magic:45:20",
            c"skill-device:32:10",
            c"skill-save:28:10",
            c"skill-stealth:3:1",
            c"skill-search:20:16",
            c"skill-melee:35:45",
            c"skill-shoot:66:30",
            c"skill-throw:55:45",
            c"skill-dig:5:1",
            c"hitdie:9",
            c"exp:30",
            c"max-attacks:4",
            c"min-weight:40",
            c"strength-multiplier:2",
            c"title:Novice",
            c"equip:magic book:2:2:5:none",
            c"obj-flags:FREE_ACT | FEATHER",
            c"player-flags:BLESS_WEAPON | ZERO_FAIL",
            c"magic:3:400:9",
            c"book:magic book:town:[First Spells]:2:arcane",
            c"book-graphics:?:R",
            c"book-properties:25:40:1 to 100",
            c"spell:Example Spell:1:2:26:4",
            c"effect:LIGHT_AREA",
            c"effect-yx:22:40",
            c"dice:10",
            c"expr:D:PLAYER_LEVEL:- 1 / 5 + 3",
            c"effect-msg:example effect",
            c"desc:example description",
        ],
        ParserError::MissingRecordHeader,
    )
}

fn title_table(p: &mut ClassParser<'_>) -> TestResult {
    for (slot, name) in [
        "Runner",
        "Strider",
        "Scout",
        "Courser",
        "Tracker",
        "Guide",
        "Explorer",
        "Pathfinder",
        "Ranger",
        "Ranger Lord",
    ]
    .into_iter()
    .enumerate()
    {
        let line = CString::new(format!("title:{name}")).unwrap();
        require!(parse(p, &line) == ParserError::None);
        require!(class(p).title[slot].as_deref().unwrap().to_bytes() == name.as_bytes());
    }
    ok!()
}

fn equip(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = f.class();
    require!(parse(&mut p, c"equip:magic book:2:2:5:none") == ParserError::None);
    let start = item(&mut p);
    require!((start.tval, start.sval, start.min, start.max) == (TV_MAGIC_BOOK, 2, 2, 5));
    require!(start.eopts.is_empty());
    require!(parse(&mut p, c"equip:light:lantern:1:1:birth_no_recall") == ParserError::None);
    let start = item(&mut p);
    require!((start.tval, start.sval, start.min, start.max) == (TV_LIGHT, 2, 1, 1));
    require!(start.eopts.len() == 2 && start.eopts[0] > 0 && start.eopts[1] == 0);
    require!(option_name(start.eopts[0]) == Some(c"birth_no_recall"));
    require!(
        parse(
            &mut p,
            c"equip:light:wooden torch:1:2:NOT-birth_no_recall | birth_force_descend"
        ) == ParserError::None
    );
    let start = item(&mut p);
    require!((start.tval, start.sval, start.min, start.max) == (TV_LIGHT, 1, 1, 2));
    require!(
        start.eopts.len() == 3 && start.eopts[0] < 0 && start.eopts[1] > 0 && start.eopts[2] == 0
    );
    require!(option_name(-start.eopts[0]) == Some(c"birth_no_recall"));
    require!(option_name(start.eopts[1]) == Some(c"birth_force_descend"));
    ok!()
}

fn equip_bad(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = f.class();
    require!(parse(&mut p, c"equip:xyzzy:1:1:3:none") == ParserError::UnrecognisedTval);
    require!(parse(&mut p, c"equip:light:xyzzy:1:3:none") == ParserError::UnrecognisedSval);
    check_lines(
        &mut p,
        &[
            c"equip:light:wooden torch:1:100:none",
            c"equip:light:wooden torch:104:3:none",
            c"equip:light:wooden torch:100:105:none",
        ],
        ParserError::InvalidItemNumber,
    )?;
    check_lines(
        &mut p,
        &[
            c"equip:light:wooden torch:1:2:rogue_like_commands",
            c"equip:light:wooden torch:1:2:NOT-rogue_like_commands",
            c"equip:light:wooden torch:1:2:xyzzy",
            c"equip:light:wooden torch:1:2:NOT-xyzzy",
        ],
        ParserError::InvalidOption,
    )
}

fn player_flags(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = f.class();
    require!(parse(&mut p, c"player-flags:") == ParserError::None);
    require!(class(&mut p).pflags == [0; PF_SIZE]);
    check_lines(
        &mut p,
        &[
            c"player-flags:ZERO_FAIL",
            c"player-flags:BLESS_WEAPON | CHOOSE_SPELLS",
        ],
        ParserError::None,
    )?;
    let mut expected = [0; PF_SIZE];
    for flag in [PF_ZERO_FAIL, PF_BLESS_WEAPON, PF_CHOOSE_SPELLS] {
        flag_on(&mut expected, PF_SIZE, flag);
    }
    require!(class(&mut p).pflags == expected);
    ok!()
}

fn object_flags(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = f.class();
    require!(parse(&mut p, c"obj-flags:") == ParserError::None);
    require!(class(&mut p).flags == [0; OF_SIZE]);
    check_lines(
        &mut p,
        &[c"obj-flags:FEATHER", c"obj-flags:SEE_INVIS | IMPAIR_HP"],
        ParserError::None,
    )?;
    let mut expected = [0; OF_SIZE];
    for flag in [OF_FEATHER, OF_SEE_INVIS, OF_IMPAIR_HP] {
        flag_on(&mut expected, OF_SIZE, flag);
    }
    require!(class(&mut p).flags == expected);
    ok!()
}

fn missing_spell(p: &mut ClassParser<'_>) -> TestResult {
    check_lines(
        p,
        &[
            c"effect:LIGHT_AREA",
            c"effect-yx:22:40",
            c"dice:$Dd4",
            c"expr:D:PLAYER_LEVEL:- 1 / 5 + 3",
            c"effect-msg:example effect",
            c"desc:example description",
        ],
        ParserError::MissingRecordHeader,
    )
}

fn missing_book(p: &mut ClassParser<'_>) -> TestResult {
    check_lines(
        p,
        &[c"book-graphics:?:R", c"book-properties:25:40:1 to 100"],
        ParserError::MissingRecordHeader,
    )?;
    require!(parse(p, c"spell:Example Spell:1:2:26:4") == ParserError::TooManyEntries);
    missing_spell(p)
}

fn check_book(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = f.book();
    let current = book(&mut p);
    require!(
        (
            current.tval,
            current.sval,
            current.dungeon,
            current.num_spells
        ) == (TV_MAGIC_BOOK, 1, false, 0)
    );
    require!(current.realm == Some(MagicRealmId(0)) && current.spells.is_empty());
    let current = kind(&mut p);
    require!(
        (current.tval, current.sval, current.name.as_deref())
            == (TV_MAGIC_BOOK, 1, Some(c"[First Spells]"))
    );
    let constants = &state(&mut p).lookups.constants;
    require!(constants.k_max == constants.ordinary_kind_max && constants.k_max == 5);
    ok!()
}

fn graphics(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = f.book();
    for (line, glyph, color) in [
        (c"book-graphics:?:y", '?', COLOUR_YELLOW),
        (c"book-graphics:_:Light Green", '_', COLOUR_L_GREEN),
        (c"book-graphics:?:light red", '?', COLOUR_L_RED),
        (c"book-graphics:£:r", '£', COLOUR_RED),
    ] {
        require!(parse(&mut p, line) == ParserError::None);
        let kind = kind(&mut p);
        require!((kind.d_char, kind.d_attr) == (glyph as i32, color));
    }
    ok!()
}

fn properties(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = f.book();
    require!(parse(&mut p, c"book-properties:25:40:1 to 100") == ParserError::None);
    let k = kind(&mut p);
    require!((k.cost, k.alloc_prob, k.level, k.alloc_min, k.alloc_max) == (25, 40, 1, 1, 100));
    ok!()
}

fn check_spell(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = f.spell();
    require!(
        *spell(&mut p)
            == ClassSpell {
                name: Some(c"Example Spell".to_owned()),
                realm: Some(MagicRealmId(0)),
                slevel: 1,
                smana: 2,
                sfail: 26,
                sexp: 4,
                ..ClassSpell::default()
            }
    );
    require!(class(&mut p).magic.total_spells == 1 && book(&mut p).num_spells == 1);
    ok!()
}

fn effects(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = f.spell();
    for (line, index, subtype, radius, other) in [
        (c"effect:LIGHT_AREA", EF_LIGHT_AREA, 0, 0, 0),
        (
            c"effect:BOLT_OR_BEAM:COLD",
            EF_BOLT_OR_BEAM,
            PROJ_COLD,
            0,
            0,
        ),
        (c"effect:BALL:FIRE:2", EF_BALL, PROJ_FIRE, 2, 0),
        (
            c"effect:SHORT_BEAM:ELEC:0:1",
            EF_SHORT_BEAM,
            PROJ_ELEC,
            0,
            1,
        ),
    ] {
        require!(parse(&mut p, line) == ParserError::None);
        let effect = tail(&mut p);
        require!(i32::from(effect.index) == index);
        require!((effect.subtype, effect.radius, effect.other) == (subtype, radius, other));
        require!(effect.dice.is_none() && effect.msg.is_none());
        require!((effect.y, effect.x) == (0, 0));
    }
    ok!()
}

fn dice(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = f.spell();
    require!(parse(&mut p, c"effect:LIGHT_AREA") == ParserError::None);
    for (line, base, count, sides, bonus) in
        [(c"dice:8+1d10m5", 8, 1, 10, 5), (c"dice:6+2d4", 6, 2, 4, 0)]
    {
        require!(parse(&mut p, line) == ParserError::None);
        let id = tail(&mut p).dice.expect("effect dice");
        let dice = state(&mut p).table.effects.dice(id).expect("dice link");
        require!(dice_test_values(dice, base, count, sides, bonus));
    }
    ok!()
}

fn spell_bad(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = f.spell();
    check_lines(
        &mut p,
        &[
            c"spell:Invalid Level:-1:5:10:1",
            c"spell:Invalid Experience:3:6:2:-1",
            c"spell:Overflowing Experience:30:50:35:71582789",
        ],
        ParserError::InvalidValue,
    )?;
    require!(parse(&mut p, c"spell:Test Spell 1:2:2:22:4") == ParserError::None);
    require!(parse(&mut p, c"spell:Bad Spell:3:2:24:4") == ParserError::TooManyEntries);
    ok!()
}

fn book_bad(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = f.book();
    require!(parse(&mut p, c"book:xyzzy:town:[Nothing]:6:arcane") == ParserError::UnrecognisedTval);
    check_lines(
        &mut p,
        &[
            c"book:magic book:dungeon:[Test Book 1]:5:arcane",
            c"book:magic book:dungeon:[Test Book 2]:6:arcane",
        ],
        ParserError::None,
    )?;
    require!(
        parse(&mut p, c"book:magic book:dungeon:[Bad Book 1]:4:arcane")
            == ParserError::TooManyEntries
    );
    ok!()
}

fn main() -> ExitCode {
    // src/tests/parse/c-info.c:tests:1305-1355.
    let cases: [(&str, TestFunction<Fixture>); 48] = [
        ("missing_record_header0", missing_record_header),
        ("name0", |f, _| {
            require!(
                *class(&mut f.class())
                    == PlayerClass {
                        name: Some(c"Example Class".to_owned()),
                        ..PlayerClass::default()
                    }
            );
            ok!()
        }),
        ("stats0", |f, _| {
            check(f, c"stats:3:-3:2:-2:1", |c| {
                require!(c.c_adj == [3, -3, 2, -2, 1]);
                ok!()
            })
        }),
        ("skill_disarm_phys0", |f, _| {
            check_skill(f, c"skill-disarm-phys:30:8", 0, (30, 8))
        }),
        ("skill_disarm_magic0", |f, _| {
            check_skill(f, c"skill-disarm-magic:20:10", 1, (20, 10))
        }),
        ("skill_device0", |f, _| {
            check_skill(f, c"skill-device:32:10", 2, (32, 10))
        }),
        ("skill_save0", |f, _| {
            check_skill(f, c"skill-save:28:10", 3, (28, 10))
        }),
        ("skill_stealth0", |f, _| {
            check_skill(f, c"skill-stealth:3:0", 5, (3, 0))
        }),
        ("skill_search0", |f, _| {
            check_skill(f, c"skill-search:24:0", 4, (24, 0))
        }),
        ("skill_melee0", |f, _| {
            check_skill(f, c"skill-melee:56:30", 6, (56, 30))
        }),
        ("skill_shoot0", |f, _| {
            check_skill(f, c"skill-shoot:72:45", 7, (72, 45))
        }),
        ("skill_throw0", |f, _| {
            check_skill(f, c"skill-throw:72:45", 8, (72, 45))
        }),
        ("skill_dig0", |f, _| {
            check_skill(f, c"skill-dig:0:0", 9, (0, 0))
        }),
        ("hitdie0", |f, _| {
            check(f, c"hitdie:4", |c| {
                require!(c.c_mhp == 4);
                ok!()
            })
        }),
        ("exp0", |f, _| {
            check(f, c"exp:30", |c| {
                require!(c.c_exp == 30);
                ok!()
            })
        }),
        ("max_attacks0", |f, _| {
            check(f, c"max-attacks:5", |c| {
                require!(c.max_attacks == 5);
                ok!()
            })
        }),
        ("min_weight0", |f, _| {
            check(f, c"min-weight:35", |c| {
                require!(c.min_weight == 35);
                ok!()
            })
        }),
        ("strength_multiplier0", |f, _| {
            check(f, c"strength-multiplier:4", |c| {
                require!(c.att_multiply == 4);
                ok!()
            })
        }),
        ("title0", |f, _| title_table(&mut f.class())),
        ("title_bad0", |f, _| {
            let mut p = f.class();
            title_table(&mut p)?;
            require!(parse(&mut p, c"title:One Title Too Many") == ParserError::TooManyEntries);
            ok!()
        }),
        ("equip0", equip),
        ("equip_bad0", equip_bad),
        ("player_flags0", player_flags),
        ("player_flags_bad0", |f, _| {
            check_lines(
                &mut f.class(),
                &[c"player-flags:XYZZY"],
                ParserError::InvalidFlag,
            )
        }),
        ("obj_flags0", object_flags),
        ("obj_flags_bad0", |f, _| {
            check_lines(
                &mut f.class(),
                &[c"obj-flags:XYZZY"],
                ParserError::InvalidFlag,
            )
        }),
        ("missing_magic0", |f, _| {
            let mut p = f.class();
            require!(
                parse(&mut p, c"book:magic book:town:[First Spells]:7:arcane")
                    == ParserError::TooManyEntries
            );
            missing_book(&mut p)
        }),
        ("magic0", |f, _| {
            let mut p = f.magic();
            let row = class(&mut p);
            require!((row.magic.spell_first, row.magic.spell_weight) == (4, 400));
            require!(state(&mut p).class_max_books == 3);
            ok!()
        }),
        ("missing_book0", |f, _| missing_book(&mut f.magic())),
        ("book0", check_book),
        ("book_graphics0", graphics),
        ("book_properties0", properties),
        ("book_properties_bad0", |f, _| {
            check_lines(
                &mut f.book(),
                &[c"book-properties:25:40:1 100"],
                ParserError::InvalidAllocation,
            )
        }),
        ("missing_spell0", |f, _| missing_spell(&mut f.book())),
        ("spell0", check_spell),
        ("missing_effect0", |f, _| {
            let mut p = f.spell();
            require!(spell(&mut p).effect.is_none());
            check_lines(
                &mut p,
                &[
                    c"effect-yx:11:22",
                    c"dice:10+8d4",
                    c"expr:S:PLAYER_LEVEL:* 2",
                    c"effect-msg:self sacrifice",
                ],
                ParserError::None,
            )?;
            require!(spell(&mut p).effect.is_none());
            ok!()
        }),
        ("effect0", effects),
        ("effect_yx0", |f, _| {
            let mut p = f.spell();
            check_lines(
                &mut p,
                &[c"effect:LIGHT_AREA", c"effect-yx:22:40"],
                ParserError::None,
            )?;
            let effect = tail(&mut p);
            require!((effect.y, effect.x) == (22, 40));
            ok!()
        }),
        ("dice0", dice),
        ("dice_bad0", |f, _| {
            let mut p = f.spell();
            require!(parse(&mut p, c"effect:BOLT:FIRE") == ParserError::None);
            require!(parse(&mut p, c"dice:1d4 + 1d8") == ParserError::InvalidDice);
            ok!()
        }),
        ("missing_dice0", |f, _| {
            let mut p = f.spell();
            check_lines(
                &mut p,
                &[c"effect:BOLT:FIRE", c"expr:B:PLAYER_LEVEL:* 3 - 2"],
                ParserError::None,
            )?;
            require!(tail(&mut p).dice.is_none());
            ok!()
        }),
        ("expr0", |f, _| {
            check_lines(
                &mut f.spell(),
                &[
                    c"effect:BOLT:FIRE",
                    c"dice:$Dd8",
                    c"expr:D:PLAYER_LEVEL:/ 5 + 1",
                ],
                ParserError::None,
            )
        }),
        ("expr_bad0", |f, _| {
            let mut p = f.spell();
            check_lines(
                &mut p,
                &[c"effect:BOLT:FIRE", c"dice:$Dd8"],
                ParserError::None,
            )?;
            require!(parse(&mut p, c"expr:D:PLAYER_LEVEL:^ 2") == ParserError::BadExpressionString);
            require!(
                parse(&mut p, c"expr:E:PLAYER_LEVEL:* 4 - 3") == ParserError::UnboundExpression
            );
            ok!()
        }),
        ("effect_msg0", |f, _| {
            let mut p = f.spell();
            check_lines(
                &mut p,
                &[c"effect:BOLT:FIRE", c"effect-msg:shadow shifting"],
                ParserError::None,
            )?;
            require!(tail(&mut p).msg.as_deref() == Some(c"shadow shifting"));
            require!(parse(&mut p, c"effect-msg: went wrong") == ParserError::None);
            require!(tail(&mut p).msg.as_deref() == Some(c"shadow shifting went wrong"));
            ok!()
        }),
        ("desc0", |f, _| {
            let mut p = f.spell();
            require!(parse(&mut p, c"desc:First sentence.") == ParserError::None);
            require!(spell(&mut p).text.as_deref() == Some(c"First sentence."));
            require!(parse(&mut p, c"desc:  Second sentence.") == ParserError::None);
            require!(spell(&mut p).text.as_deref() == Some(c"First sentence.  Second sentence."));
            ok!()
        }),
        ("spell_bad0", spell_bad),
        ("book_bad0", book_bad),
        ("magic_repeated0", |f, _| {
            check_lines(
                &mut f.magic(),
                &[c"magic:1:350:5"],
                ParserError::RepeatedDirective,
            )
        }),
    ];
    suite_main(
        "parse/c-info",
        setup,
        |_| Ok(()),
        &cases.map(|(name, function)| TestCase { name, function }),
    )
}
