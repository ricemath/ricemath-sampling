//! Plain numbered WebAssembly ABI; see `docs/wasm.md` for the slot encoding.
use core::cell::RefCell;
use core::ffi::CStr;
use ricemath_sampling::{
    Float, RandomSource, alias, bernoulli, directional, gamma, inversion, normal, stratified,
    subset, uniform, weighted_reservoir,
};
use ricemath_sampling_capi::{self as capi, RmSamplingErrorDetail};

/// Invalid encoding or a function reserved for a later part.
pub const RM_SAMPLING_WASM_BAD_CALL: i32 = 100;
const LIMIT: usize = 16_777_216;
/// Logical C export order, then missing functions in root module order.
#[rustfmt::skip]
pub const FUNCTION_NAMES: [&CStr; 46] = [
    c"standard_normal", c"normal", c"normal_tail", c"exponential", c"weibull", c"gumbel", c"logistic", c"cauchy", c"pareto",
    c"gamma", c"beta", c"chi_squared", c"student_t", c"uniform_fine", c"uniform_open", c"bernoulli", c"geometric",
    c"bernoulli_ratio", c"uniform_below", c"shuffle", c"choose_sorted", c"reservoir_offer", c"weighted_reservoir_offer",
    c"alias_build", c"alias_sample", c"stratified", c"latin_hypercube", c"alias_weights_from_float", c"alias_build_float",
    c"poisson", c"binomial", c"hypergeometric", c"multinomial", c"dirichlet", c"fisher_f", c"normal_truncated",
    c"normal_between", c"cholesky_lower", c"multivariate_normal", c"unit_sphere", c"unit_ball",
    c"latin_hypercube_centered", c"jittered_grid", c"reservoir_skip_start", c"reservoir_skip_next", c"von_mises",
];
/// A malformed call or the C encoding of a core error.
#[derive(Debug)]
pub enum Fault {
    /// Invalid argument list.
    BadCall(&'static str),
    /// Core error with C argument positions and detail text.
    Core(capi::Fault),
}
fn bad() -> Fault {
    Fault::BadCall("invalid argument list")
}
#[rustfmt::skip]
fn count(value: f64) -> Result<usize, Fault> {
    if value.to_bits() != value.floor().to_bits() { return Err(bad()); }
    let n = value.floor_to_u64().and_then(|n| usize::try_from(n).ok()).ok_or_else(bad)?;
    if n <= LIMIT { Ok(n) } else { Err(bad()) }
}
struct Input<'a>(&'a [f64]);
#[rustfmt::skip]
impl Input<'_> {
    fn slot(&mut self) -> Result<f64, Fault> {
        let (v, rest) = self.0.split_first().ok_or_else(bad)?; self.0 = rest; Ok(*v)
    }
    fn list(&mut self) -> Result<&[f64], Fault> {
        let n = count(self.slot()?)?;
        let (v, rest) = self.0.split_at_checked(n).ok_or_else(bad)?; self.0 = rest; Ok(v)
    }
    fn end(&self) -> Result<(), Fault> { if self.0.is_empty() { Ok(()) } else { Err(bad()) } }
}
struct Words<'a> {
    words: core::slice::Iter<'a, f64>,
    exhausted: bool,
}
#[rustfmt::skip]
impl RandomSource for Words<'_> {
    fn next_u64(&mut self) -> u64 {
        self.words.next().map_or_else(|| { self.exhausted = true; 1 << 63 }, |v| v.to_bits())
    }
}
#[rustfmt::skip]
fn floats<T: Float>(a: &[f64]) -> Vec<T> { a.iter().copied().map(T::from_f64).collect() }
#[rustfmt::skip]
fn integers(a: &[f64]) -> Vec<u64> { a.iter().map(|v| v.to_bits()).collect() }
#[rustfmt::skip]
fn emit<T: Float>(out: &mut Vec<f64>, a: &[T]) { out.extend(a.iter().map(|v| v.to_f64())); }
#[rustfmt::skip]
fn emit_int(out: &mut Vec<f64>, a: &[u64]) { out.extend(a.iter().copied().map(f64::from_bits)); }
fn core<T>(r: Result<T, ricemath_sampling::Error>, names: &[&str]) -> Result<T, Fault> {
    r.map_err(|e| Fault::Core(capi::fault_of(&e, names)))
}
macro_rules! scalar {
    ($a:ident, $out:ident, $f:path $(, $p:ident)*) => {{
        $(let $p = T::from_f64($a.slot()?);)*
        let mut rng = Words { words: $a.0.iter(), exhausted: false };
        let y: T = core($f($($p,)* &mut rng), &[$(stringify!($p),)* "next_u64", "ctx", "out"])?;
        if rng.exhausted { return Err(bad()); } $out.push(y.to_f64());
    }};
}
/// Call the core with encoded slots. Results are empty on every failure.
/// # Errors
/// Returns `BadCall` for malformed lists, missing words or reserved numbers,
/// and `Core` for a core validation or sampling error.
#[rustfmt::skip]
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    if args.len() > LIMIT { return Err(bad()); }
    let result = dispatch::<T>(function, &mut Input(args), out);
    let result = result.and_then(|()| if out.len() <= LIMIT { Ok(()) } else { Err(bad()) });
    if result.is_err() { out.clear(); } result
}
#[rustfmt::skip]
fn dispatch<T: Float>(function: u32, a: &mut Input<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    match function {
        0 => { scalar!(a, out, normal::standard_normal); }
        1 => { scalar!(a, out, normal, mean, standard_deviation); }
        2 => { let lower = T::from_f64(a.slot()?); let mut rng = Words { words: a.0.iter(), exhausted: false }; let y = core(normal::normal_tail(lower, &mut rng), &["a", "next_u64", "ctx", "out"])?; if rng.exhausted { return Err(bad()); } out.push(y.to_f64()); }
        3 => { scalar!(a, out, inversion::exponential, rate); }
        4 => { scalar!(a, out, inversion::weibull, shape, scale); }
        5 => { scalar!(a, out, inversion::gumbel, location, scale); }
        6 => { scalar!(a, out, inversion::logistic, location, scale); }
        7 => { scalar!(a, out, inversion::cauchy, location, scale); }
        8 => { scalar!(a, out, inversion::pareto, shape, scale); }
        13 => { let mut rng = Words { words: a.0.iter(), exhausted: false }; let y = uniform::uniform_fine::<T, _>(&mut rng); if rng.exhausted { return Err(bad()); } out.push(y.to_f64()); }
        14 => { let bits = a.slot()?.to_bits(); a.end()?; out.push(uniform::uniform_open::<T>(bits).to_f64()); }
        18 | 19 => {
            let n = if function == 18 { a.slot()?.to_bits() } else { 0 };
            let mut items = if function == 19 { integers(a.list()?) } else { Vec::new() };
            let mut rng = Words { words: a.0.iter(), exhausted: false };
            if function == 18 { out.push(f64::from_bits(core(uniform::uniform_below(n, &mut rng), &["n", "next_u64", "ctx", "out"])?)); }
            else { core(uniform::shuffle(&mut items, &mut rng), &["items", "items_len", "next_u64", "ctx"])?; emit_int(out, &items); }
            if rng.exhausted { return Err(bad()); }
        }
        23 | 27 | 28 => { build::<T>(function, a.0, out)?; }
        24 => {
            let threshold = integers(a.list()?); let aliases = a.list()?.iter().map(|&v| count(v).and_then(|n| u32::try_from(n).map_err(|_| bad()))).collect::<Result<Vec<_>, _>>()?;
            let total = a.slot()?.to_bits(); let mut rng = Words { words: a.0.iter(), exhausted: false };
            let y = core(alias::alias_sample(&threshold, &aliases, total, &mut rng), &["threshold", "threshold_len", "alias", "alias_len", "total", "next_u64", "ctx", "out"])?;
            if rng.exhausted { return Err(bad()); } out.push(f64::from(u32::try_from(y).map_err(|_| bad())?));
        }
        35 => { scalar!(a, out, normal::normal_truncated, lower, upper); }
        36 => { scalar!(a, out, normal::normal_between, mean, std_dev, lower, upper); }
        37 => {
            let covariance = floats::<T>(a.list()?); let n = count(a.slot()?)?;
            let size = if a.0.is_empty() { n.checked_mul(n).filter(|&v| v <= LIMIT).ok_or_else(bad)? } else { count(a.slot()?)? }; a.end()?; let mut lower = vec![T::ZERO; size];
            core(normal::cholesky_lower(&covariance, n, &mut lower), &["covariance", "covariance_len", "n", "lower", "lower_len"])?; emit(out, &lower);
        }
        38..=40 => {
            let mean = if function == 38 { floats::<T>(a.list()?) } else { Vec::new() };
            let lower = if function == 38 { floats::<T>(a.list()?) } else { Vec::new() };
            let n = count(a.slot()?)?; let mut values = vec![T::ZERO; n]; let mut rng = Words { words: a.0.iter(), exhausted: false };
            let r = match function { 38 => normal::multivariate_normal(&mean, &lower, &mut values, &mut rng), 39 => normal::unit_sphere(&mut values, &mut rng), _ => normal::unit_ball(&mut values, &mut rng) };
            core(r, if function == 38 { &["mean", "mean_len", "lower", "lower_len", "out", "out_len"] } else { &["out"] })?;
            if rng.exhausted { return Err(bad()); } emit(out, &values);
        }
        _ => return more::<T>(function, a, out),
    }
    Ok(())
}
#[rustfmt::skip]
fn words<'a>(a: &Input<'a>) -> Words<'a> { Words { words: a.0.iter(), exhausted: false } }
#[rustfmt::skip]
fn done(r: &Words<'_>) -> Result<(), Fault> { if r.exhausted { Err(bad()) } else { Ok(()) } }
/// Length `k^d * d` of a jittered grid; zero when `k` or `d` is zero so that the core reports it.
#[rustfmt::skip]
fn grid_len(k: u32, d: usize) -> Result<usize, Fault> {
    if k == 0 || d == 0 { return Ok(0); }
    let base = usize::try_from(k).map_err(|_| bad())?; let mut size = 1_usize;
    for _ in 0..d { size = size.checked_mul(base).filter(|&v| v <= LIMIT).ok_or_else(bad)?; }
    size.checked_mul(d).filter(|&v| v <= LIMIT).ok_or_else(bad)
}
/// Part 2 calls:numbers 9-12, 15-17, 20-22, 25, 26, 29-34 and 41-44.
#[rustfmt::skip]
fn more<T: Float>(function: u32, a: &mut Input<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let tail = ["next_u64", "ctx", "out"];
    match function {
        9 => { scalar!(a, out, gamma, shape, scale); }
        10 => {
            let (p, q) = (T::from_f64(a.slot()?), T::from_f64(a.slot()?)); let mut r = words(a);
            let y = core(gamma::beta(p, q, &mut r), &["a", "b", tail[0], tail[1], tail[2]])?; done(&r)?; out.push(y.to_f64());
        }
        11 => { scalar!(a, out, gamma::chi_squared, degrees_of_freedom); }
        12 => { scalar!(a, out, gamma::student_t, degrees_of_freedom); }
        34 => { scalar!(a, out, gamma::fisher_f, d1, d2); }
        33 => {
            let alpha = floats::<T>(a.list()?); let mut values = vec![T::ZERO; alpha.len()]; let mut r = words(a);
            core(gamma::dirichlet(&alpha, &mut values, &mut r), &["alpha", "alpha_len", "out", "out_len"])?; done(&r)?; emit(out, &values);
        }
        29 => {
            let mean = T::from_f64(a.slot()?); let mut r = words(a);
            let y = core(bernoulli::poisson(mean, &mut r), &["mean", tail[0], tail[1], tail[2]])?; done(&r)?; out.push(f64::from_bits(y));
        }
        30 => {
            let n = a.slot()?.to_bits(); let p = T::from_f64(a.slot()?); let mut r = words(a);
            let y = core(bernoulli::binomial(n, p, &mut r), &["n", "p", tail[0], tail[1], tail[2]])?; done(&r)?; out.push(f64::from_bits(y));
        }
        15 => {
            let p = T::from_f64(a.slot()?); let mut r = words(a);
            let y = core(bernoulli(p, &mut r), &["p", tail[0], tail[1], tail[2]])?; done(&r)?; out.push(f64::from(u8::from(y)));
        }
        16 => {
            let p = T::from_f64(a.slot()?); let mut r = words(a);
            let y = core(bernoulli::geometric(p, &mut r), &["p", tail[0], tail[1], tail[2]])?; done(&r)?; out.push(f64::from_bits(y));
        }
        17 => {
            let (num, den) = (a.slot()?.to_bits(), a.slot()?.to_bits()); let mut r = words(a);
            let y = core(bernoulli::bernoulli_ratio(num, den, &mut r), &["numerator", "denominator", tail[0], tail[1], tail[2]])?; done(&r)?; out.push(f64::from(u8::from(y)));
        }
        31 => {
            let (p, s, d) = (a.slot()?.to_bits(), a.slot()?.to_bits(), a.slot()?.to_bits()); let mut r = words(a);
            let y = core(bernoulli::hypergeometric(p, s, d, &mut r), &["population", "successes", "draws", tail[0], tail[1], tail[2]])?; done(&r)?; out.push(f64::from_bits(y));
        }
        32 => {
            let n = a.slot()?.to_bits(); let w = floats::<T>(a.list()?); let mut counts = vec![0_u64; count(a.slot()?)?]; let mut r = words(a);
            core(bernoulli::multinomial(n, &w, &mut counts, &mut r), &["n", "weights", "weights_len", "out", "out_len"])?; done(&r)?; emit_int(out, &counts);
        }
        25 => {
            let mut values = vec![T::ZERO; count(a.slot()?)?]; let mut r = words(a);
            core(stratified(&mut values, &mut r), &["out", "out_len"])?; done(&r)?; emit(out, &values);
        }
        26 | 41 => {
            let n = count(a.slot()?)?; let mut values = vec![T::ZERO; count(a.slot()?)?]; let mut perm = vec![0_u32; n]; let mut r = words(a);
            let names = ["n", "out", "out_len", "perm", "perm_len"];
            core(if function == 26 { stratified::latin_hypercube(n, &mut values, &mut perm, &mut r) } else { stratified::latin_hypercube_centered(n, &mut values, &mut perm, &mut r) }, &names)?;
            done(&r)?; emit(out, &values);
        }
        42 => {
            let k = u32::try_from(count(a.slot()?)?).map_err(|_| bad())?; let d = count(a.slot()?)?;
            let mut values = vec![T::ZERO; grid_len(k, d)?]; let mut r = words(a);
            core(stratified::jittered_grid(k, d, &mut values, &mut r), &["k", "d", "out", "out_len"])?; done(&r)?; emit(out, &values);
        }
        _ => return subsets::<T>(function, a, out),
    }
    Ok(())
}
/// Part 2 calls of the subset modules: numbers 20-22, 43 and 44.
#[rustfmt::skip]
fn subsets<T: Float>(function: u32, a: &mut Input<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let tail = ["next_u64", "ctx", "out"];
    match function {
        20 => {
            let n = a.slot()?.to_bits(); let mut chosen = vec![0_u64; count(a.slot()?)?]; let mut r = words(a);
            core(subset::choose_sorted(n, &mut chosen, &mut r), &["n", "out", "out_len"])?; done(&r)?; emit_int(out, &chosen);
        }
        21 => {
            let mut items = integers(a.list()?); let mut seen = a.slot()?.to_bits(); let item = a.slot()?.to_bits(); let mut r = words(a);
            core(subset::reservoir_offer(&mut items, &mut seen, item, &mut r), &["items", "items_len", "seen", "item"])?; done(&r)?;
            emit_int(out, &items); out.push(f64::from_bits(seen));
        }
        22 => {
            let mut items = integers(a.list()?); let mut keys = floats::<T>(a.list()?); let mut len = count(a.slot()?)?;
            let item = a.slot()?.to_bits(); let weight = T::from_f64(a.slot()?); let mut r = words(a);
            core(weighted_reservoir::weighted_reservoir_offer(&mut items, &mut keys, &mut len, item, weight, &mut r), &["items", "items_len", "keys", "keys_len", "len", "item", "weight"])?; done(&r)?;
            emit_int(out, &items); emit(out, &keys); out.push(f64::from(u32::try_from(len).map_err(|_| bad())?));
        }
        43 => {
            let k = a.slot()?.to_bits(); let mut r = words(a);
            let y: T = core(subset::reservoir_skip_start(k, &mut r), &["k", tail[0], tail[1], tail[2]])?; done(&r)?; out.push(y.to_f64());
        }
        44 => {
            let k = a.slot()?.to_bits(); let mut w = T::from_f64(a.slot()?); let mut r = words(a);
            let (skip, slot) = core(subset::reservoir_skip_next(k, &mut w, &mut r), &["k", "w", tail[0], tail[1]])?; done(&r)?;
            out.push(w.to_f64()); out.push(f64::from_bits(skip)); out.push(f64::from_bits(slot));
        }
        45 => { scalar!(a, out, directional::von_mises, location, concentration); }
        _ => return Err(Fault::BadCall("unknown or reserved function")),
    }
    Ok(())
}
#[rustfmt::skip]
fn build<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    let n = args.len(); if n > (LIMIT - 1) / (if function == 28 { 4 } else if function == 23 { 3 } else { 1 }) { return Err(bad()); }
    let weights = if function == 23 { integers(args) } else { Vec::new() }; let float_weights = if function == 23 { Vec::new() } else { floats::<T>(args) };
    let (mut scaled, mut threshold, mut aliases, mut work) = (vec![0; n], vec![0; n], vec![0; n], vec![0; n]);
    if function == 27 {
        out.push(f64::from(core(alias::alias_weights_from_float(&float_weights, &mut scaled), &["weights", "weights_len", "scaled", "scaled_len", "out"])?)); emit_int(out, &scaled);
    } else {
        let total = if function == 23 { core(alias::alias_build(&weights, &mut threshold, &mut aliases, &mut work), &["weights", "weights_len", "threshold", "threshold_len", "alias", "alias_len", "work", "work_len", "out"])? }
            else { core(alias::alias_build_float(&float_weights, &mut scaled, &mut threshold, &mut aliases, &mut work), &["weights", "weights_len", "scaled", "scaled_len", "threshold", "threshold_len", "alias", "alias_len", "work", "work_len", "out"])? };
        out.push(f64::from_bits(total)); if function == 28 { emit_int(out, &scaled); } emit_int(out, &threshold);
        out.extend(aliases.into_iter().map(f64::from)); out.extend(work.into_iter().map(f64::from));
    }
    Ok(())
}
#[rustfmt::skip]
fn detail(code: i32, reason: &str) -> RmSamplingErrorDetail {
    let mut d = RmSamplingErrorDetail { code, set: 0, expected: 0, found: 0, index: 0, expected_value: 0.0, found_value: 0.0, field: [0; 32], reason: [0; 128] };
    for (slot, byte) in d.reason.iter_mut().zip(reason.bytes()) { *slot = core::ffi::c_char::from_ne_bytes([byte]); } d
}
struct State {
    args: Vec<f64>,
    result: Vec<f64>,
    detail: RmSamplingErrorDetail,
    valid: bool,
}
std::thread_local! { static STATE: RefCell<State> = RefCell::new(State { args: Vec::new(), result: Vec::new(), detail: detail(0, ""), valid: true }); }
// WebAssembly linear-memory addresses fit u32; native tests never dereference these exports.
#[rustfmt::skip]
fn address<T>(p: *const T) -> u32 { (p as usize).to_le_bytes().into_iter().take(4).enumerate().fold(0, |a, (i, b)| a | (u32::from(b) << (i * 8))) }
#[rustfmt::skip]
fn run<T: Float>(function: u32) -> i32 {
    STATE.with(|s| {
        let mut s = s.borrow_mut(); let State { args, result, detail: d, valid } = &mut *s;
        let r = if *valid { call::<T>(function, args, result) } else { result.clear(); Err(bad()) };
        *d = match r { Ok(()) => detail(0, ""), Err(Fault::BadCall(reason)) => detail(100, reason), Err(Fault::Core(f)) => f.detail() }; d.code
    })
}
/// Allocate zeroed argument slots; zero means an excessive count.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_sampling_wasm_args(count: u32) -> u32 {
    STATE.with(|s| { let mut s = s.borrow_mut(); s.valid = usize::try_from(count).is_ok_and(|n| n <= LIMIT); s.result.clear(); s.detail = detail(0, "");
        if !s.valid { s.args.clear(); return 0; } s.args.resize(usize::try_from(count).unwrap_or(0), 0.0); s.args.fill(0.0); address(s.args.as_ptr()) })
}
macro_rules! export {
    ($name:ident($($p:ident: $t:ty),*) -> $r:ty, $body:expr) => {
        #[doc = "WebAssembly ABI export; see docs/wasm.md."]
        #[unsafe(no_mangle)]
        pub extern "C" fn $name($($p: $t),*) -> $r { $body }
    };
}
export!(
    rm_sampling_wasm_call(function: u32) -> i32,
    run::<f64>(function)
);
export!(
    rm_sampling_wasm_call_f32(function: u32) -> i32,
    run::<f32>(function)
);
export!(rm_sampling_wasm_result_ptr() -> u32, STATE.with(|s| address(s.borrow().result.as_ptr())));
export!(rm_sampling_wasm_result_len() -> u32, STATE.with(|s| u32::try_from(s.borrow().result.len()).unwrap_or(0)));
export!(rm_sampling_wasm_error_ptr() -> u32, STATE.with(|s| address(core::ptr::from_ref(&s.borrow().detail))));
export!(rm_sampling_wasm_function_count() -> u32, u32::try_from(FUNCTION_NAMES.len()).unwrap_or(0));
export!(
    rm_sampling_wasm_function_name(function: u32) -> u32,
    FUNCTION_NAMES
        .get(usize::try_from(function).unwrap_or(usize::MAX))
        .map_or(0, |n| address(n.as_ptr()))
);
export!(
    rm_sampling_wasm_status_name(status: i32) -> u32,
    if status == 100 {
        address(c"bad_call".as_ptr())
    } else {
        address(capi::rm_sampling_error_kind_name(status))
    }
);
export!(rm_sampling_wasm_version() -> u32, address(capi::rm_sampling_version()));
#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    fn same<T: Float>(number: u32, args: &[f64], expected: &[f64]) {
        let mut out = vec![1.0];
        assert!(call::<T>(number, args, &mut out).is_ok(), "function {number}");
        assert_eq!(out.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), expected.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), "function {number}");
    }
    fn replay<T: Float>() -> Result<(), Fault> {
        let words = vec![f64::from_bits((1 << 63) + 1); 64];
        macro_rules! check {
            ($id:expr, $f:path $(, $p:expr)*) => {{
                let mut rng = Words { words: words.iter(), exhausted: false };
                let y: T = core($f($(T::from_f64($p),)* &mut rng), &[])?;
                let mut args = vec![$($p,)*]; args.extend_from_slice(&words);
                same::<T>($id, &args, &[y.to_f64()]);
            }};
        }
        check!(0, normal::standard_normal); check!(1, normal, 1.000_000_03, 2.000_000_07);
        check!(2, normal::normal_tail, 1.000_000_03); check!(3, inversion::exponential, 2.000_000_07);
        check!(4, inversion::weibull, 2.000_000_07, 3.000_000_09); check!(5, inversion::gumbel, 1.000_000_03, 2.000_000_07);
        check!(6, inversion::logistic, 1.000_000_03, 2.000_000_07); check!(7, inversion::cauchy, 1.000_000_03, 2.000_000_07);
        check!(8, inversion::pareto, 2.000_000_07, 3.000_000_09); check!(35, normal::normal_truncated, -1.0, 2.0);
        check!(36, normal::normal_between, 1.000_000_03, 2.000_000_07, -1.0, 3.0);
        let mut rng = Words { words: words.iter(), exhausted: false };
        same::<T>(13, &words, &[uniform::uniform_fine::<T, _>(&mut rng).to_f64()]);
        same::<T>(14, &words[..1], &[uniform::uniform_open::<T>((1 << 63) + 1).to_f64()]);
        let mut args = vec![f64::from_bits(u64::MAX)]; args.extend_from_slice(&words);
        let mut rng = Words { words: words.iter(), exhausted: false };
        same::<T>(18, &args, &[f64::from_bits(core(uniform::uniform_below(u64::MAX, &mut rng), &[])?)]);
        let mut items = [u64::MAX, 1, 1 << 63];
        let mut args = vec![3.0]; emit_int(&mut args, &items); args.extend_from_slice(&words);
        let mut rng = Words { words: words.iter(), exhausted: false }; core(uniform::shuffle(&mut items, &mut rng), &[])?;
        let mut expected = Vec::new(); emit_int(&mut expected, &items); same::<T>(19, &args, &expected);
        let float_weights = floats::<T>(&[1.000_000_03, 2.000_000_07, 3.000_000_09]);
        for id in [23, 27, 28] {
            let (mut scaled, mut threshold, mut aliases, mut work) = ([0; 3], [0; 3], [0; 3], [0; 3]);
            let mut expected = Vec::new();
            let args = if id == 23 { vec![f64::from_bits(1), f64::from_bits(2), f64::from_bits(3)] } else { vec![1.000_000_03, 2.000_000_07, 3.000_000_09] };
            if id == 27 {
                expected.push(f64::from(core(alias::alias_weights_from_float(&float_weights, &mut scaled), &[])?)); emit_int(&mut expected, &scaled);
            } else {
                let total = if id == 23 { core(alias::alias_build(&[1, 2, 3], &mut threshold, &mut aliases, &mut work), &[])? }
                    else { core(alias::alias_build_float(&float_weights, &mut scaled, &mut threshold, &mut aliases, &mut work), &[])? };
                expected.push(f64::from_bits(total)); if id == 28 { emit_int(&mut expected, &scaled); } emit_int(&mut expected, &threshold);
                expected.extend(aliases.map(f64::from)); expected.extend(work.map(f64::from));
                let mut sample = vec![3.0]; emit_int(&mut sample, &threshold); sample.push(3.0); sample.extend(aliases.map(f64::from)); sample.push(f64::from_bits(total)); sample.extend_from_slice(&words);
                let mut rng = Words { words: words.iter(), exhausted: false };
                let index = core(alias::alias_sample(&threshold, &aliases, total, &mut rng), &[])?;
                same::<T>(24, &sample, &[f64::from(u32::try_from(index).map_err(|_| bad())?)]);
            }
            same::<T>(id, &args, &expected);
        }
        let covariance = floats::<T>(&[4.000_000_13, 1.0, 1.0, 2.000_000_07]); let mut lower = [T::ZERO; 4];
        core(normal::cholesky_lower(&covariance, 2, &mut lower), &[])?;
        let mut expected = Vec::new(); emit(&mut expected, &lower);
        same::<T>(37, &[4.0, 4.000_000_13, 1.0, 1.0, 2.000_000_07, 2.0], &expected);
        for id in 38..=40 {
            let mean = floats::<T>(&[1.000_000_03, 2.000_000_07]); let mut values = [T::ZERO; 2]; let mut args = Vec::new();
            if id == 38 { args.push(2.0); emit(&mut args, &mean); args.push(4.0); emit(&mut args, &lower); }
            args.push(2.0); args.extend_from_slice(&words);
            let mut rng = Words { words: words.iter(), exhausted: false };
            core(match id { 38 => normal::multivariate_normal(&mean, &lower, &mut values, &mut rng), 39 => normal::unit_sphere(&mut values, &mut rng), _ => normal::unit_ball(&mut values, &mut rng) }, &[])?;
            let mut expected = Vec::new(); emit(&mut expected, &values); same::<T>(id, &args, &expected);
        }
        Ok(())
    }
    fn replay2<T: Float>() -> Result<(), Fault> {
        let words = vec![f64::from_bits((1 << 63) + 1); 64];
        let rng = || Words { words: words.iter(), exhausted: false };
        let u = f64::from_bits;
        let go = |id: u32, mut args: Vec<f64>, expected: Vec<f64>| { args.extend_from_slice(&words); same::<T>(id, &args, &expected); };
        let t = T::from_f64;
        go(9, vec![2.000_000_07, 3.000_000_09], vec![core(gamma(t(2.000_000_07), t(3.000_000_09), &mut rng()), &[])?.to_f64()]);
        go(10, vec![2.000_000_07, 3.000_000_09], vec![core(gamma::beta(t(2.000_000_07), t(3.000_000_09), &mut rng()), &[])?.to_f64()]);
        go(11, vec![3.000_000_09], vec![core(gamma::chi_squared(t(3.000_000_09), &mut rng()), &[])?.to_f64()]);
        go(12, vec![3.000_000_09], vec![core(gamma::student_t(t(3.000_000_09), &mut rng()), &[])?.to_f64()]);
        go(34, vec![3.000_000_09, 4.000_000_11], vec![core(gamma::fisher_f(t(3.000_000_09), t(4.000_000_11), &mut rng()), &[])?.to_f64()]);
        let alpha = [1.000_000_03, 2.000_000_07, 3.000_000_09]; let mut v = [T::ZERO; 3];
        core(gamma::dirichlet(&floats::<T>(&alpha), &mut v, &mut rng()), &[])?; let mut e = Vec::new(); emit(&mut e, &v);
        go(33, vec![3.0, alpha[0], alpha[1], alpha[2]], e);
        go(29, vec![5.000_000_1], vec![u(core(bernoulli::poisson(t(5.000_000_1), &mut rng()), &[])?)]);
        go(30, vec![u(10), 0.500_000_1], vec![u(core(bernoulli::binomial(10, t(0.500_000_1), &mut rng()), &[])?)]);
        go(15, vec![0.500_000_1], vec![f64::from(u8::from(core(bernoulli(t(0.500_000_1), &mut rng()), &[])?))]);
        go(16, vec![0.300_000_1], vec![u(core(bernoulli::geometric(t(0.300_000_1), &mut rng()), &[])?)]);
        go(17, vec![u(1), u(3)], vec![f64::from(u8::from(core(bernoulli::bernoulli_ratio(1, 3, &mut rng()), &[])?))]);
        go(31, vec![u(20), u(7), u(5)], vec![u(core(bernoulli::hypergeometric(20, 7, 5, &mut rng()), &[])?)]);
        let mut counts = [0_u64; 3]; core(bernoulli::multinomial(10, &floats::<T>(&alpha), &mut counts, &mut rng()), &[])?;
        let mut e = Vec::new(); emit_int(&mut e, &counts); go(32, vec![u(10), 3.0, alpha[0], alpha[1], alpha[2], 3.0], e);
        let mut v = [T::ZERO; 4]; core(stratified(&mut v, &mut rng()), &[])?; let mut e = Vec::new(); emit(&mut e, &v); go(25, vec![4.0], e);
        for id in [26, 41] {
            let mut v = [T::ZERO; 4]; let mut perm = [0_u32; 2];
            core(if id == 26 { stratified::latin_hypercube(2, &mut v, &mut perm, &mut rng()) } else { stratified::latin_hypercube_centered(2, &mut v, &mut perm, &mut rng()) }, &[])?;
            let mut e = Vec::new(); emit(&mut e, &v); go(id, vec![2.0, 4.0], e);
        }
        let mut v = [T::ZERO; 8]; core(stratified::jittered_grid(2, 2, &mut v, &mut rng()), &[])?; let mut e = Vec::new(); emit(&mut e, &v); go(42, vec![2.0, 2.0], e);
        let mut c = [0_u64; 3]; core(subset::choose_sorted(10, &mut c, &mut rng()), &[])?; let mut e = Vec::new(); emit_int(&mut e, &c); go(20, vec![u(10), 3.0], e);
        let (mut items, mut seen) = ([1_u64, 2, 3], 3_u64); core(subset::reservoir_offer(&mut items, &mut seen, 9, &mut rng()), &[])?;
        let mut e = Vec::new(); emit_int(&mut e, &items); e.push(u(seen)); go(21, vec![3.0, u(1), u(2), u(3), u(3), u(9)], e);
        let (mut items, mut keys, mut len) = ([0_u64; 2], [T::ZERO; 2], 0_usize);
        core(weighted_reservoir::weighted_reservoir_offer(&mut items, &mut keys, &mut len, 5, t(2.000_000_07), &mut rng()), &[])?;
        let mut e = Vec::new(); emit_int(&mut e, &items); emit(&mut e, &keys); e.push(1.0);
        go(22, vec![2.0, u(0), u(0), 2.0, 0.0, 0.0, 0.0, u(5), 2.000_000_07], e);
        go(43, vec![u(3)], vec![core::<T>(subset::reservoir_skip_start(3, &mut rng()), &[])?.to_f64()]);
        let mut w = t(0.500_000_1); let (skip, slot) = core(subset::reservoir_skip_next(3, &mut w, &mut rng()), &[])?;
        go(44, vec![u(3), 0.500_000_1], vec![w.to_f64(), u(skip), u(slot)]);
        Ok(())
    }
    #[test] fn part2_core_bits_f64() -> Result<(), Fault> { replay2::<f64>() }
    #[test] fn part2_core_bits_f32() -> Result<(), Fault> { replay2::<f32>() }
    #[test] fn part2_errors_and_wrong_counts() {
        for f32_mode in [false, true] {
            for (id, args, code, field) in [(9, vec![-1.0, 1.0], 257, "shape"), (29, vec![-1.0], 257, "mean"), (25, vec![0.0], 257, "out"), (21, vec![0.0, 0.0, 0.0], 257, "items"), (22, vec![0.0, 0.0, 0.0, 0.0, 0.0, 1.0], 257, "items")] {
                STATE.with(|s| { let mut s = s.borrow_mut(); s.args = args; s.valid = true; s.result = vec![1.0]; });
                assert_eq!(if f32_mode { rm_sampling_wasm_call_f32(id) } else { rm_sampling_wasm_call(id) }, code, "function {id}");
                STATE.with(|s| { let s = s.borrow(); assert_eq!(s.result.len(), 0); assert_eq!(s.detail.code, code); assert_eq!(s.detail.field.iter().take(field.len()).map(|c| c.to_ne_bytes()[0]).collect::<Vec<_>>(), field.as_bytes()); });
            }
            for (id, args) in [(9, vec![]), (9, vec![2.0, 1.0]), (29, vec![]), (32, vec![1.0]), (33, vec![3.0]), (42, vec![2.0]), (26, vec![2.0, 4.0]), (44, vec![1.0]), (45, vec![])] {
                STATE.with(|s| { let mut s = s.borrow_mut(); s.args = args; s.valid = true; s.result = vec![1.0]; });
                assert_eq!(if f32_mode { rm_sampling_wasm_call_f32(id) } else { rm_sampling_wasm_call(id) }, 100, "function {id}"); assert_eq!(rm_sampling_wasm_result_len(), 0);
            }
        }
    }
    #[test] fn core_bits_f64() -> Result<(), Fault> { replay::<f64>() }
    #[test] fn core_bits_f32() -> Result<(), Fault> { replay::<f32>() }
    #[test] fn errors_and_state() {
        for f32_mode in [false, true] {
            for (id, args, code, field) in [(18, vec![f64::from_bits(0)], 257, "n"), (23, vec![], 257, "weights"), (3, vec![-1.0], 257, "rate"), (1, vec![0.0, -1.0], 513, "standard_deviation")] {
                STATE.with(|s| { let mut s = s.borrow_mut(); s.args = args; s.valid = true; s.result = vec![1.0]; });
                assert_eq!(if f32_mode { rm_sampling_wasm_call_f32(id) } else { rm_sampling_wasm_call(id) }, code);
                STATE.with(|s| { let s = s.borrow(); assert_eq!(s.result.len(), 0); assert_eq!(s.detail.code, code); assert_eq!(s.detail.set, 0); assert_eq!(s.detail.field.iter().take(field.len()).map(|c| c.to_ne_bytes()[0]).collect::<Vec<_>>(), field.as_bytes()); });
            }
            for (id, args) in [(14, vec![]), (14, vec![0.0, 0.0]), (3, vec![]), (3, vec![1.0]), (24, vec![3.0]), (37, vec![0.5]), (9, vec![]), (u32::MAX, vec![])] {
                STATE.with(|s| { let mut s = s.borrow_mut(); s.args = args; s.result = vec![1.0]; });
                assert_eq!(if f32_mode { rm_sampling_wasm_call_f32(id) } else { rm_sampling_wasm_call(id) }, 100); assert_eq!(rm_sampling_wasm_result_len(), 0);
            }
        }
        assert_eq!(rm_sampling_wasm_args(16_777_217), 0); assert_eq!(run::<f64>(14), 100);
        rm_sampling_wasm_args(1); assert_eq!(run::<f64>(14), 0);
        STATE.with(|s| { let s = s.borrow(); assert_eq!(s.detail.code, 0); assert!(s.detail.field.iter().chain(&s.detail.reason).all(|c| *c == 0)); });
    }
    #[test] fn function_numbers_follow_c_exports() {
        let source = include_str!("../../capi/src/lib.rs");
        let mut names = Vec::new();
        for line in source.lines() {
            let name = if line.starts_with("draw!(\"") { line.split(", ").nth(1) }
                else if line.starts_with("draw!(@open ") { line.strip_prefix("draw!(@open ").and_then(|s| s.split(',').next()) }
                else { line.strip_prefix("pub unsafe extern \"C\" fn ").and_then(|s| s.split('(').next()) };
            if let Some(name) = name.and_then(|s| s.strip_prefix("rm_sampling_")) { if !name.ends_with("_f32") && !name.contains("_centred") && name != "von_mises" { names.push(if name == "shuffle_u64" { "shuffle" } else { name }); } }
        }
        assert_eq!(names.len(), 45);
        assert_eq!(names.len(), FUNCTION_NAMES.len() - 1);
        for (name, actual) in names.iter().take(27).zip(FUNCTION_NAMES) { assert_eq!(name.as_bytes(), actual.to_bytes()); }
        assert_eq!(rm_sampling_wasm_function_count(), 46); assert_eq!(rm_sampling_wasm_function_name(46), 0);
    }
}

#[cfg(test)]
mod replay_output_tests {
    use super::{Fault, call};

    #[test]
    fn replay_errors_use_c_argument_positions() {
        let cases = [
            (37, vec![1.0, 9.0, 0.0], 769),
            (37, vec![1.0, 9.0, 1.0, 2.0], 1025),
            (38, vec![1.0, 0.0, 0.0, 1.0], 769),
            (38, vec![1.0, 0.0, 1.0, 1.0, 2.0], 1281),
        ];
        for (function, args, code) in cases {
            let mut out = Vec::new();
            for result in [
                call::<f64>(function, &args, &mut out),
                call::<f32>(function, &args, &mut out),
            ] {
                let Err(Fault::Core(fault)) = result else {
                    panic!("expected a core error");
                };
                assert_eq!(fault.detail().code, code);
            }
        }
    }

    #[test]
    fn cholesky_optional_output_length_replays_invalid_lower() {
        let mut out = Vec::new();
        let args = [1.0, 9.0, 1.0];
        call::<f64>(37, &args, &mut out).unwrap();
        assert_eq!(out[0].to_bits(), 3.0_f64.to_bits());
        call::<f64>(37, &[1.0, 9.0, 1.0, 1.0], &mut out).unwrap();
        assert_eq!(out[0].to_bits(), 3.0_f64.to_bits());
        for result in [
            call::<f64>(37, &[1.0, 9.0, 1.0, 2.0], &mut out),
            call::<f32>(37, &[1.0, 9.0, 1.0, 2.0], &mut out),
        ] {
            let Err(Fault::Core(fault)) = result else {
                panic!("expected core validation error")
            };
            assert_eq!(
                fault.detail().field[..5]
                    .iter()
                    .map(|c| c.to_ne_bytes()[0])
                    .collect::<Vec<_>>(),
                b"lower"
            );
        }
        assert_eq!(out.len(), 0);
    }
}
