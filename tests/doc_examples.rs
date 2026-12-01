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
    let compact = |s: &str| s.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    let tests = compact(include_str!("doc_examples.rs"));
    for page in [
        include_str!("../docs/guide/uniform-random-numbers-integers-and-shuffle.md"),
        include_str!(
            "../docs/guide/inversion-sampling-exponential-weibull-gumbel-logistic-cauchy-pareto.md"
        ),
        include_str!("../docs/guide/normal-random-numbers-with-ziggurat.md"),
        include_str!("../docs/guide/gamma-beta-chi-squared-student-t-samples.md"),
        include_str!("../docs/guide/bernoulli-binomial-poisson-geometric-samples.md"),
        include_str!("../docs/guide/weighted-random-choice-with-alias-table.md"),
        include_str!("../docs/guide/random-subsets-and-reservoir-sampling.md"),
        include_str!("../docs/guide/latin-hypercube-and-stratified-sampling.md"),
    ] {
        assert!(page.contains("```rust\n"));
        for after in page.split("```rust\n").skip(1) {
            let body = after.split("```").next().unwrap();
            assert!(
                tests.contains(&compact(body)),
                "guide block needs a runnable test"
            );
        }
    }
}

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

#[test]
fn bernoulli_binomial_poisson_geometric_samples_block_1() {
    use ricemath_sampling::{RandomSource, bernoulli, bernoulli_ratio, geometric};
    struct Counter(u64); // example only: use your own generator
    impl RandomSource for Counter {
        fn next_u64(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            self.0
        }
    }
    let mut rng = Counter(1);
    let hit: bool = bernoulli(0.25_f64, &mut rng).unwrap(); // p: unitless
    let one_in_three: bool = bernoulli_ratio(1, 3, &mut rng).unwrap(); // counts
    let failures: u64 = geometric(0.5_f64, &mut rng).unwrap(); // p: unitless
    assert!(failures < u64::MAX);
    println!("hit={hit}, one_in_three={one_in_three}, failures={failures}");
}

#[test]
fn weighted_random_choice_with_alias_table_block_1() {
    use ricemath_sampling::{RandomSource, alias_build, alias_sample};
    struct Counter(u64); // example only: use your own generator
    impl RandomSource for Counter {
        fn next_u64(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            self.0
        }
    }
    let mut rng = Counter(1);
    let weights = [1_u64, 3, 6]; // integer weights: 10% / 30% / 60%
    let mut threshold = [0_u64; 3];
    let mut alias = [0_u32; 3];
    let mut work = [0_u32; 3];
    let total = alias_build(&weights, &mut threshold, &mut alias, &mut work).unwrap();
    let index = alias_sample(&threshold, &alias, total, &mut rng).unwrap();
    assert_eq!(total, 10);
    assert!(index < 3);
    println!("total={total}, index={index}");
}

#[test]
fn random_subsets_and_reservoir_sampling_block_1() {
    use ricemath_sampling::{
        RandomSource, choose_sorted, reservoir_offer, weighted_reservoir_offer,
    };
    struct Counter(u64); // example only: use your own generator
    impl RandomSource for Counter {
        fn next_u64(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            self.0
        }
    }
    let mut rng = Counter(1);
    let mut subset = [0_u64; 3]; // k = 3
    choose_sorted(10, &mut subset, &mut rng).unwrap(); // n = 10
    let mut reservoir = [0_u64; 2];
    let mut seen = 0_u64; // start at 0
    for id in 100..110_u64 {
        reservoir_offer(&mut reservoir, &mut seen, id, &mut rng).unwrap();
    }
    let mut items = [0_u64; 2];
    let mut keys = [0.0_f64; 2];
    let mut len = 0_usize; // start at 0
    for (id, weight) in [(1_u64, 1.0_f64), (2, 5.0), (3, 2.0)] {
        weighted_reservoir_offer(&mut items, &mut keys, &mut len, id, weight, &mut rng).unwrap();
    }
    assert!(subset[0] < subset[1] && subset[1] < subset[2] && subset[2] < 10);
    assert_eq!(seen, 10);
    assert!(reservoir.iter().all(|v| (100..110).contains(v)));
    assert_eq!(len, 2);
    println!("subset={subset:?}, reservoir={reservoir:?}, weighted={items:?}");
}

#[test]
fn latin_hypercube_and_stratified_sampling_block_1() {
    use ricemath_sampling::{RandomSource, latin_hypercube, stratified};
    struct Counter(u64); // example only: use your own generator
    impl RandomSource for Counter {
        fn next_u64(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            self.0
        }
    }
    let mut rng = Counter(1);
    let mut line = [0.0_f64; 4]; // n = 4 strata
    stratified(&mut line, &mut rng).unwrap();
    let mut points = [0.0_f64; 8]; // n = 4 points, d = 2 coordinates, point by point
    let mut perm = [0_u32; 4]; // scratch, length n
    latin_hypercube(4, &mut points, &mut perm, &mut rng).unwrap();
    let edges = [0.0, 0.25, 0.5, 0.75, 1.0]; // strata edges for n = 4
    for k in 0..4 {
        assert!((edges[k]..edges[k + 1]).contains(&line[k])); // one value per stratum
        let in_stratum = points
            .chunks(2)
            .filter(|p| (edges[k]..edges[k + 1]).contains(&p[0]))
            .count();
        assert_eq!(in_stratum, 1); // one point per stratum of coordinate 0
    }
    println!("line={line:?}, points={points:?}");
}

// Given every guide and README link, when the files are read, then each relative link resolves.
#[test]
fn guide_and_readme_links_resolve() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide")).unwrap() {
        files.push(entry.unwrap().path());
    }
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        for part in text.split("](").skip(1) {
            let target = part.split(')').next().unwrap();
            if target.starts_with("http") || target.starts_with('#') {
                continue;
            }
            let path = target.split('#').next().unwrap();
            assert!(
                file.parent().unwrap().join(path).exists(),
                "broken link {target} in {}",
                file.display()
            );
        }
    }
}

// Given the guide index, when read, then it links every guide page.
#[test]
fn guide_index_lists_every_page() {
    let index = include_str!("../docs/guide/index.md");
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for entry in std::fs::read_dir(root.join("docs/guide")).unwrap() {
        let name = entry.unwrap().file_name().into_string().unwrap();
        assert!(
            name == "index.md" || index.contains(&name),
            "index misses {name}"
        );
    }
    assert!(index.contains("Which function do I need?"));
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
