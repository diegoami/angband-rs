// Cases from src/tests/parse/a-info.c:104-599.
use super::parse_ego_items::{activations, BRANDS, CURSES, SLAYS};
use super::{colors, parse};
use crate::common::runner::{suite_main, RunOptions, TestCase, TestFunction, TestResult};
use crate::{ok, require};
use angband::base::bitflag::{flag_off, flag_on};
use angband::base::color::{COLOUR_BLUE, COLOUR_L_GREEN, COLOUR_YELLOW};
use angband::data::artifact::{init_parse_artifact, ArtifactLookups, ArtifactParse};
use angband::data::curse::CurseTable;
use angband::data::object_base::ObjectBaseTable;
use angband::data::parser::{parser_priv, Parser, ParserError};
use angband::game::message::messages_init;
use angband::list::elements::{ELEM_ACID, ELEM_FIRE};
use angband::list::kind_flags::KF_INSTA_ART;
use angband::list::object_flags::{OF_HOLD_LIFE, OF_SEE_INVIS};
use angband::list::tvals::TV_LIGHT;
use angband::obj::types::{
    Activation, ActivationId, Artifact, ObjectBase, ObjectKind, EL_INFO_HATES, KF_SIZE,
};
use angband::types::misc::{AngbandConstants, OF_SIZE};
use angband::types::state::{EventBus, Messages};
use std::ffi::CStr;
use std::process::ExitCode;

struct Fixture {
    constants: AngbandConstants,
    bases: ObjectBaseTable,
    kinds: Vec<ObjectKind>,
    acts: [Activation; 4],
    curses: CurseTable,
    messages: Messages,
    events: EventBus,
}

impl Fixture {
    fn parser(&mut self) -> Parser<ArtifactParse<'_>> {
        self.constants.k_max = 1;
        self.constants.ordinary_kind_max = 1;
        self.bases[TV_LIGHT as usize].num_svals = 0;
        self.kinds.truncate(1);
        init_parse_artifact(ArtifactLookups {
            constants: &mut self.constants,
            object_bases: &mut self.bases,
            object_kinds: &mut self.kinds,
            activations: &self.acts,
            brands: &*BRANDS,
            slays: &*SLAYS,
            curses: &mut self.curses,
            colors: colors(),
            messages: &mut self.messages,
            event_bus: &mut self.events,
        })
        .expect("artifact parser")
    }

    fn header(&mut self) -> Parser<ArtifactParse<'_>> {
        let mut p = self.parser();
        assert_eq!(parse(&mut p, c"name:Test Artifact"), ParserError::None);
        p
    }

    fn record(&mut self) -> Parser<ArtifactParse<'_>> {
        let mut p = self.header();
        assert_eq!(
            parse(&mut p, c"base-object:light:Test Light"),
            ParserError::None
        );
        p
    }
}

fn setup(_: &RunOptions) -> Result<Fixture, String> {
    let mut bases = std::array::from_fn(|_| ObjectBase::default());
    bases[TV_LIGHT as usize].tval = TV_LIGHT;
    let mut messages = Messages::default();
    messages_init(&mut messages);
    Ok(Fixture {
        constants: AngbandConstants::default(),
        bases,
        kinds: vec![ObjectKind::default()],
        acts: activations([c"RECALL", c"CLAIRVOYANCE", c"HASTE"]),
        curses: CurseTable {
            records: CURSES.to_vec(),
            ..CurseTable::default()
        },
        messages,
        events: EventBus::default(),
    })
}

fn state<'p, 'a>(p: &'p mut Parser<ArtifactParse<'a>>) -> &'p mut ArtifactParse<'a> {
    parser_priv(p).unwrap()
}

fn current<'p>(p: &'p mut Parser<ArtifactParse<'_>>) -> &'p Artifact {
    state(p).table.records.last().expect("artifact")
}

fn kind<'p>(p: &'p mut Parser<ArtifactParse<'_>>) -> &'p mut ObjectKind {
    let state = state(p);
    let art = state.table.records.last().expect("artifact");
    state
        .lookups
        .object_kinds
        .iter_mut()
        .find(|k| (k.tval, k.sval) == (art.tval, art.sval))
        .expect("artifact kind")
}

fn check(f: &mut Fixture, line: &CStr, check: impl FnOnce(&Artifact) -> TestResult) -> TestResult {
    let mut p = f.record();
    require!(parse(&mut p, line) == ParserError::None);
    check(current(&mut p))
}

fn rejects(p: &mut Parser<ArtifactParse<'_>>, lines: &[&CStr], error: ParserError) -> TestResult {
    for line in lines {
        require!(parse(p, line) == error);
    }
    ok!()
}

fn missing_header(f: &mut Fixture, _: &RunOptions) -> TestResult {
    rejects(
        &mut f.parser(),
        &[
            c"base-object:light:Test Light",
            c"graphics:~:y",
            c"level:50",
            c"weight:5",
            c"cost:50000",
            c"alloc:2:50 to 127",
            c"attack:1d1:0:0",
            c"armor:0:0",
            c"flags:SEE_INVIS | HOLD_LIFE | NO_FUEL",
            c"act:CLAIRVOYANCE",
            c"time:50+d50",
            c"msg:Example",
            c"values:LIGHT[4] | RES_LIGHT[1] | RES_DARK[1]",
            c"desc:Example",
            c"slay:ANIMAL_2",
            c"brand:ACID_3",
            c"curse:teleportation:8",
        ],
        ParserError::MissingRecordHeader,
    )
}

fn base_object(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = f.record();
    let expected = i32::from(state(&mut p).lookups.constants.ordinary_kind_max);
    let a = current(&mut p);
    require!((a.tval, a.sval) == (TV_LIGHT, expected));
    ok!()
}

fn graphics(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = f.record();
    flag_on(&mut kind(&mut p).kind_flags, KF_SIZE, KF_INSTA_ART);
    for (line, glyph, color) in [
        (c"graphics:&:b", '&', COLOUR_BLUE),
        (c"graphics:~:Yellow", '~', COLOUR_YELLOW),
        (c"graphics:+:light green", '+', COLOUR_L_GREEN),
    ] {
        require!(parse(&mut p, line) == ParserError::None);
        let k = kind(&mut p);
        require!((k.d_char, k.d_attr) == (glyph as i32, color));
    }
    ok!()
}

fn graphics_bad(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = f.record();
    flag_off(&mut kind(&mut p).kind_flags, KF_SIZE, KF_INSTA_ART);
    rejects(&mut p, &[c"graphics:~:y"], ParserError::NotSpecialArtifact)
}

fn flags(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = f.record();
    for element in &mut state(&mut p).table.records.last_mut().unwrap().el_info {
        element.flags = 0;
    }
    for line in [
        c"flags:",
        c"flags:SEE_INVIS | HOLD_LIFE",
        c"flags:HATES_FIRE",
    ] {
        require!(parse(&mut p, line) == ParserError::None);
    }
    let mut expected = [0; OF_SIZE];
    flag_on(&mut expected, OF_SIZE, OF_SEE_INVIS);
    flag_on(&mut expected, OF_SIZE, OF_HOLD_LIFE);
    let a = current(&mut p);
    require!(a.flags == expected);
    for (index, element) in a.el_info.iter().enumerate() {
        require!(
            i32::from(element.flags)
                == if index == ELEM_FIRE as usize {
                    EL_INFO_HATES
                } else {
                    0
                }
        );
    }
    ok!()
}

fn values(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = f.record();
    require!(parse(&mut p, c"values:STR[1] | CON[1]") == ParserError::None);
    require!(current(&mut p).modifiers[0] == 1 && current(&mut p).modifiers[4] == 1);
    require!(parse(&mut p, c"values:RES_ACID[-1]") == ParserError::None);
    require!(current(&mut p).el_info[ELEM_ACID as usize].res_level == -1);
    ok!()
}

fn curse(f: &mut Fixture, _: &RunOptions) -> TestResult {
    let mut p = f.record();
    for line in [c"curse:vulnerability:0", c"curse:vulnerability:-7"] {
        require!(parse(&mut p, line) == ParserError::None);
        require!(current(&mut p).curses.is_empty());
    }
    require!(parse(&mut p, c"curse:teleportation:15") == ParserError::None);
    require!(current(&mut p).curses == [0, 0, 15]);
    ok!()
}

pub(super) fn suite() -> ExitCode {
    let cases: [(&str, TestFunction<Fixture>); 29] = [
        ("missing_record_header0", missing_header),
        ("name0", |f, _| {
            let mut p = f.header();
            require!(current(&mut p).name.as_deref() == Some(c"Test Artifact"));
            ok!()
        }),
        ("badtval0", |f, _| {
            rejects(
                &mut f.header(),
                &[c"base-object:badtval:Junk"],
                ParserError::UnrecognisedTval,
            )
        }),
        ("badtval1", |f, _| {
            rejects(
                &mut f.header(),
                &[c"base-object:-1:Junk"],
                ParserError::UnrecognisedTval,
            )
        }),
        ("base-object0", base_object),
        ("graphics0", graphics),
        ("graphics_bad0", graphics_bad),
        ("level0", |f, _| {
            check(f, c"level:3", |a| {
                require!(a.level == 3);
                ok!()
            })
        }),
        ("weight0", |f, _| {
            let mut p = f.record();
            require!(parse(&mut p, c"weight:8") == ParserError::None);
            require!(current(&mut p).weight == 8 && kind(&mut p).weight == 8);
            ok!()
        }),
        ("cost0", |f, _| {
            let mut p = f.record();
            require!(parse(&mut p, c"cost:200") == ParserError::None);
            require!(current(&mut p).cost == 200 && kind(&mut p).cost == 200);
            ok!()
        }),
        ("alloc0", |f, _| {
            rejects(
                &mut f.record(),
                &[c"alloc:3:5"],
                ParserError::InvalidAllocation,
            )
        }),
        ("alloc1", |f, _| {
            rejects(
                &mut f.record(),
                &[c"alloc:3:5 to 300"],
                ParserError::OutOfBounds,
            )
        }),
        ("alloc2", |f, _| {
            check(f, c"alloc:3:5 to 10", |a| {
                require!((a.alloc_prob, a.alloc_min, a.alloc_max) == (3, 5, 10));
                ok!()
            })
        }),
        ("attack0", |f, _| {
            check(f, c"attack:4d5:8:2", |a| {
                require!((a.dd, a.ds, a.to_h, a.to_d) == (4, 5, 8, 2));
                ok!()
            })
        }),
        ("armor0", |f, _| {
            check(f, c"armor:3:1", |a| {
                require!((a.ac, a.to_a) == (3, 1));
                ok!()
            })
        }),
        ("flags0", flags),
        ("flags_bad0", |f, _| {
            rejects(
                &mut f.record(),
                &[c"flags:XYZZY", c"flags:HATES_XYZZY", c"flags:IGNORE_XYZZY"],
                ParserError::InvalidFlag,
            )
        }),
        ("act0", |f, _| {
            let mut p = f.record();
            require!(parse(&mut p, c"act:CLAIRVOYANCE") == ParserError::None);
            require!(kind(&mut p).activation == Some(ActivationId(2)));
            ok!()
        }),
        ("time0", |f, _| {
            let mut p = f.record();
            require!(parse(&mut p, c"time:20+d30") == ParserError::None);
            let time = kind(&mut p).time;
            require!((time.base, time.sides) == (20, 30));
            ok!()
        }),
        ("msg0", |f, _| {
            let mut p = f.record();
            require!(parse(&mut p, c"msg:foo") == ParserError::None);
            require!(parse(&mut p, c"msg:bar") == ParserError::None);
            require!(current(&mut p).alt_msg.as_deref() == Some(c"foobar"));
            ok!()
        }),
        ("desc0", |f, _| {
            let mut p = f.record();
            require!(parse(&mut p, c"desc:baz") == ParserError::None);
            require!(parse(&mut p, c"desc: quxx") == ParserError::None);
            require!(current(&mut p).text.as_deref() == Some(c"baz quxx"));
            ok!()
        }),
        ("values0", values),
        ("values_bad0", |f, _| {
            rejects(
                &mut f.record(),
                &[c"values:XYZZY[-4]", c"values:RES_XYZZY[1]"],
                ParserError::InvalidValue,
            )
        }),
        ("slay0", |f, _| {
            check(f, c"slay:ANIMAL_2", |a| {
                require!(a.slays == [false, false, true]);
                ok!()
            })
        }),
        ("slay_bad0", |f, _| {
            rejects(
                &mut f.record(),
                &[c"slay:XYZZY"],
                ParserError::UnrecognisedSlay,
            )
        }),
        ("brand0", |f, _| {
            check(f, c"brand:ACID_3", |a| {
                require!(a.brands == [false, false, true]);
                ok!()
            })
        }),
        ("brand_bad0", |f, _| {
            rejects(
                &mut f.record(),
                &[c"brand:XYZZY"],
                ParserError::UnrecognisedBrand,
            )
        }),
        ("curse0", curse),
        ("curse_bad0", |f, _| {
            rejects(
                &mut f.record(),
                &[c"curse:xyzzy:25"],
                ParserError::UnrecognisedCurse,
            )
        }),
    ];
    suite_main(
        "parse/a-info",
        setup,
        |_| Ok(()),
        &cases.map(|(name, function)| TestCase { name, function }),
    )
}
