//! Every Rust code block of the documentation pages, one test per block (page and block name).
#![cfg(test)]

#[test]
fn readme_quick_start() {
    use ricemath_sampling::{RandomSource, normal};
    struct Counter(u64); // example only: use your own generator
    impl RandomSource for Counter {
        fn next_u64(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            self.0
        }
    }
    let mut rng = Counter(1);
    let x: f64 = normal(10.0, 2.0, &mut rng).unwrap(); // mean 10, standard deviation 2
    assert!(x.is_finite());
}

#[test]
fn readme_errors() {
    use ricemath_sampling::{Error, RandomSource, exponential};
    struct Zero;
    impl RandomSource for Zero {
        fn next_u64(&mut self) -> u64 {
            0
        }
    }
    let result = exponential(-1.0_f64, &mut Zero);
    assert!(matches!(
        result,
        Err(Error::InvalidInput { name: "rate", .. })
    ));
}
