//! Plain numbered WebAssembly ABI; see `docs/wasm.md` for the slot encoding.
use core::ffi::CStr;
use ricemath_sampling::{Float, RandomSource, alias, inversion, normal, uniform};
use ricemath_sampling_capi::{self as capi, RmSamplingErrorDetail};
use std::cell::RefCell;

/// Invalid encoding or a function reserved for a later part.
pub const RM_SAMPLING_WASM_BAD_CALL: i32 = 100;
const LIMIT: usize = 16_777_216;
/// Logical C export order, then missing functions in root module order.
#[rustfmt::skip]
pub const FUNCTION_NAMES: [&CStr; 45] = [
    c"standard_normal", c"normal", c"normal_tail", c"exponential", c"weibull", c"gumbel", c"logistic", c"cauchy", c"pareto",
    c"gamma", c"beta", c"chi_squared", c"student_t", c"uniform_fine", c"uniform_open", c"bernoulli", c"geometric",
    c"bernoulli_ratio", c"uniform_below", c"shuffle", c"choose_sorted", c"reservoir_offer", c"weighted_reservoir_offer",
    c"alias_build", c"alias_sample", c"stratified", c"latin_hypercube", c"alias_weights_from_float", c"alias_build_float",
    c"poisson", c"binomial", c"hypergeometric", c"multinomial", c"dirichlet", c"fisher_f", c"normal_truncated",
    c"normal_between", c"cholesky_lower", c"multivariate_normal", c"unit_sphere", c"unit_ball",
    c"latin_hypercube_centred", c"jittered_grid", c"reservoir_skip_start", c"reservoir_skip_next",
];
/// A malformed call or the C encoding of a core error.
#[derive(Debug)]
pub enum Fault {
    /// Invalid argument list.
    BadCall(&'static str),
    /// Core error with C argument positions and detail text.
    Core(capi::Fault),
}
fn bad() -> Fault { Fault::BadCall("invalid argument list") }
fn count(value: f64) -> Result<usize, Fault> {
    let n = value.to_string().parse::<usize>().map_err(|_| bad())?;
    if n <= LIMIT { Ok(n) } else { Err(bad()) }
}
struct Input<'a>(&'a [f64]);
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
struct Words<'a> { words: core::slice::Iter<'a, f64>, exhausted: bool }
impl RandomSource for Words<'_> {
    fn next_u64(&mut self) -> u64 {
        self.words.next().map_or_else(|| { self.exhausted = true; 1 << 63 }, |v| v.to_bits())
    }
}
fn floats<T: Float>(a: &[f64]) -> Vec<T> { a.iter().copied().map(T::from_f64).collect() }
fn integers(a: &[f64]) -> Vec<u64> { a.iter().map(|v| v.to_bits()).collect() }
fn emit<T: Float>(out: &mut Vec<f64>, a: &[T]) { out.extend(a.iter().map(|v| v.to_f64())); }
fn emit_int(out: &mut Vec<f64>, a: &[u64]) { out.extend(a.iter().copied().map(f64::from_bits)); }
fn core<T>(r: Result<T, ricemath_sampling::Error>, names: &[&str]) -> Result<T, Fault> {
    r.map_err(|e| Fault::Core(capi::fault_of(&e, names)))
}
macro_rules! scalar {
    ($a:ident, $out:ident, $f:path $(, $p:ident)*) => {{
        $(let $p = T::from_f64($a.slot()?);)*
        let mut rng = Words { words: $a.0.iter(), exhausted: false };
        let y = core($f($($p,)* &mut rng), &[$(stringify!($p),)* "next_u64", "ctx", "out"])?;
        if rng.exhausted { return Err(bad()); } $out.push(y.to_f64());
    }};
}
/// Call the core with encoded slots. Results are empty on every failure.
/// # Errors
/// Returns `BadCall` for malformed lists, missing words or reserved numbers,
/// and `Core` for a core validation or sampling error.
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    if args.len() > LIMIT { return Err(bad()); }
    let result = dispatch::<T>(function, &mut Input(args), out);
    if result.is_err() { out.clear(); } result
}
#[rustfmt::skip]
fn dispatch<T: Float>(function: u32, a: &mut Input<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    match function {
        0 => { scalar!(a, out, normal::standard_normal); }
        1 => { scalar!(a, out, normal::normal, mean, standard_deviation); }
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
            let covariance = floats::<T>(a.list()?); let n = count(a.slot()?)?; a.end()?;
            let size = n.checked_mul(n).filter(|&v| v <= LIMIT).ok_or_else(bad)?; let mut lower = vec![T::ZERO; size];
            core(normal::cholesky_lower(&covariance, n, &mut lower), &["covariance", "n", "lower"])?; emit(out, &lower);
        }
        38..=40 => {
            let mean = if function == 38 { floats::<T>(a.list()?) } else { Vec::new() };
            let lower = if function == 38 { floats::<T>(a.list()?) } else { Vec::new() };
            let n = count(a.slot()?)?; let mut values = vec![T::ZERO; n]; let mut rng = Words { words: a.0.iter(), exhausted: false };
            let r = match function { 38 => normal::multivariate_normal(&mean, &lower, &mut values, &mut rng), 39 => normal::unit_sphere(&mut values, &mut rng), _ => normal::unit_ball(&mut values, &mut rng) };
            core(r, if function == 38 { &["mean", "lower", "out"] } else { &["out"] })?;
            if rng.exhausted { return Err(bad()); } emit(out, &values);
        }
        _ => return Err(Fault::BadCall("unknown or reserved function")),
    }
    Ok(())
}
#[rustfmt::skip]
fn build<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    let n = args.len(); let weights = integers(args); let float_weights = floats::<T>(args);
    let (mut scaled, mut threshold, mut aliases, mut work) = (vec![0; n], vec![0; n], vec![0; n], vec![0; n]);
    if function == 27 {
        out.push(f64::from(core(alias::alias_weights_from_float(&float_weights, &mut scaled), &["weights", "scaled"])?)); emit_int(out, &scaled);
    } else {
        let total = if function == 23 { core(alias::alias_build(&weights, &mut threshold, &mut aliases, &mut work), &["weights", "weights_len", "threshold", "threshold_len", "alias", "alias_len", "work", "work_len", "out"])? }
            else { core(alias::alias_build_float(&float_weights, &mut scaled, &mut threshold, &mut aliases, &mut work), &["weights", "scaled", "threshold", "alias", "work"])? };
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
struct State { args: Vec<f64>, result: Vec<f64>, detail: RmSamplingErrorDetail, valid: bool }
std::thread_local! { static STATE: RefCell<State> = RefCell::new(State { args: Vec::new(), result: Vec::new(), detail: detail(0, ""), valid: true }); }
fn address<T>(p: *const T) -> u32 { u32::try_from(p as usize).unwrap_or(0) }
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
export!(rm_sampling_wasm_call(function: u32) -> i32, run::<f64>(function));
export!(rm_sampling_wasm_call_f32(function: u32) -> i32, run::<f32>(function));
export!(rm_sampling_wasm_result_ptr() -> u32, STATE.with(|s| address(s.borrow().result.as_ptr())));
export!(rm_sampling_wasm_result_len() -> u32, STATE.with(|s| u32::try_from(s.borrow().result.len()).unwrap_or(0)));
export!(rm_sampling_wasm_error_ptr() -> u32, STATE.with(|s| address(core::ptr::from_ref(&s.borrow().detail))));
export!(rm_sampling_wasm_function_count() -> u32, u32::try_from(FUNCTION_NAMES.len()).unwrap_or(0));
export!(rm_sampling_wasm_function_name(function: u32) -> u32, FUNCTION_NAMES.get(usize::try_from(function).unwrap_or(usize::MAX)).map_or(0, |n| address(n.as_ptr())));
export!(rm_sampling_wasm_status_name(status: i32) -> u32, if status == 100 { address(c"bad_call".as_ptr()) } else { address(capi::rm_sampling_error_kind_name(status)) });
export!(rm_sampling_wasm_version() -> u32, address(capi::rm_sampling_version()));
#[cfg(test)]
mod tests {
    #[test]
    fn bad_call_clears_result() {
        let mut out = vec![1.0];
        assert!(super::call::<f64>(u32::MAX, &[], &mut out).is_err());
        assert!(out.is_empty());
    }
}
