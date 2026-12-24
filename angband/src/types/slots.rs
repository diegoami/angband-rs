//! Indexed storage for Rust records with vacant slots.

use std::collections::TryReserveError;

/// Fill the first vacancy or append a new slot without shifting any index.
/// If reserving space fails, the slots are unchanged.
pub(crate) fn try_insert<T>(
    slots: &mut Vec<Option<T>>,
    value: T,
) -> Result<usize, TryReserveError> {
    if let Some((index, slot)) = slots
        .iter_mut()
        .enumerate()
        .find(|(_, slot)| slot.is_none())
    {
        *slot = Some(value);
        return Ok(index);
    }

    slots.try_reserve(1)?;
    let index = slots.len();
    slots.push(Some(value));
    Ok(index)
}

/// Borrow an occupied slot. Vacant and out-of-range indices return `None`.
pub(crate) fn get<T>(slots: &[Option<T>], index: usize) -> Option<&T> {
    slots.get(index).and_then(Option::as_ref)
}

/// Mutably borrow an occupied slot. Vacant and out-of-range indices return `None`.
pub(crate) fn get_mut<T>(slots: &mut [Option<T>], index: usize) -> Option<&mut T> {
    slots.get_mut(index).and_then(Option::as_mut)
}

#[cfg(test)]
mod tests {
    use super::{get, get_mut, try_insert};

    #[test]
    fn insertion_fills_vacancies_in_order_then_appends() {
        let mut slots = vec![Some("first"), None, Some("third"), None];

        assert_eq!(try_insert(&mut slots, "second").unwrap(), 1);
        assert_eq!(try_insert(&mut slots, "fourth").unwrap(), 3);
        assert_eq!(try_insert(&mut slots, "fifth").unwrap(), 4);
        assert_eq!(
            slots,
            [
                Some("first"),
                Some("second"),
                Some("third"),
                Some("fourth"),
                Some("fifth")
            ]
        );
    }

    #[test]
    fn borrowing_checks_the_index_and_occupancy() {
        let mut slots = [None, Some(String::from("old"))];

        assert!(get(&slots, 0).is_none());
        assert!(get(&slots, 2).is_none());
        assert!(get_mut(&mut slots, 0).is_none());
        assert!(get_mut(&mut slots, 2).is_none());
        get_mut(&mut slots, 1).unwrap().push_str(" value");
        assert_eq!(get(&slots, 1).map(String::as_str), Some("old value"));
    }
}
