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
        include_str!(
            "../docs/guide/inversion-sampling-exponential-weibull-gumbel-logistic-cauchy-pareto.md"
        ),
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

// Given valid inputs, when sampling, then support checks pass and results print.
#[test]
fn uniform_random_numbers_integers_and_shuffle_block_1() {
    use ricemath_sampling::{RandomSource, shuffle, uniform_below, uniform_fine, uniform_open};
    struct Counter(u64); // example only: use your own generator
    impl RandomSource for Counter {
        fn next_u64(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            self.0
        }
    }
    let mut rng = Counter(1);
    let grid: f64 = uniform_open(rng.next_u64());
    let fine: f64 = uniform_fine(&mut rng);
    let index = uniform_below(6, &mut rng).unwrap(); // count: 0 through 5
    let mut items = [1, 2, 3];
    shuffle(&mut items, &mut rng).unwrap();
    assert!(grid > 0.0 && grid < 1.0 && fine > 0.0 && fine < 1.0);
    assert!(index < 6);
    let mut sorted = items;
    sorted.sort_unstable();
    assert_eq!(sorted, [1, 2, 3]);
    println!("grid={grid}, fine={fine}, index={index}, items={items:?}");
}

// Given valid inputs, when sampling, then support checks pass and results print.
#[test]
fn inversion_sampling_exponential_weibull_gumbel_logistic_cauchy_pareto_block_1() {
    use ricemath_sampling::{RandomSource, cauchy, exponential, gumbel, logistic, pareto, weibull};
    struct Counter(u64); // example only: use your own generator
    impl RandomSource for Counter {
        fn next_u64(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            self.0
        }
    }
    let mut rng = Counter(1);
    let wait: f64 = exponential(2.0, &mut rng).unwrap(); // rate: 2/s; result: s
    let life: f64 = weibull(1.5, 3.0, &mut rng).unwrap(); // shape: unitless; scale: s
    let extreme: f64 = gumbel(10.0, 2.0, &mut rng).unwrap(); // location and scale: Pa
    let logit: f64 = logistic(10.0, 2.0, &mut rng).unwrap(); // location and scale: Pa
    let heavy: f64 = cauchy(10.0, 2.0, &mut rng).unwrap(); // location and scale: Pa
    let size: f64 = pareto(3.0, 1.0, &mut rng).unwrap(); // shape: unitless; scale: m
    assert!(wait >= 0.0 && life >= 0.0 && size >= 1.0);
    assert!(extreme.is_finite() && logit.is_finite() && heavy.is_finite());
    println!(
        "wait={wait} s, life={life} s, Gumbel={extreme} Pa, logistic={logit} Pa, Cauchy={heavy} Pa, Pareto={size} m"
    );
}

// Given valid inputs, when sampling, then support checks pass and results print.
#[test]
fn normal_random_numbers_with_ziggurat_block_1() {
    use ricemath_sampling::{RandomSource, normal, normal_tail, standard_normal};
    struct Counter(u64); // example only: use your own generator
    impl RandomSource for Counter {
        fn next_u64(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            self.0
        }
    }
    let mut rng = Counter(1);
    let z: f64 = standard_normal(&mut rng).unwrap(); // unitless
    let length: f64 = normal(10.0, 2.0, &mut rng).unwrap(); // mean: 10 m; SD: 2 m
    let tail: f64 = normal_tail(3.0, &mut rng).unwrap(); // threshold: 3 standard deviations
    assert!(z.is_finite() && length.is_finite() && tail >= 3.0);
    println!("standard={z}, length={length} m, tail={tail}");
}

// Given valid inputs, when sampling, then support checks pass and results print.
#[test]
fn gamma_beta_chi_squared_student_t_samples_block_1() {
    use ricemath_sampling::{RandomSource, beta, chi_squared, gamma, student_t};
    struct Counter(u64); // example only: use your own generator
    impl RandomSource for Counter {
        fn next_u64(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            self.0
        }
    }
    let mut rng = Counter(1);
    let wait: f64 = gamma(2.0, 3.0, &mut rng).unwrap(); // shape: unitless; scale: s
    let fraction: f64 = beta(2.0, 5.0, &mut rng).unwrap(); // a and b: unitless
    let chi: f64 = chi_squared(4.0, &mut rng).unwrap(); // degrees of freedom: unitless
    let t: f64 = student_t(5.0, &mut rng).unwrap(); // degrees of freedom: unitless
    assert!(wait >= 0.0 && (0.0..=1.0).contains(&fraction));
    assert!(chi >= 0.0 && t.is_finite());
    println!("gamma={wait} s, beta={fraction}, chi-squared={chi}, Student t={t}");
}

// Given uniform fixtures, when replayed, then the guide's exactness claim holds.
#[test]
fn guide_uniform_exactness() {
    let report = common::replay::<f64, _>("uniform_open", |v, _| {
        Ok(ricemath_sampling::uniform_open(v[1..].parse().unwrap()))
    });
    assert_eq!((report.rows, report.error_rows, report.x_rows), (12, 0, 0));
    assert!(report.worst <= 0.0);
}
