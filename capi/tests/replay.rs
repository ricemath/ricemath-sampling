//! Replay every values and integers fixture through the C boundary and the Rust core.
#![cfg(test)]
use core::{ffi::c_void, ptr};
use ricemath_sampling::{self as core_api, Error, RandomSource};
use ricemath_sampling_capi::*;
use std::{collections::BTreeSet, time::Instant};

#[derive(Debug)]
struct Source(u64);
impl RandomSource for Source {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}
unsafe extern "C" fn splitmix(ctx: *mut c_void) -> u64 {
    // SAFETY: each call supplies a live, exclusively borrowed u64 state.
    let state = unsafe { &mut *ctx.cast::<u64>() };
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}
fn part(v: &str, prefix: char) -> Option<u64> {
    v.split('/')
        .find_map(|p| p.strip_prefix(prefix)?.parse().ok())
}
fn parse<T: core::str::FromStr>(s: &str) -> T
where
    T::Err: core::fmt::Debug,
{
    s.parse().unwrap()
}
fn size(s: &str) -> usize {
    parse(&parse::<f64>(s).to_string())
}
fn detail(mark: bool) -> RmSamplingErrorDetail {
    let n = u64::from(mark);
    RmSamplingErrorDetail {
        code: i32::from(mark),
        set: u32::from(mark),
        expected: n,
        found: n,
        index: n,
        expected_value: f64::from(u32::from(mark)),
        found_value: f64::from(u32::from(mark)),
        field: [i8::from(mark); 32],
        reason: [i8::from(mark); 128],
    }
}
trait Key {
    fn key(&self) -> u64;
}
macro_rules! key {
    ($t:ty, $f:expr) => {
        impl Key for $t {
            fn key(&self) -> u64 {
                ($f)(*self)
            }
        }
    };
}
key!(f64, f64::to_bits);
key!(f32, |v: f32| u64::from(v.to_bits()));
key!(u64, |v| v);
key!(usize, |v| u64::try_from(v).unwrap());
key!(i32, |v| u64::try_from(v).unwrap());
fn equal<T: Key>(a: &[T], b: &[T]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| a.key() == b.key())
}
struct Replay {
    rust: Source,
    c: u64,
    null: bool,
    ok: bool,
}
impl Replay {
    fn context(&mut self) -> *mut c_void {
        ptr::from_mut(&mut self.c).cast()
    }
    fn check<T>(
        &mut self,
        r: &Result<T, Error>,
        code: i32,
        names: &[&str],
        d: &RmSamplingErrorDetail,
    ) {
        let expected = r
            .as_ref()
            .err()
            .map_or_else(|| detail(false), |e| fault_of(e, names).detail());
        self.ok &= code == r.as_ref().err().map_or(0, |e| error_code(e, names));
        self.ok &= self.null
            || (d.code == expected.code
                && d.set == expected.set
                && d.expected == expected.expected
                && d.found == expected.found
                && d.index == expected.index
                && d.expected_value.to_bits() == expected.expected_value.to_bits()
                && d.found_value.to_bits() == expected.found_value.to_bits()
                && d.field == expected.field
                && d.reason == expected.reason);
    }
}
macro_rules! checked {
    ($s:ident, $d:ident, [$($name:literal),*], $core:expr, $c:expr) => {{
        let result = $core;
        let mut storage = detail(true);
        let $d = if $s.null { ptr::null_mut() } else { ptr::from_mut(&mut storage) };
        // SAFETY: all buffers and outputs are live, aligned, disjoint, and of the supplied lengths;
        // the callback context is the separate C generator state and detail is null or writable.
        let code = unsafe { $c };
        $s.check(&result, code, &[$($name),*], &storage);
        result
    }};
}
macro_rules! scalar {
    ($s:ident, [$($name:literal),*], $core:expr, $c:ident($($arg:expr),*), $marker:expr) => {{
        let mut out = $marker;
        let result = checked!($s, d, [$($name),*], $core, $c($($arg,)* &mut out, d));
        $s.ok &= out.key() == result.as_ref().map_or_else(|_| ($marker).key(), Key::key);
        result.map(|_| ())
    }};
}
macro_rules! floats {
    ($fn:ident, $t:ty, $open:ident, $fine:ident, $strata:ident, $latin:ident, $(($name:literal, $core:ident, $c:ident, [$($p:literal => $i:literal),*])),*) => {
        #[rustfmt::skip]
        fn $fn(f: &str, v: &str, a: &[&str], s: &mut Replay) -> Result<(), Error> {
            let index = usize::try_from(part(v, 'i').unwrap_or(0)).unwrap();
            match f {
                "uniform_open" => scalar!(s, ["bits", "out"], Ok::<$t, Error>(core_api::uniform_open(parse(&v[1..]))), $open(parse(&v[1..])), <$t>::from(-123.0_f32)),
                "stratified" | "latin_hypercube" => {
                    let n = size(a[0]);
                    let len = if f == "stratified" { n } else { n * size(a[1]) };
                    let (mut x, mut y, mut p, mut q) = (vec![<$t>::from(0.0_f32); len], vec![<$t>::from(0.0_f32); len], vec![0; n], vec![0; n]);
                    let r = if f == "stratified" {
                        checked!(s, d, ["out", "out_len", "next_u64", "ctx"], core_api::stratified(&mut x, &mut s.rust), $strata(y.as_mut_ptr(), len, Some(splitmix), s.context(), d))
                    } else {
                        checked!(s, d, ["n", "out", "out_len", "perm", "perm_len", "next_u64", "ctx"], core_api::latin_hypercube(n, &mut x, &mut p, &mut s.rust), $latin(n, y.as_mut_ptr(), len, q.as_mut_ptr(), n, Some(splitmix), s.context(), d))
                    };
                    s.ok &= equal(&x, &y) && p == q;
                    if r.is_ok() { s.ok &= x[index].to_bits() == y[index].to_bits(); }
                    r
                }
                "uniform_fine" => {
                    for _ in 0..=index { scalar!(s, ["next_u64", "ctx", "out"], Ok::<$t, Error>(core_api::uniform_fine(&mut s.rust)), $fine(Some(splitmix), s.context()), <$t>::from(-123.0_f32))?; }
                    Ok(())
                }
                $($name => {
                    for _ in 0..=index {
                        scalar!(s, [$($p,)* "next_u64", "ctx", "out"], core_api::$core::<$t, _>($(parse::<$t>(a[$i]),)* &mut s.rust), $c($(parse::<$t>(a[$i]),)* Some(splitmix), s.context()), <$t>::from(-123.0_f32))?;
                    }
                    Ok(())
                },)*
                _ => panic!("unknown float function {f}"),
            }
        }
    };
}
macro_rules! float_table {
    ($fn:ident, $t:ty, $open:ident, $fine:ident, $strata:ident, $latin:ident, $($c:ident),*) => {
        float_table!(@expand $fn, $t, $open, $fine, $strata, $latin; $($c),*);
    };
    (@expand $fn:ident, $t:ty, $open:ident, $fine:ident, $strata:ident, $latin:ident;
        $sn:ident, $n:ident, $nt:ident, $e:ident, $w:ident, $gu:ident, $l:ident, $ca:ident, $p:ident, $ga:ident, $b:ident, $ch:ident, $st:ident) => {
        floats!($fn, $t, $open, $fine, $strata, $latin,
            ("standard_normal", standard_normal, $sn, []),
            ("normal", normal, $n, ["mean" => 0, "standard_deviation" => 1]),
            ("normal_tail", normal_tail, $nt, ["a" => 0]),
            ("exponential", exponential, $e, ["rate" => 0]),
            ("weibull", weibull, $w, ["shape" => 0, "scale" => 1]),
            ("gumbel", gumbel, $gu, ["location" => 0, "scale" => 1]),
            ("logistic", logistic, $l, ["location" => 0, "scale" => 1]),
            ("cauchy", cauchy, $ca, ["location" => 0, "scale" => 1]),
            ("pareto", pareto, $p, ["shape" => 0, "scale" => 1]),
            ("gamma", gamma, $ga, ["shape" => 0, "scale" => 1]),
            ("beta", beta, $b, ["a" => 0, "b" => 1]),
            ("chi_squared", chi_squared, $ch, ["degrees_of_freedom" => 0]),
            ("student_t", student_t, $st, ["degrees_of_freedom" => 0]));
    };
}
#[rustfmt::skip]
float_table!(float64, f64, rm_sampling_uniform_open, rm_sampling_uniform_fine, rm_sampling_stratified, rm_sampling_latin_hypercube,
    rm_sampling_standard_normal, rm_sampling_normal, rm_sampling_normal_tail, rm_sampling_exponential, rm_sampling_weibull,
    rm_sampling_gumbel, rm_sampling_logistic, rm_sampling_cauchy, rm_sampling_pareto, rm_sampling_gamma, rm_sampling_beta,
    rm_sampling_chi_squared, rm_sampling_student_t);
#[rustfmt::skip]
float_table!(float32, f32, rm_sampling_uniform_open_f32, rm_sampling_uniform_fine_f32, rm_sampling_stratified_f32, rm_sampling_latin_hypercube_f32,
    rm_sampling_standard_normal_f32, rm_sampling_normal_f32, rm_sampling_normal_tail_f32, rm_sampling_exponential_f32, rm_sampling_weibull_f32,
    rm_sampling_gumbel_f32, rm_sampling_logistic_f32, rm_sampling_cauchy_f32, rm_sampling_pareto_f32, rm_sampling_gamma_f32, rm_sampling_beta_f32,
    rm_sampling_chi_squared_f32, rm_sampling_student_t_f32);

macro_rules! typed_integers {
    ($fn:ident, $t:ty, $bernoulli:ident, $geometric:ident, $weighted:ident) => {
        #[rustfmt::skip]
        fn $fn(f: &str, v: &str, a: &[&str], s: &mut Replay) -> Result<(), Error> {
            let index = usize::try_from(part(v, 'i').unwrap_or(0)).unwrap();
            if f == "weighted_reservoir_offer" {
                let k = usize::try_from(part(v, 'k').unwrap()).unwrap();
                let (mut x, mut y, mut keys, mut ckeys, mut len, mut clen) = (vec![0; k], vec![0; k], vec![<$t>::from(0.0_f32); k], vec![<$t>::from(0.0_f32); k], 0, 0);
                for (i, w) in a.iter().enumerate() {
                    let item = u64::try_from(i).unwrap();
                    let r = checked!(s, d, ["items", "items_len", "keys", "keys_len", "len", "item", "weight", "next_u64", "ctx"],
                        core_api::weighted_reservoir_offer(&mut x, &mut keys, &mut len, item, parse::<$t>(w), &mut s.rust),
                        $weighted(y.as_mut_ptr(), k, ckeys.as_mut_ptr(), k, &mut clen, item, parse::<$t>(w), Some(splitmix), s.context(), d));
                    s.ok &= x == y && equal(&keys, &ckeys) && len == clen;
                    r?;
                }
            } else {
                for _ in 0..=index {
                    if f == "bernoulli" {
                        scalar!(s, ["p", "next_u64", "ctx", "out"], core_api::bernoulli(parse::<$t>(a[0]), &mut s.rust).map(i32::from), $bernoulli(parse::<$t>(a[0]), Some(splitmix), s.context()), 123_i32)?;
                    } else {
                        scalar!(s, ["p", "next_u64", "ctx", "out"], core_api::geometric(parse::<$t>(a[0]), &mut s.rust), $geometric(parse::<$t>(a[0]), Some(splitmix), s.context()), 123_u64)?;
                    }
                }
            }
            Ok(())
        }
    };
}
#[rustfmt::skip]
typed_integers!(int64, f64, rm_sampling_bernoulli, rm_sampling_geometric, rm_sampling_weighted_reservoir_offer);
#[rustfmt::skip]
typed_integers!(int32, f32, rm_sampling_bernoulli_f32, rm_sampling_geometric_f32, rm_sampling_weighted_reservoir_offer_f32);

#[rustfmt::skip]
fn integers(f: &str, v: &str, a: &[&str], s: &mut Replay) -> Result<(), Error> {
    let index = usize::try_from(part(v, 'i').unwrap_or(0)).unwrap();
    match f {
        "bernoulli" | "geometric" | "weighted_reservoir_offer" => {
            if v.starts_with("f32/") { int32(f, v, a, s) } else { int64(f, v, a, s) }
        }
        "uniform_below" | "bernoulli_ratio" => {
            for _ in 0..=index {
                if f == "uniform_below" {
                    scalar!(s, ["n", "next_u64", "ctx", "out"], core_api::uniform_below(parse(a[0]), &mut s.rust), rm_sampling_uniform_below(parse(a[0]), Some(splitmix), s.context()), 123_u64)?;
                } else {
                    scalar!(s, ["numerator", "denominator", "next_u64", "ctx", "out"], core_api::bernoulli_ratio(parse(a[0]), parse(a[1]), &mut s.rust).map(i32::from), rm_sampling_bernoulli_ratio(parse(a[0]), parse(a[1]), Some(splitmix), s.context()), 123_i32)?;
                }
            }
            Ok(())
        }
        "shuffle" | "choose_sorted" | "reservoir_offer" => {
            let n: u64 = parse(a[0]);
            let mut x: Vec<u64> = if f == "shuffle" { (0..n).collect() } else { vec![0; size(a[1])] };
            let mut y = x.clone();
            let k = x.len();
            let (mut seen, mut cseen) = (0, 0);
            let result = if f == "shuffle" {
                checked!(s, d, ["items", "items_len", "next_u64", "ctx"], core_api::shuffle(&mut x, &mut s.rust), rm_sampling_shuffle_u64(y.as_mut_ptr(), k, Some(splitmix), s.context(), d))
            } else if f == "choose_sorted" {
                checked!(s, d, ["n", "out", "out_len", "next_u64", "ctx"], core_api::choose_sorted(n, &mut x, &mut s.rust), rm_sampling_choose_sorted(n, y.as_mut_ptr(), k, Some(splitmix), s.context(), d))
            } else {
                (|| {
                    for item in 0..n {
                        let r = checked!(s, d, ["items", "items_len", "seen", "item", "next_u64", "ctx"], core_api::reservoir_offer(&mut x, &mut seen, item, &mut s.rust), rm_sampling_reservoir_offer(y.as_mut_ptr(), k, &mut cseen, item, Some(splitmix), s.context(), d));
                        s.ok &= x == y && seen == cseen;
                        r?;
                    }
                    Ok(())
                })()
            };
            s.ok &= x == y && seen == cseen;
            result
        }
        "alias_build" | "alias_sample" => {
            let weights: Vec<u64> = a.iter().map(|s| parse(s)).collect();
            let n = weights.len();
            let (mut t, mut al, mut work) = (vec![0; n], vec![0; n], vec![0; n]);
            if f == "alias_build" {
                let (mut ct, mut ca, mut cw, mut total) = (t.clone(), al.clone(), work.clone(), 123_u64);
                let r = checked!(s, d, ["weights", "weights_len", "threshold", "threshold_len", "alias", "alias_len", "work", "work_len", "out"], core_api::alias_build(&weights, &mut t, &mut al, &mut work), rm_sampling_alias_build(weights.as_ptr(), n, ct.as_mut_ptr(), n, ca.as_mut_ptr(), n, cw.as_mut_ptr(), n, &mut total, d));
                s.ok &= total == *r.as_ref().unwrap_or(&123) && t == ct && al == ca && work == cw;
                r.map(|_| ())
            } else {
                let total = core_api::alias_build(&weights, &mut t, &mut al, &mut work).unwrap();
                for _ in 0..=index {
                    scalar!(s, ["threshold", "threshold_len", "alias", "alias_len", "total", "next_u64", "ctx", "out"], core_api::alias_sample(&t, &al, total, &mut s.rust), rm_sampling_alias_sample(t.as_ptr(), n, al.as_ptr(), n, total, Some(splitmix), s.context()), 123_usize)?;
                }
                Ok(())
            }
        }
        _ => panic!("unknown integer function {f}"),
    }
}
#[test]
fn replay_values_and_integers() {
    let start = Instant::now();
    let mut failures = Vec::new();
    for (name, text, expected, expected_errors, functions) in [
        (
            "values.tsv",
            include_str!("../../tests/fixtures/values.tsv"),
            1105,
            35,
            17,
        ),
        (
            "values_f32.tsv",
            include_str!("../../tests/fixtures/values_f32.tsv"),
            1090,
            41,
            17,
        ),
        (
            "integers.tsv",
            include_str!("../../tests/fixtures/integers.tsv"),
            493,
            24,
            11,
        ),
    ] {
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
        let col = |name| columns.iter().position(|&c| c == name).unwrap();
        let (mut count, mut errors, mut names) = (0, 0, BTreeSet::new());
        for line in lines {
            let row: Vec<_> = line.split('\t').collect();
            let (f, v, args) = (row[col("function")], row[col("variant")], row[col("args")]);
            let a: Vec<_> = if args == "-" {
                vec![]
            } else {
                args.split(',').collect()
            };
            count += 1;
            names.insert(f);
            let mut error = false;
            for null in [false, true] {
                if null && !error {
                    break;
                }
                let seed = part(v, 's').unwrap_or(0);
                let mut s = Replay {
                    rust: Source(seed),
                    c: seed,
                    null,
                    ok: true,
                };
                let result = if f == "splitmix64" {
                    let want: Vec<u64> = row[col("o")].split(',').map(parse).collect();
                    let rust: Vec<_> = (0..4).map(|_| s.rust.next_u64()).collect();
                    let c: Vec<_> = (0..4)
                        .map(|_| {
                            // SAFETY: context points to the live, separate C generator state.
                            unsafe { splitmix(s.context()) }
                        })
                        .collect();
                    s.ok &= rust == want && c == want;
                    Ok(())
                } else if name == "integers.tsv" {
                    integers(f, v, &a, &mut s)
                } else if name == "values.tsv" {
                    float64(f, v, &a, &mut s)
                } else {
                    float32(f, v, &a, &mut s)
                };
                error = result.is_err();
                s.ok &= error == (row[col("error")] != "-") && s.rust.0 == s.c;
                if !s.ok {
                    failures.push(format!("{name} {f} {v} null_detail={null}"));
                }
            }
            errors += usize::from(error);
        }
        println!(
            "{name}: {count} rows, {errors} errors, {} functions",
            names.len()
        );
        assert_eq!(
            (count, errors, names.len()),
            (expected, expected_errors, functions)
        );
    }
    println!("replay seconds: {:.6}", start.elapsed().as_secs_f64());
    assert!(
        failures.is_empty(),
        "{} differing rows:\n{}",
        failures.len(),
        failures.into_iter().take(20).collect::<Vec<_>>().join("\n")
    );
}
