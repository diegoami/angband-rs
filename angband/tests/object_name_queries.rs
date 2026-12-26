use angband::obj::desc::{obj_desc_name_format, object_base_name, object_kind_name};
use angband::obj::types::{Flavor, FlavorId, ObjectBase, ObjectKind};
use angband::types::state::GameData;
use std::ffi::CStr;

const BUFFER_SIZE: usize = 32;
const FILL: u8 = b'?';

fn templates() -> GameData {
    let mut data = GameData {
        object_bases: vec![ObjectBase::default(); 4],
        ..GameData::default()
    };
    data.object_bases[1].name = Some(c"& Crate~".into());
    data.object_bases[2].name = Some(c"".into());
    data.object_bases[3].name = Some(c"& Inde|x|xes|".into());
    data.flavors.records = vec![
        Flavor::default(),
        Flavor {
            text: Some(c"& Mist~|s|z|".into()),
            fidx: 84,
            ..Flavor::default()
        },
    ];
    data
}

fn check_case(case: &str, output: &[u8], expected: Option<&CStr>) {
    let expected = expected.map_or(&[][..], CStr::to_bytes_with_nul);
    assert_eq!(&output[..expected.len()], expected, "{case}");
    assert!(
        output[expected.len()..].iter().all(|&b| b == FILL),
        "{case}"
    );
    let hex: String = output.iter().map(|byte| format!("{byte:02x}")).collect();
    println!("name-case {case} {hex}");
}

#[test]
fn base_queries_select_the_tval_slot_and_format_plural_names() {
    let data = templates();
    for (case, max, tval, plural, expected) in [
        ("base-singular", BUFFER_SIZE, 1, false, Some(c"Crate")),
        ("base-plural", BUFFER_SIZE, 1, true, Some(c"Crates")),
        ("base-irregular", BUFFER_SIZE, 3, true, Some(c"Indexes")),
        ("base-suffix-bound", 6, 1, true, Some(c"Crate")),
        ("base-absent", BUFFER_SIZE, 0, true, None),
        ("base-empty", BUFFER_SIZE, 2, false, None),
    ] {
        let mut output = [FILL; BUFFER_SIZE];
        object_base_name(&data, &mut output, max, tval, plural);
        check_case(case, &output, expected);
    }
}

#[test]
fn kind_queries_use_raw_flavor_or_the_formatted_known_name() {
    let data = templates();
    for (case, max, flavor, aware, easy_know, expected) in [
        (
            "kind-unaware",
            BUFFER_SIZE,
            true,
            false,
            false,
            c"& Mist~|s|z|",
        ),
        ("kind-flavor-bound", 6, true, false, false, c"& Mis"),
        ("kind-aware", BUFFER_SIZE, true, true, false, c"Index"),
        ("kind-easy-know", BUFFER_SIZE, true, false, true, c"Index"),
        ("kind-no-flavor", BUFFER_SIZE, false, false, false, c"Index"),
    ] {
        let kind = ObjectKind {
            name: Some(c"& Inde|x|xes|".into()),
            flavor: flavor.then_some(FlavorId(1)),
            aware,
            ..ObjectKind::default()
        };
        let mut output = [FILL; BUFFER_SIZE];
        object_kind_name(&data, &mut output, max, Some(&kind), easy_know);
        check_case(case, &output, Some(expected));
    }
}

#[test]
fn formatter_appends_a_plural_modifier_to_an_existing_prefix() {
    let mut output = [FILL; BUFFER_SIZE];
    output[..2].copy_from_slice(b"+ ");
    let end = obj_desc_name_format(
        &mut output,
        BUFFER_SIZE,
        2,
        Some(c"& # Crate~"),
        Some(c"wax box~"),
        true,
    );
    assert_eq!(end, c"+ wax boxes Crates".count_bytes());
    check_case("format-prefix", &output, Some(c"+ wax boxes Crates"));
}

#[test]
fn queries_respect_the_smaller_buffer_bound() {
    let data = templates();
    let kind = ObjectKind {
        name: Some(c"& Inde|x|xes|".into()),
        flavor: Some(FlavorId(1)),
        ..ObjectKind::default()
    };
    let mut output = [FILL; 7];
    object_base_name(&data, &mut output, 3, 1, false);
    assert_eq!(&output, b"Cr\0????");
    object_kind_name(&data, &mut output, 10, Some(&kind), false);
    assert_eq!(&output, b"& Mist\0");
    object_kind_name(&data, &mut output, 1, Some(&kind), true);
    assert_eq!(&output, b"\0 Mist\0");
    object_kind_name(&data, &mut output, 0, Some(&kind), false);
    assert_eq!(&output, b"\0 Mist\0");
    object_base_name(&data, &mut [], 1, 1, false);
}

#[test]
fn formatter_truncates_literal_and_expanded_tokens() {
    let mut output = [FILL; 8];
    let end = obj_desc_name_format(&mut output, 32, 0, Some(c"& Inde|x|xes| tail"), None, true);
    assert_eq!(end, 7);
    assert_eq!(&output, b"Indexes\0");
    let end = obj_desc_name_format(
        &mut output,
        6,
        0,
        Some(c"# Crate~"),
        Some(c"wax box~"),
        true,
    );
    assert_eq!(end, 5);
    assert_eq!(&output, b"wax b\0s\0");
}

#[test]
fn absent_records_leave_base_output_or_use_the_known_kind_name() {
    let data = templates();
    let mut output = [FILL; BUFFER_SIZE];
    object_base_name(&data, &mut output, BUFFER_SIZE, -1, false);
    object_kind_name(&data, &mut output, BUFFER_SIZE, None, false);
    assert_eq!(output, [FILL; BUFFER_SIZE]);

    for flavor in [FlavorId(0), FlavorId(50)] {
        let kind = ObjectKind {
            name: Some(c"& Inde|x|xes|".into()),
            flavor: Some(flavor),
            ..ObjectKind::default()
        };
        object_kind_name(&data, &mut output, BUFFER_SIZE, Some(&kind), false);
        assert_eq!(&output[..6], b"Index\0");
    }
}
