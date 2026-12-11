//! Tests that kill mutants of `reservoir_offer` and of the `f32` conversion of NaN payloads.
#![cfg(test)]

use ricemath_sampling::Float;
use ricemath_sampling::subset::reservoir_offer;
use ricemath_sampling::uniform::RandomSource;

struct Counting(u64);
impl RandomSource for Counting {
    fn next_u64(&mut self) -> u64 {
        self.0 += 1;
        u64::MAX / 3
    }
}

#[test]
fn reservoir_offer_draws_when_seen_equals_capacity() {
    let mut rng = Counting(0);
    let mut items = [0_u64; 3];
    let mut seen = 0_u64;
    for item in 10..13 {
        reservoir_offer(&mut items, &mut seen, item, &mut rng).expect("fill");
    }
    assert_eq!((seen, rng.0, items), (3, 0, [10, 11, 12]));
    reservoir_offer(&mut items, &mut seen, 99, &mut rng).expect("offer");
    assert_eq!(seen, 4);
    assert!(rng.0 >= 1, "the first offer after the fill must draw");
}

#[test]
fn f32_nan_keeps_quiet_bit_and_payload() {
    let signalling = f64::from_bits(0x7ff0_0000_2000_0000);
    assert_eq!(<f32 as Float>::from_f64(signalling).to_bits(), 0x7fc0_0001);
    let quiet = f64::from_bits(0x7ff8_0000_2000_0000);
    assert_eq!(<f32 as Float>::from_f64(quiet).to_bits(), 0x7fc0_0001);
    let negative = f64::from_bits(0xfff8_0000_0000_0000);
    assert_eq!(<f32 as Float>::from_f64(negative).to_bits(), 0xffc0_0000);
}

#[test]
fn f32_normal_and_subnormal_bits() {
    assert_eq!(<f32 as Float>::from_f64(1.0).to_bits(), 0x3f80_0000);
    assert_eq!(<f32 as Float>::from_f64(-1.5).to_bits(), 0xbfc0_0000);
    assert_eq!(
        <f32 as Float>::from_f64(f64::from(f32::MIN_POSITIVE) / 2.0).to_bits(),
        0x0040_0000
    );
    assert_eq!(<f32 as Float>::from_f64(-f64::MAX).to_bits(), 0xff80_0000);
}

#[test]
fn decompose_splits_normal_and_subnormal() {
    assert_eq!(1.0_f32.decompose().0, 1 << 23);
    assert_eq!(f32::from_bits(3).decompose().0, 3);
    assert_eq!(1.0_f64.decompose().0, 1 << 52);
    assert_eq!(f64::from_bits(5).decompose().0, 5);
    assert_eq!(f32::from_bits(0x3fff_ffff).decompose().0, 0x00ff_ffff);
}
