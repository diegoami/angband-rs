#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

//! The circular integer queue and the integer priority queue of `z-queue.c`.
//!
//! **`Queue`** is `struct queue`: a ring of `uintptr_t` of `size` slots (one more than the
//! capacity the caller asked for, so a full ring is told from an empty one). `q_push` onto a
//! full queue and `q_pop` from an empty one call `abort()` in the C; the Rust panics (the same
//! end in the game, and a failure a test can catch). `q_resize` is ported as it is, including
//! its reported defect: a queue that has wrapped keeps its head and tail when it is only
//! grown, and `q_len` after that counts as the C does (the oracle's `wrapped-resize-current-c`
//! case; fixing it is a declared divergence first, RULES 27).
//!
//! **`PriorityQueue`** is `struct priority_queue`: a min-heap of `priority_queue_element`s,
//! the lowest priority popped first, each carrying an `int` or a `void *` payload in one union.
//! The union is the element's `payload` word: the `int` is its low four bytes (little endian,
//! as the oracle's), a pointer is a `usize` handle the caller owns (the Rust has no pointers
//! to hand out: the caller keeps what the handle names). `payload_free` is a `FnMut(usize)`
//! over those handles. Mixing integer and pointer payloads in one queue is undefined in the C.
//! Where the C asserts (a null queue, a push onto a full one, a pop from an empty one) the
//! Rust asserts. The `NDEBUG` macro forms of `qp_size`, `qp_len`, `qp_peek_*` are not ported:
//! the oracle is a debug build.
//!
//! `q_push_int`, `q_pop_int`, `q_push_ptr` and `q_pop_ptr` are the header's macros
//! (`z-queue.h:41-45`).

use super::util::{quit, Log, Quit};
use std::ffi::CString;

/// `struct queue` (`z-queue.h:24-29`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Queue {
    /// `data`: `size` slots.
    data: Vec<usize>,
    size: usize,
    head: usize,
    tail: usize,
}

/// `struct priority_queue_element` (`z-queue.h:55-58`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PriorityQueueElement {
    /// The union `{ void *p; int i; }`: `i` is the low four bytes.
    payload: usize,
    priority: i32,
}

impl PriorityQueueElement {
    fn int(&self) -> i32 {
        self.payload as u32 as i32
    }

    /// Writing `payload.i` leaves the other four bytes of the union as they were.
    fn set_int(&mut self, value: i32) {
        self.payload = (self.payload & !0xffff_ffff) | (value as u32 as usize);
    }
}

/// `struct priority_queue` (`z-queue.h:59-62`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PriorityQueue {
    /// `data`: `size` elements.
    data: Vec<PriorityQueueElement>,
    size: usize,
    count: usize,
}

/// `sizeof(uintptr_t)`.
const SIZEOF_UINTPTR: usize = 8;
/// `sizeof(struct priority_queue_element)`: an 8-byte union and an `int`, padded.
const SIZEOF_ELEMENT: usize = 16;

fn quit_text(log: &mut dyn Log, text: &str) -> Quit {
    quit(log, Some(&CString::new(text).unwrap()))
}

/// Port of `src/z-queue.c:q_new:32-44`.
pub fn q_new(log: &mut dyn Log, size: usize) -> Result<Queue, Quit> {
    if size > usize::MAX / SIZEOF_UINTPTR - 1 {
        return Err(quit_text(log, "Size overflow for queue!"));
    }
    Ok(Queue {
        data: vec![0; size + 1],
        size: size + 1,
        head: 0,
        tail: 0,
    })
}

/// Port of `src/z-queue.c:q_resize:46-80`.
pub fn q_resize(q: &mut Queue, size: usize) -> bool {
    if size > usize::MAX / SIZEOF_UINTPTR - 1 {
        return true;
    }
    assert!(q.size > 0);
    if size < q.size - 1 && q.head != q.tail && (q.head > size || q.tail > size) {
        // The C mem_alloc branch leaves any uncopied slots unspecified.
        let mut new_data = vec![0usize; size + 1];

        if q.tail > q.head {
            let count = (q.tail - q.head).min(size + 1);
            new_data[..count].copy_from_slice(&q.data[q.head..q.head + count]);
            q.tail -= q.head;
        } else {
            let head_sz = (q.size - q.head).min(size + 1);

            new_data[..head_sz].copy_from_slice(&q.data[q.head..q.head + head_sz]);
            if head_sz < size + 1 {
                let rest = size + 1 - head_sz;
                new_data[head_sz..head_sz + rest].copy_from_slice(&q.data[..rest]);
            }
            q.tail = size;
        }
        q.head = 0;
        q.data = new_data;
    } else {
        // mem_realloc: the old contents are kept, a larger tail is unspecified (zeros here)
        q.data.resize(size + 1, 0);
    }
    q.size = size + 1;
    false
}

/// Port of `src/z-queue.c:q_size:82-86`.
pub fn q_size(q: &Queue) -> usize {
    assert!(q.size > 0);
    q.size - 1
}

/// Port of `src/z-queue.c:q_len:88-91`.
pub fn q_len(q: &Queue) -> usize {
    if q.tail >= q.head {
        q.tail - q.head
    } else {
        (q.size - q.head) + q.tail
    }
}

/// Port of `src/z-queue.c:q_push:93-97`.
pub fn q_push(q: &mut Queue, item: usize) {
    q.data[q.tail] = item;
    q.tail = (q.tail + 1) % q.size;
    if q.tail == q.head {
        panic!("q_push: the queue is full (the C calls abort())");
    }
}

/// Port of `src/z-queue.c:q_pop:99-104`.
pub fn q_pop(q: &mut Queue) -> usize {
    let item = q.data[q.head];
    if q.head == q.tail {
        panic!("q_pop: the queue is empty (the C calls abort())");
    }
    q.head = (q.head + 1) % q.size;
    item
}

/// Port of `src/z-queue.c:q_free:106-109`.
pub fn q_free(q: Queue) {
    drop(q);
}

/// `q_push_int` (`z-queue.h:44`): `(uintptr_t)(i)`, sign-extended.
pub fn q_push_int(q: &mut Queue, i: i32) {
    q_push(q, i as isize as usize);
}

/// `q_pop_int` (`z-queue.h:45`): `(int)` of the popped word.
pub fn q_pop_int(q: &mut Queue) -> i32 {
    q_pop(q) as i32
}

/// `q_push_ptr` (`z-queue.h:41`): a pointer is a handle here.
pub fn q_push_ptr(q: &mut Queue, ptr: usize) {
    q_push(q, ptr);
}

/// `q_pop_ptr` (`z-queue.h:42`).
pub fn q_pop_ptr(q: &mut Queue) -> usize {
    q_pop(q)
}

/// Help priority queue operations:  push the ith element of the heap upward
/// if its priority is less than that of its parent.
/// (`src/z-queue.c:up_heap:115-133`, static.)
fn up_heap(qp: &mut PriorityQueue, mut i: usize) {
    loop {
        if i == 0 {
            break;
        }
        let parent = (i - 1) >> 1;
        if qp.data[i].priority >= qp.data[parent].priority {
            break;
        }
        qp.data.swap(i, parent);
        i = parent;
    }
}

/// Help priority queue operations:  push the ith element of the heap downward
/// if its priority is greater than that of its children.
/// (`src/z-queue.c:down_heap:139-183`, static.)
fn down_heap(qp: &mut PriorityQueue, mut i: usize) {
    loop {
        let child1 = (i << 1) + 1;

        if child1 >= qp.count {
            break;
        }
        if child1 == qp.count - 1 {
            // There's only one child.
            if qp.data[i].priority <= qp.data[child1].priority {
                break;
            }
            qp.data.swap(i, child1);
            break;
        }
        if qp.data[i].priority > qp.data[child1].priority {
            if qp.data[i].priority <= qp.data[child1 + 1].priority
                || qp.data[child1].priority < qp.data[child1 + 1].priority
            {
                qp.data.swap(i, child1);
                i = child1;
            } else {
                qp.data.swap(i, child1 + 1);
                i = child1 + 1;
            }
        } else if qp.data[i].priority > qp.data[child1 + 1].priority {
            qp.data.swap(i, child1 + 1);
            i = child1 + 1;
        } else {
            break;
        }
    }
}

/// Create a new integer priority queue.
///
/// \param size is the maximum number of entries the queue can hold.
/// \return the queue (the C's NULL for "could not be created" never happens: the overflow
/// is a `quit`).
///
/// Attempts to create priority queues with sizes larger than SIZE_MAX /
/// MAX(2, sizeof(struct priority_queue_element)) will fail.
/// Port of `src/z-queue.c:qp_new:194-206`.
pub fn qp_new(log: &mut dyn Log, size: usize) -> Result<PriorityQueue, Quit> {
    if size > usize::MAX / SIZEOF_ELEMENT.max(2) {
        return Err(quit_text(log, "Size overflow for priority queue!"));
    }
    Ok(PriorityQueue {
        data: vec![PriorityQueueElement::default(); size],
        size,
        count: 0,
    })
}

/// Resize an existing priority queue to hold up to size elements.
///
/// \param qp is the priority queue to modify.
/// \param size is the new number of elements to hold.
/// \param payload_free will, if not NULL, be called on the pointer payload
/// of an existing element that does not fit in the new size before discarding
/// that element.
/// \return false if the operation was successful; otherwise return true.
/// If the resizing fails, the existing elements, length, and size of the
/// queue will remain unchanged.
///
/// An attempt to resize a priority queue to have more than SIZE_MAX /
/// MAX(2, sizeof(struct priority_queue_element)) elements will fail.
/// Any existing elements that would not fit in the new size are discarded.
/// (Without a `payload_free` the C leaves `count` above the new `size`: kept.)
/// Port of `src/z-queue.c:qp_resize:224-242`.
pub fn qp_resize(
    qp: &mut PriorityQueue,
    size: usize,
    payload_free: Option<&mut dyn FnMut(usize)>,
) -> bool {
    assert!(qp.count <= qp.size);
    if size > usize::MAX / SIZEOF_ELEMENT.max(2) {
        return true;
    }
    if size < qp.count {
        if let Some(payload_free) = payload_free {
            for element in &qp.data[size..qp.count] {
                payload_free(element.payload);
            }
            qp.count = size;
        }
    }
    qp.data.resize(size, PriorityQueueElement::default());
    qp.size = size;
    false
}

/// Remove all entries currently in a priority queue.
///
/// \param qp is queue to modify.
/// \param payload_free will, if not NULL, be called on the pointer payload
/// for all entries removed from the queue.
/// Port of `src/z-queue.c:qp_flush:251-262`.
pub fn qp_flush(qp: &mut PriorityQueue, payload_free: Option<&mut dyn FnMut(usize)>) {
    assert!(qp.count <= qp.size);
    if let Some(payload_free) = payload_free {
        for element in &qp.data[..qp.count] {
            payload_free(element.payload);
        }
    }
    qp.count = 0;
}

/// Release the resources allocated by a call to qp_new().
///
/// \param qp is a priority queue returned by qp_new().  It may be NULL.
/// \param payload_free will, if not NULL, be called on the pointer payload
/// for any existing elements in the queue.
/// Port of `src/z-queue.c:qp_free:271-286`.
pub fn qp_free(qp: Option<PriorityQueue>, payload_free: Option<&mut dyn FnMut(usize)>) {
    let Some(qp) = qp else {
        return;
    };
    assert!(qp.count <= qp.size);
    if let Some(payload_free) = payload_free {
        for element in &qp.data[..qp.count] {
            payload_free(element.payload);
        }
    }
}

/// Return the maximum number of elements a priority queue can hold.
/// Port of `src/z-queue.c:qp_size:291-295`.
pub fn qp_size(qp: &PriorityQueue) -> usize {
    assert!(qp.count <= qp.size);
    qp.size
}

/// Return the number of elements currently in a priority queue.
/// Port of `src/z-queue.c:qp_len:300-304`.
pub fn qp_len(qp: &PriorityQueue) -> usize {
    assert!(qp.count <= qp.size);
    qp.count
}

/// Push an integer, payload, with the given priority on to a priority queue.
///
/// \param qp is the priority queue to modify.
/// \param priority is the priority for the new element.
/// \param payload is the integer payload for the new element.
///
/// Has undefined behavior if the priority queue is already full or if the
/// queue has existing elements and some of those were pushed onto the queue
/// with pointer payloads.
/// Port of `src/z-queue.c:qp_push_int:317-324`.
pub fn qp_push_int(qp: &mut PriorityQueue, priority: i32, payload: i32) {
    assert!(qp.count < qp.size);
    qp.data[qp.count].priority = priority;
    qp.data[qp.count].set_int(payload);
    up_heap(qp, qp.count);
    qp.count += 1;
}

/// Push a pointer, payload, with the given priority on to a priority queue.
///
/// \param qp is the priority queue to modify.
/// \param priority is the priority for the new element.
/// \param payload is the pointer payload (a handle) for the new element.
///
/// Has undefined behavior if the priority queue is already full or if the
/// queue has existing elements and some of those were pushed onto the queue
/// with integer payloads.
/// Port of `src/z-queue.c:qp_push_ptr:337-344`.
pub fn qp_push_ptr(qp: &mut PriorityQueue, priority: i32, payload: usize) {
    assert!(qp.count < qp.size);
    qp.data[qp.count].priority = priority;
    qp.data[qp.count].payload = payload;
    up_heap(qp, qp.count);
    qp.count += 1;
}

/// Pop the element at the head of a priority queue and return its integer
/// payload.
///
/// \param qp is the priority queue to modify.
/// \return the integer payload for the element that was at the head of the
/// queue.
///
/// Has undefined behavior if there are no elements currently in the queue
/// or if the queue has one or more elements that were added with pointer
/// payloads.
/// Port of `src/z-queue.c:qp_pop_int:358-368`.
pub fn qp_pop_int(qp: &mut PriorityQueue) -> i32 {
    assert!(qp.count > 0 && qp.count <= qp.size);
    let result = qp.data[0].int();
    qp.count -= 1;
    qp.data[0] = qp.data[qp.count];
    down_heap(qp, 0);
    result
}

/// Pop the element at the head of a priority queue and return its pointer
/// payload.
///
/// \param qp is the priority queue to modify.
/// \return the pointer payload (a handle) for the element that was at the
/// head of the queue.
///
/// Has undefined behavior if there are no elements currently in the queue
/// or if the queue has one or more elements that were added with integer
/// payloads.
/// Port of `src/z-queue.c:qp_pop_ptr:382-392`.
pub fn qp_pop_ptr(qp: &mut PriorityQueue) -> usize {
    assert!(qp.count > 0 && qp.count <= qp.size);
    let result = qp.data[0].payload;
    qp.count -= 1;
    qp.data[0] = qp.data[qp.count];
    down_heap(qp, 0);
    result
}

/// Push an integer, payload, with the given priority on to a priority queue,
/// pop the element at the head of the queue, and return that popped element's
/// integer payload.
///
/// \param qp is the priority queue to modify
/// \param priority is the priority for the new element.
/// \param payload is the integer payload for the new element.
/// \return the integer payload for the element that was at the head of the
/// queue after pushing the element given by priority and payload.
///
/// Has better performance than calling qp_push_int(qp, priority, payload) and
/// then qp_pop_int(qp).
/// Has undefined behavior if the priority queue has existing elements and
/// some of those were pushed onto the queue with pointer payloads.
/// Port of `src/z-queue.c:qp_pushpop_int:410-431`.
pub fn qp_pushpop_int(qp: &mut PriorityQueue, priority: i32, payload: i32) -> i32 {
    assert!(qp.count <= qp.size);
    let result;
    if qp.count == 0 || priority <= qp.data[0].priority {
        result = payload;
    } else {
        result = qp.data[0].int();
        if priority <= qp.data[qp.count - 1].priority {
            qp.data[0].priority = priority;
            qp.data[0].set_int(payload);
        } else {
            qp.data[0] = qp.data[qp.count - 1];
            qp.data[qp.count - 1].priority = priority;
            qp.data[qp.count - 1].set_int(payload);
        }
        down_heap(qp, 0);
    }

    result
}

/// Push a pointer, payload, with the given priority on to a priority queue,
/// pop the element at the head of the queue, and return that popped element's
/// pointer payload.
///
/// \param qp is the priority queue to modify
/// \param priority is the priority for the new element.
/// \param payload is the pointer payload (a handle) for the new element.
/// \return the pointer payload for the element that was at the head of the
/// queue after pushing the element given by priority and payload.
///
/// Has better performance than calling qp_push_ptr(qp, priority, payload) and
/// then qp_pop_ptr(qp).
/// Has undefined behavior if the priority queue has existing elements and
/// some of those were pushed onto the queue with integer payloads.
/// Port of `src/z-queue.c:qp_pushpop_ptr:449-470`.
pub fn qp_pushpop_ptr(qp: &mut PriorityQueue, priority: i32, payload: usize) -> usize {
    assert!(qp.count <= qp.size);
    let result;
    if qp.count == 0 || priority <= qp.data[0].priority {
        result = payload;
    } else {
        result = qp.data[0].payload;
        if priority <= qp.data[qp.count - 1].priority {
            qp.data[0].priority = priority;
            qp.data[0].payload = payload;
        } else {
            qp.data[0] = qp.data[qp.count - 1];
            qp.data[qp.count - 1].priority = priority;
            qp.data[qp.count - 1].payload = payload;
        }
        down_heap(qp, 0);
    }

    result
}

/// Return the integer payload for the element at the head of a priority queue.
///
/// Has undefined behavior if the priority queue is empty or has one or more
/// existing elements that were pushed with pointer payloads.
/// Port of `src/z-queue.c:qp_peek_int:478-482`.
pub fn qp_peek_int(qp: &PriorityQueue) -> i32 {
    assert!(qp.count > 0 && qp.count <= qp.size);
    qp.data[0].int()
}

/// Return the pointer payload for the element at the head of a priority queue.
///
/// Has undefined behavior if the priority queue is empty or has one or more
/// existing elements that were pushed with integer payloads.
/// Port of `src/z-queue.c:qp_peek_ptr:490-494`.
pub fn qp_peek_ptr(qp: &PriorityQueue) -> usize {
    assert!(qp.count > 0 && qp.count <= qp.size);
    qp.data[0].payload
}

/// Return true if a priority queue does not satisfy the expected invariants;
/// otherwise return false.
/// Port of `src/z-queue.c:qp_isinvalid:500-539`.
pub fn qp_isinvalid(qp: Option<&PriorityQueue>) -> bool {
    let Some(qp) = qp else {
        return true;
    };
    if qp.count > qp.size {
        return true;
    }

    // Queues with less than two elements have nothing to check.
    if qp.count < 2 {
        return false;
    }

    let mut start;
    if (qp.count & 1) == 0 {
        // On the deepest layer, there is a node that does not have
        // a sibling with the same parent.
        let parent = (qp.count - 2) >> 1;
        if qp.data[qp.count - 1].priority < qp.data[parent].priority {
            return true;
        }
        start = qp.count - 2;
    } else {
        // All nodes on the deepest layer have a sibling.
        start = qp.count - 1;
    }

    while start > 1 {
        let parent = (start - 1) >> 1;
        if qp.data[start].priority < qp.data[parent].priority
            || qp.data[start - 1].priority < qp.data[parent].priority
        {
            return true;
        }
        start -= 2;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    struct NoLog;
    impl Log for NoLog {}

    #[test]
    fn the_ring_wraps_and_holds_its_capacity() {
        let mut q = q_new(&mut NoLog, 3).unwrap();
        assert_eq!(q_size(&q), 3);
        q_push_int(&mut q, 10);
        q_push_int(&mut q, 20);
        assert_eq!(q_len(&q), 2);
        assert_eq!(q_pop_int(&mut q), 10);
        q_push_int(&mut q, 30);
        q_push_int(&mut q, 40);
        let drained: Vec<i32> =
            std::iter::from_fn(|| (q_len(&q) > 0).then(|| q_pop_int(&mut q))).collect();
        assert_eq!(drained, [20, 30, 40]);
        q_free(q);
    }

    #[test]
    fn shrinking_copies_the_ring_from_its_head() {
        // worked by hand from the C (z-queue.c:46-80): the straight case keeps the first
        // size + 1 entries and the wrapped case the first entries from the head on
        let mut q = q_new(&mut NoLog, 5).unwrap();
        for i in 1..=4 {
            q_push_int(&mut q, i);
        }
        assert!(!q_resize(&mut q, 2));
        assert_eq!((q_pop_int(&mut q), q_pop_int(&mut q)), (1, 2));

        let mut q = q_new(&mut NoLog, 5).unwrap();
        for i in 1..=5 {
            q_push_int(&mut q, i);
        }
        for _ in 0..3 {
            q_pop_int(&mut q);
        }
        q_push_int(&mut q, 6);
        q_push_int(&mut q, 7);
        assert!(!q_resize(&mut q, 2));
        assert_eq!((q_pop_int(&mut q), q_pop_int(&mut q)), (4, 5));
    }

    #[test]
    fn negative_integers_survive_the_word() {
        let mut q = q_new(&mut NoLog, 2).unwrap();
        q_push_int(&mut q, -5);
        assert_eq!(q_pop_int(&mut q), -5);
    }

    #[test]
    #[should_panic(expected = "full")]
    fn pushing_onto_a_full_queue_is_an_abort() {
        let mut q = q_new(&mut NoLog, 1).unwrap();
        q_push(&mut q, 1);
        q_push(&mut q, 2);
    }

    #[test]
    #[should_panic(expected = "empty")]
    fn popping_an_empty_queue_is_an_abort() {
        let mut q = q_new(&mut NoLog, 1).unwrap();
        q_pop(&mut q);
    }

    #[test]
    fn a_size_that_overflows_is_a_quit() {
        assert!(q_new(&mut NoLog, usize::MAX / 8).is_err());
        assert!(qp_new(&mut NoLog, usize::MAX / 16 + 1).is_err());
        let mut q = q_new(&mut NoLog, 3).unwrap();
        assert!(q_resize(&mut q, usize::MAX / 8));
    }

    #[test]
    fn the_heap_pops_the_lowest_priority_first_with_ties_in_the_c_order() {
        let mut qp = qp_new(&mut NoLog, 12).unwrap();
        let priorities = [6, 3, 17, 16, 0, 9, -3, 14, 20, 11, 5, -4];
        for (i, p) in priorities.iter().enumerate() {
            qp_push_int(&mut qp, *p, i as i32);
            assert!(!qp_isinvalid(Some(&qp)));
        }
        let mut order = Vec::new();
        while qp_len(&qp) > 0 {
            order.push(priorities[qp_pop_int(&mut qp) as usize]);
            assert!(!qp_isinvalid(Some(&qp)));
        }
        let mut sorted = priorities;
        sorted.sort();
        assert_eq!(order, sorted);
    }

    #[test]
    fn an_integer_payload_keeps_the_high_half_of_the_union() {
        let mut qp = qp_new(&mut NoLog, 2).unwrap();
        qp_push_ptr(&mut qp, 1, 0x1234_5678_9abc_def0);
        assert_eq!(qp_pop_int(&mut qp), 0x9abc_def0_u32 as i32);
        // the slot is reused: the int overwrites the low half only
        qp_push_int(&mut qp, 1, 7);
        assert_eq!(qp_peek_ptr(&qp), 0x1234_5678_0000_0007);
    }

    #[test]
    fn shrinking_without_a_payload_free_leaves_the_count_above_the_size() {
        let mut qp = qp_new(&mut NoLog, 3).unwrap();
        for i in 0..3 {
            qp_push_int(&mut qp, i, i);
        }
        assert!(!qp_resize(&mut qp, 1, None));
        assert_eq!(qp.size, 1);
        assert_eq!(qp.count, 3);
    }
}
