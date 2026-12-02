//! Nonfinite inputs and required null pointers fail before drawing or changing outputs.
#![cfg(test)]
use core::{ffi::c_void, ptr};
use ricemath_sampling::{self as core_api, Error, RandomSource};
use ricemath_sampling_capi::*;

#[derive(Debug)]
struct Source {
    state: u64,
    calls: usize,
}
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
fn detail(mark: bool) -> RmSamplingErrorDetail {
    RmSamplingErrorDetail {
        code: i32::from(mark),
        set: u32::from(mark),
        expected: u64::from(mark),
        found: u64::from(mark),
        index: u64::from(mark),
        expected_value: f64::from(u32::from(mark)),
        found_value: f64::from(u32::from(mark)),
        field: [core::ffi::c_char::from(mark); 32],
        reason: [core::ffi::c_char::from(mark); 128],
    }
}
fn same_detail(a: &RmSamplingErrorDetail, b: &RmSamplingErrorDetail) -> bool {
    a == b
        && a.expected_value.to_bits() == b.expected_value.to_bits()
        && a.found_value.to_bits() == b.found_value.to_bits()
}

macro_rules! invalid {
    ($count:ident, $t:ty, $c:ident, $core:ident, $marker:expr, [$($name:literal => $i:literal),+]) => {{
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
    }};
}
macro_rules! parameter_cases {
    ($count:ident, $t:ty, $(($c:ident, $core:ident, $marker:expr, [$($name:literal => $i:literal),+])),+ $(,)?) => {
        $(invalid!($count, $t, $c, $core, $marker, [$($name => $i),+]);)+
    };
}
macro_rules! weighted_invalid {
    ($count:ident, $t:ty, $c:ident) => {
        for weight in [<$t>::NAN, <$t>::INFINITY, <$t>::NEG_INFINITY] {
            let names = &[
                "items",
                "items_len",
                "keys",
                "keys_len",
                "len",
                "item",
                "weight",
                "next_u64",
                "ctx",
            ];
            let (mut items, mut keys, mut len) = ([77], [123.0 as $t], 0);
            let mut rust = Source { state: 1, calls: 0 };
            let e = core_api::weighted_reservoir_offer(
                &mut items, &mut keys, &mut len, 9, weight, &mut rust,
            )
            .unwrap_err();
            let mut c = Source { state: 1, calls: 0 };
            let mut d = detail(true);
            // SAFETY: all buffers and scalars are disjoint live values of the stated lengths.
            let code = unsafe {
                $c(
                    items.as_mut_ptr(),
                    1,
                    keys.as_mut_ptr(),
                    1,
                    &mut len,
                    9,
                    weight,
                    Some(splitmix),
                    ptr::from_mut(&mut c).cast(),
                    &mut d,
                )
            };
            assert_eq!(code, error_code(&e, names));
            assert_eq!(code, 1 + 256 * 7);
            assert!(same_detail(&d, &fault_of(&e, names).detail()));
            assert_eq!(items, [77]);
            assert_eq!(keys[0].to_bits(), (123.0 as $t).to_bits());
            assert_eq!((len, c.calls, rust.calls), (0, 0, 0));
            $count += 1;
        }
    };
}
#[test]
#[rustfmt::skip]
fn nonfinite_parameters() {
    let mut count = 0;
    parameter_cases!(count, f64,
        (rm_sampling_normal, normal, -123.0_f64, ["mean" => 0, "standard_deviation" => 1]),
        (rm_sampling_normal_tail, normal_tail, -123.0_f64, ["a" => 0]),
        (rm_sampling_exponential, exponential, -123.0_f64, ["rate" => 0]),
        (rm_sampling_weibull, weibull, -123.0_f64, ["shape" => 0, "scale" => 1]),
        (rm_sampling_gumbel, gumbel, -123.0_f64, ["location" => 0, "scale" => 1]),
        (rm_sampling_logistic, logistic, -123.0_f64, ["location" => 0, "scale" => 1]),
        (rm_sampling_cauchy, cauchy, -123.0_f64, ["location" => 0, "scale" => 1]),
        (rm_sampling_pareto, pareto, -123.0_f64, ["shape" => 0, "scale" => 1]),
        (rm_sampling_gamma, gamma, -123.0_f64, ["shape" => 0, "scale" => 1]),
        (rm_sampling_beta, beta, -123.0_f64, ["a" => 0, "b" => 1]),
        (rm_sampling_chi_squared, chi_squared, -123.0_f64, ["degrees_of_freedom" => 0]),
        (rm_sampling_student_t, student_t, -123.0_f64, ["degrees_of_freedom" => 0]),
        (rm_sampling_bernoulli, bernoulli, 123_i32, ["p" => 0]),
        (rm_sampling_geometric, geometric, 123_u64, ["p" => 0]),
    );
    parameter_cases!(count, f32,
        (rm_sampling_normal_f32, normal, -123.0_f32, ["mean" => 0, "standard_deviation" => 1]),
        (rm_sampling_normal_tail_f32, normal_tail, -123.0_f32, ["a" => 0]),
        (rm_sampling_exponential_f32, exponential, -123.0_f32, ["rate" => 0]),
        (rm_sampling_weibull_f32, weibull, -123.0_f32, ["shape" => 0, "scale" => 1]),
        (rm_sampling_gumbel_f32, gumbel, -123.0_f32, ["location" => 0, "scale" => 1]),
        (rm_sampling_logistic_f32, logistic, -123.0_f32, ["location" => 0, "scale" => 1]),
        (rm_sampling_cauchy_f32, cauchy, -123.0_f32, ["location" => 0, "scale" => 1]),
        (rm_sampling_pareto_f32, pareto, -123.0_f32, ["shape" => 0, "scale" => 1]),
        (rm_sampling_gamma_f32, gamma, -123.0_f32, ["shape" => 0, "scale" => 1]),
        (rm_sampling_beta_f32, beta, -123.0_f32, ["a" => 0, "b" => 1]),
        (rm_sampling_chi_squared_f32, chi_squared, -123.0_f32, ["degrees_of_freedom" => 0]),
        (rm_sampling_student_t_f32, student_t, -123.0_f32, ["degrees_of_freedom" => 0]),
        (rm_sampling_bernoulli_f32, bernoulli, 123_i32, ["p" => 0]),
        (rm_sampling_geometric_f32, geometric, 123_u64, ["p" => 0]),
    );
    weighted_invalid!(count, f64, rm_sampling_weighted_reservoir_offer);
    weighted_invalid!(count, f32, rm_sampling_weighted_reservoir_offer_f32);
    assert_eq!(count, 138);
    println!("nonfinite C calls: {count}");
}
macro_rules! argument {
    ($null:expr, $name:expr, val($v:expr)) => {
        $v
    };
    ($null:expr, $name:expr, ctx($v:expr)) => {
        $v
    };
    ($null:expr, $name:expr, ptr($v:expr)) => {
        if $null == $name { ptr::null_mut() } else { $v }
    };
    ($null:expr, $name:expr, cb($v:expr)) => {
        if $null == $name {
            None
        } else {
            Some($v as unsafe extern "C" fn(*mut c_void) -> u64)
        }
    };
}
macro_rules! null_case {
    ($rows:ident, $calls:ident, $source:ident, $f:ident($($name:ident: $kind:ident($value:expr)),* $(,)?)) => {{
        $rows.push(stringify!($f));
        let names = &[$(stringify!($name)),*];
        let kinds = &[$(stringify!($kind)),*];
        for (k, (&name, &kind)) in names.iter().zip(kinds).enumerate() {
            if kind != "ptr" && kind != "cb" { continue; }
            for null_detail in [false, true] {
                let mut d = detail(true);
                let dp = if null_detail { ptr::null_mut() } else { ptr::from_mut(&mut d) };
                // SAFETY: only the pointer under test is null; other buffers are live and disjoint.
                let code = unsafe { $f($(argument!(name, stringify!($name), $kind($value)),)* dp) };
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
    }};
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
    null_case!(rows, calls, source, rm_sampling_stratified_f32(out: ptr(f32s.as_mut_ptr()), out_len: val(1), next_u64: cb(splitmix), ctx: ctx(ctx)));
    null_case!(rows, calls, source, rm_sampling_latin_hypercube_f32(n: val(1), out: ptr(f32s.as_mut_ptr()), out_len: val(1), perm: ptr(work.as_mut_ptr()), perm_len: val(1), next_u64: cb(splitmix), ctx: ctx(ctx)));
    let header = include_str!("../include/ricemath_sampling.h");
    let declarations: Vec<_> = header.lines().filter_map(|line| {
        let (_, rest) = line.split_once(" rm_sampling_")?;
        let (name, _) = rest.split_once('(')?;
        Some(format!("rm_sampling_{name}"))
    }).filter(|name| !["rm_sampling_error_kind", "rm_sampling_error_kind_name", "rm_sampling_version"].contains(&name.as_str())).collect();
    assert_eq!(rows.len(), declarations.len());
    rows.sort_unstable(); rows.dedup();
    assert_eq!(rows.len(), declarations.len());
    assert!(declarations.iter().all(|name| rows.contains(&name.as_str())));
    println!("null C calls: {calls}; exports: {}", rows.len());
}
unsafe extern "C" fn constant(_: *mut c_void) -> u64 {
    1 << 63
}
#[test]
fn null_context_is_allowed() {
    let (mut out, mut d) = (123.0_f64, detail(true));
    // SAFETY: this callback ignores ctx; output and detail are disjoint writable values.
    assert_eq!(
        unsafe { rm_sampling_standard_normal(Some(constant), ptr::null_mut(), &mut out, &mut d) },
        0
    );
    assert!(same_detail(&d, &detail(false)));
    assert!(out.is_finite());
}
