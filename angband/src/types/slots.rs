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

/// Mutably borrow two occupied slots in request order. Duplicate, vacant, and
/// out-of-range indices return `None`.
pub(crate) fn get_pair_mut<T>(
    slots: &mut [Option<T>],
    first: usize,
    second: usize,
) -> Option<[&mut T; 2]> {
    let [first, second] = slots.get_disjoint_mut([first, second]).ok()?;
    Some([first.as_mut()?, second.as_mut()?])
}

/// Walk an acyclic chain across edits to the records already visited.
pub(crate) struct LinkCursor<I> {
    next: Option<I>,
}

impl<I: Copy> LinkCursor<I> {
    pub(crate) fn new(head: Option<I>) -> Self {
        Self { next: head }
    }

    /// Resolve one slot and save its successor before handing back the record.
    /// The cursor holds only the successor ID, so the caller can release the
    /// borrow and edit the arena before advancing again. A missing slot ends
    /// the walk and returns its ID.
    pub(crate) fn advance<'a, T: 'a>(
        &mut self,
        lookup: impl FnOnce(I) -> Option<&'a T>,
        link: impl FnOnce(&T) -> Option<I>,
    ) -> Option<Result<(I, &'a T), I>> {
        let id = self.next.take()?;
        let Some(record) = lookup(id) else {
            return Some(Err(id));
        };
        self.next = link(record);
        Some(Ok((id, record)))
    }
}

/// Walk an acyclic chain, resolving each ID only when its record is requested.
/// A missing record yields its ID as an error and ends the walk.
pub(crate) fn follow_links<'a, T: 'a, I: Copy>(
    head: Option<I>,
    mut lookup: impl FnMut(I) -> Option<&'a T>,
    mut link: impl FnMut(&T) -> Option<I>,
) -> impl Iterator<Item = Result<&'a T, I>> {
    let mut cursor = LinkCursor::new(head);
    std::iter::from_fn(move || {
        cursor
            .advance(&mut lookup, &mut link)
            .map(|entry| entry.map(|(_, record)| record))
    })
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::{follow_links, get, get_mut, get_pair_mut, try_insert, LinkCursor};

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

    #[test]
    fn mutable_pair_keeps_request_order() {
        let mut slots = [Some(1), None, Some(3)];

        let [first, second] = get_pair_mut(&mut slots, 2, 0).unwrap();
        *first += 10;
        *second += 20;

        assert_eq!(slots, [Some(21), None, Some(13)]);
    }

    #[test]
    fn mutable_pair_requires_two_distinct_occupied_slots() {
        let mut slots = [Some(1), None, Some(3)];

        assert!(get_pair_mut(&mut slots, 0, 0).is_none());
        for invalid in [1, slots.len(), usize::MAX] {
            assert!(get_pair_mut(&mut slots, 0, invalid).is_none());
            assert!(get_pair_mut(&mut slots, invalid, 0).is_none());
        }
        assert_eq!(slots, [Some(1), None, Some(3)]);
    }

    #[test]
    fn records_are_visited_in_link_order() {
        let slots = [Some(("tail", None)), None, Some(("head", Some(0)))];
        let walk = |head| follow_links(head, |id| get(&slots, id), |record| record.1);

        assert!(walk(None).next().is_none());
        assert!(walk(Some(2))
            .map(|record| record.unwrap().0)
            .eq(["head", "tail"]));
    }

    #[test]
    fn cursor_keeps_the_successor_when_the_current_slot_is_removed() {
        let mut slots = [Some(("tail", None)), None, Some(("head", Some(0)))];
        let mut cursor = LinkCursor::new(Some(2));

        let (id, record) = cursor
            .advance(|id| get(&slots, id), |record| record.1)
            .unwrap()
            .unwrap();
        assert_eq!((id, record.0), (2, "head"));
        assert_eq!(slots[id].take(), Some(("head", Some(0))));

        assert_eq!(
            cursor.advance(|id| get(&slots, id), |record| record.1),
            Some(Ok((0, &("tail", None))))
        );
        assert_eq!(
            cursor.advance(|id| get(&slots, id), |record| record.1),
            None
        );
    }

    #[test]
    fn missing_link_is_reported_only_when_requested() {
        for missing in [1, 2] {
            let slots = [Some(("head", Some(missing))), None];
            let lookups = Cell::new(0);
            let mut walk = follow_links(
                Some(0),
                |id| {
                    lookups.set(lookups.get() + 1);
                    get(&slots, id)
                },
                |record| record.1,
            );

            assert_eq!(lookups.get(), 0);
            assert_eq!(walk.next(), Some(Ok(&("head", Some(missing)))));
            assert_eq!(lookups.get(), 1);
            assert_eq!(walk.next(), Some(Err(missing)));
            assert_eq!(walk.next(), None);
            assert_eq!(lookups.get(), 2);
        }
    }
}
