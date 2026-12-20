use super::dump_format::{effects, integer, object, random, text};
use angband::data::blow_methods::BlowMethodTable;
use angband::data::lore::LoreTable;
use angband::data::monster::MonsterTable;
use angband::data::monster_spell::MonsterSpellTable;
use angband::data::summon::SummonTable;
use angband::mon::types::{
    BlowEffect, MonsterBase, MonsterBlow, MonsterDrop, MonsterDropId, MonsterFriends,
    MonsterFriendsBase, MonsterFriendsBaseId, MonsterFriendsId, MonsterMimic, MonsterMimicId,
};
use angband::types::misc::{MonsterBaseId, PitProfile};
use angband_parity::json::JsonValue;

fn link(table: &str, index: Option<impl ToString>) -> JsonValue {
    super::dump_format::link(table, "index", index)
}

fn bits(flags: &[u8]) -> JsonValue {
    JsonValue::Array(flags.iter().copied().map(integer).collect())
}

fn base_link(bases: &[MonsterBase], id: Option<MonsterBaseId>) -> JsonValue {
    id.map_or(JsonValue::Null, |id| {
        object([
            ("table", JsonValue::String("monster_bases".to_owned())),
            ("index", integer(id.0)),
            ("name", text(bases[id.0 as usize].name.as_deref())),
        ])
    })
}

fn linked<I: Copy>(
    mut head: Option<I>,
    max: usize,
    mut value: impl FnMut(I, usize) -> (Option<I>, JsonValue),
) -> JsonValue {
    if head.is_none() {
        return JsonValue::Null;
    }
    let mut values = Vec::new();
    while let Some(id) = head {
        assert!(values.len() < max, "cyclic link in loaded data");
        let (next, row) = value(id, values.len());
        values.push(row);
        head = next;
    }
    JsonValue::Array(values)
}

fn blows(records: &[MonsterBlow]) -> JsonValue {
    if records.is_empty() {
        return JsonValue::Null;
    }
    JsonValue::Array(
        records
            .iter()
            .map(|blow| {
                object([
                    ("next", link("monster_blows", blow.next.map(|next| next.0))),
                    ("method", link("blow_methods", blow.method.map(|id| id.0))),
                    ("effect", link("blow_effects", blow.effect.map(|id| id.0))),
                    ("dice", random(blow.dice)),
                    ("times_seen", integer(blow.times_seen)),
                ])
            })
            .collect(),
    )
}

fn drops(records: &[MonsterDrop], head: Option<MonsterDropId>) -> JsonValue {
    linked(head, records.len(), |id, index| {
        let drop = &records[id.0];
        (
            drop.next,
            object([
                ("next", link("monster_drops", drop.next.map(|_| index + 1))),
                ("kind", link("objects", drop.kind.map(|id| id.0))),
                ("tval", integer(drop.tval)),
                ("percent_chance", integer(drop.percent_chance)),
                ("min", integer(drop.min)),
                ("max", integer(drop.max)),
            ]),
        )
    })
}

fn friends(records: &[MonsterFriends], head: Option<MonsterFriendsId>) -> JsonValue {
    linked(head, records.len(), |id, index| {
        let friend = &records[id.0];
        assert!(
            friend.name.is_none(),
            "friend name must be dropped after lookup"
        );
        (
            friend.next,
            object([
                (
                    "next",
                    link("monster_friends", friend.next.map(|_| index + 1)),
                ),
                // The C dump emits this marker for the freed parse-time name.
                (
                    "name",
                    object([("status", text(Some(c"freed-parser-string")))]),
                ),
                ("race", link("monsters", friend.race.map(|id| id.0))),
                ("role", integer(friend.role as i32)),
                ("percent_chance", integer(friend.percent_chance)),
                ("number_dice", integer(friend.number_dice)),
                ("number_side", integer(friend.number_side)),
            ]),
        )
    })
}

fn friends_bases(
    records: &[MonsterFriendsBase],
    head: Option<MonsterFriendsBaseId>,
    bases: &[MonsterBase],
) -> JsonValue {
    linked(head, records.len(), |id, index| {
        let friend = &records[id.0];
        (
            friend.next,
            object([
                (
                    "next",
                    link("monster_friends_bases", friend.next.map(|_| index + 1)),
                ),
                ("base", base_link(bases, friend.base)),
                ("role", integer(friend.role as i32)),
                ("percent_chance", integer(friend.percent_chance)),
                ("number_dice", integer(friend.number_dice)),
                ("number_side", integer(friend.number_side)),
            ]),
        )
    })
}

fn mimics(records: &[MonsterMimic], head: Option<MonsterMimicId>) -> JsonValue {
    linked(head, records.len(), |id, index| {
        let mimic = &records[id.0];
        (
            mimic.next,
            object([
                (
                    "next",
                    link("monster_mimics", mimic.next.map(|_| index + 1)),
                ),
                ("kind", link("objects", mimic.kind.map(|id| id.0))),
            ]),
        )
    })
}

fn optional_list(values: impl Iterator<Item = JsonValue>) -> JsonValue {
    let values: Vec<_> = values.collect();
    if values.is_empty() {
        JsonValue::Null
    } else {
        JsonValue::Array(values)
    }
}

pub(super) fn blow_methods(data: &BlowMethodTable) -> Vec<JsonValue> {
    let mut rows = Vec::new();
    for method in &data.records {
        let messages = linked(method.messages, data.messages.len(), |id, index| {
            let message = &data.messages[id.0];
            (
                message.next,
                object([
                    ("act_msg", text(message.act_msg.as_deref())),
                    (
                        "next",
                        message.next.map_or(JsonValue::Null, |_| integer(index + 1)),
                    ),
                ]),
            )
        });
        let actual = object([
            ("name", text(method.name.as_deref())),
            ("cut", JsonValue::Bool(method.cut)),
            ("stun", JsonValue::Bool(method.stun)),
            ("miss", JsonValue::Bool(method.miss)),
            ("phys", JsonValue::Bool(method.phys)),
            ("msgt", integer(method.msgt)),
            ("messages", messages),
            ("num_messages", integer(method.num_messages)),
            ("desc", text(method.desc.as_deref())),
            ("next", link("blow_methods", method.next.map(|next| next.0))),
        ]);
        rows.push(actual);
    }
    rows
}

pub(super) fn blow_effects(data: &[BlowEffect]) -> Vec<JsonValue> {
    let mut rows = Vec::new();
    for effect in data {
        let actual = object([
            ("name", text(effect.name.as_deref())),
            ("power", integer(effect.power)),
            ("eval", integer(effect.eval)),
            ("desc", text(effect.desc.as_deref())),
            ("lore_attr", integer(effect.lore_attr)),
            ("lore_attr_resist", integer(effect.lore_attr_resist)),
            ("lore_attr_immune", integer(effect.lore_attr_immune)),
            ("effect_type", text(effect.effect_type.as_deref())),
            ("resist", integer(effect.resist)),
            ("lash_type", integer(effect.lash_type)),
            ("next", link("blow_effects", effect.next.map(|next| next.0))),
        ]);
        rows.push(actual);
    }
    rows
}

pub(super) fn summons(data: &SummonTable, bases: &[MonsterBase]) -> Vec<JsonValue> {
    let mut rows = Vec::new();
    for summon in data
        .records
        .iter()
        .take_while(|summon| summon.desc.is_some())
    {
        let filters = linked(summon.bases, data.bases.len(), |id, index| {
            let filter = &data.bases[id.0];
            (
                filter.next,
                object([
                    ("base", base_link(bases, filter.base)),
                    (
                        "next",
                        link("monster_base_list", filter.next.map(|_| index + 1)),
                    ),
                ]),
            )
        });
        let actual = object([
            ("next", link("summons", summon.next.map(|next| next.0))),
            ("name", text(summon.name.as_deref())),
            ("message_type", integer(summon.message_type)),
            ("unique_allowed", JsonValue::Bool(summon.unique_allowed)),
            ("bases", filters),
            ("race_flag", integer(summon.race_flag)),
            ("fallback_name", text(summon.fallback_name.as_deref())),
            ("fallback", integer(summon.fallback)),
            ("desc", text(summon.desc.as_deref())),
        ]);
        rows.push(actual);
    }
    rows
}

pub(super) fn races(data: &MonsterTable, bases: &[MonsterBase]) -> Vec<JsonValue> {
    let mut rows = Vec::new();
    for race in &data.records {
        let messages = linked(race.spell_msgs, data.spell_messages.len(), |id, index| {
            let message = &data.spell_messages[id.0];
            (
                message.next,
                object([
                    (
                        "next",
                        message.next.map_or(JsonValue::Null, |_| integer(index + 1)),
                    ),
                    ("message", text(message.message.as_deref())),
                    ("msg_type", integer(message.msg_type as i32)),
                    ("index", integer(message.index)),
                ]),
            )
        });
        let shapes = linked(race.shapes, data.shapes.len(), |id, index| {
            let shape = &data.shapes[id.0];
            (
                shape.next,
                object([
                    (
                        "next",
                        link("monster_shapes", shape.next.map(|_| index + 1)),
                    ),
                    ("name", text(shape.name.as_deref())),
                    ("race", link("monsters", shape.race.map(|id| id.0))),
                    ("base", base_link(bases, shape.base)),
                ]),
            )
        });
        let actual = object([
            ("next", link("monsters", race.next.map(|id| id.0))),
            ("ridx", integer(race.ridx)),
            ("name", text(race.name.as_deref())),
            ("text", text(race.text.as_deref())),
            ("plural", text(race.plural.as_deref())),
            ("base", base_link(bases, race.base)),
            ("avg_hp", integer(race.avg_hp)),
            ("ac", integer(race.ac)),
            ("sleep", integer(race.sleep)),
            ("hearing", integer(race.hearing)),
            ("smell", integer(race.smell)),
            ("speed", integer(race.speed)),
            ("light", integer(race.light)),
            ("mexp", integer(race.mexp)),
            ("freq_innate", integer(race.freq_innate)),
            ("freq_spell", integer(race.freq_spell)),
            ("spell_power", integer(race.spell_power)),
            ("flags", bits(&race.flags)),
            ("spell_flags", bits(&race.spell_flags)),
            ("blow", blows(&race.blow)),
            ("level", integer(race.level)),
            ("rarity", integer(race.rarity)),
            ("d_attr", integer(race.d_attr)),
            ("d_char", integer(race.d_char as u32)),
            ("max_num", integer(race.max_num)),
            ("cur_num", integer(race.cur_num)),
            ("spell_msgs", messages),
            ("drops", drops(&data.drops, race.drops)),
            ("friends", friends(&data.friends, race.friends)),
            (
                "friends_base",
                friends_bases(&data.friends_bases, race.friends_base, bases),
            ),
            ("mimic_kinds", mimics(&data.mimics, race.mimic_kinds)),
            ("shapes", shapes),
            ("num_shapes", integer(race.num_shapes)),
        ]);
        rows.push(actual);
    }
    rows
}

pub(super) fn pits(data: &[PitProfile], bases: &[MonsterBase]) -> Vec<JsonValue> {
    let mut rows = Vec::new();
    for pit in data {
        let allowed = optional_list(
            std::iter::successors(pit.bases.as_deref(), |node| node.next.as_deref())
                .enumerate()
                .map(|(index, node)| {
                    object([
                        (
                            "next",
                            link(
                                "pit_monster_profiles",
                                node.next.as_ref().map(|_| index + 1),
                            ),
                        ),
                        ("base", base_link(bases, node.base)),
                    ])
                }),
        );
        let colors = optional_list(
            std::iter::successors(pit.colors.as_deref(), |node| node.next.as_deref())
                .enumerate()
                .map(|(index, node)| {
                    object([
                        (
                            "next",
                            node.next
                                .as_ref()
                                .map_or(JsonValue::Null, |_| integer(index + 1)),
                        ),
                        ("color", integer(node.color)),
                    ])
                }),
        );
        let forbidden = optional_list(
            std::iter::successors(pit.forbidden_monsters.as_deref(), |node| {
                node.next.as_deref()
            })
            .enumerate()
            .map(|(index, node)| {
                object([
                    (
                        "next",
                        link(
                            "pit_forbidden_monsters",
                            node.next.as_ref().map(|_| index + 1),
                        ),
                    ),
                    ("race", link("monsters", node.race.map(|id| id.0))),
                ])
            }),
        );
        let actual = object([
            ("next", link("pits", pit.next.map(|id| id.0))),
            ("pit_idx", integer(pit.pit_idx)),
            ("name", text(pit.name.as_deref())),
            ("room_type", integer(pit.room_type)),
            ("ave", integer(pit.ave)),
            ("rarity", integer(pit.rarity)),
            ("obj_rarity", integer(pit.obj_rarity)),
            ("flags", bits(&pit.flags)),
            ("forbidden_flags", bits(&pit.forbidden_flags)),
            ("freq_innate", integer(pit.freq_innate)),
            ("spell_flags", bits(&pit.spell_flags)),
            ("forbidden_spell_flags", bits(&pit.forbidden_spell_flags)),
            ("bases", allowed),
            ("colors", colors),
            ("forbidden_monsters", forbidden),
        ]);
        rows.push(actual);
    }
    rows
}

pub(super) fn lore(data: &LoreTable, bases: &[MonsterBase]) -> Vec<JsonValue> {
    let mut rows = Vec::new();
    for lore in &data.records {
        let actual = object([
            ("ridx", integer(lore.ridx)),
            ("sights", integer(lore.sights)),
            ("deaths", integer(lore.deaths)),
            ("pkills", integer(lore.pkills)),
            ("thefts", integer(lore.thefts)),
            ("tkills", integer(lore.tkills)),
            ("wake", integer(lore.wake)),
            ("ignore", integer(lore.ignore)),
            ("drop_gold", integer(lore.drop_gold)),
            ("drop_item", integer(lore.drop_item)),
            ("cast_innate", integer(lore.cast_innate)),
            ("cast_spell", integer(lore.cast_spell)),
            ("blows", blows(&lore.blows)),
            ("flags", bits(&lore.flags)),
            ("spell_flags", bits(&lore.spell_flags)),
            ("drops", drops(&data.drops, lore.drops)),
            ("friends", friends(&data.friends, lore.friends)),
            (
                "friends_base",
                friends_bases(&data.friends_bases, lore.friends_base, bases),
            ),
            ("mimic_kinds", mimics(&data.mimics, lore.mimic_kinds)),
            ("all_known", JsonValue::Bool(lore.all_known)),
            (
                "blow_known",
                JsonValue::Array(
                    lore.blow_known
                        .iter()
                        .copied()
                        .map(JsonValue::Bool)
                        .collect(),
                ),
            ),
            ("armour_known", JsonValue::Bool(lore.armour_known)),
            ("drop_known", JsonValue::Bool(lore.drop_known)),
            ("sleep_known", JsonValue::Bool(lore.sleep_known)),
            ("spell_freq_known", JsonValue::Bool(lore.spell_freq_known)),
            ("innate_freq_known", JsonValue::Bool(lore.innate_freq_known)),
        ]);
        rows.push(actual);
    }
    rows
}

pub(super) fn spells(data: &MonsterSpellTable) -> Vec<JsonValue> {
    let mut rows = Vec::new();
    let mut id = data.head;
    while let Some(link_id) = id {
        let index = rows.len();
        let spell = &data.records[link_id.0];
        let levels = linked(spell.level, data.levels.len(), |id, index| {
            let level = &data.levels[id.0];
            (
                level.next,
                object([
                    (
                        "next",
                        level.next.map_or(JsonValue::Null, |_| integer(index + 1)),
                    ),
                    ("power", integer(level.power)),
                    ("lore_desc", text(level.lore_desc.as_deref())),
                    ("lore_attr", integer(level.lore_attr)),
                    ("lore_attr_resist", integer(level.lore_attr_resist)),
                    ("lore_attr_immune", integer(level.lore_attr_immune)),
                    ("message", text(level.message.as_deref())),
                    ("blind_message", text(level.blind_message.as_deref())),
                    ("miss_message", text(level.miss_message.as_deref())),
                    ("save_message", text(level.save_message.as_deref())),
                ]),
            )
        });
        rows.push(object([
            (
                "next",
                link("monster_spells", spell.next.map(|_| index + 1)),
            ),
            ("index", integer(spell.index)),
            ("msgt", integer(spell.msgt)),
            ("hit", integer(spell.hit)),
            ("effect", effects(&data.effects, spell.effect)),
            ("level", levels),
        ]));
        id = spell.next;
    }
    assert_eq!(rows.len(), data.records.len());
    rows
}
