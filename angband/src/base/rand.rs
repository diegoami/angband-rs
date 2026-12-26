#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

//! The random number generators of `z-rand.c`: the "complex" WELL1024a generator,
//! the "quick" linear congruential one, `Rand_div`'s rejection division, the
//! integer-table `Rand_normal` and the dice and bonus helpers built on them.
//!
//! Everything is integer arithmetic, as in the C (RULES 26): `u32` where the C
//! wraps, `i32` where it is a C `int` (wrapping, as on the oracle's x86-64). The C's
//! globals (`STATE`, `state_i`, `Rand_quick`, `Rand_value`, `rand_fixed`,
//! `rand_fixval` and `Rand_simple`'s static seed) are the fields of [`Rng`], the
//! one generator a game owns; the order of draws is the caller's (RULES 15).
//! `randint0`, `randint1`, `rand_spread` and `one_in_` (macros of `z-rand.h`) are
//! methods of [`Rng`].

use crate::types::misc::{Aspect, RandomValue};

/// `RAND_DEG`: the number of 32-bit integers of seed state (`z-rand.h:RAND_DEG:51`).
pub const RAND_DEG: usize = 32;
/// `MAX_RAND_DEPTH` (`z-rand.h:32`): the level at which `m_bonus` saturates.
pub const MAX_RAND_DEPTH: i32 = 128;

const RANDNOR_NUM: i16 = 256;
const RANDNOR_STD: i64 = 64;

/// `LCRNG(X)`, the simple generator's step (`z-rand.c:LCRNG:88`), `u32` wrapping.
fn lcrng(x: u32) -> u32 {
    x.wrapping_mul(1103515245).wrapping_add(12345)
}

/// One advance of the generator, kept when the feature `rng-trace` is on (the
/// C's `rng.log`, SPEC §4): the bound the caller asked for, the value the advance
/// produced (before the rejection test, as the patch logs it) and the function.
#[cfg(feature = "rng-trace")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RngDraw {
    pub bound: u32,
    pub result: u32,
    pub function: &'static str,
}

/// The one random-number state of a game: the C's `STATE`, `state_i`, `Rand_quick`,
/// `Rand_value`, `rand_fixed`, `rand_fixval` and `Rand_simple`'s `seed`
/// (`z-rand.c`). The fields the C saves keep the C's representation. Defined here so
/// that `crate::types::state::Rng`, the path every signature takes, is this struct
/// (STATE_HOMES, T2.37).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rng {
    /// `state_i`: the index of the WELL state's current entry.
    pub state_i: u32,
    /// `STATE`: the complex generator's 32 words.
    pub state: [u32; RAND_DEG],
    /// `Rand_quick`: true while the simple generator is in use (the C starts true).
    pub rand_quick: bool,
    /// `Rand_value`: the simple generator's seed.
    pub rand_value: u32,
    /// `rand_fixed` and `rand_fixval`: `rand_fix`'s fixed draws (a test seam).
    rand_fixed: bool,
    rand_fixval: u32,
    /// The `static seed` of `Rand_simple`.
    simple_seed: u32,
    /// Every advance since the log was last taken (feature `rng-trace`).
    #[cfg(feature = "rng-trace")]
    pub draws: Vec<RngDraw>,
}

impl Default for Rng {
    /// The C's initial values: zero state, `Rand_quick = true`, `Rand_value = 0`.
    fn default() -> Self {
        Self {
            state_i: 0,
            state: [0; RAND_DEG],
            rand_quick: true,
            rand_value: 0,
            rand_fixed: false,
            rand_fixval: 0,
            simple_seed: 0,
            #[cfg(feature = "rng-trace")]
            draws: Vec::new(),
        }
    }
}

/// `struct random_chance_s`, typedef `random_chance` (`z-rand.h:random_chance_s:46-49`):
/// a chance such as 8 in 125.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RandomChance {
    pub numerator: i32,
    pub denominator: i32,
}

impl Rng {
    /// `WELLRNG1024a` (`z-rand.c:WELLRNG1024a:69-77`): the next 32-bit output.
    fn well(&mut self) -> u32 {
        let i = self.state_i as usize;
        let at = |offset: usize| (i + offset) & 0x1f;
        let z0 = self.state[at(31)];
        let z1 = self.state[i] ^ mat0pos(8, self.state[at(3)]);
        let z2 = mat0neg(19, self.state[at(24)]) ^ mat0neg(14, self.state[at(10)]);
        self.state[i] = z1 ^ z2;
        self.state[at(31)] = mat0neg(11, z0) ^ mat0neg(7, z1) ^ mat0neg(13, z2);
        self.state_i = at(31) as u32;
        self.state[self.state_i as usize]
    }

    #[cfg(feature = "rng-trace")]
    fn log(&mut self, bound: u32, result: u32, function: &'static str) {
        self.draws.push(RngDraw {
            bound,
            result,
            function,
        });
    }

    #[cfg(not(feature = "rng-trace"))]
    fn log(&mut self, _bound: u32, _result: u32, _function: &'static str) {}

    /// `randint0(M)` (`z-rand.h:randint0:75`): uniform in `0 <= X < M`.
    pub fn randint0(&mut self, m: i32) -> i32 {
        rand_div(self, m as u32) as i32
    }

    /// `randint1(M)` (`z-rand.h:randint1:83`): uniform in `1 <= X <= M`.
    pub fn randint1(&mut self, m: i32) -> i32 {
        (rand_div(self, m as u32) as i32).wrapping_add(1)
    }

    /// `rand_spread(A, D)` (`z-rand.h:rand_spread:92`): uniform in `A - D <= X <= A + D`.
    pub fn rand_spread(&mut self, a: i32, d: i32) -> i32 {
        let draw = self.randint0(1i32.wrapping_add(d).wrapping_add(d));
        a.wrapping_add(draw).wrapping_sub(d)
    }

    /// `one_in_(x)` (`z-rand.h:one_in_:97`): true one time in `x`.
    pub fn one_in_(&mut self, x: i32) -> bool {
        self.randint0(x) == 0
    }
}

/// `MAT0POS(t, v)`.
fn mat0pos(t: u32, v: u32) -> u32 {
    v ^ (v >> t)
}

/// `MAT0NEG(t, v)` for a negative `t`: `v ^ (v << -t)`; `shift` is `-t`.
fn mat0neg(shift: u32, v: u32) -> u32 {
    v ^ (v << shift)
}

/// The normal distribution table of `Rand_normal` (`z-rand.c:Rand_normal_table:216-250`).
const RAND_NORMAL_TABLE: [i16; 256] = [
    206, 613, 1022, 1430, 1838, 2245, 2652, 3058, //
    3463, 3867, 4271, 4673, 5075, 5475, 5874, 6271, //
    6667, 7061, 7454, 7845, 8234, 8621, 9006, 9389, //
    9770, 10148, 10524, 10898, 11269, 11638, 12004, 12367, //
    12727, 13085, 13440, 13792, 14140, 14486, 14828, 15168, //
    15504, 15836, 16166, 16492, 16814, 17133, 17449, 17761, //
    18069, 18374, 18675, 18972, 19266, 19556, 19842, 20124, //
    20403, 20678, 20949, 21216, 21479, 21738, 21994, 22245, //
    22493, 22737, 22977, 23213, 23446, 23674, 23899, 24120, //
    24336, 24550, 24759, 24965, 25166, 25365, 25559, 25750, //
    25937, 26120, 26300, 26476, 26649, 26818, 26983, 27146, //
    27304, 27460, 27612, 27760, 27906, 28048, 28187, 28323, //
    28455, 28585, 28711, 28835, 28955, 29073, 29188, 29299, //
    29409, 29515, 29619, 29720, 29818, 29914, 30007, 30098, //
    30186, 30272, 30356, 30437, 30516, 30593, 30668, 30740, //
    30810, 30879, 30945, 31010, 31072, 31133, 31192, 31249, //
    31304, 31358, 31410, 31460, 31509, 31556, 31601, 31646, //
    31688, 31730, 31770, 31808, 31846, 31882, 31917, 31950, //
    31983, 32014, 32044, 32074, 32102, 32129, 32155, 32180, //
    32205, 32228, 32251, 32273, 32294, 32314, 32333, 32352, //
    32370, 32387, 32404, 32420, 32435, 32450, 32464, 32477, //
    32490, 32503, 32515, 32526, 32537, 32548, 32558, 32568, //
    32577, 32586, 32595, 32603, 32611, 32618, 32625, 32632, //
    32639, 32645, 32651, 32657, 32662, 32667, 32672, 32677, //
    32682, 32686, 32690, 32694, 32698, 32702, 32705, 32708, //
    32711, 32714, 32717, 32720, 32722, 32725, 32727, 32729, //
    32731, 32733, 32735, 32737, 32739, 32740, 32742, 32743, //
    32745, 32746, 32747, 32748, 32749, 32750, 32751, 32752, //
    32753, 32754, 32755, 32756, 32757, 32757, 32758, 32758, //
    32759, 32760, 32760, 32761, 32761, 32761, 32762, 32762, //
    32763, 32763, 32763, 32764, 32764, 32764, 32764, 32765, //
    32765, 32765, 32765, 32766, 32766, 32766, 32766, 32767, //
];

/// Initialize the complex RNG using a new seed.
/// Port of `src/z-rand.c:Rand_state_init:104-126`.
pub fn rand_state_init(rng: &mut Rng, seed: u32) {
    // Seed the table
    rng.state[0] = seed;
    // Propagate the seed
    for i in 1..RAND_DEG {
        rng.state[i] = lcrng(rng.state[i - 1]);
    }
    // Cycle the table ten times per degree
    for _ in 0..RAND_DEG * 10 {
        // Acquire the next index
        let j = ((rng.state_i as usize) + 1) % RAND_DEG;
        // Update the table, extract an entry
        rng.state[j] = rng.state[j].wrapping_add(rng.state[rng.state_i as usize]);
        // Advance the index
        rng.state_i = j as u32;
    }
}

/// Initialise the RNG, from the wall clock and the process id as the C does on Unix.
/// Wall time reaches play only here, in a live game; a replay seeds explicitly.
/// Port of `src/z-rand.c:Rand_init:131-154`.
pub fn rand_init(rng: &mut Rng) {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs());
    rand_init_with(rng, now as u32, std::process::id());
}

/// `Rand_init` with the time and the process id given (`time(NULL)`, `getpid()`).
pub fn rand_init_with(rng: &mut Rng, time: u32, pid: u32) {
    // Init RNG
    if rng.rand_quick {
        // Basic seed, mutated on Unix machines: (seed >> 3) * (getpid() << 1)
        let seed = (time >> 3).wrapping_mul(pid.wrapping_shl(1));
        // Use the complex RNG
        rng.rand_quick = false;
        // Seed the "complex" RNG
        rand_state_init(rng, seed);
    }
}

/// Extract a "random" number from 0 to m - 1, via division.
///
/// This method selects "random" 28-bit numbers, and then uses division to drop
/// those numbers into "m" different partitions, plus a small non-partition to
/// reduce bias, taking as the final value the first "good" partition that a
/// number falls into. It has no bias, and is potentially non-terminating.
/// Port of `src/z-rand.c:Rand_div:168-213`.
pub fn rand_div(rng: &mut Rng, m: u32) -> u32 {
    // Division by zero will result if m is larger than 0x10000000
    assert!(m <= 0x10000000);
    // Simple case
    if m <= 1 {
        return 0;
    }
    if rng.rand_fixed {
        return rng.rand_fixval.wrapping_mul(1000).wrapping_mul(m - 1) / (100 * 1000);
    }
    // Partition size
    let n = 0x10000000 / m;
    loop {
        let r = if rng.rand_quick {
            // Use a simple RNG: cycle the generator
            rng.rand_value = lcrng(rng.rand_value);
            rng.rand_value
        } else {
            // Use a complex RNG: get the next pseudorandom number
            rng.well()
        };
        // Mutate a 28-bit "random" number
        let r = ((r >> 4) & 0x0FFFFFFF) / n;
        // This actual advance is logged even if the result is rejected
        rng.log(m, r, "Rand_div");
        // Done
        if r < m {
            return r;
        }
    }
}

/// Generate a random integer number of NORMAL distribution
///
/// The table is used to generate a psuedo-normal distribution, in a manner which
/// is much faster than calling a transcendental function. Entry 64 * N represents
/// the number of times out of 32767 that a random variable with normal
/// distribution will fall within N standard deviations of the mean. The final
/// entry is "faked" so that every value is strictly less than four standard
/// deviations away. The binary search takes up to 16 quick iterations.
/// Port of `src/z-rand.c:Rand_normal:287-320`.
pub fn rand_normal(rng: &mut Rng, mean: i32, stand: i32) -> i16 {
    let mut low: i16 = 0;
    let mut high: i16 = RANDNOR_NUM;
    // Paranoia
    if stand < 1 {
        return mean as i16;
    }
    // Roll for probability
    let tmp = rng.randint0(32768) as i16;
    // Binary Search
    while low < high {
        let mid = (i32::from(low) + i32::from(high)) >> 1;
        // Move right if forced
        if RAND_NORMAL_TABLE[mid as usize] < tmp {
            low = (mid + 1) as i16;
        } else {
            high = mid as i16;
        }
    }
    // Convert the index into an offset
    let offset = (i64::from(stand) * i64::from(low) / RANDNOR_STD) as i16;
    // One half should be negative
    if rng.one_in_(2) {
        return mean.wrapping_sub(i32::from(offset)) as i16;
    }
    // One half should be positive
    mean.wrapping_add(i32::from(offset)) as i16
}

/// Choose an integer from a distribution where we know the mean and approximate
/// upper and lower bounds.
///
/// The imagined distribution is divided into two halves, above and below the
/// mean; the bounds are treated as the given number of standard deviations from
/// the mean (`stand_u` and `stand_l` are 10 times that number). The function
/// chooses an integer from a normal distribution and scales it to fit.
/// Port of `src/z-rand.c:Rand_sample:335-351`.
pub fn rand_sample(
    rng: &mut Rng,
    mean: i32,
    upper: i32,
    lower: i32,
    stand_u: i32,
    stand_l: i32,
) -> i32 {
    let mut pick = i32::from(rand_normal(rng, 0, 1000));
    // Scale to fit
    if pick > 0 {
        // Positive pick, scale up
        pick = pick.wrapping_mul(upper.wrapping_sub(mean));
        pick /= 100i32.wrapping_mul(stand_u);
    } else if pick < 0 {
        // Negative pick, scale down
        pick = pick.wrapping_mul(mean.wrapping_sub(lower));
        pick /= 100i32.wrapping_mul(stand_l);
    }
    mean.wrapping_add(pick)
}

/// Generates damage for "2d6" style dice rolls
/// Port of `src/z-rand.c:damroll:356-366`.
pub fn damroll(rng: &mut Rng, num: i32, sides: i32) -> i32 {
    let mut sum: i32 = 0;
    if sides <= 0 {
        return 0;
    }
    for _ in 0..num {
        sum = sum.wrapping_add(rng.randint1(sides));
    }
    sum
}

/// Calculation helper function for damroll
/// Port of `src/z-rand.c:damcalc:373-385`.
pub fn damcalc(rng: &mut Rng, num: i32, sides: i32, dam_aspect: Aspect) -> i32 {
    match dam_aspect {
        Aspect::MAXIMISE | Aspect::EXTREMIFY => num.wrapping_mul(sides),
        Aspect::RANDOMISE => damroll(rng, num, sides),
        Aspect::MINIMISE => num,
        Aspect::AVERAGE => num.wrapping_mul(sides.wrapping_add(1)) / 2,
    }
}

/// Generates a random signed long integer X where `A` <= X <= `B`.
/// The integer X falls along a uniform distribution.
///
/// Note that "rand_range(0, N-1)" == "randint0(N)".
/// Port of `src/z-rand.c:rand_range:394-400`.
pub fn rand_range(rng: &mut Rng, a: i32, b: i32) -> i32 {
    if a == b {
        return a;
    }
    assert!(a < b);
    a.wrapping_add(rand_div(rng, 1i32.wrapping_add(b).wrapping_sub(a) as u32) as i32)
}

// `simulate_division` (`src/z-rand.c:simulate_division:405-412`, static): division,
// possibly rounding up or down depending on the size of the remainder and chance.
fn simulate_division(rng: &mut Rng, dividend: i32, divisor: i32) -> i32 {
    let mut quotient = dividend / divisor;
    let remainder = dividend % divisor;
    if rng.randint0(divisor) < remainder {
        quotient += 1;
    }
    quotient
}

/// Help determine an "enchantment bonus" for an object.
///
/// To avoid floating point but still provide a smooth distribution of bonuses, the
/// results of division are rounded so as to "average" the correct value. It uses
/// `Rand_normal` to choose values from a normal distribution whose mean moves from
/// zero towards the max as the level increases, whose standard deviation is 1/4 of
/// the max, and whose values are forced to lie between zero and the max, inclusive.
/// (The C's table of sample distributions is at `z-rand.c:431-452`.)
/// Port of `src/z-rand.c:m_bonus:455-478`.
pub fn m_bonus(rng: &mut Rng, max: i32, level: i32) -> i16 {
    // Make sure level is reasonable
    let level = if level >= MAX_RAND_DEPTH {
        MAX_RAND_DEPTH - 1
    } else {
        level
    };
    // The bonus approaches max as level approaches MAX_RAND_DEPTH
    let bonus = simulate_division(rng, max.wrapping_mul(level), MAX_RAND_DEPTH);
    // The standard deviation is 1/4 of the max
    let stand = simulate_division(rng, max, 4);
    // Choose a value
    let value = i32::from(rand_normal(rng, bonus, stand));
    // Return, enforcing the min and max values
    if value < 0 {
        0
    } else if value > max {
        max as i16
    } else {
        value as i16
    }
}

/// Calculation helper function for m_bonus
/// Port of `src/z-rand.c:m_bonus_calc:484-496`.
pub fn m_bonus_calc(rng: &mut Rng, max: i32, level: i32, bonus_aspect: Aspect) -> i16 {
    match bonus_aspect {
        Aspect::EXTREMIFY | Aspect::MAXIMISE => max as i16,
        Aspect::RANDOMISE => m_bonus(rng, max, level),
        Aspect::MINIMISE => 0,
        Aspect::AVERAGE => (max.wrapping_mul(level) / MAX_RAND_DEPTH) as i16,
    }
}

/// Deterministic minimum in `src/z-rand.c:randcalc:502-514`.
pub(crate) fn randcalc_min(v: RandomValue) -> i32 {
    v.base.wrapping_add(v.dice)
}

/// Deterministic maximum in `src/z-rand.c:randcalc:502-514`, including
/// the signed 16-bit return of `m_bonus_calc`.
pub(crate) fn randcalc_max(v: RandomValue) -> i32 {
    v.base
        .wrapping_add(v.dice.wrapping_mul(v.sides))
        .wrapping_add(i32::from(v.m_bonus as i16))
}

/// Calculation helper function for random_value structs
/// Port of `src/z-rand.c:randcalc:502-514`.
pub fn randcalc(rng: &mut Rng, v: RandomValue, level: i32, rand_aspect: Aspect) -> i32 {
    match rand_aspect {
        Aspect::MINIMISE => randcalc_min(v),
        Aspect::MAXIMISE => randcalc_max(v),
        Aspect::EXTREMIFY => {
            let min = randcalc_min(v);
            let max = randcalc_max(v);
            if min.wrapping_abs() > max.wrapping_abs() {
                min
            } else {
                max
            }
        }
        Aspect::RANDOMISE | Aspect::AVERAGE => {
            let dmg = damcalc(rng, v.dice, v.sides, rand_aspect);
            let bonus = m_bonus_calc(rng, v.m_bonus, level, rand_aspect);
            v.base.wrapping_add(dmg).wrapping_add(i32::from(bonus))
        }
    }
}

/// Test to see if a value is within a random_value's range
/// Port of `src/z-rand.c:randcalc_valid:520-528`.
pub fn randcalc_valid(rng: &mut Rng, v: RandomValue, test: i32) -> bool {
    if test < randcalc(rng, v, 0, Aspect::MINIMISE) {
        false
    } else {
        test <= randcalc(rng, v, 0, Aspect::MAXIMISE)
    }
}

/// Test to see if a random_value actually varies
/// Port of `src/z-rand.c:randcalc_varies:533-536`.
pub fn randcalc_varies(rng: &mut Rng, v: RandomValue) -> bool {
    randcalc(rng, v, 0, Aspect::MINIMISE) != randcalc(rng, v, 0, Aspect::MAXIMISE)
}

/// Roll on a random chance and check for success.
/// Port of `src/z-rand.c:random_chance_check:543-547`.
pub fn random_chance_check(rng: &mut Rng, c: RandomChance) -> bool {
    // Calculated so that high rolls pass the check
    rng.randint0(c.denominator) >= c.denominator.wrapping_sub(c.numerator)
}

/// Scales a random chance to use the denominator provided in the scale argument
/// and returns the appropriate numerator. For example, a chance of 7 / 13 (53.8%)
/// with scale 100 would be 53.
/// Port of `src/z-rand.c:random_chance_scaled:558-561`.
pub fn random_chance_scaled(c: RandomChance, scale: i32) -> i32 {
    scale.wrapping_mul(c.numerator) / c.denominator
}

/// Cause the output from Rand_div() to be fixed rather than random: `val` is the
/// percent of the maximum value that Rand_div() will return, 0 to 100.
/// Port of `src/z-rand.c:rand_fix:569-573`.
pub fn rand_fix(rng: &mut Rng, val: u32) {
    rng.rand_fixed = true;
    rng.rand_fixval = val;
}

/// Another simple RNG that does not use any of the above state (so can be used
/// without disturbing the game's RNG state). Its seed mixes the wall clock and the
/// process id on Unix; `rand_simple_with` takes them as arguments.
/// Port of `src/z-rand.c:Rand_simple:579-592`.
pub fn rand_simple(rng: &mut Rng, m: u32) -> u32 {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs());
    rand_simple_with(rng, m, now as u32, std::process::id())
}

/// `Rand_simple` with `time(NULL)` and `getpid()` given.
pub fn rand_simple_with(rng: &mut Rng, m: u32, time: u32, pid: u32) -> u32 {
    rng.simple_seed = lcrng(rng.simple_seed % m).wrapping_add((time << 16) ^ time ^ pid);
    let result = rng.simple_seed % m;
    rng.log(m, result, "Rand_simple");
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rand_fix_makes_rand_div_a_fixed_percentage_of_its_range() {
        let mut rng = Rng::default();
        rand_fix(&mut rng, 50);
        // (50 * 1000 * (m - 1)) / (100 * 1000), the C's expression
        assert_eq!(rand_div(&mut rng, 101), 50);
        assert_eq!(rand_div(&mut rng, 1), 0);
        rand_fix(&mut rng, 100);
        assert_eq!(rand_div(&mut rng, 11), 10);
    }

    #[test]
    fn the_initial_state_is_the_c_s_and_init_switches_to_the_complex_generator() {
        let mut rng = Rng::default();
        assert!(rng.rand_quick);
        assert_eq!(
            (rng.rand_value, rng.state_i, rng.state),
            (0, 0, [0; RAND_DEG])
        );
        rand_init_with(&mut rng, 80, 7);
        assert!(!rng.rand_quick);
        // seed = (80 >> 3) * (7 << 1)
        let mut expected = Rng::default();
        rand_state_init(&mut expected, 10 * 14);
        assert_eq!(rng.state, expected.state);
        // a second Rand_init does nothing once the complex generator is in use
        let before = rng.clone();
        rand_init_with(&mut rng, 1_000_000, 99);
        assert_eq!(rng, before);
    }

    #[test]
    fn rand_normal_without_a_deviation_is_its_mean_and_draws_nothing() {
        let mut rng = Rng::default();
        let before = rng.clone();
        assert_eq!(rand_normal(&mut rng, 77, 0), 77);
        assert_eq!(rng, before);
    }

    #[test]
    fn the_aspects_that_draw_nothing_leave_the_state_alone() {
        let mut rng = Rng::default();
        let before = rng.clone();
        let value = RandomValue {
            base: 2,
            dice: 3,
            sides: 6,
            m_bonus: 4,
        };
        assert_eq!(randcalc(&mut rng, value, 40, Aspect::MINIMISE), 2 + 3);
        assert_eq!(randcalc(&mut rng, value, 40, Aspect::MAXIMISE), 2 + 18 + 4);
        assert_eq!(
            randcalc(&mut rng, value, 40, Aspect::AVERAGE),
            2 + 3 * 7 / 2 + 4 * 40 / 128
        );
        assert_eq!(rng, before);
    }

    #[test]
    fn deterministic_bounds_wrap_and_narrow_the_maximum_bonus() {
        let value = RandomValue {
            base: i32::MAX,
            dice: 2,
            sides: i32::MAX,
            m_bonus: 65_533,
        };
        assert_eq!(randcalc_min(value), i32::MIN + 1);
        assert_eq!(randcalc_max(value), i32::MAX - 5);
    }

    #[cfg(feature = "rng-trace")]
    #[test]
    fn every_advance_is_logged_including_a_rejected_division_result() {
        let mut rng = Rng::default();
        rand_state_init(&mut rng, 1);
        rng.rand_quick = false;
        let value = rand_div(&mut rng, 3);
        // every logged advance carries the bound; the last one is the accepted value
        assert!(!rng.draws.is_empty());
        assert!(rng
            .draws
            .iter()
            .all(|draw| draw.bound == 3 && draw.function == "Rand_div"));
        assert_eq!(rng.draws.last().unwrap().result, value);
        // a bound of 1 or less does not advance the generator and is not logged
        let before = rng.draws.len();
        rand_div(&mut rng, 1);
        assert_eq!(rng.draws.len(), before);
        // Rand_simple is logged under its own name
        rand_simple_with(&mut rng, 17, 0, 1);
        assert_eq!(rng.draws.last().unwrap().function, "Rand_simple");
    }
}
