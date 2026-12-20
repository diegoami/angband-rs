#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::datafile::{parse_file_quit_not_found, FileParserContext};
use super::parser::{
    parser_destroy, parser_getint, parser_getstr, parser_getsym, parser_getuint, parser_new,
    parser_priv, parser_reg, parser_setpriv, Parser, ParserError,
};
use crate::base::util::{plog, Log, Quit};
use crate::game::message::message_lookup_by_name;
use crate::types::misc::{AngbandConstants, CriticalLevel, Errr, OCriticalLevel};

// src/init.c:parse_constants_melee_critical_level:739-768 and
// src/init.c:parse_constants_ranged_critical_level:802-831.
fn parse_critical_level(
    p: &mut Parser<AngbandConstants>,
    log: &mut dyn Log,
    head: fn(&mut AngbandConstants) -> &mut Option<Box<CriticalLevel>>,
) -> Result<ParserError, Quit> {
    let msgt = message_lookup_by_name(parser_getstr(p, log, c"msg")?);
    if msgt < 0 {
        return Ok(ParserError::InvalidMessage);
    }
    let level = CriticalLevel {
        cutoff: parser_getint(p, log, c"cutoff")?,
        mult: parser_getint(p, log, c"mult")?,
        add: parser_getint(p, log, c"add")?,
        msgt,
        next: None,
    };
    let mut link = head(parser_priv(p).expect("constants parser state"));
    while let Some(previous) = link {
        link = &mut previous.next;
    }
    *link = Some(Box::new(level));
    Ok(ParserError::None)
}

// src/init.c:parse_constants_o_melee_critical_level:858-890 and
// src/init.c:parse_constants_o_ranged_critical_level:921-953.
fn parse_o_critical_level(
    p: &mut Parser<AngbandConstants>,
    log: &mut dyn Log,
    head: fn(&mut AngbandConstants) -> &mut Option<Box<OCriticalLevel>>,
) -> Result<ParserError, Quit> {
    let chance = parser_getuint(p, log, c"chance")?;
    let msgt = message_lookup_by_name(parser_getstr(p, log, c"msg")?);
    if chance == 0 {
        return Ok(ParserError::InvalidValue);
    }
    if msgt < 0 {
        return Ok(ParserError::InvalidMessage);
    }
    let level = OCriticalLevel {
        chance,
        added_dice: parser_getuint(p, log, c"dice")?,
        msgt,
        next: None,
    };
    let mut link = head(parser_priv(p).expect("constants parser state"));
    while let Some(previous) = link {
        link = &mut previous.next;
    }
    *link = Some(Box::new(level));
    Ok(ParserError::None)
}

// src/init.c:check_critical_levels:992-1010.
fn cutoffs_out_of_order(mut level: Option<&CriticalLevel>) -> bool {
    while let Some(previous) = level {
        let Some(next) = previous.next.as_deref() else {
            break;
        };
        if next.next.is_some() && next.cutoff <= previous.cutoff {
            return true;
        }
        level = Some(next);
    }
    false
}

/// ------------------------------------------------------------------------
/// Initialize game constants
/// ------------------------------------------------------------------------
/// Port of `src/init.c:parse_constants_level_max:436-454`.
pub fn parse_constants_level_max(
    p: &mut Parser<AngbandConstants>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let label = parser_getsym(p, log, c"label")?.to_owned();
    let value = parser_getint(p, log, c"value")?;
    if value < 0 {
        return Ok(ParserError::InvalidValue);
    }
    let constants = parser_priv(p).expect("constants parser state");
    match label.to_bytes() {
        b"monsters" => constants.level_monster_max = value as u16,
        _ => return Ok(ParserError::UndefinedDirective),
    }
    Ok(ParserError::None)
}
/// Port of `src/init.c:parse_constants_mon_gen:456-490`.
pub fn parse_constants_mon_gen(
    p: &mut Parser<AngbandConstants>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let label = parser_getsym(p, log, c"label")?.to_owned();
    let value = parser_getint(p, log, c"value")?;
    if value < 0 {
        return Ok(ParserError::InvalidValue);
    }
    let constants = parser_priv(p).expect("constants parser state");
    match label.to_bytes() {
        b"chance" => constants.alloc_monster_chance = value as u16,
        b"level-min" => constants.level_monster_min = value as u16,
        b"town-day" => constants.town_monsters_day = value as u16,
        b"town-night" => constants.town_monsters_night = value as u16,
        b"repro-max" => constants.repro_monster_max = value as u16,
        b"ood-chance" => constants.ood_monster_chance = value as u16,
        b"ood-amount" => constants.ood_monster_amount = value as u16,
        b"group-max" => constants.monster_group_max = value as u16,
        b"group-dist" => constants.monster_group_dist = value as u16,
        _ => return Ok(ParserError::UndefinedDirective),
    }
    Ok(ParserError::None)
}
/// Port of `src/init.c:parse_constants_mon_play:492-522`.
pub fn parse_constants_mon_play(
    p: &mut Parser<AngbandConstants>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let label = parser_getsym(p, log, c"label")?.to_owned();
    let value = parser_getint(p, log, c"value")?;
    if value < 0 {
        return Ok(ParserError::InvalidValue);
    }
    let constants = parser_priv(p).expect("constants parser state");
    match label.to_bytes() {
        b"break-glyph" => constants.glyph_hardness = value as u16,
        b"mult-rate" => constants.repro_monster_rate = value as u16,
        b"life-drain" if value > 100 => return Ok(ParserError::InvalidValue),
        b"life-drain" => constants.life_drain_percent = value as u16,
        b"flee-range" => constants.flee_range = value as u16,
        b"turn-range" => constants.turn_range = value as u16,
        _ => return Ok(ParserError::UndefinedDirective),
    }
    Ok(ParserError::None)
}
/// Port of `src/init.c:parse_constants_dun_gen:524-556`.
pub fn parse_constants_dun_gen(
    p: &mut Parser<AngbandConstants>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let label = parser_getsym(p, log, c"label")?.to_owned();
    let value = parser_getint(p, log, c"value")?;
    if value < 0 {
        return Ok(ParserError::InvalidValue);
    }
    let constants = parser_priv(p).expect("constants parser state");
    match label.to_bytes() {
        b"cent-max" => constants.level_room_max = value as u16,
        b"door-max" => constants.level_door_max = value as u16,
        b"wall-max" => constants.wall_pierce_max = value as u16,
        b"tunn-max" => constants.tunn_grid_max = value as u16,
        b"amt-room" => constants.room_item_av = value as u16,
        b"amt-item" => constants.both_item_av = value as u16,
        b"amt-gold" => constants.both_gold_av = value as u16,
        b"pit-max" => constants.level_pit_max = value as u16,
        _ => return Ok(ParserError::UndefinedDirective),
    }
    Ok(ParserError::None)
}
/// Port of `src/init.c:parse_constants_world:558-594`.
pub fn parse_constants_world(
    p: &mut Parser<AngbandConstants>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let label = parser_getsym(p, log, c"label")?.to_owned();
    let value = parser_getint(p, log, c"value")?;
    if value < 0 {
        return Ok(ParserError::InvalidValue);
    }
    let constants = parser_priv(p).expect("constants parser state");
    match label.to_bytes() {
        b"max-depth" => constants.max_depth = value as u16,
        b"day-length" => constants.day_length = value as u16,
        b"dungeon-hgt" => constants.dungeon_hgt = value as u16,
        b"dungeon-wid" => constants.dungeon_wid = value as u16,
        b"town-hgt" => constants.town_hgt = value as u16,
        b"town-wid" => constants.town_wid = value as u16,
        b"feeling-total" => constants.feeling_total = value as u16,
        b"feeling-need" => constants.feeling_need = value as u16,
        b"stair-skip" => constants.stair_skip = value as u16,
        b"move-energy" => constants.move_energy = value as u16,
        _ => return Ok(ParserError::UndefinedDirective),
    }
    Ok(ParserError::None)
}
/// Port of `src/init.c:parse_constants_carry_cap:596-622`.
pub fn parse_constants_carry_cap(
    p: &mut Parser<AngbandConstants>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let label = parser_getsym(p, log, c"label")?.to_owned();
    let value = parser_getint(p, log, c"value")?;
    if value < 0 {
        return Ok(ParserError::InvalidValue);
    }
    let constants = parser_priv(p).expect("constants parser state");
    match label.to_bytes() {
        b"pack-size" => constants.pack_size = value as u16,
        b"quiver-size" => constants.quiver_size = value as u16,
        b"quiver-slot-size" => constants.quiver_slot_size = value as u16,
        b"thrown-quiver-mult" => constants.thrown_quiver_mult = value as u16,
        b"floor-size" => constants.floor_size = value as u16,
        _ => return Ok(ParserError::UndefinedDirective),
    }
    Ok(ParserError::None)
}
/// Port of `src/init.c:parse_constants_store:624-648`.
pub fn parse_constants_store(
    p: &mut Parser<AngbandConstants>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let label = parser_getsym(p, log, c"label")?.to_owned();
    let value = parser_getint(p, log, c"value")?;
    if value < 0 {
        return Ok(ParserError::InvalidValue);
    }
    let constants = parser_priv(p).expect("constants parser state");
    match label.to_bytes() {
        b"inven-max" => constants.store_inven_max = value as u16,
        b"turns" => constants.store_turns = value as u16,
        b"shuffle" => constants.store_shuffle = value as u16,
        b"magic-level" => constants.store_magic_level = value as u16,
        _ => return Ok(ParserError::UndefinedDirective),
    }
    Ok(ParserError::None)
}
/// Port of `src/init.c:parse_constants_obj_make:650-678`.
pub fn parse_constants_obj_make(
    p: &mut Parser<AngbandConstants>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let label = parser_getsym(p, log, c"label")?.to_owned();
    let value = parser_getint(p, log, c"value")?;
    if value < 0 {
        return Ok(ParserError::InvalidValue);
    }
    let constants = parser_priv(p).expect("constants parser state");
    match label.to_bytes() {
        b"max-depth" => constants.max_obj_depth = value as u16,
        b"great-obj" => constants.great_obj = value as u16,
        b"great-ego" => constants.great_ego = value as u16,
        b"fuel-torch" => constants.fuel_torch = value as u16,
        b"fuel-lamp" => constants.fuel_lamp = value as u16,
        b"default-lamp" => constants.default_lamp = value as u16,
        _ => return Ok(ParserError::UndefinedDirective),
    }
    Ok(ParserError::None)
}
/// Port of `src/init.c:parse_constants_player:680-706`.
pub fn parse_constants_player(
    p: &mut Parser<AngbandConstants>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let label = parser_getsym(p, log, c"label")?.to_owned();
    let value = parser_getint(p, log, c"value")?;
    if value < 0 {
        return Ok(ParserError::InvalidValue);
    }
    let constants = parser_priv(p).expect("constants parser state");
    match label.to_bytes() {
        b"max-sight" => constants.max_sight = value as u16,
        b"max-range" => constants.max_range = value as u16,
        b"start-gold" => constants.start_gold = value as u16,
        b"food-value" => constants.food_value = value as u16,
        b"lore-cast-threshold" => constants.lore_cast_threshold = value as u16,
        _ => return Ok(ParserError::UndefinedDirective),
    }
    Ok(ParserError::None)
}
/// Port of `src/init.c:parse_constants_melee_critical:708-737`.
pub fn parse_constants_melee_critical(
    p: &mut Parser<AngbandConstants>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let label = parser_getsym(p, log, c"label")?.to_owned();
    let value = parser_getint(p, log, c"value")?;
    let constants = parser_priv(p).expect("constants parser state");
    match label.to_bytes() {
        b"debuff-toh" => constants.m_crit_debuff_toh = value,
        b"chance-weight-scale" => constants.m_crit_chance_weight_scl = value,
        b"chance-toh-scale" => constants.m_crit_chance_toh_scl = value,
        b"chance-level-scale" => constants.m_crit_chance_level_scl = value,
        b"chance-toh-skill-scale" => constants.m_crit_chance_toh_skill_scl = value,
        b"chance-offset" => constants.m_crit_chance_offset = value,
        b"chance-range" => constants.m_crit_chance_range = value,
        b"power-weight-scale" => constants.m_crit_power_weight_scl = value,
        b"power-random" => constants.m_crit_power_random = value,
        _ => return Ok(ParserError::UndefinedDirective),
    }
    Ok(ParserError::None)
}
/// Port of `src/init.c:parse_constants_melee_critical_level:739-768`.
pub fn parse_constants_melee_critical_level(
    p: &mut Parser<AngbandConstants>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_critical_level(p, log, |constants| &mut constants.m_crit_level_head)
}
/// Port of `src/init.c:parse_constants_ranged_critical:770-800`.
pub fn parse_constants_ranged_critical(
    p: &mut Parser<AngbandConstants>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let label = parser_getsym(p, log, c"label")?.to_owned();
    let value = parser_getint(p, log, c"value")?;
    let constants = parser_priv(p).expect("constants parser state");
    match label.to_bytes() {
        b"debuff-toh" => constants.r_crit_debuff_toh = value,
        b"chance-weight-scale" => constants.r_crit_chance_weight_scl = value,
        b"chance-toh-scale" => constants.r_crit_chance_toh_scl = value,
        b"chance-level-scale" => constants.r_crit_chance_level_scl = value,
        b"chance-launched-toh-skill-scale" => {
            constants.r_crit_chance_launched_toh_skill_scl = value
        }
        b"chance-thrown-toh-skill-scale" => constants.r_crit_chance_thrown_toh_skill_scl = value,
        b"chance-offset" => constants.r_crit_chance_offset = value,
        b"chance-range" => constants.r_crit_chance_range = value,
        b"power-weight-scale" => constants.r_crit_power_weight_scl = value,
        b"power-random" => constants.r_crit_power_random = value,
        _ => return Ok(ParserError::UndefinedDirective),
    }
    Ok(ParserError::None)
}
/// Port of `src/init.c:parse_constants_ranged_critical_level:802-831`.
pub fn parse_constants_ranged_critical_level(
    p: &mut Parser<AngbandConstants>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_critical_level(p, log, |constants| &mut constants.r_crit_level_head)
}
/// Port of `src/init.c:parse_constants_o_melee_critical:833-856`.
pub fn parse_constants_o_melee_critical(
    p: &mut Parser<AngbandConstants>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let label = parser_getsym(p, log, c"label")?.to_owned();
    let value = parser_getint(p, log, c"value")?;
    let constants = parser_priv(p).expect("constants parser state");
    match label.to_bytes() {
        b"debuff-toh" => constants.o_m_crit_debuff_toh = value,
        b"power-toh-scale-numerator" => constants.o_m_crit_power_toh_scl_num = value,
        b"power-toh-scale-denominator" => constants.o_m_crit_power_toh_scl_den = value,
        b"chance-power-scale-numerator" => constants.o_m_crit_chance_power_scl_num = value,
        b"chance-power-scale-denominator" => constants.o_m_crit_chance_power_scl_den = value,
        b"chance-add-denominator" => constants.o_m_crit_chance_add_den = value,
        _ => return Ok(ParserError::UndefinedDirective),
    }
    Ok(ParserError::None)
}
/// Port of `src/init.c:parse_constants_o_melee_critical_level:858-890`.
pub fn parse_constants_o_melee_critical_level(
    p: &mut Parser<AngbandConstants>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_o_critical_level(p, log, |constants| &mut constants.o_m_crit_level_head)
}
/// Port of `src/init.c:parse_constants_o_ranged_critical:892-919`.
pub fn parse_constants_o_ranged_critical(
    p: &mut Parser<AngbandConstants>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let label = parser_getsym(p, log, c"label")?.to_owned();
    let value = parser_getint(p, log, c"value")?;
    let constants = parser_priv(p).expect("constants parser state");
    match label.to_bytes() {
        b"debuff-toh" => constants.o_r_crit_debuff_toh = value,
        b"power-launched-toh-scale-numerator" => {
            constants.o_r_crit_power_launched_toh_scl_num = value
        }
        b"power-launched-toh-scale-denominator" => {
            constants.o_r_crit_power_launched_toh_scl_den = value
        }
        b"power-thrown-toh-scale-numerator" => constants.o_r_crit_power_thrown_toh_scl_num = value,
        b"power-thrown-toh-scale-denominator" => {
            constants.o_r_crit_power_thrown_toh_scl_den = value
        }
        b"chance-power-scale-numerator" => constants.o_r_crit_chance_power_scl_num = value,
        b"chance-power-scale-denominator" => constants.o_r_crit_chance_power_scl_den = value,
        b"chance-add-denominator" => constants.o_r_crit_chance_add_den = value,
        _ => return Ok(ParserError::UndefinedDirective),
    }
    Ok(ParserError::None)
}
/// Port of `src/init.c:parse_constants_o_ranged_critical_level:921-953`.
pub fn parse_constants_o_ranged_critical_level(
    p: &mut Parser<AngbandConstants>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    parse_o_critical_level(p, log, |constants| &mut constants.o_r_crit_level_head)
}
/// Port of `src/init.c:init_parse_constants:955-986`.
pub fn init_parse_constants() -> Option<Parser<AngbandConstants>> {
    let mut p = parser_new();
    parser_setpriv(&mut p, Some(AngbandConstants::default()));
    parser_reg(
        &mut p,
        c"level-max sym label int value",
        parse_constants_level_max,
    );
    parser_reg(
        &mut p,
        c"mon-gen sym label int value",
        parse_constants_mon_gen,
    );
    parser_reg(
        &mut p,
        c"mon-play sym label int value",
        parse_constants_mon_play,
    );
    parser_reg(
        &mut p,
        c"dun-gen sym label int value",
        parse_constants_dun_gen,
    );
    parser_reg(&mut p, c"world sym label int value", parse_constants_world);
    parser_reg(
        &mut p,
        c"carry-cap sym label int value",
        parse_constants_carry_cap,
    );
    parser_reg(&mut p, c"store sym label int value", parse_constants_store);
    parser_reg(
        &mut p,
        c"obj-make sym label int value",
        parse_constants_obj_make,
    );
    parser_reg(
        &mut p,
        c"player sym label int value",
        parse_constants_player,
    );
    parser_reg(
        &mut p,
        c"melee-critical sym label int value",
        parse_constants_melee_critical,
    );
    parser_reg(
        &mut p,
        c"melee-critical-level int cutoff int mult int add str msg",
        parse_constants_melee_critical_level,
    );
    parser_reg(
        &mut p,
        c"ranged-critical sym label int value",
        parse_constants_ranged_critical,
    );
    parser_reg(
        &mut p,
        c"ranged-critical-level int cutoff int mult int add str msg",
        parse_constants_ranged_critical_level,
    );
    parser_reg(
        &mut p,
        c"o-melee-critical sym label int value",
        parse_constants_o_melee_critical,
    );
    parser_reg(
        &mut p,
        c"o-melee-critical-level uint chance uint dice str msg",
        parse_constants_o_melee_critical_level,
    );
    parser_reg(
        &mut p,
        c"o-ranged-critical sym label int value",
        parse_constants_o_ranged_critical,
    );
    parser_reg(
        &mut p,
        c"o-ranged-critical-level uint chance uint dice str msg",
        parse_constants_o_ranged_critical_level,
    );
    Some(p)
}
/// Port of `src/init.c:run_parse_constants:988-990`.
pub fn run_parse_constants(
    p: &mut Parser<AngbandConstants>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    parse_file_quit_not_found(p, context, c"constants")
}
/// Port of `src/init.c:finish_parse_constants:1012-1032`.
pub fn finish_parse_constants(
    p: Parser<AngbandConstants>,
    log: &mut dyn Log,
) -> Result<AngbandConstants, Errr> {
    let mut p = p;
    let mut constants = std::mem::take(parser_priv(&mut p).expect("constants parser state"));
    parser_destroy(p);
    let melee_invalid = cutoffs_out_of_order(constants.m_crit_level_head.as_deref());
    if melee_invalid {
        plog(
            log,
            c"The cutoffs for melee criticals in constants.txt are not strictly increasing.",
        );
    }
    let ranged_invalid = cutoffs_out_of_order(constants.r_crit_level_head.as_deref());
    if ranged_invalid {
        plog(
            log,
            c"The cutoffs for ranged criticals in constants.txt are not strictly increasing.",
        );
    }
    if melee_invalid || ranged_invalid {
        cleanup_constants(&mut constants);
        Err(ParserError::NonSequentialRecords as Errr)
    } else {
        Ok(constants)
    }
}
/// Port of `src/init.c:cleanup_constants:1054-1061`.
pub fn cleanup_constants(constants: &mut AngbandConstants) {
    for head in [
        &mut constants.m_crit_level_head,
        &mut constants.r_crit_level_head,
    ] {
        while let Some(mut level) = head.take() {
            *head = level.next.take();
        }
    }
    for head in [
        &mut constants.o_m_crit_level_head,
        &mut constants.o_r_crit_level_head,
    ] {
        while let Some(mut level) = head.take() {
            *head = level.next.take();
        }
    }
    *constants = AngbandConstants::default();
}
