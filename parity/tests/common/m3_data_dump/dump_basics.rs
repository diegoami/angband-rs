use super::dump_format::{integer, object, optional_array, random, text};
use angband::mon::types::{MonsterBase, MonsterPain};
use angband::obj::types::{Brand, Slay};
use angband::types::misc::{AngbandConstants, CriticalLevel, MyRational, OCriticalLevel};
use angband::types::projection::Projection;
use angband_parity::json::JsonValue;

pub(super) fn brand_fields(brand: &Brand) -> JsonValue {
    assert!(brand.next.is_none());
    object([
        ("code", text(brand.code.as_deref())),
        ("name", text(brand.name.as_deref())),
        ("verb", text(brand.verb.as_deref())),
        ("resist_flag", integer(brand.resist_flag)),
        ("vuln_flag", integer(brand.vuln_flag)),
        ("multiplier", integer(brand.multiplier)),
        ("o_multiplier", integer(brand.o_multiplier)),
        ("power", integer(brand.power)),
        ("next", JsonValue::Null),
    ])
}

pub(super) fn projection_fields(projection: &Projection) -> JsonValue {
    // The oracle records the presence of the old parser link.
    let next = if projection.next.is_some() {
        object([
            ("table", text(Some(c"projections"))),
            ("status", text(Some(c"freed-parser-link"))),
        ])
    } else {
        JsonValue::Null
    };
    object([
        ("index", integer(projection.index)),
        ("name", text(projection.name.as_deref())),
        ("type", text(projection.r#type.as_deref())),
        ("desc", text(projection.desc.as_deref())),
        ("player_desc", text(projection.player_desc.as_deref())),
        ("blind_desc", text(projection.blind_desc.as_deref())),
        ("lash_desc", text(projection.lash_desc.as_deref())),
        ("numerator", integer(projection.numerator)),
        ("denominator", random(projection.denominator)),
        ("divisor", integer(projection.divisor)),
        ("damage_cap", integer(projection.damage_cap)),
        ("msgt", integer(projection.msgt)),
        ("obvious", JsonValue::Bool(projection.obvious)),
        ("wake", JsonValue::Bool(projection.wake)),
        ("color", integer(projection.color)),
        ("next", next),
    ])
}

pub(super) fn pain_fields(record: &MonsterPain) -> JsonValue {
    object([
        (
            "messages",
            JsonValue::Array(
                record
                    .messages
                    .iter()
                    .map(|message| text(message.as_deref()))
                    .collect(),
            ),
        ),
        ("pain_idx", integer(record.pain_idx)),
        (
            "next",
            link("pain_messages", record.next.map(|next| u32::from(next.0))),
        ),
    ])
}

pub(super) fn base_fields(record: &MonsterBase) -> JsonValue {
    object([
        (
            "next",
            link("monster_bases", record.next.map(|next| next.0)),
        ),
        ("name", text(record.name.as_deref())),
        ("text", text(record.text.as_deref())),
        (
            "flags",
            JsonValue::Array(record.flags.iter().map(integer).collect()),
        ),
        ("d_char", integer(record.d_char as u32)),
        (
            "pain",
            link("pain_messages", record.pain.map(|pain| u32::from(pain.0))),
        ),
    ])
}

pub(super) fn slay_fields(slay: &Slay) -> JsonValue {
    assert!(slay.next.is_none());
    JsonValue::Object(
        [
            ("code", text(slay.code.as_deref())),
            ("name", text(slay.name.as_deref())),
            ("base", text(slay.base.as_deref())),
            ("melee_verb", text(slay.melee_verb.as_deref())),
            ("range_verb", text(slay.range_verb.as_deref())),
            ("race_flag", integer(slay.race_flag)),
            ("multiplier", integer(slay.multiplier)),
            ("o_multiplier", integer(slay.o_multiplier)),
            ("power", integer(slay.power)),
            ("next", JsonValue::Null),
        ]
        .into_iter()
        .map(|(key, value)| (key.to_owned(), value))
        .collect(),
    )
}

fn critical_levels(level: Option<&CriticalLevel>) -> JsonValue {
    optional_array(
        std::iter::successors(level, |level| level.next.as_deref())
            .enumerate()
            .map(|(index, level)| {
                object([
                    (
                        "next",
                        level
                            .next
                            .as_ref()
                            .map_or(JsonValue::Null, |_| integer(index + 1)),
                    ),
                    ("cutoff", integer(level.cutoff)),
                    ("mult", integer(level.mult)),
                    ("add", integer(level.add)),
                    ("msgt", integer(level.msgt)),
                ])
            })
            .collect(),
    )
}

fn o_critical_levels(level: Option<&OCriticalLevel>) -> JsonValue {
    optional_array(
        std::iter::successors(level, |level| level.next.as_deref())
            .enumerate()
            .map(|(index, level)| {
                object([
                    (
                        "next",
                        level
                            .next
                            .as_ref()
                            .map_or(JsonValue::Null, |_| integer(index + 1)),
                    ),
                    ("chance", integer(level.chance)),
                    ("added_dice", integer(level.added_dice)),
                    ("msgt", integer(level.msgt)),
                ])
            })
            .collect(),
    )
}

fn rational(value: MyRational) -> JsonValue {
    object([("n", integer(value.n)), ("d", integer(value.d))])
}

pub(super) fn constants(z: &AngbandConstants) -> JsonValue {
    object([
        ("store_max", integer(z.store_max)),
        ("trap_max", integer(z.trap_max)),
        ("k_max", integer(z.k_max)),
        ("a_max", integer(z.a_max)),
        ("e_max", integer(z.e_max)),
        ("r_max", integer(z.r_max)),
        ("mp_max", integer(z.mp_max)),
        ("s_max", integer(z.s_max)),
        ("pit_max", integer(z.pit_max)),
        ("act_max", integer(z.act_max)),
        ("curse_max", integer(z.curse_max)),
        ("slay_max", integer(z.slay_max)),
        ("brand_max", integer(z.brand_max)),
        ("mon_blows_max", integer(z.mon_blows_max)),
        ("blow_methods_max", integer(z.blow_methods_max)),
        ("blow_effects_max", integer(z.blow_effects_max)),
        ("equip_slots_max", integer(z.equip_slots_max)),
        ("profile_max", integer(z.profile_max)),
        ("quest_max", integer(z.quest_max)),
        ("projection_max", integer(z.projection_max)),
        ("calculation_max", integer(z.calculation_max)),
        ("property_max", integer(z.property_max)),
        ("ordinary_kind_max", integer(z.ordinary_kind_max)),
        ("shape_max", integer(z.shape_max)),
        ("level_monster_max", integer(z.level_monster_max)),
        ("alloc_monster_chance", integer(z.alloc_monster_chance)),
        ("level_monster_min", integer(z.level_monster_min)),
        ("town_monsters_day", integer(z.town_monsters_day)),
        ("town_monsters_night", integer(z.town_monsters_night)),
        ("repro_monster_max", integer(z.repro_monster_max)),
        ("ood_monster_chance", integer(z.ood_monster_chance)),
        ("ood_monster_amount", integer(z.ood_monster_amount)),
        ("monster_group_max", integer(z.monster_group_max)),
        ("monster_group_dist", integer(z.monster_group_dist)),
        ("glyph_hardness", integer(z.glyph_hardness)),
        ("repro_monster_rate", integer(z.repro_monster_rate)),
        ("life_drain_percent", integer(z.life_drain_percent)),
        ("flee_range", integer(z.flee_range)),
        ("turn_range", integer(z.turn_range)),
        ("level_room_max", integer(z.level_room_max)),
        ("level_door_max", integer(z.level_door_max)),
        ("wall_pierce_max", integer(z.wall_pierce_max)),
        ("tunn_grid_max", integer(z.tunn_grid_max)),
        ("room_item_av", integer(z.room_item_av)),
        ("both_item_av", integer(z.both_item_av)),
        ("both_gold_av", integer(z.both_gold_av)),
        ("level_pit_max", integer(z.level_pit_max)),
        ("max_depth", integer(z.max_depth)),
        ("day_length", integer(z.day_length)),
        ("dungeon_hgt", integer(z.dungeon_hgt)),
        ("dungeon_wid", integer(z.dungeon_wid)),
        ("town_hgt", integer(z.town_hgt)),
        ("town_wid", integer(z.town_wid)),
        ("feeling_total", integer(z.feeling_total)),
        ("feeling_need", integer(z.feeling_need)),
        ("stair_skip", integer(z.stair_skip)),
        ("move_energy", integer(z.move_energy)),
        ("pack_size", integer(z.pack_size)),
        ("quiver_size", integer(z.quiver_size)),
        ("quiver_slot_size", integer(z.quiver_slot_size)),
        ("thrown_quiver_mult", integer(z.thrown_quiver_mult)),
        ("floor_size", integer(z.floor_size)),
        ("store_inven_max", integer(z.store_inven_max)),
        ("store_turns", integer(z.store_turns)),
        ("store_shuffle", integer(z.store_shuffle)),
        ("store_magic_level", integer(z.store_magic_level)),
        ("max_obj_depth", integer(z.max_obj_depth)),
        ("great_obj", integer(z.great_obj)),
        ("great_ego", integer(z.great_ego)),
        ("fuel_torch", integer(z.fuel_torch)),
        ("fuel_lamp", integer(z.fuel_lamp)),
        ("default_lamp", integer(z.default_lamp)),
        ("max_sight", integer(z.max_sight)),
        ("max_range", integer(z.max_range)),
        ("start_gold", integer(z.start_gold)),
        ("food_value", integer(z.food_value)),
        ("lore_cast_threshold", integer(z.lore_cast_threshold)),
        ("m_crit_debuff_toh", integer(z.m_crit_debuff_toh)),
        (
            "m_crit_chance_weight_scl",
            integer(z.m_crit_chance_weight_scl),
        ),
        ("m_crit_chance_toh_scl", integer(z.m_crit_chance_toh_scl)),
        (
            "m_crit_chance_level_scl",
            integer(z.m_crit_chance_level_scl),
        ),
        (
            "m_crit_chance_toh_skill_scl",
            integer(z.m_crit_chance_toh_skill_scl),
        ),
        ("m_crit_chance_offset", integer(z.m_crit_chance_offset)),
        ("m_crit_chance_range", integer(z.m_crit_chance_range)),
        (
            "m_crit_power_weight_scl",
            integer(z.m_crit_power_weight_scl),
        ),
        ("m_crit_power_random", integer(z.m_crit_power_random)),
        (
            "m_crit_level_head",
            critical_levels(z.m_crit_level_head.as_deref()),
        ),
        ("r_crit_debuff_toh", integer(z.r_crit_debuff_toh)),
        (
            "r_crit_chance_weight_scl",
            integer(z.r_crit_chance_weight_scl),
        ),
        ("r_crit_chance_toh_scl", integer(z.r_crit_chance_toh_scl)),
        (
            "r_crit_chance_level_scl",
            integer(z.r_crit_chance_level_scl),
        ),
        (
            "r_crit_chance_launched_toh_skill_scl",
            integer(z.r_crit_chance_launched_toh_skill_scl),
        ),
        (
            "r_crit_chance_thrown_toh_skill_scl",
            integer(z.r_crit_chance_thrown_toh_skill_scl),
        ),
        ("r_crit_chance_offset", integer(z.r_crit_chance_offset)),
        ("r_crit_chance_range", integer(z.r_crit_chance_range)),
        (
            "r_crit_power_weight_scl",
            integer(z.r_crit_power_weight_scl),
        ),
        ("r_crit_power_random", integer(z.r_crit_power_random)),
        (
            "r_crit_level_head",
            critical_levels(z.r_crit_level_head.as_deref()),
        ),
        ("o_m_crit_debuff_toh", integer(z.o_m_crit_debuff_toh)),
        (
            "o_m_crit_power_toh_scl_num",
            integer(z.o_m_crit_power_toh_scl_num),
        ),
        (
            "o_m_crit_power_toh_scl_den",
            integer(z.o_m_crit_power_toh_scl_den),
        ),
        (
            "o_m_crit_chance_power_scl_num",
            integer(z.o_m_crit_chance_power_scl_num),
        ),
        (
            "o_m_crit_chance_power_scl_den",
            integer(z.o_m_crit_chance_power_scl_den),
        ),
        (
            "o_m_crit_chance_add_den",
            integer(z.o_m_crit_chance_add_den),
        ),
        (
            "o_m_crit_level_head",
            o_critical_levels(z.o_m_crit_level_head.as_deref()),
        ),
        ("o_m_max_added", rational(z.o_m_max_added)),
        ("o_r_crit_debuff_toh", integer(z.o_r_crit_debuff_toh)),
        (
            "o_r_crit_power_launched_toh_scl_num",
            integer(z.o_r_crit_power_launched_toh_scl_num),
        ),
        (
            "o_r_crit_power_launched_toh_scl_den",
            integer(z.o_r_crit_power_launched_toh_scl_den),
        ),
        (
            "o_r_crit_power_thrown_toh_scl_num",
            integer(z.o_r_crit_power_thrown_toh_scl_num),
        ),
        (
            "o_r_crit_power_thrown_toh_scl_den",
            integer(z.o_r_crit_power_thrown_toh_scl_den),
        ),
        (
            "o_r_crit_chance_power_scl_num",
            integer(z.o_r_crit_chance_power_scl_num),
        ),
        (
            "o_r_crit_chance_power_scl_den",
            integer(z.o_r_crit_chance_power_scl_den),
        ),
        (
            "o_r_crit_chance_add_den",
            integer(z.o_r_crit_chance_add_den),
        ),
        (
            "o_r_crit_level_head",
            o_critical_levels(z.o_r_crit_level_head.as_deref()),
        ),
        ("o_r_max_added", rational(z.o_r_max_added)),
        ("max_hearing", integer(z.max_hearing)),
    ])
}

fn link(table: &str, index: Option<impl ToString>) -> JsonValue {
    super::dump_format::link(table, "index", index)
}
