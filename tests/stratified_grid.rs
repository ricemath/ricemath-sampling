//! Replay centered Latin hypercube and jittered grid fixtures and verify their strata.
#![cfg(test)]
mod common;
mod tool_present;

use tool_present::tool_present;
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
fn centered_and_grid_properties() {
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

const RUST_CONSUMER: &str = r#"
use ricemath_sampling::stratified;
#[path = @RNG@] mod rng;
macro_rules! replay {
    ($function:ident, $t:ty, $fixture:expr) => {{
        let mut count = 0;
        for line in $fixture.lines() {
            let fields: Vec<_> = line.split('\t').collect();
            if fields[0] != "latin_hypercube_centered" { continue; }
            let args: Vec<usize> = fields[2].split(',').map(|v| v.parse().unwrap()).collect();
            let (mut rng, index) = rng::seeded(fields[1]);
            let n = args[0];
            let mut out = vec![0.0 as $t; n * args[1]];
            let result = stratified::$function(n, &mut out, &mut vec![0; n], &mut rng);
            if fields[3] == "-" {
                result.unwrap();
                let expected: $t = fields[4].parse().unwrap();
                assert_eq!(out[index].to_bits(), expected.to_bits(), "{}", line);
            } else {
                assert!(matches!(result, Err(ricemath_sampling::Error::InvalidInput { name, .. }) if name == fields[3]));
            }
            count += 1;
        }
        assert_eq!(count, 41);
    }};
}
fn main() {
    let f64_rows = include_str!(@F64@);
    let f32_rows = include_str!(@F32@);
    replay!(latin_hypercube_centered, f64, f64_rows);
    replay!(latin_hypercube_centred, f64, f64_rows);
    replay!(latin_hypercube_centered, f32, f32_rows);
    replay!(latin_hypercube_centred, f32, f32_rows);
    replay!(latin_hypercube_centered_f32, f32, f32_rows);
    replay!(latin_hypercube_centred_f32, f32, f32_rows);
}
"#;

/// Where the consumer finds the crate library, and the target it must compile for.
struct ConsumerBuild {
    profile: std::path::PathBuf,
    target: Option<String>,
}

/// Reads the build of this test binary from its own path: the profile directory is the nearest
/// ancestor that holds Cargo's `.cargo-lock`; it is `<target-dir>/<profile>` on the host and
/// `<target-dir>/<triple>/<profile>` with `--target`.
fn consumer_build_from(executable: &std::path::Path) -> ConsumerBuild {
    let profile = executable
        .ancestors()
        .find(|directory| directory.join(".cargo-lock").is_file())
        .unwrap()
        .to_path_buf();
    let above = profile.parent().unwrap();
    // The target dir root holds `CACHEDIR.TAG` or `.rustc_info.json` (some Cargo versions write
    // only one of them); a triple directory under it holds neither.
    let is_target_dir = ["CACHEDIR.TAG", ".rustc_info.json"]
        .iter()
        .any(|marker| above.join(marker).exists());
    let target =
        (!is_target_dir).then(|| above.file_name().unwrap().to_string_lossy().into_owned());
    ConsumerBuild { profile, target }
}

fn consumer_build() -> ConsumerBuild {
    consumer_build_from(&std::env::current_exe().unwrap())
}

/// Reads `CARGO_TARGET_<TRIPLE>_<KEY>`, the setting Cargo itself uses for that target.
fn target_setting(target: &str, key: &str) -> Option<String> {
    let triple = target.to_uppercase().replace(['-', '.'], "_");
    std::env::var(format!("CARGO_TARGET_{triple}_{key}"))
        .ok()
        .filter(|value| !value.trim().is_empty())
}

// Given a test binary built with or without `--target`, the consumer build uses its profile
// directory and its target triple (a cross build keeps its libraries under the triple).
#[test]
fn consumer_build_follows_the_test_binary_target() {
    let base = std::env::temp_dir().join(format!("stratified-grid-layout-{}", std::process::id()));
    let target_dir = base.join("target");
    let cross = target_dir.join("s390x-unknown-linux-gnu/debug/build/ricemath-sampling/0/out");
    let host = target_dir.join("debug/deps");
    std::fs::create_dir_all(&cross).unwrap();
    std::fs::create_dir_all(&host).unwrap();
    std::fs::write(
        target_dir.join("CACHEDIR.TAG"),
        "Signature: 8a477f597d28d172789f06886806bc55\n",
    )
    .unwrap();
    std::fs::write(
        target_dir.join("s390x-unknown-linux-gnu/debug/.cargo-lock"),
        "",
    )
    .unwrap();
    std::fs::write(target_dir.join("debug/.cargo-lock"), "").unwrap();
    let build = consumer_build_from(&cross.join("stratified_grid-0"));
    assert_eq!(
        build.profile,
        target_dir.join("s390x-unknown-linux-gnu/debug")
    );
    assert_eq!(build.target.as_deref(), Some("s390x-unknown-linux-gnu"));
    let build = consumer_build_from(&host.join("stratified_grid-0"));
    assert_eq!(build.profile, target_dir.join("debug"));
    assert_eq!(build.target, None);
    std::fs::remove_dir_all(&base).unwrap();
    let own = consumer_build();
    assert!(own.profile.join(".cargo-lock").is_file());
}

/// Finds the newest crate library under a profile directory, and every directory with an rlib.
fn find_libraries(profile: &std::path::Path) -> (std::path::PathBuf, Vec<std::path::PathBuf>) {
    let mut directories = vec![profile.to_path_buf()];
    let mut libraries = Vec::new();
    let mut dependencies = Vec::new();
    while let Some(directory) = directories.pop() {
        for entry in std::fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                directories.push(path);
            } else if path
                .extension()
                .is_some_and(|extension| extension == "rlib")
            {
                dependencies.push(path.parent().unwrap().to_path_buf());
                if path
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with("libricemath_sampling-")
                {
                    libraries.push(path);
                }
            }
        }
    }
    let library = libraries
        .into_iter()
        .max_by_key(|path| path.metadata().unwrap().modified().unwrap())
        .unwrap();
    (library, dependencies)
}

/// Runs a consumer built for the target of this test, through the target's Cargo runner if set.
fn run_for_target(build: &ConsumerBuild, executable: &std::path::Path) -> std::process::Output {
    let runner = build
        .target
        .as_deref()
        .and_then(|target| target_setting(target, "RUNNER"))
        .unwrap_or_default();
    let mut runner = runner.split_whitespace();
    match runner.next() {
        Some(program) => std::process::Command::new(program)
            .args(runner)
            .arg(executable)
            .output()
            .unwrap(),
        None => std::process::Command::new(executable).output().unwrap(),
    }
}

// Given either legacy Rust name, compiling a consumer reports its canonical replacement.
#[test]
fn rust_names_preserve_fixture_bits_and_report_replacements() {
    // rustc links the consumer with the system C linker (cc), so the test needs cc.
    if !tool_present("cc", "--version") {
        return;
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let build = consumer_build();
    let directory = build.profile.join("latin-hypercube-consumer");
    std::fs::create_dir_all(&directory).unwrap();
    let (library, dependencies) = find_libraries(&build.profile);
    let consumer = directory.join("consumer.rs");
    let source = RUST_CONSUMER
        .replace("@RNG@", &format!("{:?}", root.join("tests/common/rng.rs")))
        .replace(
            "@F64@",
            &format!("{:?}", root.join("tests/data/stratified_grid.tsv")),
        )
        .replace(
            "@F32@",
            &format!("{:?}", root.join("tests/data/stratified_grid_f32.tsv")),
        );
    std::fs::write(&consumer, source).unwrap();
    let executable = directory.join("consumer");
    let mut command = std::process::Command::new("rustc");
    command
        .args(["--edition=2024", "-Wdeprecated"])
        .arg(&consumer)
        .arg("--extern")
        .arg(format!("ricemath_sampling={}", library.display()))
        .arg("-o")
        .arg(&executable);
    if let Some(target) = &build.target {
        command.arg("--target").arg(target);
        if let Some(linker) = target_setting(target, "LINKER") {
            command.arg(format!("-Clinker={linker}"));
        }
    }
    for dependency in dependencies {
        command
            .arg("-L")
            .arg(format!("dependency={}", dependency.display()));
    }
    let output = command.output().unwrap();
    let diagnostics = String::from_utf8(output.stderr).unwrap();
    assert!(output.status.success(), "{diagnostics}");
    let replay = run_for_target(&build, &executable);
    assert!(
        replay.status.success(),
        "{}",
        String::from_utf8_lossy(&replay.stderr)
    );
    for (old, replacement) in [
        ("latin_hypercube_centred", "latin_hypercube_centered"),
        (
            "latin_hypercube_centred_f32",
            "latin_hypercube_centered_f32",
        ),
    ] {
        assert!(
            diagnostics.contains(&format!(
                "deprecated function `ricemath_sampling::stratified::{old}`: use `{replacement}`"
            )),
            "{diagnostics}"
        );
    }
}

// Given the generated public header, only the legacy declarations carry deprecation marks.
#[test]
fn c_header_marks_legacy_replacements() {
    let header = include_str!("../capi/include/ricemath_sampling.h");
    for suffix in ["", "_f32"] {
        let old = format!("rm_sampling_latin_hypercube_centred{suffix}");
        let replacement = format!("rm_sampling_latin_hypercube_centered{suffix}");
        let legacy = header
            .lines()
            .find(|line| line.contains(&format!(" {old}(")))
            .unwrap();
        assert!(legacy.starts_with(&format!("RM_SAMPLING_DEPRECATED(\"use {replacement}\") ")));
        let canonical = header
            .lines()
            .find(|line| line.contains(&format!(" {replacement}(")))
            .unwrap();
        assert!(canonical.starts_with("int32_t "));
        assert_eq!(
            legacy
                .split_once("int32_t ")
                .unwrap()
                .1
                .replace(&old, &replacement),
            canonical.strip_prefix("int32_t ").unwrap()
        );
    }
}
