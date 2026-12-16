#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Tests if a flag is "on" in a bitflag set.
///
/// true is returned when `flag` is on in `flags`, and false otherwise.
/// The flagset size is supplied in `size`.
/// Port of `src/z-bitflag.c:flag_has:28-40`.
pub fn flag_has(flags: Option<&crate::types::misc::Bitflag>, size: usize, flag: i32) -> bool {
    todo!()
}
/// Port of `src/z-bitflag.c:flag_has_dbg:43-59`.
pub fn flag_has_dbg(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    flags: Option<&crate::types::misc::Bitflag>,
    size: usize,
    flag: i32,
    fi: Option<&std::ffi::CStr>,
    fl: Option<&std::ffi::CStr>,
) -> bool {
    todo!()
}
/// Iterates over the flags which are "on" in a bitflag set.
///
/// Returns the next on flag in `flags`, starting from (and including)
/// `flag`. FLAG_END will be returned when the end of the flag set is reached.
/// Iteration will start at the beginning of the flag set when `flag` is
/// FLAG_END. The bitfield size is supplied in `size`.
/// Port of `src/z-bitflag.c:flag_next:70-83`.
pub fn flag_next(flags: Option<&crate::types::misc::Bitflag>, size: usize, flag: i32) -> i32 {
    todo!()
}
/// Counts the flags which are "on" in a bitflag set.
///
/// The bitfield size is supplied in `size`.
/// Port of `src/z-bitflag.c:flag_count:91-105`.
pub fn flag_count(flags: Option<&crate::types::misc::Bitflag>, size: usize) -> i32 {
    todo!()
}
/// Tests a bitfield for emptiness.
///
/// true is returned when no flags are set in `flags`, and false otherwise.
/// The bitfield size is supplied in `size`.
/// Port of `src/z-bitflag.c:flag_is_empty:114-122`.
pub fn flag_is_empty(flags: Option<&crate::types::misc::Bitflag>, size: usize) -> bool {
    todo!()
}
/// Tests a bitfield for fullness.
///
/// true is returned when all flags are set in `flags`, and false otherwise.
/// The bitfield size is supplied in `size`.
/// Port of `src/z-bitflag.c:flag_is_full:131-139`.
pub fn flag_is_full(flags: Option<&crate::types::misc::Bitflag>, size: usize) -> bool {
    todo!()
}
/// Tests two bitfields for intersection.
///
/// true is returned when any flag is set in both `flags1` and `flags2`, and
/// false otherwise. The size of the bitfields is supplied in `size`.
/// Port of `src/z-bitflag.c:flag_is_inter:148-157`.
pub fn flag_is_inter(
    flags1: Option<&crate::types::misc::Bitflag>,
    flags2: Option<&crate::types::misc::Bitflag>,
    size: usize,
) -> bool {
    todo!()
}
/// Test if one bitfield is a subset of another.
///
/// true is returned when every set flag in `flags2` is also set in `flags1`,
/// and false otherwise. The size of the bitfields is supplied in `size`.
/// Port of `src/z-bitflag.c:flag_is_subset:166-175`.
pub fn flag_is_subset(
    flags1: Option<&crate::types::misc::Bitflag>,
    flags2: Option<&crate::types::misc::Bitflag>,
    size: usize,
) -> bool {
    todo!()
}
/// Tests two bitfields for equality.
///
/// true is returned when the flags set in `flags1` and `flags2` are identical,
/// and false otherwise. the size of the bitfields is supplied in `size`.
/// Port of `src/z-bitflag.c:flag_is_equal:184-188`.
pub fn flag_is_equal(
    flags1: Option<&crate::types::misc::Bitflag>,
    flags2: Option<&crate::types::misc::Bitflag>,
    size: usize,
) -> bool {
    todo!()
}
/// Sets one bitflag in a bitfield.
///
/// The bitflag identified by `flag` is set in `flags`. The bitfield size is
/// supplied in `size`.  true is returned when changes were made, false
/// otherwise.
/// Port of `src/z-bitflag.c:flag_on:198-210`.
pub fn flag_on(flags: Option<&mut crate::types::misc::Bitflag>, size: usize, flag: i32) -> bool {
    todo!()
}
/// Port of `src/z-bitflag.c:flag_on_dbg:213-229`.
pub fn flag_on_dbg(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    flags: Option<&mut crate::types::misc::Bitflag>,
    size: usize,
    flag: i32,
    fi: Option<&std::ffi::CStr>,
    fl: Option<&std::ffi::CStr>,
) -> bool {
    todo!()
}
/// Clears one flag in a bitfield.
///
/// The bitflag identified by `flag` is cleared in `flags`. The bitfield size
/// is supplied in `size`.  true is returned when changes were made, false
/// otherwise.
/// Port of `src/z-bitflag.c:flag_off:239-251`.
pub fn flag_off(flags: Option<&mut crate::types::misc::Bitflag>, size: usize, flag: i32) -> bool {
    todo!()
}
/// Clears all flags in a bitfield.
///
/// All flags in `flags` are cleared. The bitfield size is supplied in `size`.
/// Port of `src/z-bitflag.c:flag_wipe:259-262`.
pub fn flag_wipe(flags: Option<&mut crate::types::misc::Bitflag>, size: usize) {
    todo!()
}
/// Sets all flags in a bitfield.
///
/// All flags in `flags` are set. The bitfield size is supplied in `size`.
/// Port of `src/z-bitflag.c:flag_setall:270-273`.
pub fn flag_setall(flags: Option<&mut crate::types::misc::Bitflag>, size: usize) {
    todo!()
}
/// Negates all flags in a bitfield.
///
/// All flags in `flags` are toggled. The bitfield size is supplied in `size`.
/// Port of `src/z-bitflag.c:flag_negate:281-287`.
pub fn flag_negate(flags: Option<&mut crate::types::misc::Bitflag>, size: usize) {
    todo!()
}
/// Copies one bitfield into another.
///
/// All flags in `flags2` are copied into `flags1`. The size of the bitfields is
/// supplied in `size`.
/// Port of `src/z-bitflag.c:flag_copy:296-299`.
pub fn flag_copy(
    flags1: Option<&mut crate::types::misc::Bitflag>,
    flags2: Option<&crate::types::misc::Bitflag>,
    size: usize,
) {
    todo!()
}
/// Computes the union of two bitfields.
///
/// For every set flag in `flags2`, the corresponding flag is set in `flags1`.
/// The size of the bitfields is supplied in `size`. true is returned when
/// changes were made, and false otherwise.
/// Port of `src/z-bitflag.c:flag_union:309-322`.
pub fn flag_union(
    flags1: Option<&mut crate::types::misc::Bitflag>,
    flags2: Option<&crate::types::misc::Bitflag>,
    size: usize,
) -> bool {
    todo!()
}
/// Computes the intersection of two bitfields.
///
/// For every unset flag in `flags2`, the corresponding flag is cleared in
/// `flags1`. The size of the bitfields is supplied in `size`. true is returned
/// when changes were made, and false otherwise.
/// Port of `src/z-bitflag.c:flag_inter:332-346`.
pub fn flag_inter(
    flags1: Option<&mut crate::types::misc::Bitflag>,
    flags2: Option<&crate::types::misc::Bitflag>,
    size: usize,
) -> bool {
    todo!()
}
/// Computes the difference of two bitfields.
///
/// For every set flag in `flags2`, the corresponding flag is cleared in
/// `flags1`. The size of the bitfields is supplied in `size`. true is returned
/// when changes were made, and false otherwise.
/// Port of `src/z-bitflag.c:flag_diff:356-369`.
pub fn flag_diff(
    flags1: Option<&mut crate::types::misc::Bitflag>,
    flags2: Option<&crate::types::misc::Bitflag>,
    size: usize,
) -> bool {
    todo!()
}
/// Tests if any of multiple bitflags are set in a bitfield.
///
/// true is returned if any of the flags specified in `...` are set in `flags`,
/// false otherwise. The bitfield size is supplied in `size`.
///
/// WARNING: FLAG_END must be the final argument in the `...` list.
/// Port of `src/z-bitflag.c:flags_test:383-410`.
pub fn flags_test(
    flags: Option<&crate::types::misc::Bitflag>,
    size: usize,
    args: &[crate::types::state::VariadicArg],
) -> bool {
    todo!()
}
/// Tests if all of the multiple bitflags are set in a bitfield.
///
/// true is returned if all of the flags specified in `...` are set in `flags`,
/// false otherwise. The bitfield size is supplied in `size`.
///
/// WARNING: FLAG_END must be the final argument in the `...` list.
/// Port of `src/z-bitflag.c:flags_test_all:421-448`.
pub fn flags_test_all(
    flags: Option<&crate::types::misc::Bitflag>,
    size: usize,
    args: &[crate::types::state::VariadicArg],
) -> bool {
    todo!()
}
/// Clears multiple bitflags in a bitfield.
///
/// The flags specified in `...` are cleared in `flags`. The bitfield size is
/// supplied in `size`. true is returned when changes were made, false
/// otherwise.
///
/// WARNING: FLAG_END must be the final argument in the `...` list.
/// Port of `src/z-bitflag.c:flags_clear:460-487`.
pub fn flags_clear(
    flags: Option<&mut crate::types::misc::Bitflag>,
    size: usize,
    args: &[crate::types::state::VariadicArg],
) -> bool {
    todo!()
}
/// Sets multiple bitflags in a bitfield.
///
/// The flags specified in `...` are set in `flags`. The bitfield size is
/// supplied in `size`. true is returned when changes were made, false
/// otherwise.
///
/// WARNING: FLAG_END must be the final argument in the `...` list.
/// Port of `src/z-bitflag.c:flags_set:499-526`.
pub fn flags_set(
    flags: Option<&mut crate::types::misc::Bitflag>,
    size: usize,
    args: &[crate::types::state::VariadicArg],
) -> bool {
    todo!()
}
/// Wipes a bitfield, and then sets multiple bitflags.
///
/// The flags specified in `...` are set in `flags`, while all other flags are
/// cleared. The bitfield size is supplied in `size`.
///
/// WARNING: FLAG_END must be the final argument in the `...` list.
/// Port of `src/z-bitflag.c:flags_init:537-551`.
pub fn flags_init(
    flags: Option<&mut crate::types::misc::Bitflag>,
    size: usize,
    args: &[crate::types::state::VariadicArg],
) {
    todo!()
}
/// Computes the intersection of a bitfield and multiple bitflags.
///
/// The flags not specified in `...` are cleared in `flags`. The bitfield size
/// is supplied in `size`. true is returned when changes were made, false
/// otherwise.
///
/// WARNING: FLAG_END must be the final argument in the `...` list.
/// Port of `src/z-bitflag.c:flags_mask:563-589`.
pub fn flags_mask(
    flags: Option<&mut crate::types::misc::Bitflag>,
    size: usize,
    args: &[crate::types::state::VariadicArg],
) -> bool {
    todo!()
}
// END GENERATED SIGNATURE STUBS
