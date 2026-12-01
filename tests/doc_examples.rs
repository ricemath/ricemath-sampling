//! Every Rust code block of the documentation pages, one test per block (page and block name).
#![cfg(test)]

mod common;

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

// Given each guide, when its Rust block changes, then its runnable test must change too.
#[test]
fn guide_rust_blocks_match_runnable_tests() {
    let tests: String = include_str!("doc_examples.rs")
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    for page in [
        include_str!("../docs/guide/uniform-random-numbers-integers-and-shuffle.md"),
        include_str!("../docs/guide/inversion-sampling-exponential-weibull-gumbel-logistic-cauchy-pareto.md"),
        include_str!("../docs/guide/normal-random-numbers-with-ziggurat.md"),
        include_str!("../docs/guide/gamma-beta-chi-squared-student-t-samples.md"),
    ] {
        let mut blocks = 0;
        for after in page.split("```rust\n").skip(1) {
            let body = after.split("```").next().unwrap();
            let body: String = body.chars().filter(|c| !c.is_whitespace()).collect();
            assert!(tests.contains(&body), "guide block needs a runnable test");
            blocks += 1;
        }
        assert_eq!(blocks, 1);
    }
}
