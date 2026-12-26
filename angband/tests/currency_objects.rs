use angband::base::rand::Rng;
use angband::list::options::OPT_BIRTH_NO_SELLING;
use angband::list::tvals::{TV_GOLD, TV_POTION};
use angband::obj::make::{make_gold, money_kind};
use angband::obj::types::{ObjectBase, ObjectBaseId, ObjectKind};
use angband::player::types::Player;
use angband::types::misc::{ObjectKindId, RandomValue};
use angband::types::state::{EventBus, GameData, Messages};
use std::ffi::CStr;

fn roll(base: i32) -> RandomValue {
    RandomValue {
        base,
        dice: 1,
        sides: 6,
        m_bonus: 3,
    }
}

fn currency_kind(kidx: u32, sval: i32, name: &CStr) -> ObjectKind {
    let mut kind = ObjectKind {
        name: Some(name.into()),
        kidx,
        tval: TV_GOLD,
        sval,
        base: Some(ObjectBaseId(0)),
        to_h: roll(sval),
        weight: sval,
        ..ObjectKind::default()
    };
    kind.modifiers[0] = roll(sval + 10);
    kind
}

fn templates() -> GameData {
    let mut data = GameData::default();
    data.constants.max_depth = 100;
    data.object_bases.push(ObjectBase::default());
    data.object_kinds.records = vec![
        ObjectKind::default(),
        currency_kind(1, 7, c"Alpha token"),
        ObjectKind {
            name: Some(c"Delta token".into()),
            kidx: 2,
            tval: TV_POTION,
            ..ObjectKind::default()
        },
        currency_kind(3, 2, c"Beta token"),
        currency_kind(4, 9, c"Gamma token"),
    ];
    data
}

#[test]
fn names_and_rounded_ranks_select_currency_in_loaded_order() {
    let data = templates();
    let mut messages = Messages::default();
    let mut event_bus = EventBus::default();
    for (case, name, value, expected) in [
        ("zero", None, 0, 1),
        ("below-first-boundary", None, 112, 1),
        ("first-boundary", None, 113, 3),
        ("below-second-boundary", None, 221, 3),
        ("second-boundary", None, 222, 4),
        ("max-drop", None, 330, 4),
        ("above-max-drop", None, 660, 4),
        ("named", Some(c"Gamma token"), 0, 4),
        ("named-low-rank", Some(c"Alpha token"), 660, 1),
        ("case-mismatch", Some(c"gamma token"), 0, 1),
        ("noncurrency-name", Some(c"Delta token"), 113, 3),
    ] {
        let id = money_kind(&data, &mut messages, &mut event_bus, name, value);
        assert_eq!(id, ObjectKindId(expected), "{case}");
        println!(
            "currency-case kind-{case} {} {}",
            id.0, data.object_kinds.records[id.0 as usize].sval
        );
    }
}

#[test]
fn value_generation_preserves_option_timing_and_draw_order() {
    let data = templates();
    let mut player = Player::default();
    let mut messages = Messages::default();
    let mut event_bus = EventBus::default();
    let mut normal_rng = None;
    let mut uncapped_rng = None;
    for (case, seed, lev, name, no_selling, depth, expected_kind, expected_value) in [
        ("ordinary", 7693, 40, None, false, 40, 1, Some(88)),
        (
            "named",
            7693,
            40,
            Some(c"Gamma token"),
            false,
            40,
            4,
            Some(88),
        ),
        ("no-selling-town", 7693, 40, None, true, 0, 1, Some(88)),
        ("no-selling-dungeon", 7693, 40, None, true, 1, 1, Some(440)),
        ("rare-increase", 66, 100, None, false, 100, 4, Some(2770)),
        (
            "repeated-increase",
            3053,
            100,
            None,
            false,
            100,
            4,
            Some(15700),
        ),
        ("capped", 3053, 100, None, true, 100, 4, None),
    ] {
        player.opts.opt[OPT_BIRTH_NO_SELLING as usize] = no_selling;
        player.depth = depth;
        let mut rng = Rng::default();
        rng.rand_value = seed;
        let object = make_gold(
            &data,
            &player,
            &mut rng,
            &mut messages,
            &mut event_bus,
            lev,
            name,
        );
        assert_eq!(object.kind, Some(ObjectKindId(expected_kind)), "{case}");
        assert_eq!(i32::from(object.tval), TV_GOLD);
        assert_eq!(object.number, 1);
        if let Some(expected) = expected_value {
            assert_eq!(object.pval, expected, "{case}");
        }
        match case {
            "ordinary" => normal_rng = Some(rng.clone()),
            "no-selling-town" | "no-selling-dungeon" => {
                assert_eq!(&rng, normal_rng.as_ref().unwrap())
            }
            "repeated-increase" => uncapped_rng = Some(rng.clone()),
            "capped" => {
                let mut expected = uncapped_rng.take().unwrap();
                assert_eq!(
                    i32::from(object.pval),
                    i32::from(i16::MAX) - expected.randint0(200)
                );
                assert_eq!(rng, expected);
            }
            _ => (),
        }
        println!(
            "currency-case gold-{case} {} {} {} {} {} {} {} {}",
            object.kind.unwrap().0,
            object.sval,
            object.pval,
            object.number,
            object.weight,
            object.modifiers[0],
            object.to_h,
            rng.rand_value,
        );
    }
}
