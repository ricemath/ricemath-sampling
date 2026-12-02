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
    v.split('/').find_map(|p| p.strip_prefix(prefix)?.parse().ok())
}
fn parse<T: core::str::FromStr>(s: &str) -> T where T::Err: core::fmt::Debug {
    s.parse().unwrap()
}
fn size(s: &str) -> usize { parse(s) }
fn detail(mark: bool) -> RmSamplingErrorDetail {
    let n = u64::from(mark);
    RmSamplingErrorDetail { code: i32::from(mark), set: u32::from(mark), expected: n, found: n,
        index: n, expected_value: f64::from(u32::from(mark)), found_value: f64::from(u32::from(mark)),
        field: [i8::from(mark); 32], reason: [i8::from(mark); 128] }
}
trait Key { fn key(&self) -> u64; }
macro_rules! key {
    ($t:ty, $f:expr) => { impl Key for $t { fn key(&self) -> u64 { ($f)(*self) } } };
}
key!(f64, f64::to_bits);
key!(f32, |v: f32| u64::from(v.to_bits()));
key!(u64, |v| v);
key!(usize, |v| u64::try_from(v).unwrap());
key!(i32, |v| u64::try_from(v).unwrap());
fn equal<T: Key>(a: &[T], b: &[T]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a,b)| a.key() == b.key())
}
struct Replay { rust: Source, c: u64, null: bool, ok: bool }
impl Replay {
    fn context(&mut self) -> *mut c_void { ptr::from_mut(&mut self.c).cast() }
    fn check<T>(&mut self, r: &Result<T, Error>, code: i32, names: &[&str], d: &RmSamplingErrorDetail) {
        let expected = r.as_ref().err().map_or_else(|| detail(false), |e| fault_of(e, names).detail());
        self.ok &= code == r.as_ref().err().map_or(0, |e| error_code(e, names));
        self.ok &= self.null || (d.code == expected.code && d.set == expected.set
            && d.expected == expected.expected && d.found == expected.found && d.index == expected.index
            && d.expected_value.to_bits() == expected.expected_value.to_bits()
            && d.found_value.to_bits() == expected.found_value.to_bits()
            && d.field == expected.field && d.reason == expected.reason);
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
    ($fn:ident, $t:ty, $open:ident, $strata:ident, $latin:ident, $(($name:literal, $core:ident, $c:ident, [$($p:literal => $i:literal),*])),*) => {
        #[rustfmt::skip]
        fn $fn(f: &str, v: &str, a: &[&str], s: &mut Replay) -> Result<(), Error> {
            let index = usize::try_from(part(v, 'i').unwrap_or(0)).unwrap();
            match f {
                "uniform_open" => scalar!(s, ["bits", "out"], Ok::<$t, Error>(core_api::uniform_open(parse(&v[1..]))), $open(parse(&v[1..])), -123.0 as $t),
                "stratified" | "latin_hypercube" => {
                    let n = size(a[0]);
                    let len = if f == "stratified" { n } else { n * size(a[1]) };
                    let (mut x, mut y, mut p, mut q) = (vec![0.0 as $t; len], vec![0.0 as $t; len], vec![0; n], vec![0; n]);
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
                    for _ in 0..=index { scalar!(s, ["next_u64", "ctx", "out"], Ok::<$t, Error>(core_api::uniform_fine(&mut s.rust)), paste_fine!($t)(Some(splitmix), s.context()), -123.0 as $t)?; }
                    Ok(())
                }
                $($name => {
                    $(let $core = (); let _ = $core;)*
                    for _ in 0..=index {
                        scalar!(s, [$($p,)* "next_u64", "ctx", "out"], core_api::$core($(parse::<$t>(a[$i]),)* &mut s.rust), $c($(parse::<$t>(a[$i]),)* Some(splitmix), s.context()), -123.0 as $t)?;
                    }
                    Ok(())
                },)*
                _ => panic!("unknown float function {f}"),
            }
        }
    };
}
