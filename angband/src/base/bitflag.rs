#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]
//! Bitflag sets (`z-bitflag.c`, `z-bitflag.h`): a flag set is a slice of
//! `Bitflag` bytes whose length the caller also passes as `size`, as in the C.
//!
//! `assert(flag_offset < size)` of the C is `assert!` here (a violated bound is a
//! bug in the caller either way). Flags are numbered from `FLAG_START`; `FLAG_END`
//! (0) ends the argument list of the `flags_*` functions.

use crate::types::misc::Bitflag;
use crate::types::state::VariadicArg;

/// `FLAG_WIDTH`: the bits of a `bitflag` (`z-bitflag.h:25`).
pub const FLAG_WIDTH: usize = std::mem::size_of::<Bitflag>() * 8;
/// Enum flag value of the first valid flag in a set (`z-bitflag.h:FLAG_START:31`).
pub const FLAG_START: i32 = 1;
/// Sentinel value indicates no more flags present for va-arg functions
/// (`z-bitflag.h:FLAG_END:36`).
pub const FLAG_END: i32 = FLAG_START - 1;

/// `FLAG_MAX(n)`: the highest flag value plus one in an array of size `n`
/// (`z-bitflag.h:FLAG_MAX:46`).
pub const fn flag_max(n: usize) -> i32 {
    (n * FLAG_WIDTH) as i32 + FLAG_START
}

/// `FLAG_OFFSET(id)`: a flag value's array index (`z-bitflag.h:FLAG_OFFSET:51`).
/// The C divides in `size_t` (`FLAG_WIDTH` is one), so a flag below `FLAG_START`
/// gives an index no set can hold and the caller's bound check fails.
pub const fn flag_offset(id: i32) -> usize {
    ((id - FLAG_START) as isize as usize) / FLAG_WIDTH
}

/// `FLAG_BINARY(id)`: a flag value's bit in its byte (`z-bitflag.h:FLAG_BINARY:56`);
/// the remainder is a `size_t` one too.
pub const fn flag_binary(id: i32) -> u8 {
    1 << (((id - FLAG_START) as isize as usize) % FLAG_WIDTH)
}

/// The flags of a `...` list, up to `FLAG_END` (a list that ends without one ends
/// there too); each is a C `int`.
fn va_flags(args: &[VariadicArg]) -> impl Iterator<Item = i32> + '_ {
    args.iter()
        .map(|arg| match arg {
            VariadicArg::Signed(value) => *value as i32,
            VariadicArg::Unsigned(value) => *value as i32,
            other => panic!("a flag argument is an int, not {other:?}"),
        })
        .take_while(|&flag| flag != FLAG_END)
}

/// Tests if a flag is "on" in a bitflag set.
///
/// true is returned when `flag` is on in `flags`, and false otherwise.
/// The flagset size is supplied in `size`.
/// Port of `src/z-bitflag.c:flag_has:28-40`.
pub fn flag_has(flags: &[Bitflag], size: usize, flag: i32) -> bool {
    let offset = flag_offset(flag);
    let binary = flag_binary(flag);

    if flag == FLAG_END {
        return false;
    }

    assert!(offset < size);

    flags[offset] & binary != 0
}

/// Port of `src/z-bitflag.c:flag_has_dbg:43-59`.
pub fn flag_has_dbg(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    flags: &[Bitflag],
    size: usize,
    flag: i32,
    fi: Option<&std::ffi::CStr>,
    fl: Option<&std::ffi::CStr>,
) -> bool {
    let offset = flag_offset(flag);
    let binary = flag_binary(flag);

    if flag == FLAG_END {
        return false;
    }

    if offset >= size {
        quit_flag_error(
            game_state,
            log,
            c"flag_has",
            fi,
            fl,
            flag,
            size,
            offset,
            binary,
        );
    }

    flags[offset] & binary != 0
}

/// The `quit_fmt` of the two `_dbg` functions: "Error in flag_has(%s, %s):
/// FlagID[%d] Size[%u] FlagOff[%u] FlagBV[%d]\n". `quit_fmt` does not return in
/// the C (it exits), so neither does this.
fn quit_flag_error(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    name: &std::ffi::CStr,
    fi: Option<&std::ffi::CStr>,
    fl: Option<&std::ffi::CStr>,
    flag: i32,
    size: usize,
    offset: usize,
    binary: u8,
) -> ! {
    let text = |value: Option<&std::ffi::CStr>| {
        // a NULL `%s` argument is the C library's "(null)"
        VariadicArg::Text(value.map_or_else(|| c"(null)".to_owned(), std::ffi::CStr::to_owned))
    };
    let format = std::ffi::CString::new(format!(
        "Error in {}(%s, %s): FlagID[%d] Size[%u] FlagOff[%u] FlagBV[%d]\n",
        name.to_str().expect("a fixed ASCII name")
    ))
    .expect("no NUL in the format");
    crate::base::form::quit_fmt(
        game_state,
        log,
        Some(&format),
        &[
            text(fi),
            text(fl),
            VariadicArg::Signed(i64::from(flag)),
            // `(unsigned int) size` and `(unsigned int) flag_offset`
            VariadicArg::Unsigned(u64::from(size as u32)),
            VariadicArg::Unsigned(u64::from(offset as u32)),
            VariadicArg::Signed(i64::from(binary)),
        ],
    );
    unreachable!("quit_fmt exits the process")
}

/// Iterates over the flags which are "on" in a bitflag set.
///
/// Returns the next on flag in `flags`, starting from (and including)
/// `flag`. FLAG_END will be returned when the end of the flag set is reached.
/// Iteration will start at the beginning of the flag set when `flag` is
/// FLAG_END. The bitfield size is supplied in `size`.
///
/// Every caller in the game starts at `FLAG_START`. Starting at `FLAG_END`, as the
/// comment says one may, makes the C read the byte before the set (its offset is
/// an `int` of a huge `size_t`, so `flags[-1]`): undefined there. The oracle's
/// `vec-bitflag` records `flag_next(set, size, 0)` as the first flag on (the byte
/// before read as no flag), so a position before the set reads as off here:
/// iteration from `FLAG_END` starts at the beginning, as documented.
/// Port of `src/z-bitflag.c:flag_next:70-83`.
pub fn flag_next(flags: &[Bitflag], size: usize, flag: i32) -> i32 {
    let max_flags = flag_max(size);

    for f in flag..max_flags {
        // `int flag_offset = FLAG_OFFSET(f)`: the `size_t` quotient cut to an int
        let offset = flag_offset(f) as i32;
        if offset < 0 {
            // `flags[-1]`: nothing of the set
            continue;
        }
        assert!((offset as usize) < size);

        if flags[offset as usize] & flag_binary(f) != 0 {
            return f;
        }
    }

    FLAG_END
}

/// Counts the flags which are "on" in a bitflag set.
///
/// The bitfield size is supplied in `size`.
/// Port of `src/z-bitflag.c:flag_count:91-105`.
pub fn flag_count(flags: &[Bitflag], size: usize) -> i32 {
    let mut count = 0;

    for &byte in &flags[..size] {
        for j in 1..=FLAG_WIDTH as i32 {
            if byte & flag_binary(j) != 0 {
                count += 1;
            }
        }
    }

    count
}

/// Tests a bitfield for emptiness.
///
/// true is returned when no flags are set in `flags`, and false otherwise.
/// The bitfield size is supplied in `size`.
/// Port of `src/z-bitflag.c:flag_is_empty:114-122`.
pub fn flag_is_empty(flags: &[Bitflag], size: usize) -> bool {
    flags[..size].iter().all(|&byte| byte == 0)
}

/// Tests a bitfield for fullness.
///
/// true is returned when all flags are set in `flags`, and false otherwise.
/// The bitfield size is supplied in `size`.
/// Port of `src/z-bitflag.c:flag_is_full:131-139`.
pub fn flag_is_full(flags: &[Bitflag], size: usize) -> bool {
    flags[..size].iter().all(|&byte| byte == Bitflag::MAX)
}

/// Tests two bitfields for intersection.
///
/// true is returned when any flag is set in both `flags1` and `flags2`, and
/// false otherwise. The size of the bitfields is supplied in `size`.
/// Port of `src/z-bitflag.c:flag_is_inter:148-157`.
pub fn flag_is_inter(flags1: &[Bitflag], flags2: &[Bitflag], size: usize) -> bool {
    (0..size).any(|i| flags1[i] & flags2[i] != 0)
}

/// Test if one bitfield is a subset of another.
///
/// true is returned when every set flag in `flags2` is also set in `flags1`,
/// and false otherwise. The size of the bitfields is supplied in `size`.
/// Port of `src/z-bitflag.c:flag_is_subset:166-175`.
pub fn flag_is_subset(flags1: &[Bitflag], flags2: &[Bitflag], size: usize) -> bool {
    (0..size).all(|i| !flags1[i] & flags2[i] == 0)
}

/// Tests two bitfields for equality.
///
/// true is returned when the flags set in `flags1` and `flags2` are identical,
/// and false otherwise. the size of the bitfields is supplied in `size`.
/// Port of `src/z-bitflag.c:flag_is_equal:184-188`.
pub fn flag_is_equal(flags1: &[Bitflag], flags2: &[Bitflag], size: usize) -> bool {
    flags1[..size] == flags2[..size]
}

/// Sets one bitflag in a bitfield.
///
/// The bitflag identified by `flag` is set in `flags`. The bitfield size is
/// supplied in `size`.  true is returned when changes were made, false
/// otherwise.
/// Port of `src/z-bitflag.c:flag_on:198-210`.
pub fn flag_on(flags: &mut [Bitflag], size: usize, flag: i32) -> bool {
    let offset = flag_offset(flag);
    let binary = flag_binary(flag);

    assert!(offset < size);

    if flags[offset] & binary != 0 {
        return false;
    }

    flags[offset] |= binary;

    true
}

/// Port of `src/z-bitflag.c:flag_on_dbg:213-229`.
pub fn flag_on_dbg(
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::types::state::Log,
    flags: &mut [Bitflag],
    size: usize,
    flag: i32,
    fi: Option<&std::ffi::CStr>,
    fl: Option<&std::ffi::CStr>,
) -> bool {
    let offset = flag_offset(flag);
    let binary = flag_binary(flag);

    if offset >= size {
        quit_flag_error(
            game_state, log, c"flag_on", fi, fl, flag, size, offset, binary,
        );
    }

    if flags[offset] & binary != 0 {
        return false;
    }

    flags[offset] |= binary;

    true
}

/// Clears one flag in a bitfield.
///
/// The bitflag identified by `flag` is cleared in `flags`. The bitfield size
/// is supplied in `size`.  true is returned when changes were made, false
/// otherwise.
/// Port of `src/z-bitflag.c:flag_off:239-251`.
pub fn flag_off(flags: &mut [Bitflag], size: usize, flag: i32) -> bool {
    let offset = flag_offset(flag);
    let binary = flag_binary(flag);

    assert!(offset < size);

    if flags[offset] & binary == 0 {
        return false;
    }

    flags[offset] &= !binary;

    true
}

/// Clears all flags in a bitfield.
///
/// All flags in `flags` are cleared. The bitfield size is supplied in `size`.
/// Port of `src/z-bitflag.c:flag_wipe:259-262`.
pub fn flag_wipe(flags: &mut [Bitflag], size: usize) {
    flags[..size].fill(0);
}

/// Sets all flags in a bitfield.
///
/// All flags in `flags` are set. The bitfield size is supplied in `size`.
/// Port of `src/z-bitflag.c:flag_setall:270-273`.
pub fn flag_setall(flags: &mut [Bitflag], size: usize) {
    flags[..size].fill(255);
}

/// Negates all flags in a bitfield.
///
/// All flags in `flags` are toggled. The bitfield size is supplied in `size`.
/// Port of `src/z-bitflag.c:flag_negate:281-287`.
pub fn flag_negate(flags: &mut [Bitflag], size: usize) {
    for byte in &mut flags[..size] {
        *byte = !*byte;
    }
}

/// Copies one bitfield into another.
///
/// All flags in `flags2` are copied into `flags1`. The size of the bitfields is
/// supplied in `size`.
/// Port of `src/z-bitflag.c:flag_copy:296-299`.
pub fn flag_copy(flags1: &mut [Bitflag], flags2: &[Bitflag], size: usize) {
    flags1[..size].copy_from_slice(&flags2[..size]);
}

/// Computes the union of two bitfields.
///
/// For every set flag in `flags2`, the corresponding flag is set in `flags1`.
/// The size of the bitfields is supplied in `size`. true is returned when
/// changes were made, and false otherwise.
/// Port of `src/z-bitflag.c:flag_union:309-322`.
pub fn flag_union(flags1: &mut [Bitflag], flags2: &[Bitflag], size: usize) -> bool {
    let mut delta = false;

    for i in 0..size {
        // !flag_is_subset()
        if !flags1[i] & flags2[i] != 0 {
            delta = true;
        }

        flags1[i] |= flags2[i];
    }

    delta
}

/// Computes the intersection of two bitfields.
///
/// For every unset flag in `flags2`, the corresponding flag is cleared in
/// `flags1`. The size of the bitfields is supplied in `size`. true is returned
/// when changes were made, and false otherwise.
/// Port of `src/z-bitflag.c:flag_inter:332-346`.
pub fn flag_inter(flags1: &mut [Bitflag], flags2: &[Bitflag], size: usize) -> bool {
    let mut delta = false;

    for i in 0..size {
        // !flag_is_subset(flags2, flags1, ...)
        if flags1[i] & !flags2[i] != 0 {
            delta = true;
        }

        flags1[i] &= flags2[i];
    }

    delta
}

/// Computes the difference of two bitfields.
///
/// For every set flag in `flags2`, the corresponding flag is cleared in
/// `flags1`. The size of the bitfields is supplied in `size`. true is returned
/// when changes were made, and false otherwise.
/// Port of `src/z-bitflag.c:flag_diff:356-369`.
pub fn flag_diff(flags1: &mut [Bitflag], flags2: &[Bitflag], size: usize) -> bool {
    let mut delta = false;

    for i in 0..size {
        // flag_is_inter()
        if flags1[i] & flags2[i] != 0 {
            delta = true;
        }

        flags1[i] &= !flags2[i];
    }

    delta
}

/// Tests if any of multiple bitflags are set in a bitfield.
///
/// true is returned if any of the flags specified in `...` are set in `flags`,
/// false otherwise. The bitfield size is supplied in `size`.
///
/// WARNING: FLAG_END must be the final argument in the `...` list.
/// Port of `src/z-bitflag.c:flags_test:383-410`.
pub fn flags_test(flags: &[Bitflag], size: usize, args: &[VariadicArg]) -> bool {
    let mut delta = false;

    // Process each flag in the va-args
    for f in va_flags(args) {
        let offset = flag_offset(f);
        let binary = flag_binary(f);

        assert!(offset < size);

        // flag_has()
        if flags[offset] & binary != 0 {
            delta = true;
            break;
        }
    }

    delta
}

/// Tests if all of the multiple bitflags are set in a bitfield.
///
/// true is returned if all of the flags specified in `...` are set in `flags`,
/// false otherwise. The bitfield size is supplied in `size`.
///
/// WARNING: FLAG_END must be the final argument in the `...` list.
/// Port of `src/z-bitflag.c:flags_test_all:421-448`.
pub fn flags_test_all(flags: &[Bitflag], size: usize, args: &[VariadicArg]) -> bool {
    let mut delta = true;

    // Process each flag in the va-args
    for f in va_flags(args) {
        let offset = flag_offset(f);
        let binary = flag_binary(f);

        assert!(offset < size);

        // !flag_has()
        if flags[offset] & binary == 0 {
            delta = false;
            break;
        }
    }

    delta
}

/// Clears multiple bitflags in a bitfield.
///
/// The flags specified in `...` are cleared in `flags`. The bitfield size is
/// supplied in `size`. true is returned when changes were made, false
/// otherwise.
///
/// WARNING: FLAG_END must be the final argument in the `...` list.
/// Port of `src/z-bitflag.c:flags_clear:460-487`.
pub fn flags_clear(flags: &mut [Bitflag], size: usize, args: &[VariadicArg]) -> bool {
    let mut delta = false;

    // Process each flag in the va-args
    for f in va_flags(args) {
        let offset = flag_offset(f);
        let binary = flag_binary(f);

        assert!(offset < size);

        // flag_has()
        if flags[offset] & binary != 0 {
            delta = true;
        }

        // flag_off()
        flags[offset] &= !binary;
    }

    delta
}

/// Sets multiple bitflags in a bitfield.
///
/// The flags specified in `...` are set in `flags`. The bitfield size is
/// supplied in `size`. true is returned when changes were made, false
/// otherwise.
///
/// WARNING: FLAG_END must be the final argument in the `...` list.
/// Port of `src/z-bitflag.c:flags_set:499-526`.
pub fn flags_set(flags: &mut [Bitflag], size: usize, args: &[VariadicArg]) -> bool {
    let mut delta = false;

    // Process each flag in the va-args
    for f in va_flags(args) {
        let offset = flag_offset(f);
        let binary = flag_binary(f);

        assert!(offset < size);

        // !flag_has()
        if flags[offset] & binary == 0 {
            delta = true;
        }

        // flag_on()
        flags[offset] |= binary;
    }

    delta
}

/// Wipes a bitfield, and then sets multiple bitflags.
///
/// The flags specified in `...` are set in `flags`, while all other flags are
/// cleared. The bitfield size is supplied in `size`.
///
/// WARNING: FLAG_END must be the final argument in the `...` list.
/// Port of `src/z-bitflag.c:flags_init:537-551`.
pub fn flags_init(flags: &mut [Bitflag], size: usize, args: &[VariadicArg]) {
    flag_wipe(flags, size);

    // Process each flag in the va-args
    for f in va_flags(args) {
        flag_on(flags, size, f);
    }
}

/// Computes the intersection of a bitfield and multiple bitflags.
///
/// The flags not specified in `...` are cleared in `flags`. The bitfield size
/// is supplied in `size`. true is returned when changes were made, false
/// otherwise.
///
/// WARNING: FLAG_END must be the final argument in the `...` list.
/// Port of `src/z-bitflag.c:flags_mask:563-589`.
pub fn flags_mask(flags: &mut [Bitflag], size: usize, args: &[VariadicArg]) -> bool {
    // Build the mask
    let mut mask = vec![0 as Bitflag; size];

    // Process each flag in the va-args
    for f in va_flags(args) {
        flag_on(&mut mask, size, f);
    }

    flag_inter(flags, &mask, size)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::state::{GameState, Log};

    struct NoLog;
    impl Log for NoLog {}

    #[test]
    fn the_header_macros_follow_the_c() {
        assert_eq!((FLAG_WIDTH, FLAG_START, FLAG_END), (8, 1, 0));
        assert_eq!(crate::types::misc::flag_size(0), 0);
        assert_eq!(crate::types::misc::flag_size(9), 2);
        assert_eq!(flag_max(3), 25);
        assert_eq!((flag_offset(1), flag_offset(8), flag_offset(9)), (0, 0, 1));
        assert_eq!(
            (flag_binary(1), flag_binary(8), flag_binary(9)),
            (1, 128, 1)
        );
        // below FLAG_START the C divides in size_t: no set can hold the offset
        assert_eq!(flag_offset(0), usize::MAX / 8);
        assert_eq!(flag_binary(0), 128);
    }

    #[test]
    fn flag_end_is_never_on_and_out_of_range_flags_trip_the_assert() {
        let set = [0xffu8; 2];
        assert!(!flag_has(&set, 2, FLAG_END));
        assert!(flag_has(&set, 2, 16));
        assert!(std::panic::catch_unwind(|| flag_has(&[0xff; 2], 2, 17)).is_err());
        assert!(std::panic::catch_unwind(|| flag_on(&mut [0; 2], 2, 0)).is_err());
        assert!(std::panic::catch_unwind(|| flag_off(&mut [0; 2], 2, -3)).is_err());
    }

    #[test]
    fn flag_next_from_flag_end_starts_at_the_beginning() {
        let mut set = [0u8; 3];
        assert_eq!(flag_next(&set, 3, FLAG_END), FLAG_END);
        flag_on(&mut set, 3, 10);
        assert_eq!(flag_next(&set, 3, FLAG_END), 10);
        assert_eq!(flag_next(&set, 3, 10), 10);
        assert_eq!(flag_next(&set, 3, 11), FLAG_END);
        assert_eq!(flag_next(&set, 0, FLAG_START), FLAG_END);
    }

    #[test]
    fn a_flag_list_ends_at_flag_end_or_at_its_own_end() {
        let mut set = [0u8; 2];
        let list = |flags: &[i64]| -> Vec<VariadicArg> {
            flags.iter().map(|&f| VariadicArg::Signed(f)).collect()
        };
        // FLAG_END stops the list: the 5 after it is not read
        assert!(flags_set(&mut set, 2, &list(&[2, 0, 5])));
        assert!(flag_has(&set, 2, 2) && !flag_has(&set, 2, 5));
        // an unsigned int argument is read as an int too
        assert!(flags_test(&set, 2, &[VariadicArg::Unsigned(2)]));
        // a list with no FLAG_END ends with the slice
        assert!(flags_test_all(&set, 2, &list(&[2])));
        assert!(
            std::panic::catch_unwind(|| flags_test(&[0u8; 2], 2, &[VariadicArg::Real(1.0)]))
                .is_err()
        );
    }

    #[test]
    fn the_dbg_forms_behave_as_the_plain_ones_in_range() {
        let (mut state, mut log) = (GameState::default(), NoLog);
        let mut set = [0u8; 2];
        assert!(flag_on_dbg(
            &mut state,
            &mut log,
            &mut set,
            2,
            9,
            Some(c"f"),
            Some(c"FLAG")
        ));
        assert!(!flag_on_dbg(
            &mut state,
            &mut log,
            &mut set,
            2,
            9,
            Some(c"f"),
            Some(c"FLAG")
        ));
        assert!(flag_has_dbg(
            &mut state,
            &mut log,
            &set,
            2,
            9,
            Some(c"f"),
            Some(c"FLAG")
        ));
        assert!(!flag_has_dbg(
            &mut state, &mut log, &set, 2, FLAG_END, None, None
        ));
    }

    #[test]
    fn an_out_of_range_dbg_call_quits() {
        // the quit goes through `quit_fmt`, which T2.7 ports; until then it is that
        // stub's `todo!()`, and after it the C never returns
        let result = std::panic::catch_unwind(|| {
            let (mut state, mut log) = (GameState::default(), NoLog);
            flag_has_dbg(
                &mut state,
                &mut log,
                &[0u8; 1],
                1,
                9,
                Some(c"f"),
                Some(c"FLAG"),
            )
        });
        assert!(result.is_err());
    }

    #[test]
    fn flags_mask_leaves_the_listed_flags_and_reports_a_change() {
        let mut set = [0xffu8; 2];
        let list: Vec<VariadicArg> = [3, 12, 0].iter().map(|&f| VariadicArg::Signed(f)).collect();
        assert!(flags_mask(&mut set, 2, &list));
        assert_eq!(set, [0b100, 0b1000]);
        assert!(!flags_mask(&mut set, 2, &list));
    }
}
