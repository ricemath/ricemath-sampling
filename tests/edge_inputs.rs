//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.
#![cfg(test)]

#[path = "common/rng.rs"]
mod rng;

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_sampling::alias::{alias_build_float, alias_weights_from_float};
use ricemath_sampling::bernoulli::{binomial, hypergeometric, multinomial, poisson};
use ricemath_sampling::directional::von_mises;
use ricemath_sampling::gamma::{dirichlet, fisher_f};
use ricemath_sampling::normal::{
    cholesky_lower, multivariate_normal, normal_between, normal_truncated, unit_ball, unit_sphere,
};
use ricemath_sampling::stratified::{jittered_grid, latin_hypercube_centered};
use ricemath_sampling::subset::{reservoir_skip_next, reservoir_skip_start};
use ricemath_sampling::*;
use rng::SplitMix64;
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// The whole numbers: 0, -1 as the largest value, the smallest and largest values of the types.
const WHOLE: [u64; 9] = [
    0,
    1,
    2,
    u64::MAX,
    u64::MAX - 1,
    1 << 63,
    (1 << 63) - 1,
    u32::MAX as u64,
    (1 << 32) + 1,
];

/// A fixed random source for each call.
fn r() -> SplitMix64 {
    rng::seeded("edge/s24301").0
}

/// A whole number as `usize`, `u32`: the largest value when it does not fit.
fn us(x: u64) -> usize {
    usize::try_from(x).unwrap_or(usize::MAX)
}

fn u3(x: u64) -> u32 {
    u32::try_from(x).unwrap_or(u32::MAX)
}

/// An `f64` special value as `f32`.
fn f(x: f64) -> f32 {
    f32::from_f64(x)
}

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

/// The same for whole-number arguments.
fn whole_sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [u64; N],
    call: impl Fn([u64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in WHOLE {
                for y in WHOLE {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(&format!("{name}{a:?}"), &[], || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

macro_rules! whole_sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(whole_sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

// not here: latin_hypercube_centred: a deprecated name of latin_hypercube_centered, the same code
// not here: with_scalar_kernel: it exists only with the feature `simd` and has no number argument
// not here: batch_kernel: it has no argument, and it gives a text
// not here: error_kind: a function of the C interface only, with a status code and no float
// not here: error_kind_name: a function of the C interface only, with a status code and no float
// not here: version: a function of the C interface only, with no argument
// not here: shuffle_u64: the C name of shuffle; shuffle has no number argument (a list of items)
// not here: uniform_open_batch: its words are whole numbers, swept in uniform_open

#[test]
fn inversion_samplers() {
    sweeps! {
        exponential(rate = 1.5) => exponential::<f64, _>(rate, &mut r());
        weibull(shape = 1.5, scale = 2.0) => weibull::<f64, _>(shape, scale, &mut r());
        gumbel(location = 0.5, scale = 2.0) => gumbel::<f64, _>(location, scale, &mut r());
        logistic(location = 0.5, scale = 2.0) => logistic::<f64, _>(location, scale, &mut r());
        cauchy(location = 0.5, scale = 2.0) => cauchy::<f64, _>(location, scale, &mut r());
        pareto(shape = 2.5, scale = 2.0) => pareto::<f64, _>(shape, scale, &mut r());
    }
}

#[test]
fn normal_samplers() {
    sweeps! {
        normal(mean = 0.5, sd = 2.0) => normal::<f64, _>(mean, sd, &mut r());
        normal_tail(a = 3.5) => normal_tail::<f64, _>(a, &mut r());
        normal_truncated(lower = -1.5, upper = 2.5) => normal_truncated::<f64, _>(lower, upper, &mut r());
        normal_between(mean = 0.5, sd = 2.0, lower = -1.5, upper = 4.5)
            => normal_between::<f64, _>(mean, sd, lower, upper, &mut r());
        von_mises(location = 0.5, concentration = 2.5) => von_mises::<f64, _>(location, concentration, &mut r());
        cholesky_lower(a = 4.0, b = 1.0, c = 3.0) => {
            let mut lower = [0.0; 4];
            cholesky_lower(&[a, b, b, c], 2, &mut lower).map(|()| lower)
        };
        multivariate_normal(m = 0.5, l = 1.5, o = 0.25) => {
            let mut out = [0.0; 2];
            multivariate_normal(&[m, m], &[l, 0.0, o, l], &mut out, &mut r()).map(|()| out)
        };
    }
}

#[test]
fn gamma_samplers() {
    sweeps! {
        gamma(shape = 2.5, scale = 2.0) => gamma::<f64, _>(shape, scale, &mut r());
        beta(a = 2.5, b = 1.5) => beta::<f64, _>(a, b, &mut r());
        chi_squared(k = 3.5) => chi_squared::<f64, _>(k, &mut r());
        student_t(k = 3.5) => student_t::<f64, _>(k, &mut r());
        fisher_f(d1 = 3.5, d2 = 6.5) => fisher_f::<f64, _>(d1, d2, &mut r());
        dirichlet(a = 0.5, b = 1.5, c = 2.5) => {
            let mut out = [0.0; 3];
            dirichlet(&[a, b, c], &mut out, &mut r()).map(|()| out)
        };
    }
}

#[test]
fn discrete_samplers_with_float_arguments() {
    sweeps! {
        bernoulli(p = 0.3) => bernoulli::<f64, _>(p, &mut r());
        geometric(p = 0.3) => geometric::<f64, _>(p, &mut r());
        poisson(mean = 4.5) => poisson::<f64, _>(mean, &mut r());
        binomial(p = 0.3) => binomial::<f64, _>(40, p, &mut r());
        multinomial(a = 0.2, b = 0.3, c = 0.5) => {
            let mut out = [0u64; 3];
            multinomial(20, &[a, b, c], &mut out, &mut r()).map(|()| out)
        };
        alias_weights_from_float(a = 0.2, b = 1.3, c = 0.5) => {
            let mut scaled = [0u64; 3];
            alias_weights_from_float(&[a, b, c], &mut scaled).map(|t| (t, scaled))
        };
        alias_build_float(a = 0.2, b = 1.3, c = 0.5) => {
            let (mut s, mut t, mut al, mut w) = ([0u64; 3], [0u64; 3], [0u32; 3], [0u32; 3]);
            alias_build_float(&[a, b, c], &mut s, &mut t, &mut al, &mut w).map(|n| (n, t, al))
        };
        reservoir_skip_next(w = 0.5) => {
            let mut w = w;
            reservoir_skip_next(4, &mut w, &mut r()).map(|v| (v, w))
        };
        // The stored keys are the state of the reservoir that the caller got from earlier offers, not an argument.
        weighted_reservoir_offer(weight = 0.5) => {
            let (mut items, mut keys, mut len) = ([0u64; 2], [-0.25; 2], 2usize);
            weighted_reservoir_offer(&mut items, &mut keys, &mut len, 9, weight, &mut r()).map(|()| (items, keys, len))
        };
    }
}

#[test]
fn uniform_and_direction_with_float_results() {
    // uniform_open and uniform_fine have whole-number or no arguments; their results never are NaN.
    for bits in WHOLE {
        let v = uniform_open::<f64>(bits);
        assert!(v > 0.0 && v < 1.0, "uniform_open({bits}) gave {v:?}");
        let v = uniform_open::<f32>(bits);
        assert!(v > 0.0 && v < 1.0, "uniform_open({bits}) as f32 gave {v:?}");
    }
    assert!(uniform_fine::<f64, _>(&mut r()).is_finite());
    for k in [u64::MAX, 0, 1, 1 << 63] {
        let x = reservoir_skip_start::<f64, _>(k, &mut r());
        run("reservoir_skip_start", &[], || x);
    }
    assert!(standard_normal::<f64, _>(&mut r()).is_ok_and(f64::is_finite));
}

#[test]
fn whole_number_functions() {
    whole_sweeps! {
        uniform_below(n = 10) => uniform_below(n, &mut r());
        bernoulli_ratio(a = 1, b = 3) => bernoulli_ratio(a, b, &mut r());
        hypergeometric(pop = 50, succ = 20, draws = 10) => hypergeometric(pop, succ, draws, &mut r());
        binomial(n = 10) => binomial::<f64, _>(n, 0.3, &mut r());
        choose_sorted(n = 100) => {
            let mut out = [0u64; 3];
            choose_sorted(n, &mut out, &mut r()).map(|()| out)
        };
        reservoir_offer(seen = 5, item = 9) => {
            let (mut items, mut seen) = ([0u64; 3], seen);
            reservoir_offer(&mut items, &mut seen, item, &mut r()).map(|v| (v, items, seen))
        };
        reservoir_skip_next(k = 4) => {
            let mut w = 0.5;
            reservoir_skip_next(k, &mut w, &mut r()).map(|v| (v, w))
        };
        reservoir_skip_start(k = 4) => reservoir_skip_start::<f64, _>(k, &mut r());
        multinomial(n = 20) => {
            let mut out = [0u64; 3];
            multinomial(n, &[0.2_f64, 0.3, 0.5], &mut out, &mut r()).map(|()| out)
        };
        alias_build(a = 3, b = 1, c = 4) => {
            let (mut t, mut al, mut w) = ([0u64; 3], [0u32; 3], [0u32; 3]);
            alias_build(&[a, b, c], &mut t, &mut al, &mut w).map(|n| (n, t, al))
        };
        alias_sample(total = 8, t = 3) => alias_sample(&[t, 4, 2], &[1, 2, 0], total, &mut r());
        latin_hypercube(n = 4, perm_value = 0) => {
            let (mut out, mut perm) = ([0.0_f64; 8], [u3(perm_value); 4]);
            latin_hypercube(us(n), &mut out, &mut perm, &mut r()).map(|()| out)
        };
        latin_hypercube_centered(n = 4) => {
            let (mut out, mut perm) = ([0.0_f64; 8], [0u32; 4]);
            latin_hypercube_centered(us(n), &mut out, &mut perm, &mut r()).map(|()| out)
        };
        jittered_grid(k = 3, d = 2) => {
            let mut out = [0.0_f64; 18];
            jittered_grid(u3(k), us(d), &mut out, &mut r()).map(|()| out)
        };
        cholesky_lower(n = 2) => {
            let mut lower = [0.0_f64; 4];
            cholesky_lower(&[4.0, 1.0, 1.0, 3.0], us(n), &mut lower).map(|()| lower)
        };
        shuffle(len = 4) => {
            let mut items = [1u8, 2, 3, 4];
            let take = (us(len)).min(4);
            shuffle(&mut items[..take], &mut r()).map(|()| items)
        };
        weighted_reservoir_offer(item = 5, len = 1) => {
            let (mut items, mut keys, mut len) = ([0u64; 2], [0.5_f64; 2], us(len));
            weighted_reservoir_offer(&mut items, &mut keys, &mut len, item, 1.5, &mut r()).map(|()| (items, len))
        };
    }
}

#[test]
fn empty_lists_and_lists_of_a_wrong_length() {
    let mut r = r();
    let mut none64: [u64; 0] = [];
    let mut nonef: [f64; 0] = [];
    let empty: [f64; 0] = [];
    let mut three = [0.0_f64; 3];
    let mut ints = [0u64; 3];
    run("stratified", &[], || stratified(&mut nonef, &mut r));
    run("unit_sphere", &[], || unit_sphere(&mut nonef, &mut r));
    run("unit_ball", &[], || unit_ball(&mut nonef, &mut r));
    run("shuffle", &[], || shuffle(&mut none64, &mut r));
    run("choose_sorted", &[], || {
        choose_sorted(5, &mut none64, &mut r)
    });
    run("choose_sorted", &[], || choose_sorted(2, &mut ints, &mut r));
    run("multinomial", &[], || {
        multinomial(5, &empty, &mut none64, &mut r)
    });
    run("multinomial", &[], || {
        multinomial(5, &[0.5_f64, 0.5], &mut ints, &mut r)
    });
    run("dirichlet", &[], || dirichlet(&empty, &mut nonef, &mut r));
    run("dirichlet", &[], || {
        dirichlet(&[1.0_f64, 2.0], &mut three, &mut r)
    });
    run("multivariate_normal", &[], || {
        multivariate_normal(&empty, &[], &mut nonef, &mut r)
    });
    run("multivariate_normal", &[], || {
        multivariate_normal(&[0.0_f64; 2], &[1.0; 3], &mut three, &mut r)
    });
    run("cholesky_lower", &[], || {
        cholesky_lower(&empty, 0, &mut nonef)
    });
    run("cholesky_lower", &[], || {
        cholesky_lower(&[1.0_f64; 3], 2, &mut three)
    });
}

#[test]
fn wrong_lengths_of_tables_and_reservoirs() {
    let mut r = r();
    let empty: [f64; 0] = [];
    let mut none64: [u64; 0] = [];
    let mut keys2 = [0.0_f64; 2];
    let mut nonef: [f64; 0] = [];
    let mut three = [0.0_f64; 3];
    let mut ints = [0u64; 3];
    let mut perm = [0u32; 3];
    let (mut perm_short, mut perm2, mut ints2) = ([0u32; 1], [0u32; 3], [0u64; 3]);
    run("alias_build", &[], || {
        alias_build(&[], &mut none64, &mut [], &mut [])
    });
    run("alias_build", &[], || {
        alias_build(&[1, 2, 3], &mut ints, &mut perm, &mut perm_short)
    });
    run("alias_sample", &[], || alias_sample(&[], &[], 0, &mut r));
    run("alias_sample", &[], || {
        alias_sample(&[1, 2], &[0], 3, &mut r)
    });
    run("alias_weights_from_float", &[], || {
        alias_weights_from_float(&empty, &mut none64)
    });
    run("alias_build_float", &[], || {
        alias_build_float(
            &[1.0_f64, 2.0],
            &mut ints,
            &mut ints2,
            &mut perm,
            &mut perm2,
        )
    });
    run("latin_hypercube", &[], || {
        latin_hypercube(3, &mut nonef, &mut perm, &mut r)
    });
    run("latin_hypercube", &[], || {
        latin_hypercube(3, &mut three, &mut [], &mut r)
    });
    run("latin_hypercube_centered", &[], || {
        latin_hypercube_centered(3, &mut three, &mut perm_short, &mut r)
    });
    run("jittered_grid", &[], || {
        jittered_grid(2, 2, &mut three, &mut r)
    });
    run("reservoir_offer", &[], || {
        reservoir_offer(&mut none64, &mut 0, 1, &mut r)
    });
    run("weighted_reservoir_offer", &[], || {
        weighted_reservoir_offer(&mut none64, &mut nonef, &mut 0, 1, 1.0_f64, &mut r)
    });
    run("weighted_reservoir_offer", &[], || {
        weighted_reservoir_offer(&mut ints, &mut keys2, &mut 0, 1, 1.0_f64, &mut r)
    });
    run("weighted_reservoir_offer", &[], || {
        weighted_reservoir_offer(&mut ints, &mut three, &mut 9, 1, 1.0_f64, &mut r)
    });
    for words in [&[][..], &[1, 2][..]] {
        let mut out = [0.0_f64; 3];
        run("stratified_batch", &[], || {
            batch::stratified_batch(words, &mut out)
        });
        run("uniform_open_batch", &[], || {
            batch::uniform_open_batch(words, &mut out)
        });
    }
}

#[test]
fn f32_samplers() {
    // The same special values, cut to f32: the large ones become infinity, the small ones become 0.
    sweeps! {
        exponential_f32(rate = 1.5) => exponential::<f32, _>(f(rate), &mut r());
        weibull_f32(shape = 1.5, scale = 2.0) => weibull::<f32, _>(f(shape), f(scale), &mut r());
        gumbel_f32(location = 0.5, scale = 2.0) => gumbel::<f32, _>(f(location), f(scale), &mut r());
        logistic_f32(location = 0.5, scale = 2.0) => logistic::<f32, _>(f(location), f(scale), &mut r());
        cauchy_f32(location = 0.5, scale = 2.0) => cauchy::<f32, _>(f(location), f(scale), &mut r());
        pareto_f32(shape = 2.5, scale = 2.0) => pareto::<f32, _>(f(shape), f(scale), &mut r());
        normal_f32(mean = 0.5, sd = 2.0) => normal::<f32, _>(f(mean), f(sd), &mut r());
        normal_tail_f32(a = 3.5) => normal_tail::<f32, _>(f(a), &mut r());
        gamma_f32(shape = 2.5, scale = 2.0) => gamma::<f32, _>(f(shape), f(scale), &mut r());
        beta_f32(a = 2.5, b = 1.5) => beta::<f32, _>(f(a), f(b), &mut r());
        student_t_f32(k = 3.5) => student_t::<f32, _>(f(k), &mut r());
        poisson_f32(mean = 4.5) => poisson::<f32, _>(f(mean), &mut r());
        geometric_f32(p = 0.3) => geometric::<f32, _>(f(p), &mut r());
    }
}
