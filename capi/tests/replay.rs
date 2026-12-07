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
fn number<T: core_api::Float>(s: &str) -> T {
    T::from_f64(parse(s))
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
        field: [core::ffi::c_char::from(mark); 32],
        reason: [core::ffi::c_char::from(mark); 128],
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
key!(i32, |v: i32| u64::from(u32::from_ne_bytes(v.to_ne_bytes())));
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
        let result = checked!($s, d, [$($name),*], $core, $c($($arg,)* ptr::from_mut(&mut out), d));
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
                        scalar!(s, [$($p,)* "next_u64", "ctx", "out"], core_api::$core::<$t, _>($(number::<$t>(a[$i]),)* &mut s.rust), $c($(number::<$t>(a[$i]),)* Some(splitmix), s.context()), <$t>::from(-123.0_f32))?;
                    }
                    Ok(())
                },)*
                _ => panic!("unknown float function {f}"),
            }
        }
    };
}
macro_rules! float_table {
    ($(($name:literal, $core:ident, $c64:ident, $c32:ident, [$($p:literal => $i:literal),*])),*) => {
        floats!(float64, f64, rm_sampling_uniform_open, rm_sampling_uniform_fine,
            rm_sampling_stratified, rm_sampling_latin_hypercube, $(($name, $core, $c64, [$($p => $i),*])),*);
        floats!(float32, f32, rm_sampling_uniform_open_f32, rm_sampling_uniform_fine_f32,
            rm_sampling_stratified_f32, rm_sampling_latin_hypercube_f32, $(($name, $core, $c32, [$($p => $i),*])),*);
    };
}
#[rustfmt::skip]
float_table!(
    ("standard_normal", standard_normal, rm_sampling_standard_normal, rm_sampling_standard_normal_f32, []),
    ("normal", normal, rm_sampling_normal, rm_sampling_normal_f32, ["mean" => 0, "standard_deviation" => 1]),
    ("normal_tail", normal_tail, rm_sampling_normal_tail, rm_sampling_normal_tail_f32, ["a" => 0]),
    ("exponential", exponential, rm_sampling_exponential, rm_sampling_exponential_f32, ["rate" => 0]),
    ("weibull", weibull, rm_sampling_weibull, rm_sampling_weibull_f32, ["shape" => 0, "scale" => 1]),
    ("gumbel", gumbel, rm_sampling_gumbel, rm_sampling_gumbel_f32, ["location" => 0, "scale" => 1]),
    ("logistic", logistic, rm_sampling_logistic, rm_sampling_logistic_f32, ["location" => 0, "scale" => 1]),
    ("cauchy", cauchy, rm_sampling_cauchy, rm_sampling_cauchy_f32, ["location" => 0, "scale" => 1]),
    ("pareto", pareto, rm_sampling_pareto, rm_sampling_pareto_f32, ["shape" => 0, "scale" => 1]),
    ("gamma", gamma, rm_sampling_gamma, rm_sampling_gamma_f32, ["shape" => 0, "scale" => 1]),
    ("beta", beta, rm_sampling_beta, rm_sampling_beta_f32, ["a" => 0, "b" => 1]),
    ("chi_squared", chi_squared, rm_sampling_chi_squared, rm_sampling_chi_squared_f32, ["degrees_of_freedom" => 0]),
    ("student_t", student_t, rm_sampling_student_t, rm_sampling_student_t_f32, ["degrees_of_freedom" => 0]));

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
                        core_api::weighted_reservoir_offer(&mut x, &mut keys, &mut len, item, number::<$t>(w), &mut s.rust),
                        $weighted(y.as_mut_ptr(), k, ckeys.as_mut_ptr(), k, ptr::from_mut(&mut clen), item, number::<$t>(w), Some(splitmix), s.context(), d));
                    s.ok &= x == y && equal(&keys, &ckeys) && len == clen;
                    r?;
                }
            } else {
                for _ in 0..=index {
                    if f == "bernoulli" {
                        scalar!(s, ["p", "next_u64", "ctx", "out"], core_api::bernoulli(number::<$t>(a[0]), &mut s.rust).map(i32::from), $bernoulli(number::<$t>(a[0]), Some(splitmix), s.context()), 123_i32)?;
                    } else {
                        scalar!(s, ["p", "next_u64", "ctx", "out"], core_api::geometric(number::<$t>(a[0]), &mut s.rust), $geometric(number::<$t>(a[0]), Some(splitmix), s.context()), 123_u64)?;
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
                        let r = checked!(s, d, ["items", "items_len", "seen", "item", "next_u64", "ctx"], core_api::reservoir_offer(&mut x, &mut seen, item, &mut s.rust), rm_sampling_reservoir_offer(y.as_mut_ptr(), k, ptr::from_mut(&mut cseen), item, Some(splitmix), s.context(), d));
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
                let r = checked!(s, d, ["weights", "weights_len", "threshold", "threshold_len", "alias", "alias_len", "work", "work_len", "out"], core_api::alias_build(&weights, &mut t, &mut al, &mut work), rm_sampling_alias_build(weights.as_ptr(), n, ct.as_mut_ptr(), n, ca.as_mut_ptr(), n, cw.as_mut_ptr(), n, ptr::from_mut(&mut total), d));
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
fn generator_row(oracle: &str, s: &mut Replay) -> bool {
    let want: Vec<u64> = oracle.split(',').map(parse).collect();
    let rust: Vec<_> = (0..4).map(|_| s.rust.next_u64()).collect();
    let c: Vec<_> = (0..4)
        .map(|_| {
            // SAFETY: context points to the live, separate C generator state.
            unsafe { splitmix(s.context()) }
        })
        .collect();
    rust == want && c == want
}
const FLOAT64: &str = include_str!("../../tests/fixtures/values.tsv");
const FLOAT32: &str = include_str!("../../tests/fixtures/values_f32.tsv");
const INTEGERS: &str = include_str!("../../tests/fixtures/integers.tsv");
#[test]
fn replay_values_and_integers() {
    let start = Instant::now();
    let mut failures = Vec::new();
    for (name, text, expected, expected_errors, functions) in [
        ("values.tsv", FLOAT64, 1105, 35, 17),
        ("values_f32.tsv", FLOAT32, 1090, 41, 17),
        ("integers.tsv", INTEGERS, 502, 24, 11),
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
                    s.ok &= generator_row(row[col("o")], &mut s);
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

#[rustfmt::skip]
fn extra_f64() {
    type T = f64;
    let v = |x: f32| T::from(x);
    let detail_ptr = |d: &mut RmSamplingErrorDetail| ptr::from_mut(d);
    let (a, mut ca) = (Source(0x1234_5678_9ABC_DEF0_u64), 0x1234_5678_9ABC_DEF0_u64);
    let mut rust = a; let mut d = detail(true);
    let cx = |c: &mut u64| ptr::from_mut(c).cast::<c_void>();
    // poisson
    let r = core_api::bernoulli::poisson::<T, _>(v(7.5), &mut rust).unwrap();
    let mut o = 0_u64;
    // SAFETY: live, disjoint outputs and a live generator state.
    assert_eq!(unsafe { rm_sampling_poisson(v(7.5), &mut o, Some(splitmix), cx(&mut ca), detail_ptr(&mut d)) }, 0);
    assert!(o == r && rust.0 == ca, "poisson");
    // binomial
    let r = core_api::bernoulli::binomial::<T, _>(20, v(0.3), &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_binomial(20, v(0.3), &mut o, Some(splitmix), cx(&mut ca), detail_ptr(&mut d)) }, 0);
    assert!(o == r && rust.0 == ca, "binomial");
    // multinomial
    let w = [v(1.0), v(2.0), v(3.0)];
    let (mut x, mut y) = ([0_u64; 3], [0_u64; 3]);
    core_api::bernoulli::multinomial::<T, _>(30, &w, &mut x, &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_multinomial(30, w.as_ptr(), 3, y.as_mut_ptr(), 3, Some(splitmix), cx(&mut ca), detail_ptr(&mut d)) }, 0);
    assert!(x == y && rust.0 == ca, "multinomial");
    // dirichlet
    let (mut x, mut y) = ([v(0.0); 3], [v(0.0); 3]);
    core_api::gamma::dirichlet::<T, _>(&w, &mut x, &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_dirichlet(w.as_ptr(), 3, y.as_mut_ptr(), 3, Some(splitmix), cx(&mut ca), detail_ptr(&mut d)) }, 0);
    assert!(equal(&x, &y) && rust.0 == ca, "dirichlet");
    // fisher_f
    let r = core_api::gamma::fisher_f::<T, _>(v(3.0), v(5.0), &mut rust).unwrap();
    let mut t = v(-123.0);
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_fisher_f(v(3.0), v(5.0), &mut t, Some(splitmix), cx(&mut ca), detail_ptr(&mut d)) }, 0);
    assert!(t.to_bits() == r.to_bits() && rust.0 == ca, "fisher_f");
    // normal_truncated
    let r = core_api::normal::normal_truncated::<T, _>(v(0.5), v(2.0), &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_normal_truncated(v(0.5), v(2.0), Some(splitmix), cx(&mut ca), &mut t, detail_ptr(&mut d)) }, 0);
    assert!(t.to_bits() == r.to_bits() && rust.0 == ca, "normal_truncated");
    // normal_between
    let r = core_api::normal::normal_between::<T, _>(v(1.0), v(2.0), v(0.0), v(3.0), &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_normal_between(v(1.0), v(2.0), v(0.0), v(3.0), Some(splitmix), cx(&mut ca), &mut t, detail_ptr(&mut d)) }, 0);
    assert!(t.to_bits() == r.to_bits() && rust.0 == ca, "normal_between");
    // cholesky_lower
    let cov = [v(4.0), v(2.0), v(2.0), v(3.0)];
    let (mut x, mut l) = ([v(0.0); 4], [v(0.0); 4]);
    core_api::normal::cholesky_lower::<T>(&cov, 2, &mut x).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_cholesky_lower(cov.as_ptr(), 4, 2, l.as_mut_ptr(), 4, detail_ptr(&mut d)) }, 0);
    assert!(equal(&x, &l), "cholesky_lower");
    // multivariate_normal
    let mean = [v(1.0), v(2.0)];
    let (mut x, mut y) = ([v(0.0); 2], [v(0.0); 2]);
    core_api::normal::multivariate_normal::<T, _>(&mean, &l, &mut x, &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_multivariate_normal(mean.as_ptr(), 2, l.as_ptr(), 4, y.as_mut_ptr(), 2, Some(splitmix), cx(&mut ca), detail_ptr(&mut d)) }, 0);
    assert!(equal(&x, &y) && rust.0 == ca, "multivariate_normal");
    // unit_sphere and unit_ball
    let (mut x, mut y) = ([v(0.0); 4], [v(0.0); 4]);
    core_api::normal::unit_sphere::<T, _>(&mut x, &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_unit_sphere(y.as_mut_ptr(), 4, Some(splitmix), cx(&mut ca), detail_ptr(&mut d)) }, 0);
    assert!(equal(&x, &y) && rust.0 == ca, "unit_sphere");
    core_api::normal::unit_ball::<T, _>(&mut x, &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_unit_ball(y.as_mut_ptr(), 4, Some(splitmix), cx(&mut ca), detail_ptr(&mut d)) }, 0);
    assert!(equal(&x, &y) && rust.0 == ca, "unit_ball");
    // latin_hypercube centered and centred
    let (mut x, mut y, mut p, mut q) = ([v(0.0); 8], [v(0.0); 8], [0_u32; 4], [0_u32; 4]);
    core_api::stratified::latin_hypercube_centered::<T, _>(4, &mut x, &mut p, &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_latin_hypercube_centered(4, y.as_mut_ptr(), 8, q.as_mut_ptr(), 4, Some(splitmix), cx(&mut ca), detail_ptr(&mut d)) }, 0);
    assert!(equal(&x, &y) && p == q && rust.0 == ca, "latin_hypercube_centered");
    // jittered_grid
    let (mut x, mut y) = ([v(0.0); 18], [v(0.0); 18]);
    core_api::stratified::jittered_grid::<T, _>(3, 2, &mut x, &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_jittered_grid(3, 2, y.as_mut_ptr(), 18, Some(splitmix), cx(&mut ca), detail_ptr(&mut d)) }, 0);
    assert!(equal(&x, &y) && rust.0 == ca, "jittered_grid");
    // reservoir_skip_start and reservoir_skip_next
    let mut wr = core_api::subset::reservoir_skip_start::<T, _>(5, &mut rust).unwrap();
    let mut wc = v(-123.0);
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_reservoir_skip_start(5, &mut wc, Some(splitmix), cx(&mut ca), detail_ptr(&mut d)) }, 0);
    assert!(wr.to_bits() == wc.to_bits() && rust.0 == ca, "reservoir_skip_start");
    let (skip, slot) = core_api::subset::reservoir_skip_next::<T, _>(5, &mut wr, &mut rust).unwrap();
    let (mut os, mut sl) = (0_u64, 0_u64);
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_reservoir_skip_next(5, &mut wc, &mut os, &mut sl, Some(splitmix), cx(&mut ca), detail_ptr(&mut d)) }, 0);
    assert!(wr.to_bits() == wc.to_bits() && (skip, slot) == (os, sl) && rust.0 == ca, "reservoir_skip_next");
    // alias_weights_from_float and alias_build_float
    let (mut s1, mut s2) = ([0_u64; 3], [0_u64; 3]);
    let shift = core_api::alias::alias_weights_from_float::<T>(&w, &mut s1).unwrap();
    let mut sh = 123_u32;
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_alias_weights_from_float(w.as_ptr(), 3, s2.as_mut_ptr(), 3, &mut sh, detail_ptr(&mut d)) }, 0);
    assert!(s1 == s2 && shift == sh, "alias_weights_from_float");
    let (mut t1, mut a1, mut k1) = ([0_u64; 3], [0_u32; 3], [0_u32; 3]);
    let (mut t2, mut a2, mut k2) = ([0_u64; 3], [0_u32; 3], [0_u32; 3]);
    let total = core_api::alias::alias_build_float::<T>(&w, &mut s1, &mut t1, &mut a1, &mut k1).unwrap();
    let mut tc = 0_u64;
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_alias_build_float(w.as_ptr(), 3, s2.as_mut_ptr(), 3, t2.as_mut_ptr(), 3, a2.as_mut_ptr(), 3, k2.as_mut_ptr(), 3, &mut tc, detail_ptr(&mut d)) }, 0);
    assert!(total == tc && t1 == t2 && a1 == a2 && s1 == s2, "alias_build_float");
}

#[rustfmt::skip]
fn extra_f32() {
    type T = f32;
    let v = |x: f32| T::from(x);
    let detail_ptr = |d: &mut RmSamplingErrorDetail| ptr::from_mut(d);
    let (a, mut ca) = (Source(0x1234_5678_9ABC_DEF0_u64), 0x1234_5678_9ABC_DEF0_u64);
    let mut rust = a; let mut d = detail(true);
    let cx = |c: &mut u64| ptr::from_mut(c).cast::<c_void>();
    // poisson
    let r = core_api::bernoulli::poisson::<T, _>(v(7.5), &mut rust).unwrap();
    let mut o = 0_u64;
    // SAFETY: live, disjoint outputs and a live generator state.
    assert_eq!(unsafe { rm_sampling_poisson_f32(v(7.5), &mut o, Some(splitmix), cx(&mut ca), detail_ptr(&mut d)) }, 0);
    assert!(o == r && rust.0 == ca, "poisson");
    // binomial
    let r = core_api::bernoulli::binomial::<T, _>(20, v(0.3), &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_binomial_f32(20, v(0.3), &mut o, Some(splitmix), cx(&mut ca), detail_ptr(&mut d)) }, 0);
    assert!(o == r && rust.0 == ca, "binomial");
    // multinomial
    let w = [v(1.0), v(2.0), v(3.0)];
    let (mut x, mut y) = ([0_u64; 3], [0_u64; 3]);
    core_api::bernoulli::multinomial::<T, _>(30, &w, &mut x, &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_multinomial_f32(30, w.as_ptr(), 3, y.as_mut_ptr(), 3, Some(splitmix), cx(&mut ca), detail_ptr(&mut d)) }, 0);
    assert!(x == y && rust.0 == ca, "multinomial");
    // dirichlet
    let (mut x, mut y) = ([v(0.0); 3], [v(0.0); 3]);
    core_api::gamma::dirichlet::<T, _>(&w, &mut x, &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_dirichlet_f32(w.as_ptr(), 3, y.as_mut_ptr(), 3, Some(splitmix), cx(&mut ca), detail_ptr(&mut d)) }, 0);
    assert!(equal(&x, &y) && rust.0 == ca, "dirichlet");
    // fisher_f
    let r = core_api::gamma::fisher_f::<T, _>(v(3.0), v(5.0), &mut rust).unwrap();
    let mut t = v(-123.0);
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_fisher_f_f32(v(3.0), v(5.0), &mut t, Some(splitmix), cx(&mut ca), detail_ptr(&mut d)) }, 0);
    assert!(t.to_bits() == r.to_bits() && rust.0 == ca, "fisher_f");
    // normal_truncated
    let r = core_api::normal::normal_truncated::<T, _>(v(0.5), v(2.0), &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_normal_truncated_f32(v(0.5), v(2.0), Some(splitmix), cx(&mut ca), &mut t, detail_ptr(&mut d)) }, 0);
    assert!(t.to_bits() == r.to_bits() && rust.0 == ca, "normal_truncated");
    // normal_between
    let r = core_api::normal::normal_between::<T, _>(v(1.0), v(2.0), v(0.0), v(3.0), &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_normal_between_f32(v(1.0), v(2.0), v(0.0), v(3.0), Some(splitmix), cx(&mut ca), &mut t, detail_ptr(&mut d)) }, 0);
    assert!(t.to_bits() == r.to_bits() && rust.0 == ca, "normal_between");
    // cholesky_lower
    let cov = [v(4.0), v(2.0), v(2.0), v(3.0)];
    let (mut x, mut l) = ([v(0.0); 4], [v(0.0); 4]);
    core_api::normal::cholesky_lower::<T>(&cov, 2, &mut x).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_cholesky_lower_f32(cov.as_ptr(), 4, 2, l.as_mut_ptr(), 4, detail_ptr(&mut d)) }, 0);
    assert!(equal(&x, &l), "cholesky_lower");
    // multivariate_normal
    let mean = [v(1.0), v(2.0)];
    let (mut x, mut y) = ([v(0.0); 2], [v(0.0); 2]);
    core_api::normal::multivariate_normal::<T, _>(&mean, &l, &mut x, &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_multivariate_normal_f32(mean.as_ptr(), 2, l.as_ptr(), 4, y.as_mut_ptr(), 2, Some(splitmix), cx(&mut ca), detail_ptr(&mut d)) }, 0);
    assert!(equal(&x, &y) && rust.0 == ca, "multivariate_normal");
    // unit_sphere and unit_ball
    let (mut x, mut y) = ([v(0.0); 4], [v(0.0); 4]);
    core_api::normal::unit_sphere::<T, _>(&mut x, &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_unit_sphere_f32(y.as_mut_ptr(), 4, Some(splitmix), cx(&mut ca), detail_ptr(&mut d)) }, 0);
    assert!(equal(&x, &y) && rust.0 == ca, "unit_sphere");
    core_api::normal::unit_ball::<T, _>(&mut x, &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_unit_ball_f32(y.as_mut_ptr(), 4, Some(splitmix), cx(&mut ca), detail_ptr(&mut d)) }, 0);
    assert!(equal(&x, &y) && rust.0 == ca, "unit_ball");
    // latin_hypercube centered and centred
    let (mut x, mut y, mut p, mut q) = ([v(0.0); 8], [v(0.0); 8], [0_u32; 4], [0_u32; 4]);
    core_api::stratified::latin_hypercube_centered::<T, _>(4, &mut x, &mut p, &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_latin_hypercube_centered_f32(4, y.as_mut_ptr(), 8, q.as_mut_ptr(), 4, Some(splitmix), cx(&mut ca), detail_ptr(&mut d)) }, 0);
    assert!(equal(&x, &y) && p == q && rust.0 == ca, "latin_hypercube_centered");
    // jittered_grid
    let (mut x, mut y) = ([v(0.0); 18], [v(0.0); 18]);
    core_api::stratified::jittered_grid::<T, _>(3, 2, &mut x, &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_jittered_grid_f32(3, 2, y.as_mut_ptr(), 18, Some(splitmix), cx(&mut ca), detail_ptr(&mut d)) }, 0);
    assert!(equal(&x, &y) && rust.0 == ca, "jittered_grid");
    // reservoir_skip_start and reservoir_skip_next
    let mut wr = core_api::subset::reservoir_skip_start::<T, _>(5, &mut rust).unwrap();
    let mut wc = v(-123.0);
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_reservoir_skip_start_f32(5, &mut wc, Some(splitmix), cx(&mut ca), detail_ptr(&mut d)) }, 0);
    assert!(wr.to_bits() == wc.to_bits() && rust.0 == ca, "reservoir_skip_start");
    let (skip, slot) = core_api::subset::reservoir_skip_next::<T, _>(5, &mut wr, &mut rust).unwrap();
    let (mut os, mut sl) = (0_u64, 0_u64);
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_reservoir_skip_next_f32(5, &mut wc, &mut os, &mut sl, Some(splitmix), cx(&mut ca), detail_ptr(&mut d)) }, 0);
    assert!(wr.to_bits() == wc.to_bits() && (skip, slot) == (os, sl) && rust.0 == ca, "reservoir_skip_next");
    // alias_weights_from_float and alias_build_float
    let (mut s1, mut s2) = ([0_u64; 3], [0_u64; 3]);
    let shift = core_api::alias::alias_weights_from_float::<T>(&w, &mut s1).unwrap();
    let mut sh = 123_u32;
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_alias_weights_from_float_f32(w.as_ptr(), 3, s2.as_mut_ptr(), 3, &mut sh, detail_ptr(&mut d)) }, 0);
    assert!(s1 == s2 && shift == sh, "alias_weights_from_float");
    let (mut t1, mut a1, mut k1) = ([0_u64; 3], [0_u32; 3], [0_u32; 3]);
    let (mut t2, mut a2, mut k2) = ([0_u64; 3], [0_u32; 3], [0_u32; 3]);
    let total = core_api::alias::alias_build_float::<T>(&w, &mut s1, &mut t1, &mut a1, &mut k1).unwrap();
    let mut tc = 0_u64;
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_alias_build_float_f32(w.as_ptr(), 3, s2.as_mut_ptr(), 3, t2.as_mut_ptr(), 3, a2.as_mut_ptr(), 3, k2.as_mut_ptr(), 3, &mut tc, detail_ptr(&mut d)) }, 0);
    assert!(total == tc && t1 == t2 && a1 == a2 && s1 == s2, "alias_build_float");
}
#[test]
#[rustfmt::skip]
fn extra_functions_equal_rust() {
    extra_f64();
    extra_f32();
    let (mut rust, mut c, mut d) = (Source(7), 7_u64, detail(true));
    let r = core_api::bernoulli::hypergeometric(50, 20, 10, &mut rust).unwrap();
    let mut o = 0_u64;
    // SAFETY: live, disjoint outputs and a live generator state.
    assert_eq!(unsafe { rm_sampling_hypergeometric(50, 20, 10, &mut o, Some(splitmix), ptr::from_mut(&mut c).cast(), ptr::from_mut(&mut d)) }, 0);
    assert!(o == r && rust.0 == c, "hypergeometric");
}

#[rustfmt::skip]
fn extra_a_f64() {
    type T = f64;
    let v = |x: f32| T::from(x);
    let mut rust = Source(0x1234_5678_9ABC_DEF0_u64);
    let mut ca = 0x1234_5678_9ABC_DEF0_u64;
    let mut d = detail(true);
    let cx = |c: &mut u64| ptr::from_mut(c).cast::<c_void>();
    let w = [v(1.0), v(2.0), v(3.0)];
    let mut o = 0_u64;
    let r = core_api::bernoulli::poisson::<T, _>(v(7.5), &mut rust).unwrap();
    // SAFETY: live, disjoint outputs and a live generator state.
    assert_eq!(unsafe { rm_sampling_poisson(v(7.5), ptr::from_mut(&mut o), Some(splitmix), cx(&mut ca), ptr::from_mut(&mut d)) }, 0);
    assert!(o == r && rust.0 == ca, "poisson");
    let r = core_api::bernoulli::binomial::<T, _>(20, v(0.3), &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_binomial(20, v(0.3), ptr::from_mut(&mut o), Some(splitmix), cx(&mut ca), ptr::from_mut(&mut d)) }, 0);
    assert!(o == r && rust.0 == ca, "binomial");
    let (mut x, mut y) = ([0_u64; 3], [0_u64; 3]);
    core_api::bernoulli::multinomial::<T, _>(30, &w, &mut x, &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_multinomial(30, w.as_ptr(), 3, y.as_mut_ptr(), 3, Some(splitmix), cx(&mut ca), ptr::from_mut(&mut d)) }, 0);
    assert!(x == y && rust.0 == ca, "multinomial");
    let (mut x, mut y) = ([v(0.0); 3], [v(0.0); 3]);
    core_api::gamma::dirichlet::<T, _>(&w, &mut x, &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_dirichlet(w.as_ptr(), 3, y.as_mut_ptr(), 3, Some(splitmix), cx(&mut ca), ptr::from_mut(&mut d)) }, 0);
    assert!(equal(&x, &y) && rust.0 == ca, "dirichlet");
}

#[rustfmt::skip]
fn extra_b_f64() {
    type T = f64;
    let v = |x: f32| T::from(x);
    let mut rust = Source(0x1234_5678_9ABC_DEF0_u64);
    let mut ca = 0x1234_5678_9ABC_DEF0_u64;
    let mut d = detail(true);
    let cx = |c: &mut u64| ptr::from_mut(c).cast::<c_void>();
    let mut t = v(-123.0);
    let r = core_api::gamma::fisher_f::<T, _>(v(3.0), v(5.0), &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_fisher_f(v(3.0), v(5.0), ptr::from_mut(&mut t), Some(splitmix), cx(&mut ca), ptr::from_mut(&mut d)) }, 0);
    assert!(t.to_bits() == r.to_bits() && rust.0 == ca, "fisher_f");
    let r = core_api::normal::normal_truncated::<T, _>(v(0.5), v(2.0), &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_normal_truncated(v(0.5), v(2.0), Some(splitmix), cx(&mut ca), ptr::from_mut(&mut t), ptr::from_mut(&mut d)) }, 0);
    assert!(t.to_bits() == r.to_bits() && rust.0 == ca, "normal_truncated");
    let r = core_api::normal::normal_between::<T, _>(v(1.0), v(2.0), v(0.0), v(3.0), &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_normal_between(v(1.0), v(2.0), v(0.0), v(3.0), Some(splitmix), cx(&mut ca), ptr::from_mut(&mut t), ptr::from_mut(&mut d)) }, 0);
    assert!(t.to_bits() == r.to_bits() && rust.0 == ca, "normal_between");
}

#[rustfmt::skip]
fn extra_c_f64() {
    type T = f64;
    let v = |x: f32| T::from(x);
    let mut rust = Source(0x1234_5678_9ABC_DEF0_u64);
    let mut ca = 0x1234_5678_9ABC_DEF0_u64;
    let mut d = detail(true);
    let cx = |c: &mut u64| ptr::from_mut(c).cast::<c_void>();
    let cov = [v(4.0), v(2.0), v(2.0), v(3.0)];
    let (mut x, mut l) = ([v(0.0); 4], [v(0.0); 4]);
    core_api::normal::cholesky_lower::<T>(&cov, 2, &mut x).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_cholesky_lower(cov.as_ptr(), 4, 2, l.as_mut_ptr(), 4, ptr::from_mut(&mut d)) }, 0);
    assert!(equal(&x, &l), "cholesky_lower");
    let mean = [v(1.0), v(2.0)];
    let (mut x, mut y) = ([v(0.0); 2], [v(0.0); 2]);
    core_api::normal::multivariate_normal::<T, _>(&mean, &l, &mut x, &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_multivariate_normal(mean.as_ptr(), 2, l.as_ptr(), 4, y.as_mut_ptr(), 2, Some(splitmix), cx(&mut ca), ptr::from_mut(&mut d)) }, 0);
    assert!(equal(&x, &y) && rust.0 == ca, "multivariate_normal");
    let (mut x, mut y) = ([v(0.0); 4], [v(0.0); 4]);
    core_api::normal::unit_sphere::<T, _>(&mut x, &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_unit_sphere(y.as_mut_ptr(), 4, Some(splitmix), cx(&mut ca), ptr::from_mut(&mut d)) }, 0);
    assert!(equal(&x, &y) && rust.0 == ca, "unit_sphere");
    core_api::normal::unit_ball::<T, _>(&mut x, &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_unit_ball(y.as_mut_ptr(), 4, Some(splitmix), cx(&mut ca), ptr::from_mut(&mut d)) }, 0);
    assert!(equal(&x, &y) && rust.0 == ca, "unit_ball");
}

#[rustfmt::skip]
fn extra_d_f64() {
    type T = f64;
    let v = |x: f32| T::from(x);
    let mut rust = Source(0x1234_5678_9ABC_DEF0_u64);
    let mut ca = 0x1234_5678_9ABC_DEF0_u64;
    let mut d = detail(true);
    let cx = |c: &mut u64| ptr::from_mut(c).cast::<c_void>();
    let (mut x, mut y, mut p, mut q) = ([v(0.0); 8], [v(0.0); 8], [0_u32; 4], [0_u32; 4]);
    core_api::stratified::latin_hypercube_centered::<T, _>(4, &mut x, &mut p, &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_latin_hypercube_centered(4, y.as_mut_ptr(), 8, q.as_mut_ptr(), 4, Some(splitmix), cx(&mut ca), ptr::from_mut(&mut d)) }, 0);
    assert!(equal(&x, &y) && p == q && rust.0 == ca, "latin_hypercube_centered");
    let (mut x, mut y) = ([v(0.0); 18], [v(0.0); 18]);
    core_api::stratified::jittered_grid::<T, _>(3, 2, &mut x, &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_jittered_grid(3, 2, y.as_mut_ptr(), 18, Some(splitmix), cx(&mut ca), ptr::from_mut(&mut d)) }, 0);
    assert!(equal(&x, &y) && rust.0 == ca, "jittered_grid");
}

#[rustfmt::skip]
fn extra_e_f64() {
    type T = f64;
    let v = |x: f32| T::from(x);
    let mut rust = Source(0x1234_5678_9ABC_DEF0_u64);
    let mut ca = 0x1234_5678_9ABC_DEF0_u64;
    let mut d = detail(true);
    let cx = |c: &mut u64| ptr::from_mut(c).cast::<c_void>();
    let w = [v(1.0), v(2.0), v(3.0)];
    let mut wr = core_api::subset::reservoir_skip_start::<T, _>(5, &mut rust).unwrap();
    let mut wc = v(-123.0);
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_reservoir_skip_start(5, ptr::from_mut(&mut wc), Some(splitmix), cx(&mut ca), ptr::from_mut(&mut d)) }, 0);
    assert!(wr.to_bits() == wc.to_bits() && rust.0 == ca, "reservoir_skip_start");
    let (skip, slot) = core_api::subset::reservoir_skip_next::<T, _>(5, &mut wr, &mut rust).unwrap();
    let (mut os, mut sl) = (0_u64, 0_u64);
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_reservoir_skip_next(5, ptr::from_mut(&mut wc), ptr::from_mut(&mut os), ptr::from_mut(&mut sl), Some(splitmix), cx(&mut ca), ptr::from_mut(&mut d)) }, 0);
    assert!(wr.to_bits() == wc.to_bits() && (skip, slot) == (os, sl) && rust.0 == ca, "reservoir_skip_next");
    let (mut s1, mut s2) = ([0_u64; 3], [0_u64; 3]);
    let shift = core_api::alias::alias_weights_from_float::<T>(&w, &mut s1).unwrap();
    let mut sh = 123_u32;
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_alias_weights_from_float(w.as_ptr(), 3, s2.as_mut_ptr(), 3, ptr::from_mut(&mut sh), ptr::from_mut(&mut d)) }, 0);
    assert!(s1 == s2 && shift == sh, "alias_weights_from_float");
    let (mut t1, mut a1, mut k1) = ([0_u64; 3], [0_u32; 3], [0_u32; 3]);
    let (mut t2, mut a2, mut k2) = ([0_u64; 3], [0_u32; 3], [0_u32; 3]);
    let total = core_api::alias::alias_build_float::<T>(&w, &mut s1, &mut t1, &mut a1, &mut k1).unwrap();
    let mut tc = 0_u64;
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_alias_build_float(w.as_ptr(), 3, s2.as_mut_ptr(), 3, t2.as_mut_ptr(), 3, a2.as_mut_ptr(), 3, k2.as_mut_ptr(), 3, ptr::from_mut(&mut tc), ptr::from_mut(&mut d)) }, 0);
    assert!(total == tc && t1 == t2 && a1 == a2 && s1 == s2, "alias_build_float");
}

#[rustfmt::skip]
fn extra_a_f32() {
    type T = f32;
    let v = |x: f32| T::from(x);
    let mut rust = Source(0x1234_5678_9ABC_DEF0_u64);
    let mut ca = 0x1234_5678_9ABC_DEF0_u64;
    let mut d = detail(true);
    let cx = |c: &mut u64| ptr::from_mut(c).cast::<c_void>();
    let w = [v(1.0), v(2.0), v(3.0)];
    let mut o = 0_u64;
    let r = core_api::bernoulli::poisson::<T, _>(v(7.5), &mut rust).unwrap();
    // SAFETY: live, disjoint outputs and a live generator state.
    assert_eq!(unsafe { rm_sampling_poisson_f32(v(7.5), ptr::from_mut(&mut o), Some(splitmix), cx(&mut ca), ptr::from_mut(&mut d)) }, 0);
    assert!(o == r && rust.0 == ca, "poisson");
    let r = core_api::bernoulli::binomial::<T, _>(20, v(0.3), &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_binomial_f32(20, v(0.3), ptr::from_mut(&mut o), Some(splitmix), cx(&mut ca), ptr::from_mut(&mut d)) }, 0);
    assert!(o == r && rust.0 == ca, "binomial");
    let (mut x, mut y) = ([0_u64; 3], [0_u64; 3]);
    core_api::bernoulli::multinomial::<T, _>(30, &w, &mut x, &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_multinomial_f32(30, w.as_ptr(), 3, y.as_mut_ptr(), 3, Some(splitmix), cx(&mut ca), ptr::from_mut(&mut d)) }, 0);
    assert!(x == y && rust.0 == ca, "multinomial");
    let (mut x, mut y) = ([v(0.0); 3], [v(0.0); 3]);
    core_api::gamma::dirichlet::<T, _>(&w, &mut x, &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_dirichlet_f32(w.as_ptr(), 3, y.as_mut_ptr(), 3, Some(splitmix), cx(&mut ca), ptr::from_mut(&mut d)) }, 0);
    assert!(equal(&x, &y) && rust.0 == ca, "dirichlet");
}

#[rustfmt::skip]
fn extra_b_f32() {
    type T = f32;
    let v = |x: f32| T::from(x);
    let mut rust = Source(0x1234_5678_9ABC_DEF0_u64);
    let mut ca = 0x1234_5678_9ABC_DEF0_u64;
    let mut d = detail(true);
    let cx = |c: &mut u64| ptr::from_mut(c).cast::<c_void>();
    let mut t = v(-123.0);
    let r = core_api::gamma::fisher_f::<T, _>(v(3.0), v(5.0), &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_fisher_f_f32(v(3.0), v(5.0), ptr::from_mut(&mut t), Some(splitmix), cx(&mut ca), ptr::from_mut(&mut d)) }, 0);
    assert!(t.to_bits() == r.to_bits() && rust.0 == ca, "fisher_f");
    let r = core_api::normal::normal_truncated::<T, _>(v(0.5), v(2.0), &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_normal_truncated_f32(v(0.5), v(2.0), Some(splitmix), cx(&mut ca), ptr::from_mut(&mut t), ptr::from_mut(&mut d)) }, 0);
    assert!(t.to_bits() == r.to_bits() && rust.0 == ca, "normal_truncated");
    let r = core_api::normal::normal_between::<T, _>(v(1.0), v(2.0), v(0.0), v(3.0), &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_normal_between_f32(v(1.0), v(2.0), v(0.0), v(3.0), Some(splitmix), cx(&mut ca), ptr::from_mut(&mut t), ptr::from_mut(&mut d)) }, 0);
    assert!(t.to_bits() == r.to_bits() && rust.0 == ca, "normal_between");
}

#[rustfmt::skip]
fn extra_c_f32() {
    type T = f32;
    let v = |x: f32| T::from(x);
    let mut rust = Source(0x1234_5678_9ABC_DEF0_u64);
    let mut ca = 0x1234_5678_9ABC_DEF0_u64;
    let mut d = detail(true);
    let cx = |c: &mut u64| ptr::from_mut(c).cast::<c_void>();
    let cov = [v(4.0), v(2.0), v(2.0), v(3.0)];
    let (mut x, mut l) = ([v(0.0); 4], [v(0.0); 4]);
    core_api::normal::cholesky_lower::<T>(&cov, 2, &mut x).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_cholesky_lower_f32(cov.as_ptr(), 4, 2, l.as_mut_ptr(), 4, ptr::from_mut(&mut d)) }, 0);
    assert!(equal(&x, &l), "cholesky_lower");
    let mean = [v(1.0), v(2.0)];
    let (mut x, mut y) = ([v(0.0); 2], [v(0.0); 2]);
    core_api::normal::multivariate_normal::<T, _>(&mean, &l, &mut x, &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_multivariate_normal_f32(mean.as_ptr(), 2, l.as_ptr(), 4, y.as_mut_ptr(), 2, Some(splitmix), cx(&mut ca), ptr::from_mut(&mut d)) }, 0);
    assert!(equal(&x, &y) && rust.0 == ca, "multivariate_normal");
    let (mut x, mut y) = ([v(0.0); 4], [v(0.0); 4]);
    core_api::normal::unit_sphere::<T, _>(&mut x, &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_unit_sphere_f32(y.as_mut_ptr(), 4, Some(splitmix), cx(&mut ca), ptr::from_mut(&mut d)) }, 0);
    assert!(equal(&x, &y) && rust.0 == ca, "unit_sphere");
    core_api::normal::unit_ball::<T, _>(&mut x, &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_unit_ball_f32(y.as_mut_ptr(), 4, Some(splitmix), cx(&mut ca), ptr::from_mut(&mut d)) }, 0);
    assert!(equal(&x, &y) && rust.0 == ca, "unit_ball");
}

#[rustfmt::skip]
fn extra_d_f32() {
    type T = f32;
    let v = |x: f32| T::from(x);
    let mut rust = Source(0x1234_5678_9ABC_DEF0_u64);
    let mut ca = 0x1234_5678_9ABC_DEF0_u64;
    let mut d = detail(true);
    let cx = |c: &mut u64| ptr::from_mut(c).cast::<c_void>();
    let (mut x, mut y, mut p, mut q) = ([v(0.0); 8], [v(0.0); 8], [0_u32; 4], [0_u32; 4]);
    core_api::stratified::latin_hypercube_centered::<T, _>(4, &mut x, &mut p, &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_latin_hypercube_centered_f32(4, y.as_mut_ptr(), 8, q.as_mut_ptr(), 4, Some(splitmix), cx(&mut ca), ptr::from_mut(&mut d)) }, 0);
    assert!(equal(&x, &y) && p == q && rust.0 == ca, "latin_hypercube_centered");
    let (mut x, mut y) = ([v(0.0); 18], [v(0.0); 18]);
    core_api::stratified::jittered_grid::<T, _>(3, 2, &mut x, &mut rust).unwrap();
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_jittered_grid_f32(3, 2, y.as_mut_ptr(), 18, Some(splitmix), cx(&mut ca), ptr::from_mut(&mut d)) }, 0);
    assert!(equal(&x, &y) && rust.0 == ca, "jittered_grid");
}

#[rustfmt::skip]
fn extra_e_f32() {
    type T = f32;
    let v = |x: f32| T::from(x);
    let mut rust = Source(0x1234_5678_9ABC_DEF0_u64);
    let mut ca = 0x1234_5678_9ABC_DEF0_u64;
    let mut d = detail(true);
    let cx = |c: &mut u64| ptr::from_mut(c).cast::<c_void>();
    let w = [v(1.0), v(2.0), v(3.0)];
    let mut wr = core_api::subset::reservoir_skip_start::<T, _>(5, &mut rust).unwrap();
    let mut wc = v(-123.0);
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_reservoir_skip_start_f32(5, ptr::from_mut(&mut wc), Some(splitmix), cx(&mut ca), ptr::from_mut(&mut d)) }, 0);
    assert!(wr.to_bits() == wc.to_bits() && rust.0 == ca, "reservoir_skip_start");
    let (skip, slot) = core_api::subset::reservoir_skip_next::<T, _>(5, &mut wr, &mut rust).unwrap();
    let (mut os, mut sl) = (0_u64, 0_u64);
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_reservoir_skip_next_f32(5, ptr::from_mut(&mut wc), ptr::from_mut(&mut os), ptr::from_mut(&mut sl), Some(splitmix), cx(&mut ca), ptr::from_mut(&mut d)) }, 0);
    assert!(wr.to_bits() == wc.to_bits() && (skip, slot) == (os, sl) && rust.0 == ca, "reservoir_skip_next");
    let (mut s1, mut s2) = ([0_u64; 3], [0_u64; 3]);
    let shift = core_api::alias::alias_weights_from_float::<T>(&w, &mut s1).unwrap();
    let mut sh = 123_u32;
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_alias_weights_from_float_f32(w.as_ptr(), 3, s2.as_mut_ptr(), 3, ptr::from_mut(&mut sh), ptr::from_mut(&mut d)) }, 0);
    assert!(s1 == s2 && shift == sh, "alias_weights_from_float");
    let (mut t1, mut a1, mut k1) = ([0_u64; 3], [0_u32; 3], [0_u32; 3]);
    let (mut t2, mut a2, mut k2) = ([0_u64; 3], [0_u32; 3], [0_u32; 3]);
    let total = core_api::alias::alias_build_float::<T>(&w, &mut s1, &mut t1, &mut a1, &mut k1).unwrap();
    let mut tc = 0_u64;
    // SAFETY: as above.
    assert_eq!(unsafe { rm_sampling_alias_build_float_f32(w.as_ptr(), 3, s2.as_mut_ptr(), 3, t2.as_mut_ptr(), 3, a2.as_mut_ptr(), 3, k2.as_mut_ptr(), 3, ptr::from_mut(&mut tc), ptr::from_mut(&mut d)) }, 0);
    assert!(total == tc && t1 == t2 && a1 == a2 && s1 == s2, "alias_build_float");
}
#[test]
#[rustfmt::skip]
fn extra_functions_equal_rust() {
    extra_a_f64(); extra_b_f64(); extra_c_f64(); extra_d_f64(); extra_e_f64();
    extra_a_f32(); extra_b_f32(); extra_c_f32(); extra_d_f32(); extra_e_f32();
    let (mut rust, mut c, mut d) = (Source(7), 7_u64, detail(true));
    let r = core_api::bernoulli::hypergeometric(50, 20, 10, &mut rust).unwrap();
    let mut o = 0_u64;
    // SAFETY: live, disjoint outputs and a live generator state.
    assert_eq!(unsafe { rm_sampling_hypergeometric(50, 20, 10, ptr::from_mut(&mut o), Some(splitmix), ptr::from_mut(&mut c).cast(), ptr::from_mut(&mut d)) }, 0);
    assert!(o == r && rust.0 == c, "hypergeometric");
}
