//! Nonfinite inputs and required null pointers fail before drawing or changing outputs.
#![cfg(test)]
use core::{ffi::c_void, ptr};
use ricemath_sampling::{self as core_api, Error, RandomSource};
use ricemath_sampling_capi::*;
#[derive(Debug)]
#[rustfmt::skip]
struct Source { state: u64, calls: usize }
impl RandomSource for Source {
    fn next_u64(&mut self) -> u64 {
        self.calls += 1;
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}
unsafe extern "C" fn splitmix(ctx: *mut c_void) -> u64 {
    // SAFETY: the context is an exclusive, live Source for the duration of the call.
    unsafe { &mut *ctx.cast::<Source>() }.next_u64()
}
#[rustfmt::skip]
fn detail(mark: bool) -> RmSamplingErrorDetail {
    RmSamplingErrorDetail {
        code: i32::from(mark), set: u32::from(mark),
        expected: u64::from(mark), found: u64::from(mark), index: u64::from(mark),
        expected_value: f64::from(u32::from(mark)), found_value: f64::from(u32::from(mark)),
        field: [core::ffi::c_char::from(mark); 32], reason: [core::ffi::c_char::from(mark); 128],
    }
}
#[rustfmt::skip]
fn same_detail(a: &RmSamplingErrorDetail, b: &RmSamplingErrorDetail) -> bool {
    a == b && a.expected_value.to_bits() == b.expected_value.to_bits() && a.found_value.to_bits() == b.found_value.to_bits()
}
macro_rules! invalid {
    ($count:ident, $t:ty, $c:ident, $core:ident, $marker:expr, [$($name:literal => $i:literal),+]) => {{ let mut check = || {
        let names = &[$($name,)+ "next_u64", "ctx", "out"];
        for (k, name) in [$($name),+].iter().enumerate() {
            let mut named = false;
            for bad in [<$t>::NAN, <$t>::INFINITY, <$t>::NEG_INFINITY] {
                let mut args = [1.0; 2]; args[k] = bad;
                let mut rust = Source { state: 1, calls: 0 };
                let result = core_api::$core::<$t, _>($(args[$i],)+ &mut rust);
                let e = result.err().unwrap();
                let mut c = Source { state: 1, calls: 0 };
                let mut out = $marker;
                let mut d = detail(true);
                // SAFETY: output, detail and source are disjoint live values, with a valid callback.
                let code = unsafe { $c($(args[$i],)+ Some(splitmix), ptr::from_mut(&mut c).cast(), &mut out, &mut d) };
                assert_eq!(code, error_code(&e, names), "{} {name}", stringify!($c));
                assert!(same_detail(&d, &fault_of(&e, names).detail()));
                assert_eq!(out.to_ne_bytes(), ($marker).to_ne_bytes());
                if rust.calls == 0 { assert_eq!(c.calls, 0); }
                if matches!(e, Error::InvalidInput { name: n, .. } if n == *name) {
                    named = true;
                    assert_eq!(code, 1 + 256 * (i32::try_from(k).unwrap() + 1));
                }
                $count += 1;
            }
            assert!(named, "{} {name}", stringify!($c));
        }
    }; check() }};
}
macro_rules! parameter_cases {
    ($count:ident, $(($c64:ident, $c32:ident, $core:ident, $m64:expr, $m32:expr, [$($name:literal => $i:literal),+])),+ $(,)?) => {
        $(invalid!($count, f64, $c64, $core, $m64, [$($name => $i),+]);
          invalid!($count, f32, $c32, $core, $m32, [$($name => $i),+]);)+
    };
}
#[rustfmt::skip]
macro_rules! weighted_invalid {
    ($count:ident, $t:ty, $c:ident) => {
        for weight in [<$t>::NAN, <$t>::INFINITY, <$t>::NEG_INFINITY] {
            let names = &["items", "items_len", "keys", "keys_len", "len", "item", "weight", "next_u64", "ctx"];
            let (mut items, mut keys, mut len) = ([77], [<$t>::from(123.0_f32)], 0);
            let mut rust = Source { state: 1, calls: 0 };
            let e = core_api::weighted_reservoir_offer(&mut items, &mut keys, &mut len, 9, weight, &mut rust).unwrap_err();
            let mut c = Source { state: 1, calls: 0 };
            let mut d = detail(true);
            // SAFETY: all buffers and scalars are disjoint live values of the stated lengths.
            let code = unsafe { $c(items.as_mut_ptr(), 1, keys.as_mut_ptr(), 1, &mut len, 9, weight, Some(splitmix), ptr::from_mut(&mut c).cast(), &mut d) };
            assert_eq!(code, error_code(&e, names));
            assert_eq!(code, 1 + 256 * 7);
            assert!(same_detail(&d, &fault_of(&e, names).detail()));
            assert_eq!(items, [77]);
            assert_eq!(keys[0].to_bits(), (<$t>::from(123.0_f32)).to_bits());
            assert_eq!((len, c.calls, rust.calls), (0, 0, 0));
            $count += 1;
        }
    };
}
#[test]
#[rustfmt::skip]
fn nonfinite_parameters() {
    let mut count = 0;
    parameter_cases!(count,
        (rm_sampling_normal, rm_sampling_normal_f32, normal, -123.0_f64, -123.0_f32, ["mean" => 0, "standard_deviation" => 1]),
        (rm_sampling_normal_tail, rm_sampling_normal_tail_f32, normal_tail, -123.0_f64, -123.0_f32, ["a" => 0]),
        (rm_sampling_exponential, rm_sampling_exponential_f32, exponential, -123.0_f64, -123.0_f32, ["rate" => 0]),
        (rm_sampling_weibull, rm_sampling_weibull_f32, weibull, -123.0_f64, -123.0_f32, ["shape" => 0, "scale" => 1]),
        (rm_sampling_gumbel, rm_sampling_gumbel_f32, gumbel, -123.0_f64, -123.0_f32, ["location" => 0, "scale" => 1]),
        (rm_sampling_logistic, rm_sampling_logistic_f32, logistic, -123.0_f64, -123.0_f32, ["location" => 0, "scale" => 1]),
        (rm_sampling_cauchy, rm_sampling_cauchy_f32, cauchy, -123.0_f64, -123.0_f32, ["location" => 0, "scale" => 1]),
        (rm_sampling_pareto, rm_sampling_pareto_f32, pareto, -123.0_f64, -123.0_f32, ["shape" => 0, "scale" => 1]),
        (rm_sampling_gamma, rm_sampling_gamma_f32, gamma, -123.0_f64, -123.0_f32, ["shape" => 0, "scale" => 1]),
        (rm_sampling_beta, rm_sampling_beta_f32, beta, -123.0_f64, -123.0_f32, ["a" => 0, "b" => 1]),
        (rm_sampling_chi_squared, rm_sampling_chi_squared_f32, chi_squared, -123.0_f64, -123.0_f32, ["degrees_of_freedom" => 0]),
        (rm_sampling_student_t, rm_sampling_student_t_f32, student_t, -123.0_f64, -123.0_f32, ["degrees_of_freedom" => 0]),
        (rm_sampling_bernoulli, rm_sampling_bernoulli_f32, bernoulli, 123_i32, 123_i32, ["p" => 0]),
        (rm_sampling_geometric, rm_sampling_geometric_f32, geometric, 123_u64, 123_u64, ["p" => 0]),
    );
    weighted_invalid!(count, f64, rm_sampling_weighted_reservoir_offer);
    weighted_invalid!(count, f32, rm_sampling_weighted_reservoir_offer_f32);
    assert_eq!(count, 138);
    println!("nonfinite C calls: {count}");
}
#[rustfmt::skip]
macro_rules! argument {
    ($null:expr, $name:expr, val($v:expr)) => { $v };
    ($null:expr, $name:expr, ctx($v:expr)) => { $v };
    ($null:expr, $name:expr, ptr($v:expr)) => { if $null == $name { ptr::null_mut() } else { $v } };
    ($null:expr, $name:expr, cb($v:expr)) => { if $null == $name { None } else { Some($v) } };
}
macro_rules! null_case {
    ($rows:ident, $calls:ident, $source:ident, $f:ident($($name:ident: $kind:ident($value:expr)),* $(,)?)) => {{ let mut check = || {
        $rows.push(stringify!($f));
        let names = &[$(stringify!($name)),*];
        let kinds = &[$(stringify!($kind)),*];
        for (k, (&name, &kind)) in names.iter().zip(kinds).enumerate() {
            if kind != "ptr" && kind != "cb" { continue; }
            for null_detail in [false, true] {
                let mut d = detail(true);
                let dp = if null_detail { ptr::null_mut() } else { ptr::from_mut(&mut d) };
                // SAFETY: only the pointer under test is null; other buffers are live and disjoint.
                let mut call = |null: &str, dp| unsafe { $f($(argument!(null, stringify!($name), $kind($value)),)* dp) };
                let code = call(name, dp);
                assert_eq!(code, 4 + 256 * (i32::try_from(k).unwrap() + 1), "{} {name}", stringify!($f));
                assert_eq!($source.calls, 0, "{} {name}", stringify!($f));
                if !null_detail {
                    let mut expected = detail(false); expected.code = code;
                    for (slot, byte) in expected.field.iter_mut().zip(name.bytes()) { *slot = core::ffi::c_char::from_ne_bytes([byte]); }
                    for (slot, byte) in expected.reason.iter_mut().zip(b"the pointer is null") { *slot = core::ffi::c_char::from_ne_bytes([*byte]); }
                    assert!(same_detail(&d, &expected), "{} {name}", stringify!($f));
                }
                $calls += 1;
            }
        }
    }; check() }};
}
#[rustfmt::skip]
fn extra_null_rows() -> (Vec<&'static str>, usize) {
    let (mut rows, mut calls) = (Vec::new(), 0);
    let mut source = Source { state: 1, calls: 0 };
    let ctx = ptr::from_mut(&mut source).cast();
    let (mut f64s, mut f32s, mut items, mut seen, mut out64) = ([123.0_f64; 2], [123.0_f32; 2], [77_u64; 2], 0_u64, 123_u64);
    let (mut threshold, mut alias, mut work) = ([1_u64; 2], [0_u32; 2], [0_u32; 2]);
    null_case!(rows, calls, source, rm_sampling_normal_truncated(lower: val(1.0), upper: val(2.0), next_u64: cb(splitmix), ctx: ctx(ctx), out: ptr(f64s.as_mut_ptr())));
    null_case!(rows, calls, source, rm_sampling_normal_truncated_f32(lower: val(1.0), upper: val(2.0), next_u64: cb(splitmix), ctx: ctx(ctx), out: ptr(f32s.as_mut_ptr())));
    null_case!(rows, calls, source, rm_sampling_normal_between(mean: val(1.0), std_dev: val(1.0), lower: val(0.0), upper: val(2.0), next_u64: cb(splitmix), ctx: ctx(ctx), out: ptr(f64s.as_mut_ptr())));
    null_case!(rows, calls, source, rm_sampling_normal_between_f32(mean: val(1.0), std_dev: val(1.0), lower: val(0.0), upper: val(2.0), next_u64: cb(splitmix), ctx: ctx(ctx), out: ptr(f32s.as_mut_ptr())));
    null_case!(rows, calls, source, rm_sampling_fisher_f(d1: val(1.0), d2: val(1.0), out: ptr(f64s.as_mut_ptr()), next_u64: cb(splitmix), ctx: ctx(ctx)));
    null_case!(rows, calls, source, rm_sampling_fisher_f_f32(d1: val(1.0), d2: val(1.0), out: ptr(f32s.as_mut_ptr()), next_u64: cb(splitmix), ctx: ctx(ctx)));
    null_case!(rows, calls, source, rm_sampling_dirichlet(alpha: ptr(f64s.as_mut_ptr()), alpha_len: val(1), out: ptr(f64s.as_mut_ptr()), out_len: val(1), next_u64: cb(splitmix), ctx: ctx(ctx)));
    null_case!(rows, calls, source, rm_sampling_dirichlet_f32(alpha: ptr(f32s.as_mut_ptr()), alpha_len: val(1), out: ptr(f32s.as_mut_ptr()), out_len: val(1), next_u64: cb(splitmix), ctx: ctx(ctx)));
    null_case!(rows, calls, source, rm_sampling_poisson(mean: val(1.0), out: ptr(ptr::from_mut(&mut out64)), next_u64: cb(splitmix), ctx: ctx(ctx)));
    null_case!(rows, calls, source, rm_sampling_poisson_f32(mean: val(1.0), out: ptr(ptr::from_mut(&mut out64)), next_u64: cb(splitmix), ctx: ctx(ctx)));
    null_case!(rows, calls, source, rm_sampling_binomial(n: val(1), p: val(0.5), out: ptr(ptr::from_mut(&mut out64)), next_u64: cb(splitmix), ctx: ctx(ctx)));
    null_case!(rows, calls, source, rm_sampling_binomial_f32(n: val(1), p: val(0.5), out: ptr(ptr::from_mut(&mut out64)), next_u64: cb(splitmix), ctx: ctx(ctx)));
    null_case!(rows, calls, source, rm_sampling_multinomial(n: val(1), weights: ptr(f64s.as_mut_ptr()), weights_len: val(1), out: ptr(ptr::from_mut(&mut out64)), out_len: val(1), next_u64: cb(splitmix), ctx: ctx(ctx)));
    null_case!(rows, calls, source, rm_sampling_multinomial_f32(n: val(1), weights: ptr(f32s.as_mut_ptr()), weights_len: val(1), out: ptr(ptr::from_mut(&mut out64)), out_len: val(1), next_u64: cb(splitmix), ctx: ctx(ctx)));
    null_case!(rows, calls, source, rm_sampling_jittered_grid(k: val(1), d: val(1), out: ptr(f64s.as_mut_ptr()), out_len: val(1), next_u64: cb(splitmix), ctx: ctx(ctx)));
    null_case!(rows, calls, source, rm_sampling_jittered_grid_f32(k: val(1), d: val(1), out: ptr(f32s.as_mut_ptr()), out_len: val(1), next_u64: cb(splitmix), ctx: ctx(ctx)));
    null_case!(rows, calls, source, rm_sampling_reservoir_skip_start(k: val(1), out: ptr(f64s.as_mut_ptr()), next_u64: cb(splitmix), ctx: ctx(ctx)));
    null_case!(rows, calls, source, rm_sampling_reservoir_skip_start_f32(k: val(1), out: ptr(f32s.as_mut_ptr()), next_u64: cb(splitmix), ctx: ctx(ctx)));
    null_case!(rows, calls, source, rm_sampling_reservoir_skip_next(k: val(1), w: ptr(f64s.as_mut_ptr()), out: ptr(ptr::from_mut(&mut out64)), slot: ptr(ptr::from_mut(&mut seen)), next_u64: cb(splitmix), ctx: ctx(ctx)));
    null_case!(rows, calls, source, rm_sampling_reservoir_skip_next_f32(k: val(1), w: ptr(f32s.as_mut_ptr()), out: ptr(ptr::from_mut(&mut out64)), slot: ptr(ptr::from_mut(&mut seen)), next_u64: cb(splitmix), ctx: ctx(ctx)));
    null_case!(rows, calls, source, rm_sampling_unit_sphere(out: ptr(f64s.as_mut_ptr()), out_len: val(1), next_u64: cb(splitmix), ctx: ctx(ctx)));
    null_case!(rows, calls, source, rm_sampling_unit_sphere_f32(out: ptr(f32s.as_mut_ptr()), out_len: val(1), next_u64: cb(splitmix), ctx: ctx(ctx)));
    null_case!(rows, calls, source, rm_sampling_unit_ball(out: ptr(f64s.as_mut_ptr()), out_len: val(1), next_u64: cb(splitmix), ctx: ctx(ctx)));
    null_case!(rows, calls, source, rm_sampling_unit_ball_f32(out: ptr(f32s.as_mut_ptr()), out_len: val(1), next_u64: cb(splitmix), ctx: ctx(ctx)));
    null_case!(rows, calls, source, rm_sampling_cholesky_lower(covariance: ptr(f64s.as_mut_ptr()), covariance_len: val(1), n: val(1), lower: ptr(f64s.as_mut_ptr()), lower_len: val(1)));
    null_case!(rows, calls, source, rm_sampling_cholesky_lower_f32(covariance: ptr(f32s.as_mut_ptr()), covariance_len: val(1), n: val(1), lower: ptr(f32s.as_mut_ptr()), lower_len: val(1)));
    null_case!(rows, calls, source, rm_sampling_multivariate_normal(mean: ptr(f64s.as_mut_ptr()), mean_len: val(1), lower: ptr(f64s.as_mut_ptr()), lower_len: val(1), out: ptr(f64s.as_mut_ptr()), out_len: val(1), next_u64: cb(splitmix), ctx: ctx(ctx)));
    null_case!(rows, calls, source, rm_sampling_multivariate_normal_f32(mean: ptr(f32s.as_mut_ptr()), mean_len: val(1), lower: ptr(f32s.as_mut_ptr()), lower_len: val(1), out: ptr(f32s.as_mut_ptr()), out_len: val(1), next_u64: cb(splitmix), ctx: ctx(ctx)));
    null_case!(rows, calls, source, rm_sampling_alias_weights_from_float(weights: ptr(f64s.as_mut_ptr()), weights_len: val(1), scaled: ptr(items.as_mut_ptr()), scaled_len: val(1), out: ptr(work.as_mut_ptr())));
    null_case!(rows, calls, source, rm_sampling_alias_weights_from_float_f32(weights: ptr(f32s.as_mut_ptr()), weights_len: val(1), scaled: ptr(items.as_mut_ptr()), scaled_len: val(1), out: ptr(work.as_mut_ptr())));
    null_case!(rows, calls, source, rm_sampling_alias_build_float(weights: ptr(f64s.as_mut_ptr()), weights_len: val(1), scaled: ptr(items.as_mut_ptr()), scaled_len: val(1), threshold: ptr(threshold.as_mut_ptr()), threshold_len: val(1), alias: ptr(alias.as_mut_ptr()), alias_len: val(1), work: ptr(work.as_mut_ptr()), work_len: val(1), out: ptr(ptr::from_mut(&mut out64))));
    null_case!(rows, calls, source, rm_sampling_alias_build_float_f32(weights: ptr(f32s.as_mut_ptr()), weights_len: val(1), scaled: ptr(items.as_mut_ptr()), scaled_len: val(1), threshold: ptr(threshold.as_mut_ptr()), threshold_len: val(1), alias: ptr(alias.as_mut_ptr()), alias_len: val(1), work: ptr(work.as_mut_ptr()), work_len: val(1), out: ptr(ptr::from_mut(&mut out64))));
    null_case!(rows, calls, source, rm_sampling_hypergeometric(population: val(2), successes: val(1), draws: val(1), out: ptr(ptr::from_mut(&mut out64)), next_u64: cb(splitmix), ctx: ctx(ctx)));
    (rows, calls)
}
#[test]
#[rustfmt::skip]
fn required_null_pointers() {
    let (mut rows, mut calls) = (Vec::new(), 0);
    let mut source = Source { state: 1, calls: 0 };
    let ctx = ptr::from_mut(&mut source).cast();
    let (mut f64s, mut f32s, mut items, mut seen, mut len, mut out64, mut out32, mut index) = ([123.0_f64; 2], [123.0_f32; 2], [77_u64; 2], 0_u64, 0_usize, 123_u64, 123_i32, 123_usize);
    let (mut threshold, mut alias, mut work) = ([1_u64; 2], [0_u32; 2], [0_u32; 2]);
    null_case!(rows, calls, source, rm_sampling_standard_normal(next_u64: cb(splitmix), ctx: ctx(ctx), out: ptr(f64s.as_mut_ptr())));
    null_case!(rows, calls, source, rm_sampling_standard_normal_f32(next_u64: cb(splitmix), ctx: ctx(ctx), out: ptr(f32s.as_mut_ptr())));
    null_case!(rows, calls, source, rm_sampling_normal(mean: val(1.0), standard_deviation: val(1.0), next_u64: cb(splitmix), ctx: ctx(ctx), out: ptr(f64s.as_mut_ptr())));
    null_case!(rows, calls, source, rm_sampling_normal_f32(mean: val(1.0), standard_deviation: val(1.0), next_u64: cb(splitmix), ctx: ctx(ctx), out: ptr(f32s.as_mut_ptr())));
    null_case!(rows, calls, source, rm_sampling_normal_tail(a: val(1.0), next_u64: cb(splitmix), ctx: ctx(ctx), out: ptr(f64s.as_mut_ptr())));
    null_case!(rows, calls, source, rm_sampling_normal_tail_f32(a: val(1.0), next_u64: cb(splitmix), ctx: ctx(ctx), out: ptr(f32s.as_mut_ptr())));
    null_case!(rows, calls, source, rm_sampling_von_mises(location: val(1.0), concentration: val(1.0), next_u64: cb(splitmix), ctx: ctx(ctx), out: ptr(f64s.as_mut_ptr())));
    null_case!(rows, calls, source, rm_sampling_von_mises_f32(location: val(1.0), concentration: val(1.0), next_u64: cb(splitmix), ctx: ctx(ctx), out: ptr(f32s.as_mut_ptr())));
    null_case!(rows, calls, source, rm_sampling_exponential(rate: val(1.0), next_u64: cb(splitmix), ctx: ctx(ctx), out: ptr(f64s.as_mut_ptr())));
    null_case!(rows, calls, source, rm_sampling_exponential_f32(rate: val(1.0), next_u64: cb(splitmix), ctx: ctx(ctx), out: ptr(f32s.as_mut_ptr())));
    null_case!(rows, calls, source, rm_sampling_weibull(shape: val(1.0), scale: val(1.0), next_u64: cb(splitmix), ctx: ctx(ctx), out: ptr(f64s.as_mut_ptr())));
    null_case!(rows, calls, source, rm_sampling_weibull_f32(shape: val(1.0), scale: val(1.0), next_u64: cb(splitmix), ctx: ctx(ctx), out: ptr(f32s.as_mut_ptr())));
    null_case!(rows, calls, source, rm_sampling_gumbel(location: val(1.0), scale: val(1.0), next_u64: cb(splitmix), ctx: ctx(ctx), out: ptr(f64s.as_mut_ptr())));
    null_case!(rows, calls, source, rm_sampling_gumbel_f32(location: val(1.0), scale: val(1.0), next_u64: cb(splitmix), ctx: ctx(ctx), out: ptr(f32s.as_mut_ptr())));
    null_case!(rows, calls, source, rm_sampling_logistic(location: val(1.0), scale: val(1.0), next_u64: cb(splitmix), ctx: ctx(ctx), out: ptr(f64s.as_mut_ptr())));
    null_case!(rows, calls, source, rm_sampling_logistic_f32(location: val(1.0), scale: val(1.0), next_u64: cb(splitmix), ctx: ctx(ctx), out: ptr(f32s.as_mut_ptr())));
    null_case!(rows, calls, source, rm_sampling_cauchy(location: val(1.0), scale: val(1.0), next_u64: cb(splitmix), ctx: ctx(ctx), out: ptr(f64s.as_mut_ptr())));
    null_case!(rows, calls, source, rm_sampling_cauchy_f32(location: val(1.0), scale: val(1.0), next_u64: cb(splitmix), ctx: ctx(ctx), out: ptr(f32s.as_mut_ptr())));
    null_case!(rows, calls, source, rm_sampling_pareto(shape: val(1.0), scale: val(1.0), next_u64: cb(splitmix), ctx: ctx(ctx), out: ptr(f64s.as_mut_ptr())));
    null_case!(rows, calls, source, rm_sampling_pareto_f32(shape: val(1.0), scale: val(1.0), next_u64: cb(splitmix), ctx: ctx(ctx), out: ptr(f32s.as_mut_ptr())));
    null_case!(rows, calls, source, rm_sampling_gamma(shape: val(1.0), scale: val(1.0), next_u64: cb(splitmix), ctx: ctx(ctx), out: ptr(f64s.as_mut_ptr())));
    null_case!(rows, calls, source, rm_sampling_gamma_f32(shape: val(1.0), scale: val(1.0), next_u64: cb(splitmix), ctx: ctx(ctx), out: ptr(f32s.as_mut_ptr())));
    null_case!(rows, calls, source, rm_sampling_beta(a: val(1.0), b: val(1.0), next_u64: cb(splitmix), ctx: ctx(ctx), out: ptr(f64s.as_mut_ptr())));
    null_case!(rows, calls, source, rm_sampling_beta_f32(a: val(1.0), b: val(1.0), next_u64: cb(splitmix), ctx: ctx(ctx), out: ptr(f32s.as_mut_ptr())));
    null_case!(rows, calls, source, rm_sampling_chi_squared(degrees_of_freedom: val(1.0), next_u64: cb(splitmix), ctx: ctx(ctx), out: ptr(f64s.as_mut_ptr())));
    null_case!(rows, calls, source, rm_sampling_chi_squared_f32(degrees_of_freedom: val(1.0), next_u64: cb(splitmix), ctx: ctx(ctx), out: ptr(f32s.as_mut_ptr())));
    null_case!(rows, calls, source, rm_sampling_student_t(degrees_of_freedom: val(1.0), next_u64: cb(splitmix), ctx: ctx(ctx), out: ptr(f64s.as_mut_ptr())));
    null_case!(rows, calls, source, rm_sampling_student_t_f32(degrees_of_freedom: val(1.0), next_u64: cb(splitmix), ctx: ctx(ctx), out: ptr(f32s.as_mut_ptr())));
    null_case!(rows, calls, source, rm_sampling_uniform_fine(next_u64: cb(splitmix), ctx: ctx(ctx), out: ptr(f64s.as_mut_ptr())));
    null_case!(rows, calls, source, rm_sampling_uniform_fine_f32(next_u64: cb(splitmix), ctx: ctx(ctx), out: ptr(f32s.as_mut_ptr())));
    null_case!(rows, calls, source, rm_sampling_uniform_open(bits: val(1), out: ptr(f64s.as_mut_ptr())));
    null_case!(rows, calls, source, rm_sampling_uniform_open_f32(bits: val(1), out: ptr(f32s.as_mut_ptr())));
    null_case!(rows, calls, source, rm_sampling_bernoulli(p: val(1.0), next_u64: cb(splitmix), ctx: ctx(ctx), out: ptr(ptr::from_mut(&mut out32))));
    null_case!(rows, calls, source, rm_sampling_geometric(p: val(1.0), next_u64: cb(splitmix), ctx: ctx(ctx), out: ptr(ptr::from_mut(&mut out64))));
    null_case!(rows, calls, source, rm_sampling_bernoulli_f32(p: val(1.0), next_u64: cb(splitmix), ctx: ctx(ctx), out: ptr(ptr::from_mut(&mut out32))));
    null_case!(rows, calls, source, rm_sampling_geometric_f32(p: val(1.0), next_u64: cb(splitmix), ctx: ctx(ctx), out: ptr(ptr::from_mut(&mut out64))));
    null_case!(rows, calls, source, rm_sampling_bernoulli_ratio(numerator: val(1), denominator: val(1), next_u64: cb(splitmix), ctx: ctx(ctx), out: ptr(ptr::from_mut(&mut out32))));
    null_case!(rows, calls, source, rm_sampling_uniform_below(n: val(1), next_u64: cb(splitmix), ctx: ctx(ctx), out: ptr(ptr::from_mut(&mut out64))));
    null_case!(rows, calls, source, rm_sampling_shuffle_u64(items: ptr(items.as_mut_ptr()), items_len: val(1), next_u64: cb(splitmix), ctx: ctx(ctx)));
    null_case!(rows, calls, source, rm_sampling_choose_sorted(n: val(1), out: ptr(ptr::from_mut(&mut out64)), out_len: val(1), next_u64: cb(splitmix), ctx: ctx(ctx)));
    null_case!(rows, calls, source, rm_sampling_reservoir_offer(items: ptr(items.as_mut_ptr()), items_len: val(1), seen: ptr(ptr::from_mut(&mut seen)), item: val(1), next_u64: cb(splitmix), ctx: ctx(ctx)));
    null_case!(rows, calls, source, rm_sampling_weighted_reservoir_offer(items: ptr(items.as_mut_ptr()), items_len: val(1), keys: ptr(f64s.as_mut_ptr()), keys_len: val(1), len: ptr(ptr::from_mut(&mut len)), item: val(1), weight: val(1.0), next_u64: cb(splitmix), ctx: ctx(ctx)));
    null_case!(rows, calls, source, rm_sampling_weighted_reservoir_offer_f32(items: ptr(items.as_mut_ptr()), items_len: val(1), keys: ptr(f32s.as_mut_ptr()), keys_len: val(1), len: ptr(ptr::from_mut(&mut len)), item: val(1), weight: val(1.0), next_u64: cb(splitmix), ctx: ctx(ctx)));
    null_case!(rows, calls, source, rm_sampling_alias_build(weights: ptr(items.as_mut_ptr()), weights_len: val(1), threshold: ptr(threshold.as_mut_ptr()), threshold_len: val(1), alias: ptr(alias.as_mut_ptr()), alias_len: val(1), work: ptr(work.as_mut_ptr()), work_len: val(1), out: ptr(ptr::from_mut(&mut out64))));
    null_case!(rows, calls, source, rm_sampling_alias_sample(threshold: ptr(threshold.as_mut_ptr()), threshold_len: val(1), alias: ptr(alias.as_mut_ptr()), alias_len: val(1), total: val(1), next_u64: cb(splitmix), ctx: ctx(ctx), out: ptr(ptr::from_mut(&mut index))));
    null_case!(rows, calls, source, rm_sampling_stratified(out: ptr(f64s.as_mut_ptr()), out_len: val(1), next_u64: cb(splitmix), ctx: ctx(ctx)));
    null_case!(rows, calls, source, rm_sampling_latin_hypercube(n: val(1), out: ptr(f64s.as_mut_ptr()), out_len: val(1), perm: ptr(work.as_mut_ptr()), perm_len: val(1), next_u64: cb(splitmix), ctx: ctx(ctx)));
    null_case!(rows, calls, source, rm_sampling_latin_hypercube_centered(n: val(1), out: ptr(f64s.as_mut_ptr()), out_len: val(1), perm: ptr(work.as_mut_ptr()), perm_len: val(1), next_u64: cb(splitmix), ctx: ctx(ctx)));
    null_case!(rows, calls, source, rm_sampling_stratified_f32(out: ptr(f32s.as_mut_ptr()), out_len: val(1), next_u64: cb(splitmix), ctx: ctx(ctx)));
    null_case!(rows, calls, source, rm_sampling_latin_hypercube_f32(n: val(1), out: ptr(f32s.as_mut_ptr()), out_len: val(1), perm: ptr(work.as_mut_ptr()), perm_len: val(1), next_u64: cb(splitmix), ctx: ctx(ctx)));
    null_case!(rows, calls, source, rm_sampling_latin_hypercube_centered_f32(n: val(1), out: ptr(f32s.as_mut_ptr()), out_len: val(1), perm: ptr(work.as_mut_ptr()), perm_len: val(1), next_u64: cb(splitmix), ctx: ctx(ctx)));
    let ratios = [RmRatio { num: 1, den: 1 }];
    let integers = [1_i64];
    null_case!(rows, calls, source, rm_sampling_alias_weights_from_float_ratio(weights: ptr(ratios.as_ptr()), weights_len: val(1), scaled: ptr(items.as_mut_ptr()), scaled_len: val(1), values_work: ptr(f64s.as_mut_ptr()), values_work_len: val(1), out: ptr(work.as_mut_ptr())));
    null_case!(rows, calls, source, rm_sampling_alias_build_float_ratio(weights: ptr(ratios.as_ptr()), weights_len: val(1), scaled: ptr(items.as_mut_ptr()), scaled_len: val(1), threshold: ptr(threshold.as_mut_ptr()), threshold_len: val(1), alias: ptr(alias.as_mut_ptr()), alias_len: val(1), work: ptr(work.as_mut_ptr()), work_len: val(1), values_work: ptr(f64s.as_mut_ptr()), values_work_len: val(1), out: ptr(ptr::from_mut(&mut out64))));
    null_case!(rows, calls, source, rm_sampling_alias_weights_from_float_i64(weights: ptr(integers.as_ptr()), weights_len: val(1), scaled: ptr(items.as_mut_ptr()), scaled_len: val(1), values_work: ptr(f64s.as_mut_ptr()), values_work_len: val(1), out: ptr(work.as_mut_ptr())));
    null_case!(rows, calls, source, rm_sampling_alias_build_float_i64(weights: ptr(integers.as_ptr()), weights_len: val(1), scaled: ptr(items.as_mut_ptr()), scaled_len: val(1), threshold: ptr(threshold.as_mut_ptr()), threshold_len: val(1), alias: ptr(alias.as_mut_ptr()), alias_len: val(1), work: ptr(work.as_mut_ptr()), work_len: val(1), values_work: ptr(f64s.as_mut_ptr()), values_work_len: val(1), out: ptr(ptr::from_mut(&mut out64))));
    let (extra_rows, extra_calls) = extra_null_rows();
    rows.extend(extra_rows);
    calls += extra_calls;
    let header = include_str!("../include/ricemath_sampling.h");
    let declarations: Vec<_> = header.lines().filter_map(|line| {
        let (_, rest) = line.split_once(" rm_sampling_")?;
        let (name, _) = rest.split_once('(')?;
        Some(format!("rm_sampling_{name}"))
    }).filter(|name| !["rm_sampling_error_kind", "rm_sampling_error_kind_name", "rm_sampling_version"].contains(&name.as_str()) && !name.contains('"')).collect();
    assert_eq!(rows.len(), declarations.len());
    rows.sort_unstable(); rows.dedup();
    assert_eq!(rows.len(), declarations.len());
    assert_eq!(declarations.iter().filter(|name| !rows.contains(&name.as_str())).count(), 0);
    println!("null C calls: {calls}; exports: {}", rows.len());
}
unsafe extern "C" fn constant(_: *mut c_void) -> u64 {
    1 << 63
}
#[test]
#[rustfmt::skip]
fn null_context_is_allowed() {
    let (mut out, mut d) = (123.0_f64, detail(true));
    // SAFETY: this callback ignores ctx; output and detail are disjoint writable values.
    let code = unsafe { rm_sampling_standard_normal(Some(constant), ptr::null_mut(), ptr::from_mut(&mut out), ptr::from_mut(&mut d)) };
    assert_eq!(code, 0);
    assert!(same_detail(&d, &detail(false)) && out.is_finite());
}
/// D5.15 call table, a copy of `EDGE_KINDS` of tests/sverif.rs (that test proves Rust gives it).
const EDGE_KINDS: [(&str, [&str; 4]); 5] = [
    ("exponential", ["rate", "rate", "rate", "ok"]),
    ("geometric", ["p", "p", "p", "p"]),
    ("bernoulli", ["p", "ok", "p", "p"]),
    (
        "chi_squared",
        [
            "degrees_of_freedom",
            "degrees_of_freedom",
            "degrees_of_freedom",
            "ok",
        ],
    ),
    (
        "student_t",
        [
            "degrees_of_freedom",
            "degrees_of_freedom",
            "degrees_of_freedom",
            "ok",
        ],
    ),
];
fn c_kind(code: i32, d: &RmSamplingErrorDetail) -> String {
    if code == 0 {
        return "ok".to_owned();
    }
    let bytes: Vec<u8> = d
        .field
        .iter()
        .map(|c| c.to_ne_bytes()[0])
        .take_while(|b| *b != 0)
        .collect();
    String::from_utf8(bytes).unwrap()
}
macro_rules! edge_call {
    ($f:ident, $x:expr, $out:expr) => {{
        let mut source = Source { state: 1, calls: 0 };
        let mut out = $out;
        let mut d = detail(false);
        // SAFETY: output, detail and source are disjoint live values, with a valid callback.
        let code = unsafe {
            $f(
                $x,
                Some(splitmix),
                ptr::from_mut(&mut source).cast(),
                &mut out,
                &mut d,
            )
        };
        c_kind(code, &d)
    }};
}
#[test]
#[rustfmt::skip]
fn d5_15_edge_inputs_give_the_rust_error_kind() {
    for (function, want) in EDGE_KINDS {
        for (k, (x64, x32)) in [(f64::NAN, f32::NAN), (0.0, 0.0), (-1.0, -1.0), (f64::MAX, f32::MAX)].into_iter().enumerate() {
            let (a, b) = match function {
                "exponential" => (edge_call!(rm_sampling_exponential, x64, 0.0_f64), edge_call!(rm_sampling_exponential_f32, x32, 0.0_f32)),
                "geometric" => (edge_call!(rm_sampling_geometric, x64, 0_u64), edge_call!(rm_sampling_geometric_f32, x32, 0_u64)),
                "bernoulli" => (edge_call!(rm_sampling_bernoulli, x64, 0_i32), edge_call!(rm_sampling_bernoulli_f32, x32, 0_i32)),
                "chi_squared" => (edge_call!(rm_sampling_chi_squared, x64, 0.0_f64), edge_call!(rm_sampling_chi_squared_f32, x32, 0.0_f32)),
                "student_t" => (edge_call!(rm_sampling_student_t, x64, 0.0_f64), edge_call!(rm_sampling_student_t_f32, x32, 0.0_f32)),
                other => panic!("no edge function {other}"),
            };
            assert_eq!((a.as_str(), b.as_str()), (want[k], want[k]), "{function} input {k}");
        }
    }
}
#[test]
#[rustfmt::skip]
fn d5_16_short_buffer_gives_a_status_and_keeps_the_next_element() {
    let weights = [3_u64, 0, 1];
    let (mut threshold, mut alias, mut work, mut total) = ([7_u64; 3], [7_u32; 3], [7_u32; 3], 9_u64);
    let mut d = detail(false);
    // SAFETY: each length is at most the length of its live buffer; threshold is one short.
    let code = unsafe { rm_sampling_alias_build(weights.as_ptr(), 3, threshold.as_mut_ptr(), 2, alias.as_mut_ptr(), 3, work.as_mut_ptr(), 3, ptr::from_mut(&mut total), ptr::from_mut(&mut d)) };
    assert_ne!(code, 0);
    assert_eq!(c_kind(code, &d), "threshold");
    assert_eq!((threshold[2], total), (7, 9));
    let (mut out, mut perm) = ([7.0_f64; 4], [7_u32; 2]);
    let mut source = Source { state: 1, calls: 0 };
    let mut d = detail(false);
    // SAFETY: out holds 4 live elements and the call gets 3 (one short of n * dim = 4).
    let code = unsafe { rm_sampling_latin_hypercube(2, out.as_mut_ptr(), 3, perm.as_mut_ptr(), 2, Some(splitmix), ptr::from_mut(&mut source).cast(), ptr::from_mut(&mut d)) };
    assert_ne!(code, 0);
    assert_eq!(c_kind(code, &d), "out");
    assert_eq!(out[3].to_bits(), 7.0_f64.to_bits());
}
