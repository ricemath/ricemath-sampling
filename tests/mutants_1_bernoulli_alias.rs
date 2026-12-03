//! Tests that separate small code changes (mutants) from the real code in the alias,
//! bernoulli, normal, uniform and float modules. Each test names the mutant it kills.
#![cfg(test)]

use ricemath_sampling::bernoulli::{bernoulli, poisson};
use ricemath_sampling::normal::{cholesky_lower, normal_truncated, unit_sphere};
use ricemath_sampling::{
    Error, Float, RandomSource, alias_build, standard_normal, uniform_below, uniform_fine,
};

/// Returns the same word forever and counts the draws.
struct Constant {
    word: u64,
    draws: u32,
}

impl RandomSource for Constant {
    fn next_u64(&mut self) -> u64 {
        self.draws += 1;
        self.word
    }
}

/// Returns the words of a list in order, then repeats the list; counts the draws.
struct Cycle<'a> {
    words: &'a [u64],
    draws: usize,
}

impl RandomSource for Cycle<'_> {
    fn next_u64(&mut self) -> u64 {
        let word = self.words.get(self.draws % self.words.len()).copied();
        self.draws += 1;
        word.unwrap_or(0)
    }
}

// alias.rs `split` (area < width to <=) and `pair` (mass < width to <=): the weight 2 of
// [1, 2, 3] has `w n = W` exactly, and after the first pairing the large column holds exactly `W`.
#[test]
fn alias_build_equal_to_mean_weight_and_exact_remainder() {
    let (mut threshold, mut alias, mut work) = ([0_u64; 3], [0_u32; 3], [0_u32; 3]);
    let total = alias_build(&[1, 2, 3], &mut threshold, &mut alias, &mut work);
    assert_eq!(total, Ok(6));
    assert_eq!(threshold, [3, 6, 6]);
    assert_eq!(alias, [2, 1, 2]);
}

// alias.rs `alias_weights_from_float`: the term of a weight at power 0 counts in the sum.
// 4095 * 2^52 + 1 * 2^52 = 2^64 is reached exactly at shift 52, so the shift is 51.
#[test]
fn alias_weights_from_float_sum_reaching_two_pow_64_exactly() {
    let mut scaled = [0_u64; 2];
    let lost = ricemath_sampling::alias::alias_weights_from_float(&[4095.0_f64, 1.0], &mut scaled);
    assert_eq!(lost, Ok(0));
    assert_eq!(scaled, [4095_u64 << 51, 1_u64 << 51]);
}

/// The type parameter is `&mut Constant` at the call: the draw goes through the forwarding impl.
fn draw_below_ten<R: RandomSource>(mut rng: R) -> Result<u64, Error> {
    uniform_below(10, &mut rng)
}

// uniform.rs `<impl RandomSource for &mut R>::next_u64`: the word passes through.
#[test]
fn reference_source_forwards_the_word() {
    let mut source = Constant {
        word: 3 << 62,
        draws: 0,
    };
    assert_eq!(draw_below_ten(&mut source), Ok(7));
    assert_eq!(source.draws, 1);
}

// uniform.rs `uniform_below`: `rounds += 1` to `*=` never reaches the limit. A word 0 is
// always rejected for n = 3, so the call must stop after exactly 64 words.
#[test]
fn uniform_below_stops_after_the_round_limit() {
    let mut source = Constant { word: 0, draws: 0 };
    let result = uniform_below(3, &mut source);
    assert!(matches!(result, Err(Error::NoConvergence { .. })));
    assert_eq!(source.draws, 64);
}

// uniform.rs `uniform_fine`: `zeros += 64` to `*=` never reaches the cap with zero words.
#[test]
fn uniform_fine_stops_on_zero_words() {
    let mut source = Constant { word: 0, draws: 0 };
    let v: f64 = uniform_fine(&mut source);
    assert_eq!(v.to_bits(), f64::MIN_POSITIVE.to_bits());
    assert_eq!(source.draws, 17);
}

// bernoulli.rs `bernoulli`: `covered >= frac_bits` to `<`. For p = 1/2 the first word 2^63 equals
// the digits, and no digit of p remains: the trial is false after one word.
#[test]
fn bernoulli_stops_when_no_digits_remain() {
    let words = [1_u64 << 63, u64::MAX];
    let mut source = Cycle {
        words: &words,
        draws: 0,
    };
    assert_eq!(bernoulli(0.5_f64, &mut source), Ok(false));
    assert_eq!(source.draws, 1);
}

// bernoulli.rs `poisson`: `sum > mean` to `>=`. The words [2^63, 0] make u = 1/2, so the first
// sum is exactly `-ln(1/2)`, which is the mean: the event count is not closed yet.
#[test]
fn poisson_sum_equal_to_mean_counts_the_event() {
    let words = [1_u64 << 63, 0];
    let mean = -libm::log(0.5);
    let mut source = Cycle {
        words: &words,
        draws: 0,
    };
    assert_eq!(poisson(mean, &mut source), Ok(1));
}

// float.rs `f64_decompose`: the sign bit is cleared, so -x and x have the same parts.
#[test]
fn decompose_ignores_the_sign() {
    assert_eq!((-1.0_f64).decompose(), (1_u64 << 52, -52));
    assert_eq!(1.0_f64.decompose(), (1_u64 << 52, -52));
    assert_eq!((-0.375_f64).decompose(), 0.375_f64.decompose());
}

// normal.rs `cholesky_lower`: a zero pivot is not positive definite.
#[test]
fn cholesky_rejects_a_zero_pivot() {
    let mut lower = [0.0_f64; 1];
    let result = cholesky_lower(&[0.0_f64], 1, &mut lower);
    assert!(matches!(result, Err(Error::InvalidInput { .. })));
}

// normal.rs `truncated_core`: `(2 pi).sqrt()` to `(2 + pi).sqrt()`. The width 2.3 is below
// sqrt(2 pi) = 2.5066 and above sqrt(2 + pi) = 2.2679, so the proposal is uniform over the
// interval and the word 0 gives a value at the lower end, not near 0.
#[test]
fn truncated_width_between_the_two_limits_uses_the_uniform_proposal() {
    let mut source = Constant { word: 0, draws: 0 };
    let z = normal_truncated(-1.2_f64, 1.1_f64, &mut source);
    assert!(matches!(z, Ok(v) if v < -1.0));
}

/// `n` times the double `y`, rounded once (the product of two doubles has one rounding).
fn rounded_multiple(y: f64, n: u32) -> f64 {
    y * f64::from(n)
}

// normal.rs `unit_sphere`: the Kahan correction is subtracted. With one repeated word every
// component is the same z, and the sum of n equal squares is one rounding of n y.
#[test]
fn unit_sphere_sum_of_squares_is_compensated() {
    let mut checked = 0_u32;
    for k in 0..64_u64 {
        let word = 0x9E37_79B9_7F4A_7C15_u64.wrapping_mul(k + 1);
        let z = standard_normal::<f64, _>(&mut Constant { word, draws: 0 });
        let Ok(z) = z else { continue };
        if z == 0.0 {
            continue;
        }
        for n in [3_u32, 5, 6, 7] {
            let mut out = [0.0_f64; 7];
            let slice = out
                .get_mut(..usize::try_from(n).unwrap_or(0))
                .unwrap_or_default();
            let mut source = Constant { word, draws: 0 };
            assert_eq!(unit_sphere(slice, &mut source), Ok(()));
            let radius = libm::sqrt(rounded_multiple(z * z, n));
            assert_eq!(
                out[0].to_bits(),
                (z / radius).to_bits(),
                "word {word:#x} n {n}"
            );
            checked += 1;
        }
    }
    assert!(checked > 100);
}
