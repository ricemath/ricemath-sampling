//! Replay centred Latin hypercube and jittered grid fixtures and verify their strata.
#![cfg(test)]
mod common;
#[path = "common/rng.rs"]
mod rng;

use ricemath_sampling::stratified::{jittered_grid, latin_hypercube_centered};
use ricemath_sampling::{Error, Float};

fn number(s: &str) -> usize {
    s.parse::<usize>()
        .unwrap_or_else(|e| panic!("bad integer {s:?}: {e}"))
}

fn replay<T: Float>(text: &str, function: &str) {
    let mut counts = (0, 0);
    for line in text.lines().filter(|line| !line.starts_with('#')).skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        if fields[0] != function {
            continue;
        }
        counts.0 += 1;
        let args: Vec<_> = fields[2].split(',').collect();
        let (mut source, index) = rng::seeded(fields[1]);
        let result = if function.starts_with("latin_hypercube_cent") {
            let n = number(args[0]);
            let mut out = vec![T::ZERO; n * number(args[1])];
            let mut perm = vec![0; n];
            latin_hypercube_centered(n, &mut out, &mut perm, &mut source).map(|()| out[index])
        } else {
            let k = u32::try_from(number(args[0])).unwrap_or(0);
            let d = number(args[1]);
            let len = usize::try_from(k)
                .unwrap_or(0)
                .saturating_pow(u32::try_from(d).unwrap_or(0))
                .saturating_mul(d);
            let mut out = vec![T::ZERO; len];
            jittered_grid(k, d, &mut out, &mut source).map(|()| out[index])
        };
        if fields[3] == "-" {
            let got = result
                .unwrap_or_else(|e| panic!("unexpected error: {e}"))
                .to_f64();
            let oracle: f64 = fields[4]
                .parse()
                .unwrap_or_else(|e| panic!("bad oracle: {e}"));
            let scale: f64 = fields[5]
                .parse()
                .unwrap_or_else(|e| panic!("bad scale: {e}"));
            let k: f64 = fields[6].parse().unwrap_or_else(|e| panic!("bad k: {e}"));
            let eps = if T::MANTISSA_DIGITS == 53 {
                f64::EPSILON
            } else {
                f64::from(f32::EPSILON)
            };
            assert!(
                (got - oracle).abs() <= k * eps * scale,
                "{} {}",
                fields[0],
                fields[1]
            );
        } else {
            counts.1 += 1;
            assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == fields[3]));
        }
    }
    assert!(counts.0 > 0);
}

#[test]
fn fixtures_f64_and_f32() {
    let base = common::replay::<f64, _>("stratified", |variant, args| {
        let n = args[0]
            .to_f64()
            .to_string()
            .parse::<usize>()
            .unwrap_or_else(|e| panic!("bad n: {e}"));
        let (mut source, index) = rng::seeded(variant);
        let mut out = vec![0.0_f64; n];
        ricemath_sampling::stratified::stratified(&mut out, &mut source).map(|()| out[index])
    });
    assert_eq!(base.rows, 16);
    replay::<f64>(
        include_str!("data/stratified_grid.tsv"),
        "latin_hypercube_centered",
    );
    replay::<f64>(
        include_str!("data/stratified_grid.tsv"),
        "latin_hypercube_centered_f32",
    );
    replay::<f64>(
        include_str!("data/stratified_grid.tsv"),
        "latin_hypercube_centred",
    );
    replay::<f64>(
        include_str!("data/stratified_grid.tsv"),
        "latin_hypercube_centred_f32",
    );
    replay::<f64>(include_str!("data/stratified_grid.tsv"), "jittered_grid");
    replay::<f32>(
        include_str!("data/stratified_grid_f32.tsv"),
        "latin_hypercube_centered",
    );
    replay::<f32>(
        include_str!("data/stratified_grid_f32.tsv"),
        "latin_hypercube_centered_f32",
    );
    replay::<f32>(
        include_str!("data/stratified_grid_f32.tsv"),
        "latin_hypercube_centred",
    );
    replay::<f32>(
        include_str!("data/stratified_grid_f32.tsv"),
        "latin_hypercube_centred_f32",
    );
    replay::<f32>(
        include_str!("data/stratified_grid_f32.tsv"),
        "jittered_grid",
    );
}

#[test]
fn centred_and_grid_properties() {
    let mut out = [0.0_f64; 8];
    latin_hypercube_centered(4, &mut out, &mut [0; 4], &mut rng::SplitMix64::new(9)).unwrap();
    for j in 0..2 {
        let mut strata: Vec<_> = (0..4).map(|i| out[i * 2 + j]).collect();
        strata.sort_by(f64::total_cmp);
        for (i, value) in strata.iter().enumerate() {
            assert_eq!(
                value.to_bits(),
                (f64::from(u32::try_from(2 * i + 1).unwrap_or(0)) / 8.0).to_bits()
            );
        }
    }
    let mut grid = [0.0_f64; 18];
    jittered_grid(3, 2, &mut grid, &mut rng::SplitMix64::new(11)).unwrap();
    for p in 0..9 {
        assert!(grid[2 * p] >= f64::from(u32::try_from(p / 3).unwrap_or(0)) / 3.0);
        assert!(grid[2 * p] < f64::from(u32::try_from(p / 3 + 1).unwrap_or(0)) / 3.0);
        assert!(grid[2 * p + 1] >= f64::from(u32::try_from(p % 3).unwrap_or(0)) / 3.0);
        assert!(grid[2 * p + 1] < f64::from(u32::try_from(p % 3 + 1).unwrap_or(0)) / 3.0);
    }
}

#[test]
fn invalid_arguments() {
    let mut rng = rng::SplitMix64::new(0);
    assert!(matches!(
        latin_hypercube_centered::<f64, _>(0, &mut [], &mut [], &mut rng),
        Err(Error::InvalidInput { name: "n", .. })
    ));
    assert!(matches!(
        jittered_grid::<f64, _>(0, 1, &mut [], &mut rng),
        Err(Error::InvalidInput { name: "k", .. })
    ));
}

// Given either legacy Rust name, compiling a consumer reports its canonical replacement.
#[test]
fn rust_aliases_report_replacements() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let directory = root.join("target/latin-hypercube-consumer");
    std::fs::create_dir_all(&directory).unwrap();
    let mut directories = vec![root.join("target/debug")];
    let mut libraries = Vec::new();
    let mut dependencies = Vec::new();
    while let Some(directory) = directories.pop() {
        for entry in std::fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                directories.push(path);
            } else if path.extension().is_some_and(|extension| extension == "rlib") {
                dependencies.push(path.parent().unwrap().to_path_buf());
                if path.file_name().unwrap().to_string_lossy().starts_with("libricemath_sampling-") {
                    libraries.push(path);
                }
            }
        }
    }
    let library = libraries.first().unwrap();
    let consumer = directory.join("consumer.rs");
    std::fs::write(&consumer, r#"
use ricemath_sampling::stratified;
struct Bits;
impl ricemath_sampling::RandomSource for Bits {
    fn next_u64(&mut self) -> u64 { 0 }
}
fn main() {
    stratified::latin_hypercube_centred(1, &mut [0.0_f64], &mut [0], &mut Bits).unwrap();
    stratified::latin_hypercube_centred_f32(1, &mut [0.0_f32], &mut [0], &mut Bits).unwrap();
}
"#).unwrap();
    let mut command = std::process::Command::new("rustc");
    command
        .args(["--edition=2024", "--emit=metadata", "-Wdeprecated"])
        .arg(&consumer)
        .arg("--extern").arg(format!("ricemath_sampling={}", library.display()))
        .arg("--out-dir").arg(&directory);
    for dependency in dependencies {
        command.arg("-L").arg(format!("dependency={}", dependency.display()));
    }
    let output = command.output().unwrap();
    let diagnostics = String::from_utf8(output.stderr).unwrap();
    assert!(output.status.success(), "{diagnostics}");
    for (old, replacement) in [
        ("latin_hypercube_centred", "latin_hypercube_centered"),
        ("latin_hypercube_centred_f32", "latin_hypercube_centered_f32"),
    ] {
        assert!(diagnostics.contains(&format!("deprecated function `ricemath_sampling::stratified::{old}`: use `{replacement}`")), "{diagnostics}");
    }
}
