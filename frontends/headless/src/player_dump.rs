//! The oracle `dump-player` JSONL record stream.

use std::ffi::CStr;
use std::io::{self, Write};

use angband::data::gamedata::{GameData, GameState};
use angband::obj::knowledge::player_knows_rune;
use angband::obj::types::Object;
use angband::player::calcs::equipped_item_slot;
use angband::player::stat_idx_to_name;
use angband::player::types::{Player, PlayerState, STAT_MAX, TMD_MAX};
use angband::types::misc::{Loc, ObjectContainer, ObjectId, ObjectRef};

fn text(out: &mut impl Write, value: &[u8]) -> io::Result<()> {
    out.write_all(b"\"")?;
    for &byte in value.iter().take_while(|&&byte| byte != 0) {
        match byte {
            b'"' | b'\\' => out.write_all(&[b'\\', byte])?,
            0..=0x1f => write!(out, "\\u{byte:04x}")?,
            _ => out.write_all(&[byte])?,
        }
    }
    out.write_all(b"\"")
}

fn c_text(out: &mut impl Write, value: Option<&CStr>) -> io::Result<()> {
    text(out, value.map_or(b"", CStr::to_bytes))
}

fn scalar(out: &mut impl Write, record: &str, field: &str, value: i64) -> io::Result<()> {
    writeln!(
        out,
        r#"{{"record":"{record}","field":"{field}","value":{value}}}"#
    )
}

macro_rules! scalars {
    ($out:expr, $record:expr, $source:ident; $($field:ident),+ $(,)?) => {
        $(scalar($out, $record, stringify!($field), i64::from($source.$field))?;)+
    };
}

fn player_location(out: &mut impl Write, field: &str, loc: Loc) -> io::Result<()> {
    let Loc { y, x } = loc;
    writeln!(
        out,
        r#"{{"record":"player","field":"{field}","y":{y},"x":{x}}}"#
    )
}

fn indexed_state(
    out: &mut impl Write,
    record: &str,
    field: &str,
    index: usize,
    value: i32,
) -> io::Result<()> {
    writeln!(
        out,
        r#"{{"record":"{record}","field":"{field}","index":{index},"value":{value}}}"#
    )
}

fn bits(
    out: &mut impl Write,
    record: &str,
    index: usize,
    field: &str,
    values: &[u8],
) -> io::Result<()> {
    write!(
        out,
        r#"{{"record":"{record}","index":{index},"field":"{field}","value":"0x"#
    )?;
    for byte in values.iter().rev() {
        write!(out, "{byte:02x}")?;
    }
    writeln!(out, "\"}}")
}

/// Port of `engine/frontend/main-oracle.c:dump_player_state`.
fn player_state(out: &mut impl Write, record: &str, state: &PlayerState) -> io::Result<()> {
    scalars!(out, record, state; speed, num_blows, num_shots, num_moves, ammo_mult, ammo_tval,
        ac, dam_red, perc_dam_red, to_a, to_h, to_d, see_infra, cur_light, heavy_wield,
        heavy_shoot, bless_wield, cumber_armor);
    for index in 0..STAT_MAX {
        indexed_state(out, record, "stat_add", index, state.stat_add[index])?;
        indexed_state(out, record, "stat_ind", index, state.stat_ind[index])?;
        indexed_state(out, record, "stat_use", index, state.stat_use[index])?;
        indexed_state(out, record, "stat_top", index, state.stat_top[index])?;
    }
    for (index, &value) in state.skills.iter().enumerate() {
        indexed_state(out, record, "skill", index, value)?;
    }
    bits(out, record, 0, "flags", &state.flags)?;
    bits(out, record, 0, "pflags", &state.pflags)?;
    for (index, info) in state.el_info.iter().enumerate() {
        writeln!(
            out,
            r#"{{"record":"{record}","field":"element","index":{index},"res_level":{},"flags":{}}}"#,
            info.res_level, info.flags
        )?;
    }
    Ok(())
}

fn gear(
    out: &mut impl Write,
    data: &GameData,
    player: &Player,
    record: &str,
    arena: &[Option<Object>],
    mut next: Option<ObjectId>,
) -> io::Result<()> {
    let mut remaining = arena.len();
    while let Some(id) = next {
        let object = arena
            .get(usize::from(id.0))
            .and_then(Option::as_ref)
            .filter(|_| remaining != 0)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "invalid gear chain"))?;
        remaining -= 1;
        next = object.next;
        write!(
            out,
            r#"{{"record":"{record}","oidx":{},"kind":"#,
            object.oidx
        )?;
        c_text(
            out,
            object
                .kind
                .and_then(|id| data.object_kinds.records.get(id.0 as usize))
                .and_then(|kind| kind.name.as_deref()),
        )?;
        write!(out, r#","tval":{}"#, object.tval)?;
        write!(
            out,
            r#","sval":{},"number":{},"pval":{},"timeout":{}"#,
            object.sval, object.number, object.pval, object.timeout
        )?;
        if record == "gear" {
            let slot = equipped_item_slot(&data.bodies.slots, &player.body, Some(id));
            write!(out, r#","slot":{slot}"#)?;
        }
        writeln!(out, "}}")?;
    }
    Ok(())
}

fn gear_index(player: &Player, id: Option<ObjectId>) -> u16 {
    id.and_then(|id| player.gear_object(id))
        .map_or(0, |item| item.oidx)
}

fn tracked_object_index(state: &GameState, player: &Player, object: ObjectRef) -> u16 {
    let chunk = match object.container {
        ObjectContainer::Chunk => state.cave,
        ObjectContainer::KnownChunk => player.cave,
        _ => return 0,
    };
    chunk
        .and_then(|id| state.chunk(id))
        .and_then(|chunk| chunk.object(object.id))
        .map_or(0, |object| object.oidx)
}

fn upkeep(
    out: &mut impl Write,
    data: &GameData,
    state: &GameState,
    player: &Player,
) -> io::Result<()> {
    let upkeep = &player.upkeep;
    scalars!(out, "upkeep", upkeep; playing, autosave, generate_level, only_partial, dropping,
        energy_use, new_spells, notice, update, redraw, command_wrk, create_up_stair,
        create_down_stair, light_level, arena_level, resting, running, running_firststep,
        total_weight, inven_cnt, equip_cnt, quiver_cnt, recharge_pow, step_count);
    let health = upkeep.health_who.map_or(0, |id| id.0);
    let race = upkeep
        .monster_race
        .and_then(|id| data.monsters.records.get(id.0 as usize))
        .map_or(0, |race| race.ridx);
    let object = upkeep
        .object
        .map_or(0, |object| tracked_object_index(state, player, object));
    let kind = upkeep
        .object_kind
        .and_then(|id| data.object_kinds.records.get(id.0 as usize))
        .map_or(0, |kind| kind.kidx);
    let Loc { y, x } = upkeep.path_dest;
    writeln!(
        out,
        r#"{{"record":"upkeep-targets","health_midx":{health},"monster_ridx":{race},"object_oidx":{object},"kind_kidx":{kind},"path_y":{y},"path_x":{x}}}"#
    )?;
    for (record, slots, count) in [
        (
            "inventory-index",
            &upkeep.inven,
            usize::from(data.constants.pack_size) + 1,
        ),
        (
            "quiver-index",
            &upkeep.quiver,
            usize::from(data.constants.quiver_size),
        ),
    ] {
        for index in 0..count {
            let oidx = gear_index(player, slots.get(index).copied().flatten());
            writeln!(
                out,
                r#"{{"record":"{record}","index":{index},"oidx":{oidx}}}"#
            )?;
        }
    }
    for index in 0..upkeep.step_count.max(0) as usize {
        let direction = upkeep.steps.get(index).copied().unwrap_or_default();
        writeln!(
            out,
            r#"{{"record":"path-step","index":{index},"direction":{direction}}}"#
        )?;
    }
    Ok(())
}

/// Write the player projection with the field order and escaping of `dump-player`.
///
/// The caller controls the snapshot boundary and the output file. This function
/// reads the live player and its catalogues without dispatching a command or taking
/// a random draw. Port of `engine/frontend/main-oracle.c:dump_player_command`.
pub fn write_player_dump(
    out: &mut impl Write,
    data: &GameData,
    state: &GameState,
    player: &Player,
) -> io::Result<()> {
    let race = player
        .race
        .and_then(|id| data.player_races.get(id.0 as usize));
    let class = player
        .r#class
        .and_then(|id| data.classes.records.get(id.0 as usize));
    let (Some(race), Some(class)) = (race, class) else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "dump-player requires a born character",
        ));
    };
    if player.timed.len() < TMD_MAX || data.timed_effects.records.len() < TMD_MAX {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "dump-player requires initialized timed effects",
        ));
    }
    let shape = player
        .shape
        .and_then(|id| data.shapes.records.get(id.0 as usize));
    player_location(out, "grid", player.grid)?;
    player_location(out, "old_grid", player.old_grid)?;
    scalars!(out, "player", player; hitdie, expfact, age, ht, wt, au, max_depth, recall_depth,
        depth, max_lev, lev, max_exp, exp, exp_frac, mhp, chp, chp_frac, msp, csp, csp_frac,
        word_recall, deep_descent, energy, total_energy, resting_turn, food, unignoring,
        skip_cmd_coercion, total_winner, noscore, is_dead, wizard, au_birth, ht_birth, wt_birth);
    player_location(out, "noise_grid", player.noise_grid)?;
    scalars!(out, "player", player; noise_falloff);

    out.write_all(br#"{"record":"identity","full_name":"#)?;
    text(out, &player.full_name.0)?;
    out.write_all(br#","died_from":"#)?;
    text(out, &player.died_from.0)?;
    out.write_all(br#","history":"#)?;
    text(
        out,
        player
            .history
            .as_deref()
            .map_or(b"", |history| history.to_bytes()),
    )?;
    out.write_all(br#","race":"#)?;
    c_text(out, race.name.as_deref())?;
    out.write_all(br#","class":"#)?;
    c_text(out, class.name.as_deref())?;
    out.write_all(br#","shape":"#)?;
    c_text(out, shape.and_then(|entry| entry.name.as_deref()))?;
    writeln!(out, "}}")?;

    for index in 0..STAT_MAX {
        write!(out, r#"{{"record":"stat","index":{index},"name":"#)?;
        c_text(out, stat_idx_to_name(index as i32))?;
        writeln!(
            out,
            r#","max":{},"cur":{},"map":{},"birth":{}}}"#,
            player.stat_max[index],
            player.stat_cur[index],
            player.stat_map[index],
            player.stat_birth[index]
        )?;
    }
    for index in 0..TMD_MAX {
        write!(out, r#"{{"record":"timed","index":{index},"name":"#)?;
        text(
            out,
            data.timed_effects.records[index]
                .name
                .as_deref()
                .map_or(b"", str::as_bytes),
        )?;
        writeln!(out, r#","value":{}}}"#, player.timed[index])?;
    }
    for (index, &value) in player.player_hp.iter().enumerate() {
        writeln!(
            out,
            r#"{{"record":"hp-roll","index":{index},"value":{value}}}"#
        )?;
    }
    if let Some(start) = player.body.slots {
        let slots = &data.bodies.slots[start.0..][..usize::from(player.body.count)];
        for (index, slot) in slots.iter().enumerate() {
            write!(
                out,
                r#"{{"record":"slot","index":{index},"type":{},"name":"#,
                slot.r#type
            )?;
            c_text(out, slot.name.as_deref())?;
            writeln!(out, r#","oidx":{}}}"#, gear_index(player, slot.obj))?;
        }
    }
    gear(out, data, player, "gear", &player.gear_slots, player.gear)?;
    player_state(out, "state", &player.state)?;
    player_state(out, "known_state", &player.known_state)?;
    for (index, &value) in player.opts.opt.iter().enumerate() {
        writeln!(
            out,
            r#"{{"record":"player-option","index":{index},"value":{}}}"#,
            u8::from(value)
        )?;
    }
    let options = &player.opts;
    writeln!(
        out,
        r#"{{"record":"options-scalars","hitpoint_warn":{},"lazymove_delay":{},"delay_factor":{},"name_suffix":{}}}"#,
        options.hitpoint_warn, options.lazymove_delay, options.delay_factor, options.name_suffix
    )?;
    out.write_all(br#"{"record":"body","name":"#)?;
    c_text(out, player.body.name.as_deref())?;
    writeln!(out, r#","count":{}}}"#, player.body.count)?;
    for index in 0..class.magic.total_spells as usize {
        let flags = player.spell_flags.get(index).copied().unwrap_or_default();
        let order = player.spell_order.get(index).copied().unwrap_or_default();
        writeln!(
            out,
            r#"{{"record":"spell","index":{index},"flags":{flags},"order":{order}}}"#
        )?;
    }
    for quest in player
        .quests
        .iter()
        .take(usize::from(data.constants.quest_max))
    {
        write!(out, r#"{{"record":"quest","index":{},"name":"#, quest.index)?;
        c_text(out, quest.name.as_deref())?;
        write!(out, r#","level":{},"race":"#, quest.level)?;
        c_text(
            out,
            quest
                .race
                .and_then(|id| data.monsters.records.get(id.0 as usize))
                .and_then(|race| race.name.as_deref()),
        )?;
        writeln!(
            out,
            r#","cur_num":{},"max_num":{}}}"#,
            quest.cur_num, quest.max_num
        )?;
    }
    writeln!(
        out,
        r#"{{"record":"history-list","next":{},"length":{}}}"#,
        player.hist.next, player.hist.length
    )?;
    for (index, entry) in player
        .hist
        .entries
        .iter()
        .take(player.hist.next)
        .enumerate()
    {
        write!(
            out,
            r#"{{"record":"history","index":{index},"turn":{},"dlev":{},"clev":{},"artifact":{},"event":"#,
            entry.turn, entry.dlev, entry.clev, entry.a_idx
        )?;
        text(out, &entry.event.0)?;
        writeln!(out, "}}")?;
        bits(out, "history-type", index, "type", &entry.r#type)?;
    }
    gear(
        out,
        data,
        player,
        "known-gear",
        &player.known_gear_slots,
        player.gear_k,
    )?;
    for index in 0..state.runes.len() {
        let known = player_knows_rune(data, state, player, index);
        writeln!(
            out,
            r#"{{"record":"rune","index":{index},"known":{known}}}"#
        )?;
    }
    if let Some(known) = &player.obj_k {
        writeln!(
            out,
            r#"{{"record":"object-knowledge","ac":{},"to_a":{},"to_h":{},"to_d":{},"dd":{},"ds":{}}}"#,
            known.ac, known.to_a, known.to_h, known.to_d, known.dd, known.ds
        )?;
        bits(out, "object-knowledge", 0, "flags", &known.flags)?;
        for (index, &value) in known.modifiers.iter().enumerate() {
            writeln!(
                out,
                r#"{{"record":"object-knowledge-modifier","index":{index},"value":{value}}}"#
            )?;
        }
        for (index, info) in known.el_info.iter().enumerate() {
            writeln!(
                out,
                r#"{{"record":"object-knowledge-element","index":{index},"res_level":{},"flags":{}}}"#,
                info.res_level, info.flags
            )?;
        }
    }
    upkeep(out, data, state, player)
}
