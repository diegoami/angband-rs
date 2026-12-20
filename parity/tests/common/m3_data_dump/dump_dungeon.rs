use super::dump_format::{effects, integer, object, text};
use angband::data::chest_trap::ChestTrapTable;
use angband::player::types::Quest;
use angband::types::misc::{CaveProfile, ObjectKindId, RoomProfile, RoomTemplate, Vault};
use angband::types::store::Store;
use angband_parity::json::JsonValue;

fn link(table: &str, index: Option<usize>) -> JsonValue {
    super::dump_format::link(table, "index", index)
}

pub(super) fn flags(values: &[u8]) -> JsonValue {
    JsonValue::Array(values.iter().map(integer).collect())
}

pub(super) fn cave_names() -> Vec<&'static str> {
    let mut names = Vec::new();
    macro_rules! push {
        ($name:literal,$builder:ident) => {
            names.push($name);
        };
    }
    angband::list_dun_profiles_entries!(push);
    names
}

pub(super) fn room_names() -> Vec<&'static str> {
    let mut names = Vec::new();
    macro_rules! push {
        ($name:literal,$h:literal,$w:literal,$builder:ident) => {
            names.push($name);
        };
    }
    angband::list_rooms_entries!(push);
    names
}

pub(super) fn room_profile(r: &RoomProfile, names: &[&str]) -> JsonValue {
    object([
        ("next", link("room_profiles", r.next.map(|next| next.0))),
        ("name", text(r.name.as_deref())),
        (
            "builder",
            r.builder.map_or(JsonValue::Null, |b| {
                JsonValue::String(names[b as usize].to_owned())
            }),
        ),
        ("rating", integer(r.rating)),
        ("height", integer(r.height)),
        ("width", integer(r.width)),
        ("level", integer(r.level)),
        ("pit", JsonValue::Bool(r.pit)),
        ("rarity", integer(r.rarity)),
        ("cutoff", integer(r.cutoff)),
    ])
}

pub(super) fn cave_profile(r: &CaveProfile, caves: &[&str], rooms: &[&str]) -> JsonValue {
    let tun = &r.tun;
    let stream = &r.str;
    object([
        (
            "next",
            link("cave_profiles", r.next.map(|next| usize::from(next.0))),
        ),
        ("name", text(r.name.as_deref())),
        (
            "builder",
            r.builder.map_or(JsonValue::Null, |b| {
                JsonValue::String(caves[b as usize].to_owned())
            }),
        ),
        ("block_size", integer(r.block_size)),
        ("dun_rooms", integer(r.dun_rooms)),
        ("dun_unusual", integer(r.dun_unusual)),
        ("max_rarity", integer(r.max_rarity)),
        ("n_room_profiles", integer(r.n_room_profiles)),
        (
            "tun",
            object([
                (
                    "name",
                    tun.name.clone().map_or(JsonValue::Null, JsonValue::String),
                ),
                ("rnd", integer(tun.rnd)),
                ("chg", integer(tun.chg)),
                ("con", integer(tun.con)),
                ("pen", integer(tun.pen)),
                ("jct", integer(tun.jct)),
            ]),
        ),
        (
            "str",
            object([
                (
                    "name",
                    stream
                        .name
                        .clone()
                        .map_or(JsonValue::Null, JsonValue::String),
                ),
                ("den", integer(stream.den)),
                ("rng", integer(stream.rng)),
                ("mag", integer(stream.mag)),
                ("mc", integer(stream.mc)),
                ("qua", integer(stream.qua)),
                ("qc", integer(stream.qc)),
            ]),
        ),
        (
            "room_profiles",
            if r.room_profiles.is_empty() {
                JsonValue::Null
            } else {
                JsonValue::Array(
                    r.room_profiles
                        .iter()
                        .map(|row| room_profile(row, rooms))
                        .collect(),
                )
            },
        ),
        ("min_level", integer(r.min_level)),
        ("alloc", integer(r.alloc)),
    ])
}

pub(super) fn room_template(r: &RoomTemplate, index: usize) -> JsonValue {
    object([
        (
            "next",
            link("room_templates", r.next.as_ref().map(|_| index + 1)),
        ),
        ("name", text(r.name.as_deref())),
        ("text", text(r.text.as_deref())),
        ("flags", flags(&r.flags)),
        ("typ", integer(r.typ)),
        ("rat", integer(r.rat)),
        ("hgt", integer(r.hgt)),
        ("wid", integer(r.wid)),
        ("dor", integer(r.dor)),
        ("tval", integer(r.tval)),
    ])
}

pub(super) fn vault(r: &Vault, index: usize) -> JsonValue {
    object([
        ("next", link("vaults", r.next.as_ref().map(|_| index + 1))),
        ("name", text(r.name.as_deref())),
        ("text", text(r.text.as_deref())),
        ("typ", text(r.typ.as_deref())),
        ("flags", flags(&r.flags)),
        ("rat", integer(r.rat)),
        ("hgt", integer(r.hgt)),
        ("wid", integer(r.wid)),
        ("min_lev", integer(r.min_lev)),
        ("max_lev", integer(r.max_lev)),
    ])
}

pub(super) fn chest_trap_fields(table: &ChestTrapTable, i: usize) -> JsonValue {
    let trap = &table.records[i];
    let next = trap.next.map_or(JsonValue::Null, |id| {
        object([
            ("table", text(Some(c"chest_traps"))),
            ("index", integer(id.0)),
        ])
    });
    object([
        ("next", next),
        ("name", text(trap.name.as_deref())),
        ("code", text(trap.code.as_deref())),
        ("level", integer(trap.level)),
        ("pval", integer(trap.pval)),
        ("destroy", JsonValue::Bool(trap.destroy)),
        ("magic", JsonValue::Bool(trap.magic)),
        ("msg", text(trap.msg.as_deref())),
        ("msg_death", text(trap.msg_death.as_deref())),
        ("effect", effects(&table.effects, trap.effect)),
    ])
}

pub(super) fn stock_array(stock: &[ObjectKindId]) -> JsonValue {
    if stock.is_empty() {
        JsonValue::Null
    } else {
        JsonValue::Array(
            stock
                .iter()
                .map(|kind| {
                    object([
                        ("table", text(Some(c"object_kind"))),
                        ("index", integer(kind.0)),
                    ])
                })
                .collect(),
        )
    }
}

pub(super) fn store_fields(store: &Store) -> JsonValue {
    let owners: Vec<_> =
        std::iter::successors(store.owners.as_deref(), |owner| owner.next.as_deref())
            .enumerate()
            .map(|(index, owner)| {
                object([
                    ("oidx", integer(owner.oidx)),
                    (
                        "next",
                        owner
                            .next
                            .as_ref()
                            .map_or(JsonValue::Null, |_| integer(index + 1)),
                    ),
                    ("name", text(owner.name.as_deref())),
                    ("max_cost", integer(owner.max_cost)),
                ])
            })
            .collect();
    let buys: Vec<_> = std::iter::successors(store.buy.as_deref(), |buy| buy.next.as_deref())
        .enumerate()
        .map(|(index, buy)| {
            object([
                (
                    "next",
                    buy.next
                        .as_ref()
                        .map_or(JsonValue::Null, |_| integer(index + 1)),
                ),
                ("tval", integer(buy.tval)),
                ("flag", integer(buy.flag)),
            ])
        })
        .collect();
    assert!(store.owner.is_none() && store.stock.is_none() && store.stock_k.is_none());
    object([
        (
            "owners",
            if owners.is_empty() {
                JsonValue::Null
            } else {
                JsonValue::Array(owners)
            },
        ),
        ("owner", JsonValue::Null),
        ("feat", integer(store.feat)),
        ("stock_num", integer(store.stock_num)),
        ("stock_size", integer(store.stock_size)),
        ("stock", JsonValue::Null),
        ("stock_k", JsonValue::Null),
        ("always_size", integer(store.always_size)),
        ("always_num", integer(store.always_num)),
        ("always_table", stock_array(&store.always_table)),
        ("normal_size", integer(store.normal_size)),
        ("normal_num", integer(store.normal_num)),
        ("normal_table", stock_array(&store.normal_table)),
        (
            "buy",
            if buys.is_empty() {
                JsonValue::Null
            } else {
                JsonValue::Array(buys)
            },
        ),
        ("turnover", integer(store.turnover)),
        ("normal_stock_min", integer(store.normal_stock_min)),
        ("normal_stock_max", integer(store.normal_stock_max)),
    ])
}

pub(super) fn quest_fields(quest: &Quest) -> JsonValue {
    object([
        (
            "next",
            quest.next.map_or(JsonValue::Null, |id| {
                object([("table", text(Some(c"quests"))), ("index", integer(id.0))])
            }),
        ),
        ("index", integer(quest.index)),
        ("name", text(quest.name.as_deref())),
        ("level", integer(quest.level)),
        (
            "race",
            quest.race.map_or(JsonValue::Null, |id| {
                object([("table", text(Some(c"monsters"))), ("index", integer(id.0))])
            }),
        ),
        ("cur_num", integer(quest.cur_num)),
        ("max_num", integer(quest.max_num)),
    ])
}
