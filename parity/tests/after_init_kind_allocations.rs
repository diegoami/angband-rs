//! Compare initialized kind allocations and currency subtypes with the C capture.

mod common;

use angband::data::gamedata::{GameData, GameSeeds};
use angband::list::tvals::{TV_GOLD, TV_MAX};
use angband::obj::make::{money_kind, KindAllocationRow};
use angband::obj::tval::{tval_sval_count, tval_sval_list};
use angband::obj::util::lookup_kind;
use angband::types::misc::ObjectKindId;
use angband::types::state::{EventBus, Messages, Paths};
use angband_parity::diff::Difference;
use angband_parity::json::JsonValue;
use angband_parity::reference::{DataFile, DataKind};
use common::cave_capture::{number, object, text};
use common::{repository_root, TempDir};
use std::ffi::CString;

const CUMULATIVE_COUNT: usize = 41_511;
const TYPE_TOTAL_COUNT: usize = 3_636;
const MONEY_COUNT: usize = 11;

fn integer(value: &JsonValue) -> i64 {
    let JsonValue::Number(value) = value else {
        panic!("expected a numeric capture field");
    };
    value.parse().expect("an integer capture field")
}

fn take_table<'a>(remaining: &mut &'a [JsonValue], name: &str, count: usize) -> &'a [JsonValue] {
    let summary = object(vec![
        ("record", text("table")),
        ("table", text(name)),
        ("count", number(count as i64)),
    ]);
    assert!(
        remaining.first() == Some(&summary),
        "{name} summary differs"
    );
    let (table, rest) = remaining.split_at(count + 1);
    *remaining = rest;
    &table[1..]
}

fn fields<'a>(row: &'a JsonValue, table: &str, index: usize) -> &'a [(String, JsonValue)] {
    let record = row.as_object().expect("a capture record");
    assert!(
        record
            .iter()
            .map(|(key, _)| key.as_str())
            .eq(["record", "table", "index", "fields"]),
        "{table}[{index}] entry field order"
    );
    assert_eq!(record[0].1.as_str(), Some("entry"), "{table}[{index}]");
    assert_eq!(record[1].1.as_str(), Some(table), "{table}[{index}]");
    assert_eq!(integer(&record[2].1), index as i64, "{table}[{index}]");
    record[3].1.as_object().expect("capture fields")
}

type RowWeights = fn(&KindAllocationRow) -> &[u32];

// engine/frontend/dump_data.c:dump_uint32_table:3482-3498. The C arrays
// advance by depth, then by cumulative kind column or by tval column.
fn weight_difference(
    table: &str,
    expected: &[JsonValue],
    actual: &[KindAllocationRow],
    width: usize,
    select: RowWeights,
) -> Option<Difference> {
    assert_eq!(expected.len(), actual.len() * width, "{table} dimensions");
    for (depth, row) in actual.iter().enumerate() {
        let weights = select(row);
        assert_eq!(weights.len(), width, "{table} depth {depth} width");
        for (column, &weight) in weights.iter().enumerate() {
            let index = depth * width + column;
            let [(key, value)] = fields(&expected[index], table, index) else {
                panic!("{table}[{index}] should have one value field");
            };
            assert_eq!(key, "value", "{table}[{index}]");
            let expected = integer(value);
            if expected != i64::from(weight) {
                return Some(Difference::new(
                    table,
                    format!("depth {depth}, column {column}"),
                    expected.to_string(),
                    weight.to_string(),
                ));
            }
        }
    }
    None
}

// engine/frontend/dump_data.c:dump_derived_allocations:3514-3526 and
// engine/angband/src/obj-make.c:init_money_svals:184-204.
fn compare_money(data: &GameData, expected: &[JsonValue]) {
    let count = tval_sval_count(data, Some(c"gold"));
    assert_eq!(count as usize, expected.len(), "money_type subtype count");
    let mut subtypes = vec![0; expected.len()];
    assert_eq!(
        tval_sval_list(data, Some(c"gold"), &mut subtypes, count),
        count
    );
    let mut messages = Messages::default();
    let mut event_bus = EventBus::default();
    for (rank, (&sval, expected)) in subtypes.iter().zip(expected).enumerate() {
        let [(name_key, name), (type_key, subtype)] = fields(expected, "money_type", rank) else {
            panic!("money_type[{rank}] should have name and type fields");
        };
        assert_eq!(name_key, "name", "money_type[{rank}]");
        assert_eq!(type_key, "type", "money_type[{rank}]");
        assert_eq!(
            integer(subtype),
            i64::from(sval),
            "money_type[{rank}] subtype"
        );

        let kind = lookup_kind(
            &data.object_kinds.records,
            &mut messages,
            &mut event_bus,
            TV_GOLD,
            sval,
        )
        .expect("a loaded currency subtype");
        let loaded_name = kind.name.as_deref().expect("a loaded currency name");
        assert!(
            name.as_str()
                .is_some_and(|name| name.as_bytes() == loaded_name.to_bytes()),
            "money_type[{rank}] loaded name differs from the capture"
        );
        let named_kind = money_kind(data, &mut messages, &mut event_bus, Some(loaded_name), 0);
        assert_eq!(
            named_kind,
            ObjectKindId(kind.kidx),
            "money_type[{rank}] named lookup"
        );
    }
}

#[test]
fn initialized_kind_allocations_and_currency_match_the_ordered_capture() {
    let root = repository_root();
    let user = TempDir::new("after-init-kind-allocations");
    let paths = Paths {
        gamedata: CString::new(
            root.join("engine/angband/lib/gamedata")
                .as_os_str()
                .as_encoded_bytes(),
        )
        .unwrap(),
        user: CString::new(user.path().as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let (data, mut state) = GameData::load(&paths, GameSeeds::default())
        .unwrap_or_else(|_| panic!("the pinned game data must load"));
    let kind = DataKind::AfterInit;
    let dump = DataFile::load(
        kind,
        &root.join("parity/reference/data").join(kind.filename()),
    )
    .unwrap_or_else(|_| panic!("the pinned after-init dump must load"));
    let start = dump
        .records
        .iter()
        .position(|row| row.get("table").and_then(JsonValue::as_str) == Some("money_type"))
        .expect("the start of the currency and kind allocation tables");
    let mut remaining = &dump.records[start..];
    compare_money(&data, take_table(&mut remaining, "money_type", MONEY_COUNT));

    assert_eq!(
        state.kind_allocations.len(),
        usize::from(data.constants.max_obj_depth) + 1
    );
    let kind_width = usize::from(data.constants.k_max) + 1;
    let type_width = TV_MAX as usize;
    let tables: [(&str, usize, usize, RowWeights); 4] = [
        ("obj_alloc", CUMULATIVE_COUNT, kind_width, |row| {
            &row.normal.cumulative
        }),
        ("obj_alloc_great", CUMULATIVE_COUNT, kind_width, |row| {
            &row.good.cumulative
        }),
        ("obj_total_tval", TYPE_TOTAL_COUNT, type_width, |row| {
            &row.normal.tval_totals
        }),
        (
            "obj_total_tval_great",
            TYPE_TOTAL_COUNT,
            type_width,
            |row| &row.good.tval_totals,
        ),
    ];
    for (name, count, width, select) in tables {
        let reference = take_table(&mut remaining, name, count);
        if let Some(difference) =
            weight_difference(name, reference, &state.kind_allocations, width, select)
        {
            panic!("{difference}");
        }
        if name == "obj_alloc_great" {
            let original = state.kind_allocations[7].good.cumulative[6];
            let changed = original ^ 1;
            state.kind_allocations[7].good.cumulative[6] = changed;
            assert_eq!(
                weight_difference(name, reference, &state.kind_allocations, width, select),
                Some(Difference::new(
                    name,
                    "depth 7, column 6",
                    original.to_string(),
                    changed.to_string()
                ))
            );
            state.kind_allocations[7].good.cumulative[6] = original;
        }
    }
}
