//! The plain calls and their results do not change: `tests/data/plain_api.tsv` has each call and its result.
//! `{:?}` of a float is the shortest text that gives the same bits. The gate runs this test on x86-64 and on
//! ARM64, so the file also proves the same bits on both. After a wanted change run it with `WRITE_PINS=1`.
#![cfg(test)]

#[path = "common/rng.rs"]
mod rng;

use core::fmt::Debug;
use ricemath_sampling::alias::{alias_build_float, alias_weights_from_float};
use ricemath_sampling::batch::batch_kernel;
use ricemath_sampling::batch::{stratified_batch, uniform_open_batch};
use ricemath_sampling::bernoulli::{binomial, hypergeometric, multinomial, poisson};
use ricemath_sampling::directional::von_mises;
use ricemath_sampling::gamma::{dirichlet, fisher_f};
use ricemath_sampling::normal::{
    cholesky_lower, multivariate_normal, normal_between, normal_truncated, unit_ball, unit_sphere,
};
use ricemath_sampling::stratified::{
    jittered_grid, latin_hypercube_centered, latin_hypercube_centered_f32,
};
use ricemath_sampling::subset::{reservoir_skip_next, reservoir_skip_start};
use ricemath_sampling::*;
use rng::SplitMix64;
use std::collections::BTreeMap;

/// The call as text, and its result. A buffer that the call fills is a part of the result.
macro_rules! pins {
    ($($call:expr;)+) => { [$((stringify!($call), text(&$call))),+] };
}

fn text(value: &impl Debug) -> String {
    format!("{value:?}")
}

/// A fixed random source.
fn r(seed: u64) -> SplitMix64 {
    SplitMix64::new(seed)
}

/// Runs a call that fills `out`, and returns both.
fn with<T: Clone, R>(out: &[T], call: impl FnOnce(&mut [T]) -> R) -> (R, Vec<T>) {
    let mut out = out.to_vec();
    (call(&mut out), out)
}

fn table(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(call, result)| (call.to_string(), result.to_string()))
        .collect()
}

/// The calls of `old` that are absent or have another result in `new`. A new call is not a change.
fn changes(old: &str, new: &str) -> Vec<String> {
    let new = table(new);
    table(old)
        .into_iter()
        .filter(|(call, result)| new.get(call) != Some(result))
        .map(|(call, result)| format!("{call}: was {result}, is {:?}", new.get(&call)))
        .collect()
}

fn discrete_calls() -> Vec<(&'static str, String)> {
    pins! {
        bernoulli(0.314_159_265_358_979_3_f64, &mut r(1));
        bernoulli(0.718_281_8_f32, &mut r(2));
        bernoulli_ratio(355, 1130, &mut r(3));
        geometric(0.0731_f64, &mut r(4));
        geometric(0.2718_f32, &mut r(5));
        poisson(3.718_281_8_f64, &mut r(6));
        poisson(61.803_398_f64, &mut r(7));
        poisson(2.5_f32, &mut r(8));
        binomial(37, 0.381_966_0_f64, &mut r(9));
        binomial(100_003, 0.0123_f64, &mut r(10));
        hypergeometric(1009, 337, 71, &mut r(11));
        with(&[0u64; 4], |out| multinomial(97, &[0.31_f64, 0.22, 0.17, 0.3], out, &mut r(12)));
        uniform_below(1_000_003, &mut r(13));
        uniform_open::<f64>(0x9E37_79B9_7F4A_7C15);
        uniform_open::<f32>(0x9E37_79B9_7F4A_7C15);
        uniform_fine::<f64, _>(&mut r(14));
        uniform_fine::<f32, _>(&mut r(15));
        with(&[1u32, 2, 3, 4, 5, 6, 7], |items| shuffle(items, &mut r(16)));
        with(&[0u64; 5], |out| choose_sorted(1013, out, &mut r(17)));
        {
            let mut items = [0u64; 4];
            let mut seen = 0u64;
            let mut g = r(18);
            let results: Vec<_> = (100..112u64).map(|i| reservoir_offer(&mut items, &mut seen, i, &mut g)).collect();
            (results, items, seen)
        };
        reservoir_skip_start::<f64, _>(5, &mut r(19));
        {
            let mut w = 0.414_213_562_373_095_1_f64;
            let mut g = r(20);
            let first = reservoir_skip_next(5, &mut w, &mut g);
            (first, w)
        };
        {
            let mut items = [0u64; 3];
            let mut keys = [0.0_f64; 3];
            let mut len = 0usize;
            let mut g = r(21);
            let results: Vec<_> = (0..8u32).map(|i| weighted_reservoir_offer(&mut items, &mut keys, &mut len, u64::from(i), 0.5 + 0.37 * f64::from(i), &mut g)).collect();
            (results, items, keys, len)
        };
        {
            let mut t = [0u64; 5];
            let mut a = [0u32; 5];
            let mut w = [0u32; 5];
            let total = alias_build(&[3, 1, 4, 1, 5], &mut t, &mut a, &mut w);
            let draws: Vec<_> = (0..6).map(|i| alias_sample(&t, &a, 14, &mut r(30 + i))).collect();
            (total, t, a, draws)
        };
        {
            let mut scaled = [0u64; 4];
            let mut t = [0u64; 4];
            let mut a = [0u32; 4];
            let mut w = [0u32; 4];
            let total = alias_build_float(&[0.31_f64, 1.27, 0.083, 2.6], &mut scaled, &mut t, &mut a, &mut w);
            (total, scaled, t, a)
        };
        with(&[0u64; 3], |out| alias_weights_from_float(&[0.7_f32, 1.9, 0.33], out));
    }
    .to_vec()
}

fn continuous_calls() -> Vec<(&'static str, String)> {
    pins! {
        exponential(1.732_050_8_f64, &mut r(40));
        exponential(0.577_f32, &mut r(41));
        weibull(1.618_f64, 2.236_f64, &mut r(42));
        gumbel(0.577_215_664_9_f64, 1.415_213_5_f64, &mut r(43));
        logistic(-1.2345_f64, 0.8765_f64, &mut r(44));
        cauchy(0.3333_f64, 1.2599_f64, &mut r(45));
        pareto(2.727_981_8_f64, 1.098_612_3_f64, &mut r(46));
        pareto(3.5_f32, 0.6951_f32, &mut r(47));
        standard_normal::<f64, _>(&mut r(48));
        standard_normal::<f32, _>(&mut r(49));
        normal(1.415_213_5_f64, 0.717_106_7_f64, &mut r(50));
        normal_tail(3.131_592_6_f64, &mut r(51));
        normal_tail(5.7_f64, &mut r(52));
        normal_truncated(-0.618_033_9_f64, 1.618_033_9_f64, &mut r(53));
        normal_truncated(2.2_f64, 9.1_f64, &mut r(54));
        normal_between(10.5_f64, 2.738_f64, 7.3_f64, 12.9_f64, &mut r(55));
        gamma(0.4142_f64, 1.7321_f64, &mut r(56));
        gamma(2.727_981_8_f64, 1.415_213_5_f64, &mut r(57));
        gamma(7.389_056_f32, 0.5_f32, &mut r(58));
        beta(2.3_f64, 0.77_f64, &mut r(59));
        chi_squared(5.5_f64, &mut r(60));
        student_t(4.4_f64, &mut r(61));
        fisher_f(3.3_f64, 8.8_f64, &mut r(62));
        von_mises(0.775_398_1_f64, 2.5_f64, &mut r(63));
        von_mises(-2.1_f64, 0.01_f64, &mut r(64));
        with(&[0.0_f64; 3], |out| dirichlet(&[0.9_f64, 1.7, 2.3], out, &mut r(65)));
        with(&[0.0_f64; 3], |out| unit_sphere(out, &mut r(66)));
        with(&[0.0_f64; 3], |out| unit_ball(out, &mut r(67)));
        with(&[0.0_f32; 2], |out| unit_sphere(out, &mut r(68)));
        with(&[0.0_f64; 4], |out| cholesky_lower(&[4.1_f64, 1.3, 1.3, 2.9], 2, out));
        {
            let mut l = [0.0_f64; 4];
            let built = cholesky_lower(&[4.1_f64, 1.3, 1.3, 2.9], 2, &mut l);
            let mut out = [0.0_f64; 2];
            let drawn = multivariate_normal(&[1.5_f64, -0.25], &l, &mut out, &mut r(69));
            (built, l, drawn, out)
        };
    }
    .to_vec()
}

// not here: latin_hypercube_centred: a deprecated name of latin_hypercube_centered, the same call and result
// not here: with_scalar_kernel: it exists only with the feature `simd`, and it only forces the scalar kernel
// not here: error_kind: a function of the C interface only
// not here: error_kind_name: a function of the C interface only
// not here: version: a function of the C interface only (the Rust constant VERSION is called below)
// not here: shuffle_u64: the C name of shuffle for u64 items; shuffle is called above
fn grid_calls() -> Vec<(&'static str, String)> {
    pins! {
        with(&[0.0_f64; 5], |out| stratified(out, &mut r(70)));
        with(&[0.0_f32; 5], |out| stratified(out, &mut r(71)));
        {
            let mut perm = [0u32; 4];
            let mut out = [0.0_f64; 8];
            let done = latin_hypercube(4, &mut out, &mut perm, &mut r(72));
            (done, out, perm)
        };
        {
            let mut perm = [0u32; 4];
            let mut out = [0.0_f64; 8];
            let done = latin_hypercube_centered(4, &mut out, &mut perm, &mut r(73));
            (done, out, perm)
        };
        {
            let mut perm = [0u32; 3];
            let mut out = [0.0_f32; 6];
            let done = latin_hypercube_centered_f32(3, &mut out, &mut perm, &mut r(74));
            (done, out, perm)
        };
        with(&[0.0_f64; 18], |out| jittered_grid(3, 2, out, &mut r(76)));
        rng::seeded("pin/s77/i1").1;
        with(&[0.0_f64; 3], |out| uniform_open_batch(&[1, u64::MAX / 3, u64::MAX], out));
        with(&[0.0_f64; 3], |out| stratified_batch(&[7, u64::MAX / 5, u64::MAX], out));
        !batch_kernel().is_empty();
        VERSION.split('.').count();
    }
    .to_vec()
}

fn calls() -> String {
    let mut out = String::new();
    for (call, result) in [discrete_calls(), continuous_calls(), grid_calls()].concat() {
        let call: Vec<&str> = call.split_whitespace().collect();
        out += &(call.join(" ") + "\t" + &result + "\n");
    }
    out
}

#[test]
fn the_plain_calls_and_their_bits_are_unchanged() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/plain_api.tsv");
    if std::env::var_os("WRITE_PINS").is_some() {
        std::fs::write(path, calls()).unwrap();
    }
    let changed = changes(&std::fs::read_to_string(path).unwrap(), &calls());
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

#[test]
fn a_changed_or_absent_call_is_named() {
    assert_eq!(
        changes("f(1.0)\t2.0\n", "f(1.0)\t2.0\ng(1.0)\t3.0\n"),
        [""; 0]
    );
    for new in ["f(1.0)\t2.0_000_000_000_000_004\n", ""] {
        assert!(changes("f(1.0)\t2.0\n", new)[0].starts_with("f(1.0): was 2.0"));
    }
}

#[test]
fn the_version_of_libm_is_exact() {
    let cargo = include_str!("../Cargo.toml");
    assert!(
        cargo.contains("\"=0.2.16\""),
        "libm needs `=0.2.16` in Cargo.toml"
    );
}
