//! The float trait of the crate: the operations that the samplers need, for `f32` and `f64`.
//!
//! Design point G2 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic goes through the crate `libm`, so
//! a sampler gives the same bits on every platform.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the samplers accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
pub trait Float:
    Copy
    + Debug
    + Display
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// 2.
    const TWO: Self;
    /// 1/2.
    const HALF: Self;
    /// The circle constant pi.
    const PI: Self;
    /// A quiet NaN.
    const NAN: Self;
    /// Positive infinity.
    const INFINITY: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The largest finite value.
    const MAX: Self;
    /// The smallest positive normal value (`2^(MIN_EXP - 1)`).
    const MIN_POSITIVE: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;
    /// The exponent of [`Float::MIN_POSITIVE`] plus 1 (`-125` or `-1021`).
    const MIN_EXP: i32;

    /// The value nearest to `v`.
    #[must_use]
    fn from_f64(v: f64) -> Self;
    /// The value as `f64` (exact).
    fn to_f64(self) -> f64;
    /// The value nearest to the integer `n` (exact for `f64`; exact for `f32` up to `2^24`).
    #[must_use]
    fn from_u32(n: u32) -> Self;
    /// The absolute value (libm).
    #[must_use]
    fn abs(self) -> Self;
    /// The smaller of two values (`other` when `self` is NaN).
    #[must_use]
    fn min(self, other: Self) -> Self;
    /// The larger of two values (`other` when `self` is NaN).
    #[must_use]
    fn max(self, other: Self) -> Self;
    /// The largest integer value not above `self` (libm).
    #[must_use]
    fn floor(self) -> Self;
    /// The square root (libm).
    #[must_use]
    fn sqrt(self) -> Self;
    /// `e` raised to the power `self` (libm).
    #[must_use]
    fn exp(self) -> Self;
    /// `exp(self) - 1`, accurate also for small `self` (libm).
    #[must_use]
    fn exp_m1(self) -> Self;
    /// The natural logarithm (libm).
    #[must_use]
    fn ln(self) -> Self;
    /// `ln(1 + self)`, accurate also for small `self` (libm).
    #[must_use]
    fn ln_1p(self) -> Self;
    /// The sine (libm).
    #[must_use]
    fn sin(self) -> Self;
    /// The cosine (libm).
    #[must_use]
    fn cos(self) -> Self;
    /// The tangent (libm).
    #[must_use]
    fn tan(self) -> Self;
    /// `self` raised to the power `y` (libm `pow`).
    #[must_use]
    fn powf(self, y: Self) -> Self;
    /// `self * 2^n`, exact while the result is a normal value (libm `scalbn`).
    #[must_use]
    fn scale_pow2(self, n: i32) -> Self;
    /// The significand and the exponent of a finite value: `|self| = sig * 2^exp` exactly,
    /// with `sig < 2^MANTISSA_DIGITS` (a normal value has `sig >= 2^(MANTISSA_DIGITS - 1)`).
    /// `(0, 0)` for 0. NaN and infinity give `(0, 0)` too: check them first.
    fn decompose(self) -> (u64, i32);
    /// The largest integer not above `self`, when it is in `[0, 2^64)`; else `None` (also for
    /// NaN).
    fn floor_to_u64(self) -> Option<u64>;
    /// True for NaN.
    fn is_nan(self) -> bool;
    /// True when the value is neither infinite nor NaN.
    fn is_finite(self) -> bool;
}

// Round an unsigned significand to nearest, with ties going to the even integer.
// The caller supplies a shift in 29..=53, so the result fits in 25 bits.
fn rounded_significand(sig: u64, shift: u32) -> u32 {
    let retained = sig >> shift;
    let discarded = sig & ((1_u64 << shift) - 1);
    let halfway = 1_u64 << (shift - 1);
    let increment = discarded > halfway || (discarded == halfway && retained & 1 != 0);
    u32::try_from(retained + u64::from(increment)).unwrap_or(0)
}

fn f32_from_f64(v: f64) -> f32 {
    let bits = v.to_bits();
    let sign = u32::try_from(bits >> 32).unwrap_or(0) & (1_u32 << 31);
    let exponent = (bits >> 52) & 0x7ff;
    let fraction = bits & ((1_u64 << 52) - 1);
    let magnitude = match exponent {
        0x7ff => {
            let payload = u32::try_from(fraction >> 29).unwrap_or(0);
            // Conversion quiets NaNs and keeps the high payload bits and sign.
            0x7f80_0000 | payload | if fraction == 0 { 0 } else { 1 << 22 }
        }
        1151.. => 0x7f80_0000,
        897..=1150 => {
            let field = u32::try_from(exponent - 897).unwrap_or(0) << 23;
            // A rounding carry advances the exponent, including overflow to infinity.
            field + rounded_significand(fraction | (1_u64 << 52), 29)
        }
        873..=896 => {
            // Round directly to the subnormal grid to avoid double rounding.
            let shift = u32::try_from(926 - exponent).unwrap_or(0);
            rounded_significand(fraction | (1_u64 << 52), shift)
        }
        _ => 0,
    };
    f32::from_bits(sign | magnitude)
}

fn f32_to_f64(v: f32) -> f64 {
    f64::from(v)
}

fn f32_from_u32(n: u32) -> f32 {
    f32_from_f64(f64::from(n))
}

fn f64_from_f64(v: f64) -> f64 {
    v
}

fn f64_to_f64(v: f64) -> f64 {
    v
}

fn f64_from_u32(n: u32) -> f64 {
    f64::from(n)
}

/// `(sig, exp)` from the IEEE 754 fields: `word` without the sign bit, `m` significand bits
/// (the hidden bit excluded), `bias` the exponent bias plus `m`.
fn split(word: u64, m: u32, bias: i32) -> (u64, i32) {
    let field = i32::try_from(word >> m).unwrap_or(0);
    let frac = word & ((1_u64 << m) - 1);
    if field == 0 {
        if frac == 0 { (0, 0) } else { (frac, 1 - bias) }
    } else {
        (frac | (1_u64 << m), field - bias)
    }
}

fn f64_decompose(v: f64) -> (u64, i32) {
    if !v.is_finite() {
        return (0, 0);
    }
    split(v.to_bits() & !(1_u64 << 63), 52, 1075)
}

fn f32_decompose(v: f32) -> (u64, i32) {
    if !v.is_finite() {
        return (0, 0);
    }
    split(u64::from(v.to_bits() & !(1_u32 << 31)), 23, 150)
}

fn f64_floor_to_u64(v: f64) -> Option<u64> {
    // 2^64 (exact): the bits of the binary64 value.
    const TWO_POW_64: f64 = f64::from_bits(0x43F0_0000_0000_0000);
    let f = libm::floor(v);
    if (0.0..TWO_POW_64).contains(&f) {
        let (sig, exp) = f64_decompose(f);
        // The range check bounds the integer to 64 bits. Decomposition is exact;
        // negative exponents only remove zero fraction bits after floor.
        if exp >= 0 {
            sig.checked_shl(u32::try_from(exp).ok()?)
        } else {
            sig.checked_shr(exp.unsigned_abs())
        }
    } else {
        None
    }
}

fn f32_floor_to_u64(v: f32) -> Option<u64> {
    f64_floor_to_u64(f64::from(v))
}

macro_rules! impl_float {
    ($t:ident, $from:ident, $to:ident, $from_u32:ident, $decompose:ident, $floor_u64:ident,
     $abs:path, $floor:path, $sqrt:path, $exp:path, $expm1:path, $ln:path, $ln1p:path,
     $sin:path, $cos:path, $tan:path, $pow:path, $scalbn:path) => {
        impl Float for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const TWO: Self = 2.0;
            const HALF: Self = 0.5;
            const PI: Self = core::$t::consts::PI;
            const NAN: Self = $t::NAN;
            const INFINITY: Self = $t::INFINITY;
            const EPSILON: Self = $t::EPSILON;
            const MAX: Self = $t::MAX;
            const MIN_POSITIVE: Self = $t::MIN_POSITIVE;
            const MANTISSA_DIGITS: u32 = $t::MANTISSA_DIGITS;
            const MIN_EXP: i32 = $t::MIN_EXP;

            #[inline]
            fn from_f64(v: f64) -> Self {
                $from(v)
            }
            #[inline]
            fn to_f64(self) -> f64 {
                $to(self)
            }
            #[inline]
            fn from_u32(n: u32) -> Self {
                $from_u32(n)
            }
            #[inline]
            fn abs(self) -> Self {
                $abs(self)
            }
            #[inline]
            fn min(self, other: Self) -> Self {
                if self < other { self } else { other }
            }
            #[inline]
            fn max(self, other: Self) -> Self {
                if self > other { self } else { other }
            }
            #[inline]
            fn floor(self) -> Self {
                $floor(self)
            }
            #[inline]
            fn sqrt(self) -> Self {
                $sqrt(self)
            }
            #[inline]
            fn exp(self) -> Self {
                $exp(self)
            }
            #[inline]
            fn exp_m1(self) -> Self {
                $expm1(self)
            }
            #[inline]
            fn ln(self) -> Self {
                $ln(self)
            }
            #[inline]
            fn ln_1p(self) -> Self {
                $ln1p(self)
            }
            #[inline]
            fn sin(self) -> Self {
                $sin(self)
            }
            #[inline]
            fn cos(self) -> Self {
                $cos(self)
            }
            #[inline]
            fn tan(self) -> Self {
                $tan(self)
            }
            #[inline]
            fn powf(self, y: Self) -> Self {
                $pow(self, y)
            }
            #[inline]
            fn scale_pow2(self, n: i32) -> Self {
                $scalbn(self, n)
            }
            #[inline]
            fn decompose(self) -> (u64, i32) {
                $decompose(self)
            }
            #[inline]
            fn floor_to_u64(self) -> Option<u64> {
                $floor_u64(self)
            }
            #[inline]
            fn is_nan(self) -> bool {
                $t::is_nan(self)
            }
            #[inline]
            fn is_finite(self) -> bool {
                $t::is_finite(self)
            }
        }
    };
}

impl_float!(
    f32,
    f32_from_f64,
    f32_to_f64,
    f32_from_u32,
    f32_decompose,
    f32_floor_to_u64,
    libm::fabsf,
    libm::floorf,
    libm::sqrtf,
    libm::expf,
    libm::expm1f,
    libm::logf,
    libm::log1pf,
    libm::sinf,
    libm::cosf,
    libm::tanf,
    libm::powf,
    libm::scalbnf
);
impl_float!(
    f64,
    f64_from_f64,
    f64_to_f64,
    f64_from_u32,
    f64_decompose,
    f64_floor_to_u64,
    libm::fabs,
    libm::floor,
    libm::sqrt,
    libm::exp,
    libm::expm1,
    libm::log,
    libm::log1p,
    libm::sin,
    libm::cos,
    libm::tan,
    libm::pow,
    libm::scalbn
);

#[cfg(test)]
mod tests {
    use super::Float;

    fn same<T: Float>(a: T, b: f64) -> bool {
        a.to_f64().to_bits() == b.to_bits()
    }

    #[test]
    fn libm_functions_are_used() {
        assert!(same(Float::sqrt(4.0_f64), 2.0));
        assert!(same(Float::sqrt(9.0_f32), 3.0));
        assert!(same(Float::ln(1.0_f64), 0.0));
        assert!(same(Float::exp(0.0_f32), 1.0));
        assert!(same(Float::exp_m1(0.0_f64), 0.0));
        assert!(same(Float::ln_1p(0.0_f64), 0.0));
        assert!(same(Float::sin(0.0_f64), 0.0));
        assert!(same(Float::cos(0.0_f32), 1.0));
        assert!(same(Float::tan(0.0_f64), 0.0));
        assert!(same(Float::powf(4.0_f64, 0.5), 2.0));
        assert!(same(Float::floor(-1.5_f64), -2.0));
        assert!(same(Float::abs(-0.0_f64), 0.0));
        assert!(same(Float::abs(-2.5_f32), 2.5));
        assert!(same(Float::scale_pow2(1.0_f64, -1022), f64::MIN_POSITIVE));
        assert!(same(Float::scale_pow2(3.0_f32, -2), 0.75));
    }

    #[test]
    fn decompose_and_floor() {
        assert_eq!(Float::decompose(1.0_f64), (1_u64 << 52, -52));
        assert_eq!(Float::decompose(-0.75_f32), (3_u64 << 22, -24));
        assert_eq!(Float::decompose(0.0_f64), (0, 0));
        assert_eq!(Float::decompose(f64::INFINITY), (0, 0));
        assert_eq!(Float::decompose(f64::from_bits(1)), (1, -1074));
        assert_eq!(Float::decompose(f32::from_bits(1)), (1, -149));
        assert_eq!(Float::floor_to_u64(2.75_f64), Some(2));
        assert_eq!(Float::floor_to_u64(0.5_f32), Some(0));
        assert_eq!(Float::floor_to_u64(-0.5_f64), None);
        assert_eq!(Float::floor_to_u64(f64::NAN), None);
        assert_eq!(Float::floor_to_u64(1.9e19_f64), None);
        assert_eq!(
            Float::floor_to_u64(1.8e19_f64),
            Some(18_000_000_000_000_000_000)
        );
    }

    #[test]
    fn conversion_rounds_at_normal_subnormal_and_overflow_boundaries() {
        // Given both signs and each binary32 exponent, when converting exact values
        // and halfway neighbors, then ties go to even and signed zero is preserved.
        for exponent in 0_u32..255 {
            for fraction in [0, 1, 2, (1 << 23) - 2, (1 << 23) - 1] {
                let bits = (exponent << 23) | fraction;
                let lower = f64::from(f32::from_bits(bits));
                let upper = if bits == 0x7f7f_ffff {
                    Float::scale_pow2(1.0_f64, 128)
                } else {
                    f64::from(f32::from_bits(bits + 1))
                };
                let midpoint = lower + (upper - lower) * 0.5;
                let tie = bits + (bits & 1);
                for sign in [0, 1_u32 << 31] {
                    let signed = |value: f64| if sign == 0 { value } else { -value };
                    assert_eq!(
                        <f32 as Float>::from_f64(signed(lower)).to_bits(),
                        bits | sign
                    );
                    for (value, expected) in [
                        (f64::from_bits(midpoint.to_bits() - 1), bits),
                        (midpoint, tie),
                        (f64::from_bits(midpoint.to_bits() + 1), bits + 1),
                    ] {
                        assert_eq!(
                            <f32 as Float>::from_f64(signed(value)).to_bits(),
                            expected | sign
                        );
                    }
                }
            }
        }
        for value in [f64::MIN_POSITIVE, f64::from_bits(1), 0.0] {
            assert_eq!(<f32 as Float>::from_f64(value).to_bits(), 0);
            assert_eq!(<f32 as Float>::from_f64(-value).to_bits(), 1 << 31);
        }
        for sign in [0, 1_u64 << 63] {
            for payload in [0, 1, 1 << 51, (1 << 52) - 1] {
                let value = f64::from_bits(sign | (0x7ff << 52) | payload);
                let converted = <f32 as Float>::from_f64(value);
                if payload == 0 {
                    assert!(!converted.is_finite() && !converted.is_nan());
                } else {
                    assert!(converted.is_nan());
                    assert_ne!(converted.to_bits() & (1 << 22), 0);
                }
                assert_eq!(u64::from(converted.to_bits() >> 31), sign >> 63);
            }
        }
    }

    #[test]
    fn floor_conversion_preserves_range_and_exact_integers() {
        // Given integer boundaries, when flooring, then the result is exact inside
        // [0, 2^64), and invalid values are rejected.
        for exponent in 0..64 {
            let integer = 1_u64 << exponent;
            let value = Float::scale_pow2(1.0_f64, exponent);
            assert_eq!(Float::floor_to_u64(value), Some(integer));
            let below = f64::from_bits(value.to_bits() - 1);
            let gap = if exponent <= 53 {
                1
            } else {
                1 << (exponent - 53)
            };
            assert_eq!(Float::floor_to_u64(below), Some(integer - gap));
        }
        assert_eq!(Float::floor_to_u64(-0.0_f64), Some(0));
        for value in [
            -f64::from_bits(1),
            -1.0,
            Float::scale_pow2(1.0_f64, 64),
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NAN,
        ] {
            assert_eq!(Float::floor_to_u64(value), None);
        }
    }

    #[test]
    fn conversions_constants_and_flags() {
        assert!(same(<f32 as Float>::from_f64(0.5), 0.5));
        assert!(same(<f64 as Float>::from_u32(7), 7.0));
        assert!(same(<f32 as Float>::from_u32(16_777_216), 16_777_216.0));
        assert!(same(Float::to_f64(0.25_f32), 0.25));
        assert!(Float::is_nan(f64::NAN));
        assert!(Float::is_nan(<f32 as Float>::NAN));
        assert!(!Float::is_finite(<f32 as Float>::INFINITY));
        assert!(Float::is_finite(<f64 as Float>::MAX));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
        assert_eq!(<f64 as Float>::MIN_EXP, -1021);
        assert_eq!(<f32 as Float>::MIN_EXP, -125);
        assert!(same(<f64 as Float>::TWO * <f64 as Float>::HALF, 1.0));
        assert!(same(<f64 as Float>::PI, core::f64::consts::PI));
        assert!(same(<f32 as Float>::EPSILON, f64::from(f32::EPSILON)));
        assert!(same(<f64 as Float>::MIN_POSITIVE, f64::MIN_POSITIVE));
        assert!(same(Float::min(1.0_f64, 2.0), 1.0));
        assert!(same(Float::max(1.0_f32, 2.0), 2.0));
        assert!(same(<f64 as Float>::ZERO + <f64 as Float>::ONE, 1.0));
    }
}
