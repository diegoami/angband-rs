#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Port of `src/z-queue.c:q_new:32-44`.
pub fn q_new(
    log: &mut dyn crate::types::state::Log,
    size: usize,
) -> Option<&mut crate::types::state::OpaqueQueue> {
    todo!()
}
/// Port of `src/z-queue.c:q_resize:46-80`.
pub fn q_resize(q: Option<&mut crate::types::state::OpaqueQueue>, size: usize) -> bool {
    todo!()
}
/// Port of `src/z-queue.c:q_size:82-86`.
pub fn q_size(q: Option<&crate::types::state::OpaqueQueue>) -> usize {
    todo!()
}
/// Port of `src/z-queue.c:q_len:88-91`.
pub fn q_len(q: Option<&mut crate::types::state::OpaqueQueue>) -> usize {
    todo!()
}
/// Port of `src/z-queue.c:q_push:93-97`.
pub fn q_push(q: Option<&mut crate::types::state::OpaqueQueue>, item: usize) {
    todo!()
}
/// Port of `src/z-queue.c:q_pop:99-104`.
pub fn q_pop(q: Option<&mut crate::types::state::OpaqueQueue>) -> usize {
    todo!()
}
/// Port of `src/z-queue.c:q_free:106-109`.
pub fn q_free(q: Option<&mut crate::types::state::OpaqueQueue>) {
    todo!()
}
/// Create a new integer priority queue.
///
/// \param size is the maximum number of entries the queue can hold.
/// \return a pointer to the queue or NULL if it could not be created.
///
/// Attempts to create priority queues with sizes larger than SIZE_MAX /
/// MAX(2, sizeof(struct priority_queue_element)) will fail.
/// Port of `src/z-queue.c:qp_new:194-206`.
pub fn qp_new(
    log: &mut dyn crate::types::state::Log,
    size: usize,
) -> Option<&mut crate::types::state::OpaquePriorityQueue> {
    todo!()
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
/// Port of `src/z-queue.c:qp_resize:224-242`.
pub fn qp_resize(
    qp: Option<&mut crate::types::state::OpaquePriorityQueue>,
    size: usize,
    payload_free: Option<&dyn Fn(Option<&mut dyn std::any::Any>)>,
) -> bool {
    todo!()
}
/// Remove all entries currently in a priority queue.
///
/// \param qp is queue to modify.
/// \param payload_free will, if not NULL, be called on the pointer payload
/// for all entries removed from the queue.
/// Port of `src/z-queue.c:qp_flush:251-262`.
pub fn qp_flush(
    qp: Option<&mut crate::types::state::OpaquePriorityQueue>,
    payload_free: Option<&dyn Fn(Option<&mut dyn std::any::Any>)>,
) {
    todo!()
}
/// Release the resources allocated by a call to qp_new().
///
/// \param qp is a priority queue returned by qp_new().  It may be NULL.
/// \param payload_free will, if not NULL, be called on the pointer payload
/// for any existing elements in the queue.
/// Port of `src/z-queue.c:qp_free:271-286`.
pub fn qp_free(
    qp: Option<&mut crate::types::state::OpaquePriorityQueue>,
    payload_free: Option<&dyn Fn(Option<&mut dyn std::any::Any>)>,
) {
    todo!()
}
/// Return the maximum number of elements a priority queue can hold.
/// Port of `src/z-queue.c:qp_size:291-295`.
pub fn qp_size(qp: Option<&crate::types::state::OpaquePriorityQueue>) -> usize {
    todo!()
}
/// Return the number of elements currently in a priority queue.
/// Port of `src/z-queue.c:qp_len:300-304`.
pub fn qp_len(qp: Option<&crate::types::state::OpaquePriorityQueue>) -> usize {
    todo!()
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
pub fn qp_push_int(
    qp: Option<&mut crate::types::state::OpaquePriorityQueue>,
    priority: i32,
    payload: i32,
) {
    todo!()
}
/// Push a pointer, payload, with the given priority on to a priority queue.
///
/// \param qp is the priority queue to modify.
/// \param priority is the priority for the new element.
/// \param payload is the pointer payload for the new element.
///
/// Has undefined behavior if the priority queue is already full or if the
/// queue has existing elements and some of those were pushed onto the queue
/// with integer payloads.
/// Port of `src/z-queue.c:qp_push_ptr:337-344`.
pub fn qp_push_ptr(
    qp: Option<&mut crate::types::state::OpaquePriorityQueue>,
    priority: i32,
    payload: Option<&mut dyn std::any::Any>,
) {
    todo!()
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
pub fn qp_pop_int(qp: Option<&mut crate::types::state::OpaquePriorityQueue>) -> i32 {
    todo!()
}
/// Pop the element at the head of a priority queue and return its pointer
/// payload.
///
/// \param qp is the priority queue to modify.
/// \return the pointer payload for the element that was at the head of the
/// queue.
///
/// Has undefined behavior if there are no elements currently in the queue
/// or if the queue has one or more elements that were added with integer
/// payloads.
/// Port of `src/z-queue.c:qp_pop_ptr:382-392`.
pub fn qp_pop_ptr(
    qp: Option<&mut crate::types::state::OpaquePriorityQueue>,
) -> Option<&mut dyn std::any::Any> {
    todo!()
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
pub fn qp_pushpop_int(
    qp: Option<&mut crate::types::state::OpaquePriorityQueue>,
    priority: i32,
    payload: i32,
) -> i32 {
    todo!()
}
/// Push a pointer, payload, with the given priority on to a priority queue,
/// pop the element at the head of the queue, and return that popped element's
/// pointer payload.
///
/// \param qp is the priority queue to modify
/// \param priority is the priority for the new element.
/// \param payload is the pointer payload for the new element.
/// \return the pointer payload for the element that was at the head of the
/// queue after pushing the element given by priority and payload.
///
/// Has better performance than calling qp_push_ptr(qp, priority, payload) and
/// then qp_pop_ptr(qp).
/// Has undefined behavior if the priority queue has existing elements and
/// some of those were pushed onto the queue with integer payloads.
/// Port of `src/z-queue.c:qp_pushpop_ptr:449-470`.
pub fn qp_pushpop_ptr<'a>(
    qp: Option<&'a mut crate::types::state::OpaquePriorityQueue>,
    priority: i32,
    payload: Option<&'a mut dyn std::any::Any>,
) -> Option<&'a mut dyn std::any::Any> {
    todo!()
}
/// Return the integer payload for the element at the head of a priority queue.
///
/// Has undefined behavior if the priority queue is empty or has one or more
/// existing elements that were pushed with pointer payloads.
/// Port of `src/z-queue.c:qp_peek_int:478-482`.
pub fn qp_peek_int(qp: Option<&crate::types::state::OpaquePriorityQueue>) -> i32 {
    todo!()
}
/// Return the pointer payload for the element at the head of a priority queue.
///
/// Has undefined behavior if the priority queue is empty or has one or more
/// existing elements that were pushed with integer payloads.
/// Port of `src/z-queue.c:qp_peek_ptr:490-494`.
pub fn qp_peek_ptr(
    qp: Option<&crate::types::state::OpaquePriorityQueue>,
) -> Option<&mut dyn std::any::Any> {
    todo!()
}
/// Return true if a priority queue does not satisfy the expected invariants;
/// otherwise return false.
/// Port of `src/z-queue.c:qp_isinvalid:500-539`.
pub fn qp_isinvalid(qp: Option<&crate::types::state::OpaquePriorityQueue>) -> bool {
    todo!()
}
// END GENERATED SIGNATURE STUBS
