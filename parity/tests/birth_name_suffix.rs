use std::ffi::CString;

use angband::player::birth::find_roman_suffix_start;

#[test]
fn dynastic_name_suffix_matches_pinned_c_byte_offsets() {
    let mut rows = include_str!("fixtures/birth-name-suffix.tsv").lines();
    assert_eq!(rows.next(), Some("name_bytes\toffset"));
    assert_eq!(find_roman_suffix_start(None), None);
    let mut cases = 0;
    for row in rows {
        let (bytes, expected) = row.split_once('\t').unwrap();
        let name: Vec<u8> = if bytes == "-" {
            Vec::new()
        } else {
            (0..bytes.len())
                .step_by(2)
                .map(|index| u8::from_str_radix(&bytes[index..index + 2], 16).unwrap())
                .collect()
        };
        let name = CString::new(name).unwrap();
        let offset = find_roman_suffix_start(Some(&name)).map_or(-1, |suffix| {
            name.as_bytes().len() as isize - suffix.to_bytes().len() as isize
        });
        assert_eq!(offset, expected.parse::<isize>().unwrap(), "{name:?}");
        cases += 1;
    }
    assert_eq!(cases, 162);
}
