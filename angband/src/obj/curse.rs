#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::bitflag::{flag_has, flag_is_inter, flag_union};
use crate::base::rand::randcalc;
use crate::base::util::my_strcat;
use crate::data::player_timed::{TMD_FAIL_FLAG_OBJECT, TMD_FAIL_FLAG_RESIST, TMD_FAIL_FLAG_VULN};
use crate::game::message::msg;
use crate::list::object_flags::OF_MULTIPLY_WEIGHT;
use crate::obj::types::{Artifact, Curse, CurseData, ElementInfo, Object, OF_SIZE};
use crate::rules::effects::effect_lookup;
use crate::types::misc::{Aspect, Bitflag};
use crate::types::state::{EventBus, GameData, Messages, Rng, VariadicArg};
use std::ffi::CStr;

/// Resolve a real curse by its loaded name.
/// Port of `src/obj-curse.c:lookup_curse:34-44`.
pub fn lookup_curse(game_data: &GameData, name: Option<&CStr>) -> i32 {
    let Some(name) = name else {
        return 0;
    };
    game_data
        .curses
        .records
        .iter()
        .enumerate()
        .skip(1)
        .find(|(_, curse)| curse.name.as_deref() == Some(name))
        .map_or(0, |(index, _)| index as i32)
}

fn curse_definition(game_data: &GameData, index: usize) -> Option<(&Curse, &Object)> {
    let curse = game_data.curses.records.get(index)?;
    let template = game_data.curses.objects.get(usize::from(curse.obj?.0))?;
    Some((curse, template))
}

fn roll_curse(rng: &mut Rng, power: i32, template: &Object) -> CurseData {
    CurseData {
        power,
        timeout: randcalc(rng, template.time, 0, Aspect::RANDOMISE),
    }
}

/// Copy the nonzero template powers and roll fresh timeouts in slot order.
/// Port of `src/obj-curse.c:copy_curses:52-69`.
pub fn copy_curses(
    game_data: &GameData,
    rng: &mut Rng,
    obj: Option<&mut Object>,
    source: Option<&[i32]>,
) {
    let (Some(obj), Some(source)) = (obj, source) else {
        return;
    };
    let slots = game_data.curses.records.len();
    if obj.curses.len() < slots {
        obj.curses.resize(slots, CurseData::default());
    }
    for (index, &power) in source.iter().take(slots).enumerate() {
        if power == 0 {
            continue;
        }
        if let Some((_, template)) = curse_definition(game_data, index) {
            obj.curses[index] = roll_curse(rng, power, template);
        }
    }
}

/// Compare curse presence and powers with storage presence kept distinct.
/// Port of `src/obj-curse.c:curses_are_equal:77-90`.
pub fn curses_are_equal(
    game_data: &GameData,
    obj1: Option<&Object>,
    obj2: Option<&Object>,
) -> bool {
    let (Some(obj1), Some(obj2)) = (obj1, obj2) else {
        return false;
    };
    obj1.curses.is_empty() == obj2.curses.is_empty()
        && (0..game_data.curses.records.len()).all(|index| {
            let first = obj1.curses.get(index).map_or(0, |curse| curse.power);
            let second = obj2.curses.get(index).map_or(0, |curse| curse.power);
            first == second
        })
}

// src/obj-curse.c:curses_conflict:95-113.
fn curses_conflict(game_data: &GameData, first: usize, second: usize) -> bool {
    let Some(conflicts) = game_data
        .curses
        .records
        .get(first)
        .and_then(|curse| curse.conflict.as_deref())
    else {
        return false;
    };
    let Some(name) = game_data
        .curses
        .records
        .get(second)
        .and_then(|curse| curse.name.as_deref())
    else {
        return false;
    };
    let mut buffer = [0; 80];
    buffer[0] = b'|';
    let capacity = buffer.len();
    my_strcat(&mut buffer, name, capacity);
    my_strcat(&mut buffer, c"|", capacity);
    let token = CStr::from_bytes_until_nul(&buffer)
        .expect("bounded conflict name")
        .to_bytes();
    conflicts
        .to_bytes()
        .windows(token.len())
        .any(|part| part == token)
}

// src/obj-curse.c:check_object_curses:119-133.
fn clear_inactive_object_curses(obj: &mut Object) {
    if obj.curses.iter().all(|curse| curse.power == 0) {
        obj.curses.clear();
    }
}

fn curse_is_foiled(
    game_data: &GameData,
    curse: &Curse,
    template: &Object,
    flags: &[Bitflag],
    elements: &[ElementInfo],
) -> bool {
    let timed = &game_data.timed_effects;
    let mut next = template
        .effect
        .and_then(|id| game_data.curses.effects.effect(id))
        .filter(|effect| i32::from(effect.index) == effect_lookup(Some(c"TIMED_INC")))
        .and_then(|effect| timed.records.get(effect.subtype as usize))
        .and_then(|record| record.fail);
    while let Some(id) = next {
        let failure = &timed.failures[id.0];
        let resisted = match failure.code {
            TMD_FAIL_FLAG_OBJECT => flag_has(flags, OF_SIZE, failure.idx),
            TMD_FAIL_FLAG_RESIST => elements[failure.idx as usize].res_level > 0,
            TMD_FAIL_FLAG_VULN => elements[failure.idx as usize].res_level < 0,
            _ => false,
        };
        if resisted {
            return true;
        }
        next = failure.next;
    }
    flag_is_inter(flags, &curse.conflict_flags, OF_SIZE)
}

/// Apply an eligible curse if its power exceeds the current value in its slot.
/// Port of `src/obj-curse.c:append_object_curse:143-208`.
pub fn append_object_curse(
    game_data: &GameData,
    rng: &mut Rng,
    obj: Option<&mut Object>,
    pick: i32,
    power: i32,
) -> bool {
    let Some(obj) = obj else {
        return false;
    };
    let pick = pick as usize;
    let Some((curse, template)) = curse_definition(game_data, pick) else {
        return false;
    };
    if obj
        .curses
        .iter()
        .enumerate()
        .any(|(index, curse)| curse.power != 0 && curses_conflict(game_data, index, pick))
        || curse_is_foiled(game_data, curse, template, &obj.flags, &obj.el_info)
        || power <= obj.curses.get(pick).map_or(0, |current| current.power)
    {
        clear_inactive_object_curses(obj);
        return false;
    }
    let slots = game_data.curses.records.len();
    if obj.curses.len() < slots {
        obj.curses.resize(slots, CurseData::default());
    }
    obj.curses[pick] = roll_curse(rng, power, template);
    true
}

/// Remove an active curse and free its storage if the object is clear.
/// Port of `src/obj-curse.c:remove_object_curse:219-237`.
pub fn remove_object_curse(
    game_data: &GameData,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    obj: Option<&mut Object>,
    pick: i32,
    message: bool,
) -> bool {
    let Some(obj) = obj else {
        return false;
    };
    let pick = pick as usize;
    let Some(current) = obj.curses.get_mut(pick).filter(|curse| curse.power > 0) else {
        return false;
    };
    *current = CurseData::default();
    clear_inactive_object_curses(obj);
    if message {
        if let Some(name) = game_data
            .curses
            .records
            .get(pick)
            .and_then(|curse| curse.name.as_deref())
        {
            msg(
                messages,
                event_bus,
                Some(c"The %s curse is removed!"),
                &[VariadicArg::Text(name.to_owned())],
            );
        }
    }
    true
}

/// Release the artifact's curse storage once it has no active entries.
/// Port of `src/obj-curse.c:check_artifact_curses:243-257`.
pub fn check_artifact_curses(game_data: &GameData, art: Option<&mut Artifact>) {
    if let Some(art) = art {
        if art
            .curses
            .iter()
            .take(game_data.curses.records.len())
            .all(|&power| power == 0)
        {
            art.curses.clear();
        }
    }
}

/// Check a candidate curse against an artifact's existing properties.
/// Port of `src/obj-curse.c:artifact_curse_conflicts:262-308`.
pub fn artifact_curse_conflicts(
    game_data: &GameData,
    art: Option<&mut Artifact>,
    pick: i32,
) -> bool {
    let (Some(art), Some((curse, template))) = (art, curse_definition(game_data, pick as usize))
    else {
        return false;
    };
    if curse_is_foiled(game_data, curse, template, &art.flags, &art.el_info) {
        check_artifact_curses(game_data, Some(art));
        true
    } else {
        false
    }
}

/// Add an eligible curse to an artifact template and retain the strongest power.
/// Port of `src/obj-curse.c:append_artifact_curse:317-345`.
pub fn append_artifact_curse(
    game_data: &GameData,
    art: Option<&mut Artifact>,
    pick: i32,
    power: i32,
) -> bool {
    let Some(art) = art else {
        return false;
    };
    let index = pick as usize;
    let slots = game_data.curses.records.len();
    if curse_definition(game_data, index).is_none() {
        return false;
    }
    if art
        .curses
        .iter()
        .enumerate()
        .any(|(first, &power)| power != 0 && curses_conflict(game_data, first, index))
        || artifact_curse_conflicts(game_data, Some(art), pick)
    {
        check_artifact_curses(game_data, Some(art));
        return false;
    }
    if art.curses.len() < slots {
        art.curses.resize(slots, 0);
    }
    art.curses[index] = art.curses[index].max(power);
    check_artifact_curses(game_data, Some(art));
    true
}

/// Adjust a weight using the template's additive or percentage change.
/// Port of `src/obj-curse.c:modify_weight_for_curse:382-430`.
pub fn modify_weight_for_curse(game_data: &GameData, i: i32, weight: i16) -> i16 {
    let Some((_, template)) = curse_definition(game_data, i as usize) else {
        return weight.max(0);
    };
    let change = i32::from(template.weight);
    let weight = i32::from(weight.max(0));
    let adjusted = if flag_has(&template.flags, OF_SIZE, OF_MULTIPLY_WEIGHT) {
        let base = if change > 100 { weight.max(1) } else { weight };
        (base * change + 50) / 100
    } else {
        weight + change
    };
    adjusted.clamp(0, i32::from(i16::MAX)) as i16
}

fn combine_resistance(current: i16, added: i16) -> i16 {
    match (current, added) {
        (0, added) => added,
        (current, _) if current >= 3 => current,
        (_, added) if added >= 3 => 3,
        (1, added) if added < 0 => i16::MIN,
        (current, 1) if current < 0 => i16::MIN,
        _ => current,
    }
}

/// Merge the attributes of active curses in slot order, excluding slot `i`.
/// Port of `src/obj-curse.c:apply_curse_attributes:450-567`.
pub fn apply_curse_attributes(game_data: &GameData, i: i32, obj: Option<&mut Object>) {
    let Some(obj) = obj.filter(|obj| !obj.curses.is_empty()) else {
        return;
    };
    for (index, curse) in obj.curses.iter().enumerate() {
        if index as i32 == i || curse.power == 0 {
            continue;
        }
        let Some((_, template)) = curse_definition(game_data, index) else {
            continue;
        };
        obj.weight = modify_weight_for_curse(game_data, index as i32, obj.weight);
        obj.ac = obj.ac.saturating_add(template.ac);
        obj.to_a = obj.to_a.saturating_add(template.to_a);
        obj.to_h = obj.to_h.saturating_add(template.to_h);
        obj.to_d = obj.to_d.saturating_add(template.to_d);
        flag_union(&mut obj.flags, &template.flags, OF_SIZE);
        for (modifier, &added) in obj.modifiers.iter_mut().zip(&template.modifiers) {
            *modifier = modifier.saturating_add(added);
        }
        for (element, added) in obj.el_info.iter_mut().zip(&template.el_info) {
            element.res_level = combine_resistance(element.res_level, added.res_level);
        }
    }
    for element in &mut obj.el_info {
        if element.res_level == i16::MIN {
            element.res_level = 0;
        }
    }
}

#[test]
fn attribute_merge_combines_active_templates_in_order() {
    use crate::types::misc::ObjectId;

    let mut data = GameData::default();
    let mut gain = Object {
        weight: 5,
        to_h: 5,
        ..Object::default()
    };
    gain.el_info[0].res_level = 1;
    let mut loss = Object {
        weight: -10,
        to_h: -1,
        ..Object::default()
    };
    loss.el_info[0].res_level = -1;
    data.curses.objects = vec![gain, loss];
    data.curses.records = vec![
        Curse::default(),
        Curse {
            obj: Some(ObjectId(0)),
            ..Curse::default()
        },
        Curse {
            obj: Some(ObjectId(1)),
            ..Curse::default()
        },
    ];
    let object = || Object {
        weight: 20,
        to_h: i16::MAX - 1,
        curses: vec![
            CurseData::default(),
            CurseData {
                power: 20,
                timeout: 1,
            },
            CurseData {
                power: 30,
                timeout: 2,
            },
        ],
        ..Object::default()
    };

    let mut combined = object();
    apply_curse_attributes(&data, -1, Some(&mut combined));
    assert_eq!(
        (
            combined.weight,
            combined.to_h,
            combined.el_info[0].res_level
        ),
        (15, i16::MAX - 1, 0)
    );
    assert_eq!(combined.curses, object().curses);

    let mut skipped = object();
    apply_curse_attributes(&data, 2, Some(&mut skipped));
    assert_eq!(
        (skipped.weight, skipped.to_h, skipped.el_info[0].res_level),
        (25, i16::MAX, 1)
    );
}

/// Do a curse effect.
///
/// \param i the index into the curses array
/// \param obj the object with the curse
/// Port of `src/obj-curse.c:do_curse_effect:353-371`.
pub fn do_curse_effect(
    runtime: &mut crate::rules::effects::EffectRuntime<'_, '_>,
    curse_index: i32,
    source: Option<crate::types::misc::ObjectRef>,
) -> bool {
    use crate::game::message::msgt;
    use crate::list::message::MSG_GENERIC;
    use crate::obj::knowledge::player_knows_curse;
    use crate::obj::source::source_object;
    use crate::player::util::disturb;
    use crate::rules::effects::{effect_do, EffectChainSource, EffectInvocation};
    use crate::types::state::VariadicArg;

    let (curse_obj_id, effect_id, effect_msg) = {
        let Some(curse) = runtime
            .context
            .data
            .curses
            .records
            .get(curse_index as usize)
        else {
            return false;
        };
        let Some(obj_id) = curse.obj else {
            return false;
        };
        let Some(obj) = runtime
            .context
            .data
            .curses
            .objects
            .get(usize::from(obj_id.0))
        else {
            return false;
        };
        (obj_id, obj.effect, obj.effect_msg.clone())
    };

    let mut ident = false;
    let was_aware = player_knows_curse(Some(runtime.context.player), curse_index);
    let mut dir = runtime.context.rng.randint1(8);
    if dir > 4 {
        dir += 1;
    }
    if let Some(msg_text) = effect_msg {
        msgt(
            runtime.context.player,
            runtime.messages,
            runtime.context.events,
            MSG_GENERIC as u32,
            Some(c"%s"),
            &[VariadicArg::Text(msg_text)],
        );
    }
    let mut invocation = EffectInvocation {
        origin: source_object(source),
        object: None,
        aware: was_aware,
        direction: dir,
        beam: 0,
        boost: 0,
    };
    effect_do(
        runtime,
        EffectChainSource::Loaded(|data| &data.curses.effects),
        effect_id,
        &mut invocation,
        &mut ident,
        None,
    );
    if let Some(known_id) = runtime
        .context
        .data
        .curses
        .objects
        .get(usize::from(curse_obj_id.0))
        .and_then(|obj| obj.known)
    {
        if let Some(known_obj) = runtime
            .context
            .data
            .curses
            .objects
            .get_mut(usize::from(known_id.0))
        {
            known_obj.effect = effect_id;
        }
    }
    disturb(
        runtime.context.commands,
        runtime.context.events,
        runtime.context.state,
        Some(runtime.context.player),
    );
    !was_aware && ident
}

// BEGIN GENERATED SIGNATURE STUBS

/// Port of `src/obj-curse.h:init_curse_knowledge:25-25`.
pub fn init_curse_knowledge() {
    todo!()
}
// END GENERATED SIGNATURE STUBS
