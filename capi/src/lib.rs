//! Stateless C interface. Outputs are written only on success; returned strings are static.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::{c_char, c_void};
use ricemath_sampling::{Error, RandomSource};
// The core functions return errors and do not panic; a static library is the last Rust
// artifact of a firmware image, so it must hold the handler; firmware links one Rust
// static library only.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic_handler(_: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

/// Success.
pub const RM_SAMPLING_OK: i32 = 0;
/// `Error::InvalidInput`.
pub const RM_SAMPLING_INVALID_INPUT: i32 = 1;
/// `Error::NoValue`.
pub const RM_SAMPLING_NO_VALUE: i32 = 2;
/// `Error::NoConvergence`.
pub const RM_SAMPLING_NO_CONVERGENCE: i32 = 3;
/// A required pointer or callback is null.
pub const RM_SAMPLING_NULL_POINTER: i32 = 4;
/// A Rust panic was caught.
pub const RM_SAMPLING_PANIC: i32 = 5;
/// An error variant unknown to this version.
pub const RM_SAMPLING_UNKNOWN_ERROR: i32 = 6;
/// Equals `ricemath_sampling::BELOW_ROUND_LIMIT`.
pub const RM_SAMPLING_BELOW_ROUND_LIMIT: u32 = 64;
/// Gives 64 uniform random bits per call; ctx is passed unchanged and may be null.
pub type RmSamplingNextU64 = Option<unsafe extern "C" fn(ctx: *mut c_void) -> u64>;

struct CallbackSource {
    next: unsafe extern "C" fn(*mut c_void) -> u64,
    ctx: *mut c_void,
}
impl RandomSource for CallbackSource {
    fn next_u64(&mut self) -> u64 {
        // SAFETY: the caller of the export guarantees that next_u64 may be called with ctx.
        unsafe { (self.next)(self.ctx) }
    }
}

fn named_code(kind: i32, name: &str, inputs: &[&str]) -> i32 {
    let position = inputs.iter().position(|&input| input == name);
    kind + position
        .and_then(|k| i32::try_from(k).ok())
        .and_then(|k| k.checked_add(1))
        .and_then(|k| k.checked_mul(256))
        .unwrap_or(0)
}

/// Encode an error kind and the one-based position of its named input, if present.
#[must_use]
pub fn error_code(e: &Error, inputs: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => named_code(RM_SAMPLING_INVALID_INPUT, name, inputs),
        Error::NoValue { .. } => RM_SAMPLING_NO_VALUE,
        Error::NoConvergence { .. } => RM_SAMPLING_NO_CONVERGENCE,
        _ => RM_SAMPLING_UNKNOWN_ERROR,
    }
}

/// Bit of `set`: `expected` is valid.
pub const RM_SAMPLING_DETAIL_EXPECTED: u32 = 1;
/// Bit of `set`: `found` is valid.
pub const RM_SAMPLING_DETAIL_FOUND: u32 = 2;
/// Bit of `set`: `index` is valid.
pub const RM_SAMPLING_DETAIL_INDEX: u32 = 4;
/// Bit of `set`: `expected_value` is valid.
pub const RM_SAMPLING_DETAIL_EXPECTED_VALUE: u32 = 8;
/// Bit of `set`: `found_value` is valid.
pub const RM_SAMPLING_DETAIL_FOUND_VALUE: u32 = 16;

/// Caller-owned details of an error; the library keeps no copy.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmSamplingErrorDetail {
    /// The status code that the call returns.
    pub code: i32,
    /// Bits of the number fields that are valid; no core error holds a number, so it is 0.
    pub set: u32,
    /// An expected count, valid if its bit is set; else 0.
    pub expected: u64,
    /// A found count, valid if its bit is set; else 0.
    pub found: u64,
    /// An index, valid if its bit is set; else 0.
    pub index: u64,
    /// An expected value, valid if its bit is set; else 0.
    pub expected_value: f64,
    /// A found value, valid if its bit is set; else 0.
    pub found_value: f64,
    /// The core name of the input, UTF-8, NUL-terminated; empty if none.
    pub field: [c_char; 32],
    /// The reason, UTF-8, NUL-terminated.
    pub reason: [c_char; 128],
}

/// A code with its field name and reason; small, so it can be a `Result` error.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}

/// Make the fault of a core error.
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } | Error::NoConvergence { reason } => ("", *reason),
        _ => ("", ""),
    };
    Fault {
        code: error_code(e, inputs),
        field,
        reason,
    }
}

// Copy at most `destination.len() - 1` bytes of text, cut at a character boundary.
fn copy_text(text: &str, destination: &mut [c_char]) {
    let most = destination.len().saturating_sub(1);
    let length = (0..=most)
        .rev()
        .find(|&n| text.is_char_boundary(n))
        .unwrap_or(0);
    let bytes = text.as_bytes().get(..length).unwrap_or(&[]);
    for (slot, byte) in destination.iter_mut().zip(bytes) {
        *slot = c_char::from_ne_bytes([*byte]);
    }
}

impl Fault {
    /// The detail struct of this fault; the number fields and `set` are 0.
    #[must_use]
    pub fn detail(&self) -> RmSamplingErrorDetail {
        let mut detail = RmSamplingErrorDetail {
            code: self.code,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        };
        copy_text(self.field, &mut detail.field);
        copy_text(self.reason, &mut detail.reason);
        detail
    }
}

fn null_fault(name: &'static str, names: &[&str]) -> Fault {
    Fault {
        code: named_code(RM_SAMPLING_NULL_POINTER, name, names),
        field: name,
        reason: "the pointer is null",
    }
}

// The export guarantees that a non-null detail is aligned and writable.
unsafe fn finish(result: Result<(), Fault>, detail: *mut RmSamplingErrorDetail) -> i32 {
    let (code, value) = match result {
        Ok(()) => (
            RM_SAMPLING_OK,
            Fault {
                code: 0,
                field: "",
                reason: "",
            }
            .detail(),
        ),
        Err(fault) => (fault.code, fault.detail()),
    };
    if !detail.is_null() {
        // SAFETY: detail is non-null and the export caller guarantees alignment and writability.
        unsafe {
            detail.write(value);
        }
    }
    code
}

// The export guarantees alignment and writability for a non-null out pointer.
unsafe fn sample<T>(
    out: *mut T,
    names: &[&str],
    operation: impl FnOnce() -> Result<T, Error>,
) -> Result<(), Fault> {
    if out.is_null() {
        return Err(null_fault("out", names));
    }
    #[cfg(feature = "std")]
    let Ok(result) = std::panic::catch_unwind(core::panic::AssertUnwindSafe(operation)) else {
        return Err(Fault {
            code: RM_SAMPLING_PANIC,
            field: "",
            reason: "the library had an internal error",
        });
    };
    #[cfg(not(feature = "std"))]
    let result = operation();
    match result {
        Ok(value) => {
            // SAFETY: out is non-null and the export caller guarantees alignment and writability.
            unsafe {
                out.write(value);
            }
            Ok(())
        }
        Err(e) => Err(fault_of(&e, names)),
    }
}

macro_rules! draw {
    ($doc:literal, $f64:ident, $f32:ident, $($core:ident)::+ $(, $p:ident)*) => {
        draw!(@one $doc, $f64, f64, $($core)::+ $(, $p)*);
        draw!(@one $doc, $f32, f32, $($core)::+ $(, $p)*);
    };
    (@one $doc:literal, $name:ident, $t:ty, $($core:ident)::+ $(, $p:ident)*) => {
        #[doc = $doc]
        /// # Safety
        /// `out` must be aligned and writable; `next_u64` must be callable with `ctx`.
        /// `detail` is null, or aligned and valid for a write of one struct, and overlaps no other argument.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($p: $t,)* next_u64: RmSamplingNextU64, ctx: *mut c_void, out: *mut $t, detail: *mut RmSamplingErrorDetail) -> i32 {
            let names = &[$(stringify!($p),)* "next_u64", "ctx", "out"];
            let Some(next) = next_u64 else {
                // SAFETY: the export caller guarantees that a non-null detail is writable.
                return unsafe { finish(Err(null_fault("next_u64", names)), detail) };
            };
            // SAFETY: the export caller guarantees alignment and writability of non-null out.
            let result = unsafe { sample(out, names, || draw!(@call $($core)::+, $t, &mut CallbackSource { next, ctx } $(, $p)*)) };
            // SAFETY: the export caller guarantees that a non-null detail is writable.
            unsafe { finish(result, detail) }
        }
    };
    (@call ricemath_sampling::uniform::uniform_fine, $t:ty, $rng:expr) => { Ok(ricemath_sampling::uniform::uniform_fine::<$t, _>($rng)) };
    (@call $($core:ident)::+, $t:ty, $rng:expr $(, $p:expr)*) => { $($core)::+($($p,)* $rng) };
    (@open $name:ident, $t:ty) => {
        /// Convert one word to an open uniform sample.
        /// # Safety
        /// out must be aligned and writable; `detail` is null, or aligned and valid for a write of one struct, and overlaps no other argument.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(bits: u64, out: *mut $t, detail: *mut RmSamplingErrorDetail) -> i32 {
            // SAFETY: the export caller guarantees alignment and writability of non-null out.
            let result = unsafe { sample(out, &["bits", "out"], || Ok(ricemath_sampling::uniform::uniform_open::<$t>(bits))) };
            // SAFETY: the export caller guarantees that a non-null detail is writable.
            unsafe { finish(result, detail) }
        }
    };
}

#[rustfmt::skip]
draw!("Draw a standard normal sample.", rm_sampling_standard_normal, rm_sampling_standard_normal_f32, ricemath_sampling::normal::standard_normal);
#[rustfmt::skip]
draw!("Draw a normal sample.", rm_sampling_normal, rm_sampling_normal_f32, ricemath_sampling::normal::normal, mean, standard_deviation);
#[rustfmt::skip]
draw!("Draw a normal tail sample.", rm_sampling_normal_tail, rm_sampling_normal_tail_f32, ricemath_sampling::normal::normal_tail, a);
#[rustfmt::skip]
draw!("Draw a von Mises angle in radians.", rm_sampling_von_mises, rm_sampling_von_mises_f32, ricemath_sampling::directional::von_mises, location, concentration);
#[rustfmt::skip]
draw!("Draw an exponential sample.", rm_sampling_exponential, rm_sampling_exponential_f32, ricemath_sampling::inversion::exponential, rate);
#[rustfmt::skip]
draw!("Draw a weibull sample.", rm_sampling_weibull, rm_sampling_weibull_f32, ricemath_sampling::inversion::weibull, shape, scale);
#[rustfmt::skip]
draw!("Draw a gumbel sample.", rm_sampling_gumbel, rm_sampling_gumbel_f32, ricemath_sampling::inversion::gumbel, location, scale);
#[rustfmt::skip]
draw!("Draw a logistic sample.", rm_sampling_logistic, rm_sampling_logistic_f32, ricemath_sampling::inversion::logistic, location, scale);
#[rustfmt::skip]
draw!("Draw a cauchy sample.", rm_sampling_cauchy, rm_sampling_cauchy_f32, ricemath_sampling::inversion::cauchy, location, scale);
#[rustfmt::skip]
draw!("Draw a pareto sample.", rm_sampling_pareto, rm_sampling_pareto_f32, ricemath_sampling::inversion::pareto, shape, scale);
#[rustfmt::skip]
draw!("Draw a gamma sample.", rm_sampling_gamma, rm_sampling_gamma_f32, ricemath_sampling::gamma::gamma, shape, scale);
#[rustfmt::skip]
draw!("Draw a beta sample.", rm_sampling_beta, rm_sampling_beta_f32, ricemath_sampling::gamma::beta, a, b);
#[rustfmt::skip]
draw!("Draw a chi squared sample.", rm_sampling_chi_squared, rm_sampling_chi_squared_f32, ricemath_sampling::gamma::chi_squared, degrees_of_freedom);
#[rustfmt::skip]
draw!("Draw a student t sample.", rm_sampling_student_t, rm_sampling_student_t_f32, ricemath_sampling::gamma::student_t, degrees_of_freedom);
#[rustfmt::skip]
draw!("Draw a fine uniform sample.", rm_sampling_uniform_fine, rm_sampling_uniform_fine_f32, ricemath_sampling::uniform::uniform_fine);
draw!(@open rm_sampling_uniform_open, f64);
draw!(@open rm_sampling_uniform_open_f32, f32);

// These macros expand only at the C boundary, after all required null checks.
macro_rules! buffer {
    ($p:ident, $n:ident) => {{
        // SAFETY: caller supplies a valid aligned buffer of this length, disjoint from other arguments.
        unsafe { core::slice::from_raw_parts_mut($p, $n) }
    }};
    (const $p:ident, $n:ident) => {{
        // SAFETY: caller supplies a valid aligned readable buffer of this length, disjoint from outputs.
        unsafe { core::slice::from_raw_parts($p, $n) }
    }};
    (read $p:ident) => {{
        // SAFETY: caller supplies a valid aligned readable scalar; null was checked.
        unsafe { $p.read() }
    }};
}
macro_rules! boundary {
    ($detail:ident, [$($arg:ident),*], [$($pointer:ident),*], $out:expr, [$($next:ident, $ctx:ident => $rng:ident)?], $body:expr) => {{
        let names = &[$(stringify!($arg)),*];
        let result = (|| {
            $(if $pointer.is_null() { return Err(null_fault(stringify!($pointer), names)); })*
            $(let next = $next.ok_or_else(|| null_fault(stringify!($next), names))?;
            let mut $rng = CallbackSource { next, ctx: $ctx };)?
            let operation = || $body;
            // SAFETY: output is checked by sample; caller guarantees its alignment and writability.
            unsafe { sample($out, names, operation) }
        })();
        // SAFETY: caller guarantees a non-null detail is aligned, writable, and disjoint.
        unsafe { finish(result, $detail) }
    }};
}

/// Draw a dimensionless Bernoulli trial, written as 0 or 1.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint, including scalar outputs.
/// The callback must be callable with `ctx`; `detail` may be null or valid for one write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_bernoulli(p: f64, next_u64: RmSamplingNextU64, ctx: *mut c_void, out: *mut i32, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [p, next_u64, ctx, out], [], out, [next_u64, ctx => rng], ricemath_sampling::bernoulli(p, &mut rng).map(i32::from))
}
/// Draw the number of failures before the first success.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint, including scalar outputs.
/// The callback must be callable with `ctx`; `detail` may be null or valid for one write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_geometric(p: f64, next_u64: RmSamplingNextU64, ctx: *mut c_void, out: *mut u64, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [p, next_u64, ctx, out], [], out, [next_u64, ctx => rng], ricemath_sampling::geometric(p, &mut rng))
}
/// Draw a dimensionless Bernoulli trial, written as 0 or 1.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint, including scalar outputs.
/// The callback must be callable with `ctx`; `detail` may be null or valid for one write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_bernoulli_f32(p: f32, next_u64: RmSamplingNextU64, ctx: *mut c_void, out: *mut i32, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [p, next_u64, ctx, out], [], out, [next_u64, ctx => rng], ricemath_sampling::bernoulli(p, &mut rng).map(i32::from))
}
/// Draw the number of failures before the first success.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint, including scalar outputs.
/// The callback must be callable with `ctx`; `detail` may be null or valid for one write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_geometric_f32(p: f32, next_u64: RmSamplingNextU64, ctx: *mut c_void, out: *mut u64, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [p, next_u64, ctx, out], [], out, [next_u64, ctx => rng], ricemath_sampling::geometric(p, &mut rng))
}
/// Draw an exact ratio trial, written as 0 or 1.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint, including scalar outputs.
/// The callback must be callable with `ctx`; `detail` may be null or valid for one write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_bernoulli_ratio(numerator: u64, denominator: u64, next_u64: RmSamplingNextU64, ctx: *mut c_void, out: *mut i32, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [numerator, denominator, next_u64, ctx, out], [], out, [next_u64, ctx => rng], ricemath_sampling::bernoulli_ratio(numerator, denominator, &mut rng).map(i32::from))
}
/// Draw an unbiased integer in [0, n).
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint, including scalar outputs.
/// The callback must be callable with `ctx`; `detail` may be null or valid for one write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_uniform_below(n: u64, next_u64: RmSamplingNextU64, ctx: *mut c_void, out: *mut u64, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [n, next_u64, ctx, out], [], out, [next_u64, ctx => rng], ricemath_sampling::uniform_below(n, &mut rng))
}
/// Shuffle u64 items; shuffle an index array to permute caller data.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint, including scalar outputs.
/// The callback must be callable with `ctx`; `detail` may be null or valid for one write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_shuffle_u64(items: *mut u64, items_len: usize, next_u64: RmSamplingNextU64, ctx: *mut c_void, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [items, items_len, next_u64, ctx], [items], core::ptr::from_mut(&mut ()), [next_u64, ctx => rng], ricemath_sampling::shuffle(buffer!(items, items_len), &mut rng))
}
/// Draw a sorted subset of the integer range [0, n).
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint, including scalar outputs.
/// The callback must be callable with `ctx`; `detail` may be null or valid for one write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_choose_sorted(n: u64, out: *mut u64, out_len: usize, next_u64: RmSamplingNextU64, ctx: *mut c_void, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [n, out, out_len, next_u64, ctx], [out], core::ptr::from_mut(&mut ()), [next_u64, ctx => rng], ricemath_sampling::choose_sorted(n, buffer!(out, out_len), &mut rng))
}
/// Offer an item to a uniform reservoir; seen counts prior offers.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint, including scalar outputs.
/// The callback must be callable with `ctx`; `detail` may be null or valid for one write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_reservoir_offer(items: *mut u64, items_len: usize, seen: *mut u64, item: u64, next_u64: RmSamplingNextU64, ctx: *mut c_void, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [items, items_len, seen, item, next_u64, ctx], [items, seen], seen, [next_u64, ctx => rng], { let mut count = buffer!(read seen); ricemath_sampling::reservoir_offer(buffer!(items, items_len), &mut count, item, &mut rng)?; Ok(count) })
}
/// Offer an item with nonnegative relative weight to a reservoir.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint, including scalar outputs.
/// The callback must be callable with `ctx`; `detail` may be null or valid for one write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_weighted_reservoir_offer(items: *mut u64, items_len: usize, keys: *mut f64, keys_len: usize, len: *mut usize, item: u64, weight: f64, next_u64: RmSamplingNextU64, ctx: *mut c_void, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [items, items_len, keys, keys_len, len, item, weight, next_u64, ctx], [items, keys, len], len, [next_u64, ctx => rng], { let mut count = buffer!(read len); ricemath_sampling::weighted_reservoir_offer(buffer!(items, items_len), buffer!(keys, keys_len), &mut count, item, weight, &mut rng)?; Ok(count) })
}
/// Offer an item with nonnegative relative weight to a reservoir.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint, including scalar outputs.
/// The callback must be callable with `ctx`; `detail` may be null or valid for one write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_weighted_reservoir_offer_f32(items: *mut u64, items_len: usize, keys: *mut f32, keys_len: usize, len: *mut usize, item: u64, weight: f32, next_u64: RmSamplingNextU64, ctx: *mut c_void, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [items, items_len, keys, keys_len, len, item, weight, next_u64, ctx], [items, keys, len], len, [next_u64, ctx => rng], { let mut count = buffer!(read len); ricemath_sampling::weighted_reservoir_offer(buffer!(items, items_len), buffer!(keys, keys_len), &mut count, item, weight, &mut rng)?; Ok(count) })
}
/// Build an exact integer alias table; out receives the total weight.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint, including scalar outputs.
/// `detail` may be null or aligned and valid for one disjoint write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_alias_build(weights: *const u64, weights_len: usize, threshold: *mut u64, threshold_len: usize, alias: *mut u32, alias_len: usize, work: *mut u32, work_len: usize, out: *mut u64, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [weights, weights_len, threshold, threshold_len, alias, alias_len, work, work_len, out], [weights, threshold, alias, work, out], out, [], ricemath_sampling::alias_build(buffer!(const weights, weights_len), buffer!(threshold, threshold_len), buffer!(alias, alias_len), buffer!(work, work_len)))
}
/// Draw a dimensionless index from an integer alias table.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint, including scalar outputs.
/// The callback must be callable with `ctx`; `detail` may be null or valid for one write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_alias_sample(threshold: *const u64, threshold_len: usize, alias: *const u32, alias_len: usize, total: u64, next_u64: RmSamplingNextU64, ctx: *mut c_void, out: *mut usize, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [threshold, threshold_len, alias, alias_len, total, next_u64, ctx, out], [threshold, alias], out, [next_u64, ctx => rng], ricemath_sampling::alias_sample(buffer!(const threshold, threshold_len), buffer!(const alias, alias_len), total, &mut rng))
}
/// Fill ordered dimensionless strata of [0, 1), subject to rounding.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint, including scalar outputs.
/// The callback must be callable with `ctx`; `detail` may be null or valid for one write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_stratified(out: *mut f64, out_len: usize, next_u64: RmSamplingNextU64, ctx: *mut c_void, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [out, out_len, next_u64, ctx], [out], core::ptr::from_mut(&mut ()), [next_u64, ctx => rng], ricemath_sampling::stratified(buffer!(out, out_len), &mut rng))
}
/// Fill point-major dimensionless Latin hypercube coordinates in [0, 1).
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint, including scalar outputs.
/// The callback must be callable with `ctx`; `detail` may be null or valid for one write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_latin_hypercube(n: usize, out: *mut f64, out_len: usize, perm: *mut u32, perm_len: usize, next_u64: RmSamplingNextU64, ctx: *mut c_void, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [n, out, out_len, perm, perm_len, next_u64, ctx], [out, perm], core::ptr::from_mut(&mut ()), [next_u64, ctx => rng], ricemath_sampling::latin_hypercube(n, buffer!(out, out_len), buffer!(perm, perm_len), &mut rng))
}
/// Fill ordered dimensionless strata of [0, 1), subject to rounding.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint, including scalar outputs.
/// The callback must be callable with `ctx`; `detail` may be null or valid for one write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_stratified_f32(out: *mut f32, out_len: usize, next_u64: RmSamplingNextU64, ctx: *mut c_void, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [out, out_len, next_u64, ctx], [out], core::ptr::from_mut(&mut ()), [next_u64, ctx => rng], ricemath_sampling::stratified(buffer!(out, out_len), &mut rng))
}
/// Fill point-major dimensionless Latin hypercube coordinates in [0, 1).
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint, including scalar outputs.
/// The callback must be callable with `ctx`; `detail` may be null or valid for one write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_latin_hypercube_f32(n: usize, out: *mut f32, out_len: usize, perm: *mut u32, perm_len: usize, next_u64: RmSamplingNextU64, ctx: *mut c_void, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [n, out, out_len, perm, perm_len, next_u64, ctx], [out, perm], core::ptr::from_mut(&mut ()), [next_u64, ctx => rng], ricemath_sampling::latin_hypercube(n, buffer!(out, out_len), buffer!(perm, perm_len), &mut rng))
}

/// The low byte of a status code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_sampling_error_kind(code: i32) -> i32 {
    code & 255
}

/// A static NUL-terminated name for the status kind.
#[unsafe(no_mangle)]
pub extern "C" fn rm_sampling_error_kind_name(code: i32) -> *const c_char {
    match rm_sampling_error_kind(code) {
        0 => c"ok",
        1 => c"invalid_input",
        2 => c"no_value",
        3 => c"no_convergence",
        4 => c"null_pointer",
        5 => c"panic",
        6 => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}

/// The static NUL-terminated core version string.
#[unsafe(no_mangle)]
pub extern "C" fn rm_sampling_version() -> *const c_char {
    static VERSION: [u8; ricemath_sampling::VERSION.len() + 1] = const {
        let mut bytes = [0; ricemath_sampling::VERSION.len() + 1];
        let mut source = ricemath_sampling::VERSION.as_bytes();
        let mut destination: &mut [u8] = &mut bytes;
        while let (Some((byte, rest)), Some((slot, tail))) =
            (source.split_first(), destination.split_first_mut())
        {
            *slot = *byte;
            source = rest;
            destination = tail;
        }
        bytes
    };
    VERSION.as_ptr().cast()
}

#[rustfmt::skip]
draw!("Draw a bounded normal sample.", rm_sampling_normal_truncated, rm_sampling_normal_truncated_f32, ricemath_sampling::normal::normal_truncated, lower, upper);
#[rustfmt::skip]
draw!("Draw a bounded normal sample.", rm_sampling_normal_between, rm_sampling_normal_between_f32, ricemath_sampling::normal::normal_between, mean, std_dev, lower, upper);
/// Call the core `alias_weights_from_float` function with caller-owned buffers.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint; the callback must return normally.
/// `detail` may be null or valid for one disjoint write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_alias_weights_from_float(weights: *const f64, weights_len: usize, scaled: *mut u64, scaled_len: usize, out: *mut u32, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [weights, weights_len, scaled, scaled_len, out], [weights, scaled, out], out, [], ricemath_sampling::alias::alias_weights_from_float(buffer!(const weights, weights_len), buffer!(scaled, scaled_len)))
}
/// Call the core `alias_build_float` function with caller-owned buffers.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint; the callback must return normally.
/// `detail` may be null or valid for one disjoint write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_alias_build_float(weights: *const f64, weights_len: usize, scaled: *mut u64, scaled_len: usize, threshold: *mut u64, threshold_len: usize, alias: *mut u32, alias_len: usize, work: *mut u32, work_len: usize, out: *mut u64, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [weights, weights_len, scaled, scaled_len, threshold, threshold_len, alias, alias_len, work, work_len, out], [weights, scaled, threshold, alias, work, out], out, [], ricemath_sampling::alias::alias_build_float(buffer!(const weights, weights_len), buffer!(scaled, scaled_len), buffer!(threshold, threshold_len), buffer!(alias, alias_len), buffer!(work, work_len)))
}
/// Call the core `cholesky_lower` function with caller-owned buffers.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint; the callback must return normally.
/// `detail` may be null or valid for one disjoint write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_cholesky_lower(covariance: *const f64, covariance_len: usize, n: usize, lower: *mut f64, lower_len: usize, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [covariance, covariance_len, n, lower, lower_len], [covariance, lower], core::ptr::from_mut(&mut ()), [], ricemath_sampling::normal::cholesky_lower(buffer!(const covariance, covariance_len), n, buffer!(lower, lower_len)))
}
/// Call the core `multivariate_normal` function with caller-owned buffers.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint; the callback must return normally.
/// `detail` may be null or valid for one disjoint write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_multivariate_normal(mean: *const f64, mean_len: usize, lower: *const f64, lower_len: usize, out: *mut f64, out_len: usize, next_u64: RmSamplingNextU64, ctx: *mut c_void, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [mean, mean_len, lower, lower_len, out, out_len, next_u64, ctx], [mean, lower, out], core::ptr::from_mut(&mut ()), [next_u64, ctx => rng], ricemath_sampling::normal::multivariate_normal(buffer!(const mean, mean_len), buffer!(const lower, lower_len), buffer!(out, out_len), &mut rng))
}
/// Call the core `unit_sphere` function with caller-owned buffers.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint; the callback must return normally.
/// `detail` may be null or valid for one disjoint write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_unit_sphere(out: *mut f64, out_len: usize, next_u64: RmSamplingNextU64, ctx: *mut c_void, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [out, out_len, next_u64, ctx], [out], core::ptr::from_mut(&mut ()), [next_u64, ctx => rng], ricemath_sampling::normal::unit_sphere(buffer!(out, out_len), &mut rng))
}
/// Call the core `unit_ball` function with caller-owned buffers.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint; the callback must return normally.
/// `detail` may be null or valid for one disjoint write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_unit_ball(out: *mut f64, out_len: usize, next_u64: RmSamplingNextU64, ctx: *mut c_void, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [out, out_len, next_u64, ctx], [out], core::ptr::from_mut(&mut ()), [next_u64, ctx => rng], ricemath_sampling::normal::unit_ball(buffer!(out, out_len), &mut rng))
}
/// Call the core `alias_weights_from_float` function with caller-owned buffers.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint; the callback must return normally.
/// `detail` may be null or valid for one disjoint write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_alias_weights_from_float_f32(weights: *const f32, weights_len: usize, scaled: *mut u64, scaled_len: usize, out: *mut u32, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [weights, weights_len, scaled, scaled_len, out], [weights, scaled, out], out, [], ricemath_sampling::alias::alias_weights_from_float(buffer!(const weights, weights_len), buffer!(scaled, scaled_len)))
}
/// Call the core `alias_build_float` function with caller-owned buffers.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint; the callback must return normally.
/// `detail` may be null or valid for one disjoint write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_alias_build_float_f32(weights: *const f32, weights_len: usize, scaled: *mut u64, scaled_len: usize, threshold: *mut u64, threshold_len: usize, alias: *mut u32, alias_len: usize, work: *mut u32, work_len: usize, out: *mut u64, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [weights, weights_len, scaled, scaled_len, threshold, threshold_len, alias, alias_len, work, work_len, out], [weights, scaled, threshold, alias, work, out], out, [], ricemath_sampling::alias::alias_build_float(buffer!(const weights, weights_len), buffer!(scaled, scaled_len), buffer!(threshold, threshold_len), buffer!(alias, alias_len), buffer!(work, work_len)))
}
/// Call the core `cholesky_lower` function with caller-owned buffers.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint; the callback must return normally.
/// `detail` may be null or valid for one disjoint write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_cholesky_lower_f32(covariance: *const f32, covariance_len: usize, n: usize, lower: *mut f32, lower_len: usize, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [covariance, covariance_len, n, lower, lower_len], [covariance, lower], core::ptr::from_mut(&mut ()), [], ricemath_sampling::normal::cholesky_lower(buffer!(const covariance, covariance_len), n, buffer!(lower, lower_len)))
}
/// Call the core `multivariate_normal` function with caller-owned buffers.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint; the callback must return normally.
/// `detail` may be null or valid for one disjoint write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_multivariate_normal_f32(mean: *const f32, mean_len: usize, lower: *const f32, lower_len: usize, out: *mut f32, out_len: usize, next_u64: RmSamplingNextU64, ctx: *mut c_void, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [mean, mean_len, lower, lower_len, out, out_len, next_u64, ctx], [mean, lower, out], core::ptr::from_mut(&mut ()), [next_u64, ctx => rng], ricemath_sampling::normal::multivariate_normal(buffer!(const mean, mean_len), buffer!(const lower, lower_len), buffer!(out, out_len), &mut rng))
}
/// Call the core `unit_sphere` function with caller-owned buffers.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint; the callback must return normally.
/// `detail` may be null or valid for one disjoint write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_unit_sphere_f32(out: *mut f32, out_len: usize, next_u64: RmSamplingNextU64, ctx: *mut c_void, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [out, out_len, next_u64, ctx], [out], core::ptr::from_mut(&mut ()), [next_u64, ctx => rng], ricemath_sampling::normal::unit_sphere(buffer!(out, out_len), &mut rng))
}
/// Call the core `unit_ball` function with caller-owned buffers.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint; the callback must return normally.
/// `detail` may be null or valid for one disjoint write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_unit_ball_f32(out: *mut f32, out_len: usize, next_u64: RmSamplingNextU64, ctx: *mut c_void, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [out, out_len, next_u64, ctx], [out], core::ptr::from_mut(&mut ()), [next_u64, ctx => rng], ricemath_sampling::normal::unit_ball(buffer!(out, out_len), &mut rng))
}

/// Call the core `fisher_f` sampler.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint, including scalar outputs.
/// The callback must be callable with `ctx`; `detail` may be null or valid for one write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_fisher_f(d1: f64, d2: f64, out: *mut f64, next_u64: RmSamplingNextU64, ctx: *mut c_void, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [d1, d2, out, next_u64, ctx], [out], out, [next_u64, ctx => rng], ricemath_sampling::gamma::fisher_f(d1, d2, &mut rng))
}
/// Call the core `dirichlet` sampler.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint, including scalar outputs.
/// The callback must be callable with `ctx`; `detail` may be null or valid for one write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_dirichlet(alpha: *const f64, alpha_len: usize, out: *mut f64, out_len: usize, next_u64: RmSamplingNextU64, ctx: *mut c_void, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [alpha, alpha_len, out, out_len, next_u64, ctx], [alpha, out], core::ptr::from_mut(&mut ()), [next_u64, ctx => rng], ricemath_sampling::gamma::dirichlet(buffer!(const alpha, alpha_len), buffer!(out, out_len), &mut rng))
}
/// Call the core `poisson` sampler.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint, including scalar outputs.
/// The callback must be callable with `ctx`; `detail` may be null or valid for one write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_poisson(mean: f64, out: *mut u64, next_u64: RmSamplingNextU64, ctx: *mut c_void, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [mean, out, next_u64, ctx], [out], out, [next_u64, ctx => rng], ricemath_sampling::bernoulli::poisson(mean, &mut rng))
}
/// Call the core `binomial` sampler.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint, including scalar outputs.
/// The callback must be callable with `ctx`; `detail` may be null or valid for one write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_binomial(n: u64, p: f64, out: *mut u64, next_u64: RmSamplingNextU64, ctx: *mut c_void, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [n, p, out, next_u64, ctx], [out], out, [next_u64, ctx => rng], ricemath_sampling::bernoulli::binomial(n, p, &mut rng))
}
/// Call the core `multinomial` sampler.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint, including scalar outputs.
/// The callback must be callable with `ctx`; `detail` may be null or valid for one write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_multinomial(n: u64, weights: *const f64, weights_len: usize, out: *mut u64, out_len: usize, next_u64: RmSamplingNextU64, ctx: *mut c_void, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [n, weights, weights_len, out, out_len, next_u64, ctx], [weights, out], core::ptr::from_mut(&mut ()), [next_u64, ctx => rng], ricemath_sampling::bernoulli::multinomial(n, buffer!(const weights, weights_len), buffer!(out, out_len), &mut rng))
}
/// Call the core `latin_hypercube_centered` sampler.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint, including scalar outputs.
/// The callback must be callable with `ctx`; `detail` may be null or valid for one write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_latin_hypercube_centered(n: usize, out: *mut f64, out_len: usize, perm: *mut u32, perm_len: usize, next_u64: RmSamplingNextU64, ctx: *mut c_void, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [n, out, out_len, perm, perm_len, next_u64, ctx], [out, perm], core::ptr::from_mut(&mut ()), [next_u64, ctx => rng], ricemath_sampling::stratified::latin_hypercube_centered(n, buffer!(out, out_len), buffer!(perm, perm_len), &mut rng))
}
/// Deprecated spelling of `rm_sampling_latin_hypercube_centered`; forwards to the same sampler.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint, including scalar outputs.
/// The callback must be callable with `ctx`; `detail` may be null or valid for one write.
#[deprecated(note = "use rm_sampling_latin_hypercube_centered")]
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_latin_hypercube_centred(n: usize, out: *mut f64, out_len: usize, perm: *mut u32, perm_len: usize, next_u64: RmSamplingNextU64, ctx: *mut c_void, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [n, out, out_len, perm, perm_len, next_u64, ctx], [out, perm], core::ptr::from_mut(&mut ()), [next_u64, ctx => rng], ricemath_sampling::stratified::latin_hypercube_centered(n, buffer!(out, out_len), buffer!(perm, perm_len), &mut rng))
}
/// Call the core `jittered_grid` sampler.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint, including scalar outputs.
/// The callback must be callable with `ctx`; `detail` may be null or valid for one write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_jittered_grid(k: u32, d: usize, out: *mut f64, out_len: usize, next_u64: RmSamplingNextU64, ctx: *mut c_void, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [k, d, out, out_len, next_u64, ctx], [out], core::ptr::from_mut(&mut ()), [next_u64, ctx => rng], ricemath_sampling::stratified::jittered_grid(k, d, buffer!(out, out_len), &mut rng))
}
/// Call the core `reservoir_skip_start` sampler.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint, including scalar outputs.
/// The callback must be callable with `ctx`; `detail` may be null or valid for one write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_reservoir_skip_start(k: u64, out: *mut f64, next_u64: RmSamplingNextU64, ctx: *mut c_void, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [k, out, next_u64, ctx], [out], out, [next_u64, ctx => rng], ricemath_sampling::subset::reservoir_skip_start::<f64, _>(k, &mut rng))
}
/// Call the core `reservoir_skip_next` sampler.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint, including scalar outputs.
/// The callback must be callable with `ctx`; `detail` may be null or valid for one write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_reservoir_skip_next(k: u64, w: *mut f64, out: *mut u64, slot: *mut u64, next_u64: RmSamplingNextU64, ctx: *mut c_void, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [k, w, out, slot, next_u64, ctx], [w, out, slot], out, [next_u64, ctx => rng], { let one = 1; let mut weight = buffer!(read w); let (skip, selected) = ricemath_sampling::subset::reservoir_skip_next(k, &mut weight, &mut rng)?; buffer!(w, one).fill(weight); buffer!(slot, one).fill(selected); Ok(skip) })
}
/// Call the core `fisher_f` sampler.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint, including scalar outputs.
/// The callback must be callable with `ctx`; `detail` may be null or valid for one write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_fisher_f_f32(d1: f32, d2: f32, out: *mut f32, next_u64: RmSamplingNextU64, ctx: *mut c_void, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [d1, d2, out, next_u64, ctx], [out], out, [next_u64, ctx => rng], ricemath_sampling::gamma::fisher_f(d1, d2, &mut rng))
}
/// Call the core `dirichlet` sampler.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint, including scalar outputs.
/// The callback must be callable with `ctx`; `detail` may be null or valid for one write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_dirichlet_f32(alpha: *const f32, alpha_len: usize, out: *mut f32, out_len: usize, next_u64: RmSamplingNextU64, ctx: *mut c_void, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [alpha, alpha_len, out, out_len, next_u64, ctx], [alpha, out], core::ptr::from_mut(&mut ()), [next_u64, ctx => rng], ricemath_sampling::gamma::dirichlet(buffer!(const alpha, alpha_len), buffer!(out, out_len), &mut rng))
}
/// Call the core `poisson` sampler.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint, including scalar outputs.
/// The callback must be callable with `ctx`; `detail` may be null or valid for one write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_poisson_f32(mean: f32, out: *mut u64, next_u64: RmSamplingNextU64, ctx: *mut c_void, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [mean, out, next_u64, ctx], [out], out, [next_u64, ctx => rng], ricemath_sampling::bernoulli::poisson(mean, &mut rng))
}
/// Call the core `binomial` sampler.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint, including scalar outputs.
/// The callback must be callable with `ctx`; `detail` may be null or valid for one write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_binomial_f32(n: u64, p: f32, out: *mut u64, next_u64: RmSamplingNextU64, ctx: *mut c_void, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [n, p, out, next_u64, ctx], [out], out, [next_u64, ctx => rng], ricemath_sampling::bernoulli::binomial(n, p, &mut rng))
}
/// Call the core `multinomial` sampler.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint, including scalar outputs.
/// The callback must be callable with `ctx`; `detail` may be null or valid for one write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_multinomial_f32(n: u64, weights: *const f32, weights_len: usize, out: *mut u64, out_len: usize, next_u64: RmSamplingNextU64, ctx: *mut c_void, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [n, weights, weights_len, out, out_len, next_u64, ctx], [weights, out], core::ptr::from_mut(&mut ()), [next_u64, ctx => rng], ricemath_sampling::bernoulli::multinomial(n, buffer!(const weights, weights_len), buffer!(out, out_len), &mut rng))
}
/// Call the core `latin_hypercube_centered` sampler.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint, including scalar outputs.
/// The callback must be callable with `ctx`; `detail` may be null or valid for one write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_latin_hypercube_centered_f32(n: usize, out: *mut f32, out_len: usize, perm: *mut u32, perm_len: usize, next_u64: RmSamplingNextU64, ctx: *mut c_void, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [n, out, out_len, perm, perm_len, next_u64, ctx], [out, perm], core::ptr::from_mut(&mut ()), [next_u64, ctx => rng], ricemath_sampling::stratified::latin_hypercube_centered_f32(n, buffer!(out, out_len), buffer!(perm, perm_len), &mut rng))
}
/// Deprecated spelling of `rm_sampling_latin_hypercube_centered_f32`; forwards to the same sampler.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint, including scalar outputs.
/// The callback must be callable with `ctx`; `detail` may be null or valid for one write.
#[deprecated(note = "use rm_sampling_latin_hypercube_centered_f32")]
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_latin_hypercube_centred_f32(n: usize, out: *mut f32, out_len: usize, perm: *mut u32, perm_len: usize, next_u64: RmSamplingNextU64, ctx: *mut c_void, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [n, out, out_len, perm, perm_len, next_u64, ctx], [out, perm], core::ptr::from_mut(&mut ()), [next_u64, ctx => rng], ricemath_sampling::stratified::latin_hypercube_centered_f32(n, buffer!(out, out_len), buffer!(perm, perm_len), &mut rng))
}
/// Call the core `jittered_grid` sampler.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint, including scalar outputs.
/// The callback must be callable with `ctx`; `detail` may be null or valid for one write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_jittered_grid_f32(k: u32, d: usize, out: *mut f32, out_len: usize, next_u64: RmSamplingNextU64, ctx: *mut c_void, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [k, d, out, out_len, next_u64, ctx], [out], core::ptr::from_mut(&mut ()), [next_u64, ctx => rng], ricemath_sampling::stratified::jittered_grid(k, d, buffer!(out, out_len), &mut rng))
}
/// Call the core `reservoir_skip_start` sampler.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint, including scalar outputs.
/// The callback must be callable with `ctx`; `detail` may be null or valid for one write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_reservoir_skip_start_f32(k: u64, out: *mut f32, next_u64: RmSamplingNextU64, ctx: *mut c_void, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [k, out, next_u64, ctx], [out], out, [next_u64, ctx => rng], ricemath_sampling::subset::reservoir_skip_start::<f32, _>(k, &mut rng))
}
/// Call the core `reservoir_skip_next` sampler.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint, including scalar outputs.
/// The callback must be callable with `ctx`; `detail` may be null or valid for one write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_reservoir_skip_next_f32(k: u64, w: *mut f32, out: *mut u64, slot: *mut u64, next_u64: RmSamplingNextU64, ctx: *mut c_void, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [k, w, out, slot, next_u64, ctx], [w, out, slot], out, [next_u64, ctx => rng], { let one = 1; let mut weight = buffer!(read w); let (skip, selected) = ricemath_sampling::subset::reservoir_skip_next(k, &mut weight, &mut rng)?; buffer!(w, one).fill(weight); buffer!(slot, one).fill(selected); Ok(skip) })
}
/// Call the core `hypergeometric` sampler.
/// # Safety
/// Buffers must be aligned, valid for their lengths, and disjoint, including scalar outputs.
/// The callback must be callable with `ctx`; `detail` may be null or valid for one write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_sampling_hypergeometric(population: u64, successes: u64, draws: u64, out: *mut u64, next_u64: RmSamplingNextU64, ctx: *mut c_void, detail: *mut RmSamplingErrorDetail) -> i32 {
    boundary!(detail, [population, successes, draws, out, next_u64, ctx], [out], out, [next_u64, ctx => rng], ricemath_sampling::bernoulli::hypergeometric(population, successes, draws, &mut rng))
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::{ffi::CStr, mem::size_of, ptr};
    #[derive(Debug, PartialEq, Eq)]
    struct Words {
        state: u64,
        calls: u64,
    }
    impl RandomSource for Words {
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
        // SAFETY: tests pass an exclusive, aligned Words pointer for the call.
        let words = unsafe { &mut *ctx.cast::<Words>() };
        words.next_u64()
    }
    unsafe extern "C" fn constant(_: *mut c_void) -> u64 {
        1 << 63
    }
    macro_rules! status {
        ($expected:expr, $function:ident($($arg:expr),* $(,)?)) => {{
            // SAFETY: tests supply live aligned outputs and valid callback contexts, or null pointers checked before access.
            let code = unsafe { $function($($arg),*) };
            assert_eq!(code, $expected);
        }};
    }
    macro_rules! replay {
        ($t:ty, $c:ident, $core:expr $(, $arg:expr)*) => {
            for seed in [1, 2, 3] {
                let mut c = Words { state: seed, calls: 0 };
                let mut rust = Words { state: seed, calls: 0 };
                let mut out: $t = -99.0;
                // SAFETY: the callback context and output are exclusive live values.
                let code = unsafe { $c($($arg,)* Some(splitmix), ptr::from_mut(&mut c).cast(), &mut out, ptr::null_mut()) };
                assert_eq!(code, 0);
                let expected: $t = ($core)($($arg,)* &mut rust).expect("valid sample");
                assert_eq!(out.to_bits(), expected.to_bits());
                assert_eq!(c, rust);
            }
        };
    }
    macro_rules! cases {
        ($test:ident, $t:ty, $normal:ident, $tail:ident, $std:ident, $exp:ident, $wei:ident, $gum:ident, $log:ident, $cau:ident, $par:ident, $gam:ident, $beta:ident, $chi:ident, $student:ident, $open:ident, $fine:ident, $overflow:expr) => {
            mod $test {
                use super::*;
                #[test]
                fn replay() {
                    replay!($t, $std, ricemath_sampling::standard_normal);
                    replay!($t, $normal, ricemath_sampling::normal, 0.0, 1.0);
                    replay!($t, $tail, ricemath_sampling::normal_tail, 2.0);
                    replay!($t, $exp, ricemath_sampling::exponential, 1.0);
                    replay!($t, $wei, ricemath_sampling::weibull, 1.5, 2.0);
                    replay!($t, $gum, ricemath_sampling::gumbel, 0.0, 1.0);
                    replay!($t, $log, ricemath_sampling::logistic, 0.0, 1.0);
                    replay!($t, $cau, ricemath_sampling::cauchy, 0.0, 1.0);
                    replay!($t, $par, ricemath_sampling::pareto, 2.0, 1.0);
                    replay!($t, $gam, ricemath_sampling::gamma, 0.4, 1.0);
                    replay!($t, $gam, ricemath_sampling::gamma, 3.5, 2.0);
                    replay!($t, $beta, ricemath_sampling::beta, 2.0, 5.0);
                    replay!($t, $chi, ricemath_sampling::chi_squared, 3.0);
                    replay!($t, $student, ricemath_sampling::student_t, 3.0);
                    replay!($t, $fine, |rng| Ok::<$t, Error>(
                        ricemath_sampling::uniform::uniform_fine(rng)
                    ));
                    let mut out: $t = -99.0;
                    for bits in [0, 1 << 63, u64::MAX] {
                        status!(0, $open(bits, &mut out, ptr::null_mut()));
                        assert_eq!(
                            out.to_bits(),
                            ricemath_sampling::uniform_open::<$t>(bits).to_bits()
                        );
                    }
                }
                #[test]
                fn errors() {
                    let mut out: $t = -99.0;
                    let mut c = Words { state: 1, calls: 0 };
                    let ctx = ptr::from_mut(&mut c).cast();
                    status!(
                        257,
                        $normal(
                            <$t>::NAN,
                            1.0,
                            Some(splitmix),
                            ctx,
                            &mut out,
                            ptr::null_mut()
                        )
                    );
                    status!(
                        513,
                        $wei(1.5, -1.0, Some(splitmix), ctx, &mut out, ptr::null_mut())
                    );
                    status!(
                        257,
                        $chi(0.0, Some(splitmix), ctx, &mut out, ptr::null_mut())
                    );
                    status!(772, $normal(0.0, 1.0, None, ctx, &mut out, ptr::null_mut()));
                    status!(
                        1284,
                        $normal(
                            0.0,
                            1.0,
                            Some(splitmix),
                            ctx,
                            ptr::null_mut(),
                            ptr::null_mut()
                        )
                    );
                    status!(
                        772,
                        $normal(0.0, 1.0, None, ctx, ptr::null_mut(), ptr::null_mut())
                    );
                    status!(516, $open(0, ptr::null_mut(), ptr::null_mut()));
                    assert_eq!(out.to_bits(), (<$t>::from(-99.0_f32)).to_bits());
                    assert_eq!(c.calls, 0);
                    c.state = $overflow;
                    let mut rust = Words {
                        state: $overflow,
                        calls: 0,
                    };
                    status!(
                        2,
                        $par(0.002, 1.0, Some(splitmix), ctx, &mut out, ptr::null_mut())
                    );
                    assert!(matches!(
                        ricemath_sampling::pareto::<$t, _>(0.002, 1.0, &mut rust),
                        Err(Error::NoValue { .. })
                    ));
                    assert_eq!(out.to_bits(), (<$t>::from(-99.0_f32)).to_bits());
                    assert_eq!(c, rust);
                    status!(
                        0,
                        $fine(Some(constant), ptr::null_mut(), &mut out, ptr::null_mut())
                    );
                }
            }
        };
    }
    cases! { replay_f64, f64, rm_sampling_normal, rm_sampling_normal_tail, rm_sampling_standard_normal, rm_sampling_exponential, rm_sampling_weibull, rm_sampling_gumbel, rm_sampling_logistic, rm_sampling_cauchy, rm_sampling_pareto, rm_sampling_gamma, rm_sampling_beta, rm_sampling_chi_squared, rm_sampling_student_t, rm_sampling_uniform_open, rm_sampling_uniform_fine, 13 }
    cases! { replay_f32, f32, rm_sampling_normal_f32, rm_sampling_normal_tail_f32, rm_sampling_standard_normal_f32, rm_sampling_exponential_f32, rm_sampling_weibull_f32, rm_sampling_gumbel_f32, rm_sampling_logistic_f32, rm_sampling_cauchy_f32, rm_sampling_pareto_f32, rm_sampling_gamma_f32, rm_sampling_beta_f32, rm_sampling_chi_squared_f32, rm_sampling_student_t_f32, rm_sampling_uniform_open_f32, rm_sampling_uniform_fine_f32, 1 }
    #[rustfmt::skip]
    macro_rules! integer_float_cases {
        ($test:ident, $t:ty, $ber:ident, $geo:ident, $weighted:ident, $strata:ident, $latin:ident) => {
            mod $test {
                use super::*;
                #[test]
                fn trials() {
                    for seed in [1, 2] {
                        let mut c = Words { state: seed, calls: 0 };
                        let mut r = Words { state: seed, calls: 0 };
                        let ctx = ptr::from_mut(&mut c).cast();
                        let (p, q): ($t, $t) = (0.3, 0.25);
                        let mut b = -9;
                        status!(0, $ber(0.3, Some(splitmix), ctx, &raw mut b, ptr::null_mut()));
                        assert_eq!(b, i32::from(ricemath_sampling::bernoulli(p, &mut r).expect("trial")));
                        assert_eq!(c, r);
                        let mut g = 99;
                        status!(0, $geo(0.25, Some(splitmix), ctx, &raw mut g, ptr::null_mut()));
                        assert_eq!(g, ricemath_sampling::geometric(q, &mut r).expect("geometric"));
                        assert_eq!(c, r);
                    }
                }
                #[test]
                fn weighted() {
                    for seed in [1, 2] {
                        let mut c = Words { state: seed, calls: 0 };
                        let mut r = Words { state: seed, calls: 0 };
                        let ctx = ptr::from_mut(&mut c).cast();
                        let (mut items, mut expected) = ([0; 2], [0; 2]);
                        let (mut keys, mut ek): ([$t; 2], [$t; 2]) = ([0.0; 2], [0.0; 2]);
                        let (mut len, mut el) = (0, 0);
                        for item in 1..=4_u32 {
                            let weight = <$t>::from(u16::try_from(item).expect("small"));
                            status!(0, $weighted(items.as_mut_ptr(), 2, keys.as_mut_ptr(), 2, &raw mut len, u64::from(item), weight, Some(splitmix), ctx, ptr::null_mut()));
                            ricemath_sampling::weighted_reservoir_offer(&mut expected, &mut ek, &mut el, u64::from(item), weight, &mut r).expect("offer");
                            assert_eq!((items, len), (expected, el));
                            assert_eq!(keys.map(<$t>::to_bits), ek.map(<$t>::to_bits));
                            assert_eq!(c, r);
                        }
                        status!(1793, $weighted(items.as_mut_ptr(), 2, keys.as_mut_ptr(), 2, &raw mut len, 8, -1.0, Some(splitmix), ctx, ptr::null_mut()));
                        assert_eq!(len, el);
                        assert_eq!(c, r);
                    }
                }
                #[test]
                fn strata() {
                    for seed in [1, 2] {
                        let mut c = Words { state: seed, calls: 0 };
                        let mut r = Words { state: seed, calls: 0 };
                        let ctx = ptr::from_mut(&mut c).cast();
                        let (mut out, mut eo): ([$t; 8], [$t; 8]) = ([0.0; 8], [0.0; 8]);
                        status!(0, $strata(out.as_mut_ptr(), 8, Some(splitmix), ctx, ptr::null_mut()));
                        ricemath_sampling::stratified(&mut eo, &mut r).expect("strata");
                        assert_eq!(out.map(<$t>::to_bits), eo.map(<$t>::to_bits));
                        assert_eq!(c, r);
                        let (mut out, mut eo): ([$t; 12], [$t; 12]) = ([0.0; 12], [0.0; 12]);
                        let (mut perm, mut ep) = ([0; 4], [0; 4]);
                        status!(0, $latin(4, out.as_mut_ptr(), 12, perm.as_mut_ptr(), 4, Some(splitmix), ctx, ptr::null_mut()));
                        ricemath_sampling::latin_hypercube(4, &mut eo, &mut ep, &mut r).expect("latin");
                        assert_eq!(out.map(<$t>::to_bits), eo.map(<$t>::to_bits));
                        assert_eq!(perm, ep);
                        assert_eq!(c, r);
                    }
                }
            }
        };
    }
    integer_float_cases!(
        integer_f64,
        f64,
        rm_sampling_bernoulli,
        rm_sampling_geometric,
        rm_sampling_weighted_reservoir_offer,
        rm_sampling_stratified,
        rm_sampling_latin_hypercube
    );
    integer_float_cases!(
        integer_f32,
        f32,
        rm_sampling_bernoulli_f32,
        rm_sampling_geometric_f32,
        rm_sampling_weighted_reservoir_offer_f32,
        rm_sampling_stratified_f32,
        rm_sampling_latin_hypercube_f32
    );
    #[test]
    #[rustfmt::skip]
    fn integer_replay() {
        for seed in [1, 2] {
            let mut c = Words { state: seed, calls: 0 };
            let mut r = Words { state: seed, calls: 0 };
            let ctx = ptr::from_mut(&mut c).cast();
            let mut b = -9;
            status!(0, rm_sampling_bernoulli_ratio(1, 3, Some(splitmix), ctx, &raw mut b, ptr::null_mut()));
            assert_eq!(b, i32::from(ricemath_sampling::bernoulli_ratio(1, 3, &mut r).expect("ratio")));
            assert_eq!(c, r);
            let mut out = 99;
            status!(0, rm_sampling_uniform_below(10, Some(splitmix), ctx, &raw mut out, ptr::null_mut()));
            assert_eq!(out, ricemath_sampling::uniform_below(10, &mut r).expect("below"));
            assert_eq!(c, r);
            let mut items = core::array::from_fn::<_, 10, _>(|i| u64::try_from(i).expect("small"));
            let mut expected = items;
            status!(0, rm_sampling_shuffle_u64(items.as_mut_ptr(), 10, Some(splitmix), ctx, ptr::null_mut()));
            ricemath_sampling::shuffle(&mut expected, &mut r).expect("shuffle");
            assert_eq!(items, expected);
            assert_eq!(c, r);
            let (mut chosen, mut ec) = ([0; 3], [0; 3]);
            status!(0, rm_sampling_choose_sorted(10, chosen.as_mut_ptr(), 3, Some(splitmix), ctx, ptr::null_mut()));
            ricemath_sampling::choose_sorted(10, &mut ec, &mut r).expect("subset");
            assert_eq!(chosen, ec);
            assert_eq!(c, r);
        }
    }
    #[test]
    #[rustfmt::skip]
    fn reservoir_and_alias_replay() {
        for seed in [1, 2] {
            let mut c = Words { state: seed, calls: 0 };
            let mut r = Words { state: seed, calls: 0 };
            let ctx = ptr::from_mut(&mut c).cast();
            let (mut items, mut expected, mut seen, mut es) = ([0; 4], [0; 4], 0, 0);
            for item in 0..20 {
                status!(0, rm_sampling_reservoir_offer(items.as_mut_ptr(), 4, &raw mut seen, item, Some(splitmix), ctx, ptr::null_mut()));
                ricemath_sampling::reservoir_offer(&mut expected, &mut es, item, &mut r).expect("reservoir");
                assert_eq!((items, seen), (expected, es));
                assert_eq!(c, r);
            }
            let (mut t, mut a, mut w, mut total) = ([0; 4], [0; 4], [0; 4], 0);
            let (mut et, mut ea, mut ew) = ([0; 4], [0; 4], [0; 4]);
            status!(0, rm_sampling_alias_build([1,2,3,4].as_ptr(), 4, t.as_mut_ptr(), 4, a.as_mut_ptr(), 4, w.as_mut_ptr(), 4, &raw mut total, ptr::null_mut()));
            let sum = ricemath_sampling::alias_build(&[1,2,3,4], &mut et, &mut ea, &mut ew).expect("table");
            assert_eq!((t, a, w, total), (et, ea, ew, sum));
            let mut index = 99;
            status!(0, rm_sampling_alias_sample(t.as_ptr(), 4, a.as_ptr(), 4, total, Some(splitmix), ctx, &raw mut index, ptr::null_mut()));
            assert_eq!(index, ricemath_sampling::alias_sample(&et, &ea, sum, &mut r).expect("index"));
            assert_eq!(c, r);
        }
    }
    #[test]
    #[rustfmt::skip]
    fn integer_errors_and_details() {
        let mut c = Words { state: 1, calls: 0 };
        let ctx = ptr::from_mut(&mut c).cast();
        let (mut out, mut t, mut a, mut w) = (99, [0; 4], [0; 4], [0; 4]);
        let mut d = junk();
        for details in [&raw mut d, ptr::null_mut()] {
            status!(257, rm_sampling_uniform_below(0, Some(splitmix), ctx, &raw mut out, details));
            if !details.is_null() { check(&d, 257, "n", "must be at least 1"); }
            d = junk();
            status!(1793, rm_sampling_alias_build([1,2,3,4].as_ptr(), 4, t.as_mut_ptr(), 4, a.as_mut_ptr(), 4, w.as_mut_ptr(), 3, &raw mut out, details));
            if !details.is_null() { check(&d, 1793, "work", "length must equal the number of weights"); }
            let mut index = 99;
            d = junk();
            status!(260, rm_sampling_alias_sample(ptr::null(), 4, a.as_ptr(), 4, 10, Some(splitmix), ctx, &raw mut index, details));
            if !details.is_null() { check(&d, 260, "threshold", "the pointer is null"); }
            assert_eq!(index, 99);
        }
        assert_eq!(out, 99);
        d = junk();
        status!(0, rm_sampling_alias_build([1,2,3,4].as_ptr(), 4, t.as_mut_ptr(), 4, a.as_mut_ptr(), 4, w.as_mut_ptr(), 4, &raw mut out, &raw mut d));
        check(&d, 0, "", "");
        status!(513, rm_sampling_choose_sorted(3, t.as_mut_ptr(), 4, Some(splitmix), ctx, ptr::null_mut()));
        let mut b = -9;
        status!(513, rm_sampling_bernoulli_ratio(1, 0, Some(splitmix), ctx, &raw mut b, ptr::null_mut()));
        assert_eq!(b, -9);
        assert_eq!(c.calls, 0);
    }
    #[test]
    #[rustfmt::skip]
    fn integer_nulls() {
        let mut c = Words { state: 1, calls: 0 };
        let ctx = ptr::from_mut(&mut c).cast();
        let (mut out, mut t, mut a, mut w) = (99, [0; 4], [0; 4], [0; 4]);
        for position in [1, 3, 5, 7, 9] {
            status!(4 + 256 * position, rm_sampling_alias_build(if position == 1 { ptr::null() } else { [1,2,3,4].as_ptr() }, 4, if position == 3 { ptr::null_mut() } else { t.as_mut_ptr() }, 4, if position == 5 { ptr::null_mut() } else { a.as_mut_ptr() }, 4, if position == 7 { ptr::null_mut() } else { w.as_mut_ptr() }, 4, if position == 9 { ptr::null_mut() } else { &raw mut out }, ptr::null_mut()));
        }
        let mut points = [0.0; 12];
        for position in [2, 4, 6] {
            status!(4 + 256 * position, rm_sampling_latin_hypercube(4, if position == 2 { ptr::null_mut() } else { points.as_mut_ptr() }, 12, if position == 4 { ptr::null_mut() } else { a.as_mut_ptr() }, 4, if position == 6 { None } else { Some(splitmix) }, ctx, ptr::null_mut()));
            status!(4 + 256 * position, rm_sampling_latin_hypercube_f32(4, if position == 2 { ptr::null_mut() } else { [0.0_f32; 12].as_mut_ptr() }, 12, if position == 4 { ptr::null_mut() } else { a.as_mut_ptr() }, 4, if position == 6 { None } else { Some(splitmix) }, ctx, ptr::null_mut()));
        }
        assert_eq!(c.calls, 0);
    }
    #[test]
    #[rustfmt::skip]
    fn integer_callback_null_precedence() {
        let mut c = Words { state: 1, calls: 0 };
        let ctx = ptr::from_mut(&mut c).cast();
        let (mut out, mut t, mut a, mut w) = (99, [0; 4], [0; 4], [0; 4]);
        status!(516, rm_sampling_uniform_below(10, None, ctx, &raw mut out, ptr::null_mut()));
        status!(516, rm_sampling_uniform_below(10, None, ctx, ptr::null_mut(), ptr::null_mut()));
        status!(1540, rm_sampling_alias_sample(t.as_ptr(), 4, a.as_ptr(), 4, 10, None, ctx, ptr::null_mut(), ptr::null_mut()));
        status!(516, rm_sampling_latin_hypercube(0, ptr::null_mut(), 0, a.as_mut_ptr(), 0, Some(splitmix), ctx, ptr::null_mut()));
        status!(260, rm_sampling_alias_build(ptr::null(), 0, t.as_mut_ptr(), 0, a.as_mut_ptr(), 0, w.as_mut_ptr(), 0, &raw mut out, ptr::null_mut()));
        assert_eq!(c.calls, 0);
    }
    #[cfg(feature = "std")]
    #[test]
    fn panic_preserves_output() {
        let mut out = 17_u64;
        // SAFETY: out is an aligned, writable local value.
        let result = unsafe {
            sample(ptr::from_mut(&mut out), &["out"], || {
                panic!("boundary test")
            })
        };
        let mut detail = RmSamplingErrorDetail {
            code: -1,
            ..Fault {
                code: 0,
                field: "",
                reason: "",
            }
            .detail()
        };
        // SAFETY: detail is an aligned, writable local value.
        let code = unsafe { finish(result, &raw mut detail) };
        assert_eq!(text(&detail.reason), "the library had an internal error");
        assert_eq!(detail.code, 5);
        assert_eq!(code, RM_SAMPLING_PANIC);
        assert_eq!(out, 17);
    }
    fn text(bytes: &[c_char]) -> String {
        let raw: Vec<u8> = bytes
            .iter()
            .take_while(|&&c| c != 0)
            .map(|&c| c.to_ne_bytes()[0])
            .collect();
        String::from_utf8(raw).expect("utf8")
    }
    fn junk() -> RmSamplingErrorDetail {
        RmSamplingErrorDetail {
            code: -7,
            set: 99,
            expected: 5,
            found: 6,
            index: 7,
            expected_value: 1.5,
            found_value: 2.5,
            field: [0x41; 32],
            reason: [0x42; 128],
        }
    }
    fn check(d: &RmSamplingErrorDetail, code: i32, field: &str, reason: &str) {
        assert_eq!(d.code, code);
        assert_eq!(d.set, 0);
        assert_eq!((d.expected, d.found, d.index), (0, 0, 0));
        assert_eq!((d.expected_value, d.found_value), (0.0, 0.0));
        assert_eq!(text(&d.field), field);
        assert_eq!(text(&d.reason), reason);
        let f = field.len();
        let r = reason.len();
        assert!(d.field.iter().skip(f).all(|&c| c == 0));
        assert!(d.reason.iter().skip(r).all(|&c| c == 0));
    }
    macro_rules! detail_cases {
        ($test:ident, $t:ty, $normal:ident, $wei:ident, $par:ident, $open:ident, $seed:expr) => {
            #[test]
            fn $test() {
                let mut c = Words { state: 1, calls: 0 };
                let ctx: *mut c_void = ptr::from_mut(&mut c).cast();
                let mut out: $t = -99.0;
                let marker = out.to_bits();
                let mut d = junk();
                status!(
                    257,
                    $normal(<$t>::NAN, 1.0, Some(splitmix), ctx, &mut out, &mut d)
                );
                check(&d, 257, "mean", "must be finite");
                d = junk();
                status!(513, $wei(1.5, -1.0, Some(splitmix), ctx, &mut out, &mut d));
                check(&d, 513, "scale", "must be finite and positive");
                d = junk();
                status!(772, $normal(0.0, 1.0, None, ctx, &mut out, &mut d));
                check(&d, 772, "next_u64", "the pointer is null");
                d = junk();
                status!(
                    1284,
                    $normal(0.0, 1.0, Some(splitmix), ctx, ptr::null_mut(), &mut d)
                );
                check(&d, 1284, "out", "the pointer is null");
                d = junk();
                status!(516, $open(0, ptr::null_mut(), &mut d));
                check(&d, 516, "out", "the pointer is null");
                assert_eq!(c.calls, 0);
                let mut c2 = Words {
                    state: $seed,
                    calls: 0,
                };
                let ctx2: *mut c_void = ptr::from_mut(&mut c2).cast();
                d = junk();
                status!(2, $par(0.002, 1.0, Some(splitmix), ctx2, &mut out, &mut d));
                check(&d, 2, "", "inversion result is not finite");
                // Null detail: same code, no output write.
                status!(
                    257,
                    $normal(
                        <$t>::NAN,
                        1.0,
                        Some(splitmix),
                        ctx,
                        &mut out,
                        ptr::null_mut()
                    )
                );
                status!(772, $normal(0.0, 1.0, None, ctx, &mut out, ptr::null_mut()));
                assert_eq!(out.to_bits(), marker);
                // Success clears the struct.
                d = junk();
                status!(0, $normal(0.0, 1.0, Some(splitmix), ctx, &mut out, &mut d));
                check(&d, 0, "", "");
            }
        };
    }
    detail_cases! { detail_f64, f64, rm_sampling_normal, rm_sampling_weibull, rm_sampling_pareto, rm_sampling_uniform_open, 13 }
    detail_cases! { detail_f32, f32, rm_sampling_normal_f32, rm_sampling_weibull_f32, rm_sampling_pareto_f32, rm_sampling_uniform_open_f32, 1 }
    #[test]
    fn detail_layout() {
        use core::mem::offset_of;
        assert_eq!(size_of::<RmSamplingErrorDetail>(), 208);
        assert_eq!(offset_of!(RmSamplingErrorDetail, code), 0);
        assert_eq!(offset_of!(RmSamplingErrorDetail, set), 4);
        assert_eq!(offset_of!(RmSamplingErrorDetail, expected), 8);
        assert_eq!(offset_of!(RmSamplingErrorDetail, found), 16);
        assert_eq!(offset_of!(RmSamplingErrorDetail, index), 24);
        assert_eq!(offset_of!(RmSamplingErrorDetail, expected_value), 32);
        assert_eq!(offset_of!(RmSamplingErrorDetail, found_value), 40);
        assert_eq!(offset_of!(RmSamplingErrorDetail, field), 48);
        assert_eq!(offset_of!(RmSamplingErrorDetail, reason), 80);
    }
    #[test]
    fn fault_of_cases() {
        let e = Error::InvalidInput {
            name: "scale",
            reason: "must be finite and positive",
        };
        check(
            &fault_of(&e, &["shape", "scale"]).detail(),
            513,
            "scale",
            "must be finite and positive",
        );
        check(
            &fault_of(&e, &["rate"]).detail(),
            1,
            "scale",
            "must be finite and positive",
        );
        let v = Error::NoValue {
            reason: "inversion result is not finite",
        };
        check(
            &fault_of(&v, &[]).detail(),
            2,
            "",
            "inversion result is not finite",
        );
        let n = Error::NoConvergence {
            reason: "uniform_below: every word was rejected",
        };
        check(
            &fault_of(&n, &[]).detail(),
            3,
            "",
            "uniform_below: every word was rejected",
        );
    }
    #[test]
    fn text_copy_cuts() {
        for (len, want) in [(31, 31), (32, 31), (40, 31)] {
            let t = "a".repeat(len);
            let mut buf = [0; 32];
            copy_text(&t, &mut buf);
            assert_eq!(text(&buf).len(), want);
            assert_eq!(buf.last(), Some(&0));
        }
        let t = format!("{}\u{e9}{}", "a".repeat(30), "b");
        let mut buf = [0; 32];
        copy_text(&t, &mut buf);
        assert_eq!(text(&buf).len(), 30);
        assert_eq!(buf.last(), Some(&0));
    }
    #[test]
    fn threads_have_own_details() {
        std::thread::scope(|scope| {
            for k in 0..4_u64 {
                scope.spawn(move || {
                    let mut c = Words { state: k, calls: 0 };
                    let ctx: *mut c_void = ptr::from_mut(&mut c).cast();
                    let mut out = 0.0_f64;
                    let mut d = junk();
                    if k % 2 == 0 {
                        status!(
                            257,
                            rm_sampling_normal(
                                f64::NAN,
                                1.0,
                                Some(splitmix),
                                ctx,
                                &raw mut out,
                                &raw mut d
                            )
                        );
                        check(&d, 257, "mean", "must be finite");
                    } else {
                        status!(
                            513,
                            rm_sampling_weibull(
                                1.5,
                                -1.0,
                                Some(splitmix),
                                ctx,
                                &raw mut out,
                                &raw mut d
                            )
                        );
                        check(&d, 513, "scale", "must be finite and positive");
                    }
                });
            }
        });
    }
    #[test]
    fn codes_and_metadata() {
        let error = Error::InvalidInput {
            name: "scale",
            reason: "test",
        };
        assert_eq!(error_code(&error, &["shape", "scale"]), 513);
        assert_eq!(error_code(&error, &["unknown"]), 1);
        assert_eq!(error_code(&Error::NoConvergence { reason: "test" }, &[]), 3);
        assert_eq!(rm_sampling_error_kind(1284), 4);
        for (code, name) in (0..7)
            .zip([
                "ok",
                "invalid_input",
                "no_value",
                "no_convergence",
                "null_pointer",
                "panic",
                "unknown_error",
            ])
            .chain([(99, "unknown")])
        {
            // SAFETY: the export returns a static NUL-terminated string.
            let text = unsafe { CStr::from_ptr(rm_sampling_error_kind_name(code)) };
            assert_eq!(text.to_str(), Ok(name));
        }
        // SAFETY: version returns a static NUL-terminated string.
        let version = unsafe { CStr::from_ptr(rm_sampling_version()) };
        assert_eq!(version.to_str(), Ok(ricemath_sampling::VERSION));
        assert_eq!(
            RM_SAMPLING_BELOW_ROUND_LIMIT,
            ricemath_sampling::BELOW_ROUND_LIMIT
        );
        assert_eq!(size_of::<RmSamplingNextU64>(), size_of::<usize>());
    }
}

#[rustfmt::skip]
mod number_forms;
pub use number_forms::*;
