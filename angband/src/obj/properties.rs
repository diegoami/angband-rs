#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use crate::base::bitflag::{flag_on, flag_wipe};
use crate::data::p_race::OBJECT_FLAG_NAMES;
use crate::game::message::msg;
use crate::list::object_flags::OF_MAX;
use crate::list::stats::STAT_MAX;
use crate::obj::types::{
    ObjProperty, OBJ_PROPERTY_FLAG, OBJ_PROPERTY_MOD, OBJ_PROPERTY_STAT, OFT_MAX, OF_SIZE,
};
use crate::types::misc::Bitflag;
use crate::types::state::{EventBus, GameData, Messages, VariadicArg};
use std::ffi::{CStr, CString};

/// Find the first property with the given type and index in table order.
/// Port of `src/obj-properties.c:lookup_obj_property:24-44`.
pub fn lookup_obj_property(game_data: &GameData, r#type: i32, index: i32) -> Option<&ObjProperty> {
    game_data.object_properties.records.iter().find(|property| {
        property.index == index
            && (property.r#type == r#type
                || (r#type == OBJ_PROPERTY_MOD as i32
                    && property.r#type == OBJ_PROPERTY_STAT as i32))
    })
}

/// Replace the object mask with flags from the given subtypes or identification levels.
///
/// `id` selects identification levels. `OFT_MAX` terminates the selectors in `args`.
/// Port of `src/obj-properties.c:create_obj_flag_mask:55-78`.
pub fn create_obj_flag_mask(game_data: &GameData, f: &mut [Bitflag], id: bool, args: &[i32]) {
    flag_wipe(f, OF_SIZE);
    for &selector in args
        .iter()
        .take_while(|&&selector| selector != OFT_MAX as i32)
    {
        for property in game_data.object_properties.records.iter().skip(1) {
            let key = if id {
                property.id_type
            } else {
                property.subtype
            };
            if property.r#type == OBJ_PROPERTY_FLAG as i32 && key == selector {
                flag_on(f, OF_SIZE, property.index);
            }
        }
    }
}

/// Format a loaded property template in the message buffer's byte limit.
fn render_flag_message(template: &CStr, name: &CStr) -> CString {
    const MAX_TEXT_BYTES: usize = 1023;
    let mut rendered = Vec::new();
    let mut append = |text: &[u8]| {
        let length = text.len().min(MAX_TEXT_BYTES - rendered.len());
        rendered.extend_from_slice(&text[..length]);
    };

    let mut remainder = template.to_bytes();
    while let Some(open) = remainder.iter().position(|&byte| byte == b'{') {
        append(&remainder[..open]);
        remainder = &remainder[open + 1..];
        let tag_end = remainder
            .iter()
            .take_while(|byte| byte.is_ascii_alphabetic())
            .count();
        if remainder.get(tag_end) == Some(&b'}') {
            if remainder[..tag_end].starts_with(b"name") {
                append(name.to_bytes());
            }
            remainder = &remainder[tag_end + 1..];
        }
    }
    append(remainder);
    CString::new(rendered).expect("message text comes from C strings")
}

/// Send the loaded message for a newly identified object flag.
/// Port of `src/obj-properties.c:flag_message:86-139`.
pub fn flag_message(
    game_data: &GameData,
    messages: &mut Messages,
    event_bus: &mut EventBus,
    flag: i32,
    name: &CStr,
) {
    let Some(property) = lookup_obj_property(game_data, OBJ_PROPERTY_FLAG as i32, flag) else {
        let argument = VariadicArg::Signed(i64::from(flag));
        if (0..OF_MAX).contains(&flag) {
            let code = OBJECT_FLAG_NAMES[flag as usize].expect("named object flag");
            msg(
                messages,
                event_bus,
                Some(c"Bug: flag '%s' (index %d) noticed but has no entry in object_property.txt."),
                &[VariadicArg::Text(code.to_owned()), argument],
            );
        } else {
            msg(
                messages,
                event_bus,
                Some(c"Bug: invalid flag index, %d, passed to flag_message()."),
                &[argument],
            );
        }
        return;
    };
    if let Some(template) = property.msg.as_deref() {
        let rendered = render_flag_message(template, name);
        msg(
            messages,
            event_bus,
            Some(c"%s"),
            &[VariadicArg::Text(rendered)],
        );
    }
}

/// Return the sustain flag of a given stat.
/// Port of `src/obj-properties.c:sustain_flag:144-149`.
pub fn sustain_flag(stat: i32) -> i32 {
    if (0..STAT_MAX).contains(&stat) {
        stat + 1
    } else {
        -1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::message::{message_str, messages_init};
    use crate::list::object_flags::{OF_SUST_INT, OF_SUST_STR};
    use crate::list::tvals::TV_MAX;

    fn property(r#type: i32, index: i32) -> ObjProperty {
        ObjProperty {
            next: None,
            r#type,
            subtype: 0,
            id_type: 0,
            index,
            power: 0,
            mult: 0,
            type_mult: [0; TV_MAX as usize],
            name: None,
            adjective: None,
            neg_adj: None,
            msg: None,
            desc: None,
        }
    }

    #[test]
    fn a_stat_can_satisfy_a_modifier_lookup_in_table_order() {
        let mut data = GameData::default();
        data.object_properties.records = vec![
            property(OBJ_PROPERTY_STAT as i32, 2),
            property(OBJ_PROPERTY_MOD as i32, 2),
        ];
        assert!(std::ptr::eq(
            lookup_obj_property(&data, OBJ_PROPERTY_MOD as i32, 2).unwrap(),
            &data.object_properties.records[0],
        ));
        assert!(lookup_obj_property(&data, OBJ_PROPERTY_MOD as i32, 3).is_none());
        assert_eq!(sustain_flag(-1), -1);
        assert_eq!(sustain_flag(0), OF_SUST_STR);
        assert_eq!(sustain_flag(STAT_MAX - 1), STAT_MAX);
        assert_eq!(sustain_flag(STAT_MAX), -1);
    }

    #[test]
    fn flag_masks_clear_the_previous_bits_and_stop_at_the_marker() {
        let mut data = GameData::default();
        data.object_properties.records = vec![
            property(0, 0),
            ObjProperty {
                subtype: 1,
                id_type: 2,
                ..property(OBJ_PROPERTY_FLAG as i32, OF_SUST_STR)
            },
            ObjProperty {
                subtype: 2,
                id_type: 1,
                ..property(OBJ_PROPERTY_FLAG as i32, OF_SUST_INT)
            },
        ];
        let mut mask = [u8::MAX; OF_SIZE + 1];
        for (by_id, selected) in [(false, OF_SUST_STR), (true, OF_SUST_INT)] {
            let mut expected = [0; OF_SIZE];
            flag_on(&mut expected, OF_SIZE, selected);
            create_obj_flag_mask(&data, &mut mask, by_id, &[1, 1, OFT_MAX as i32, 2]);
            assert_eq!(mask[..OF_SIZE], expected);
            assert_eq!(mask[OF_SIZE], u8::MAX);
        }
    }

    #[test]
    fn flag_messages_expand_names_within_the_byte_limit() {
        let mut data = GameData::default();
        data.object_properties.records = vec![ObjProperty {
            msg: Some(c"{name} / {names}: %{unknown} {bad1} {".to_owned()),
            ..property(OBJ_PROPERTY_FLAG as i32, OF_SUST_STR)
        }];
        let mut messages = Messages::default();
        let mut events = EventBus::default();
        messages_init(&mut messages);
        flag_message(&data, &mut messages, &mut events, OF_SUST_STR, c"unit");
        assert_eq!(message_str(&messages, 0), c"unit / unit: % bad1} ");

        let long_name = CString::new(vec![b'x'; 1500]).unwrap();
        let rendered = render_flag_message(c"{name}", &long_name);
        assert_eq!(rendered.to_bytes(), &long_name.to_bytes()[..1023]);
    }
}
