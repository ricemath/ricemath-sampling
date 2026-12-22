//! The C release workflow keeps its pins, targets and tag gate.
use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/../{path}", env!("CARGO_MANIFEST_DIR"))).unwrap_or_default()
}

fn check_workflow(w: &str) -> Result<(), String> {
    for t in ["'v*'", "'c-v*'", "workflow_dispatch:"] {
        if !w.contains(t) {
            return Err(format!("missing trigger {t}"));
        }
    }
    for line in w
        .lines()
        .filter(|l| l.trim_start().trim_start_matches("- ").starts_with("uses:"))
    {
        let spec = line.split("uses:").nth(1).unwrap_or("").trim();
        let sha = spec
            .split('@')
            .nth(1)
            .unwrap_or("")
            .split_whitespace()
            .next()
            .unwrap_or("");
        if sha.len() != 40 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(format!("unpinned: {line}"));
        }
    }
    for t in [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
        "SHA256SUMS.txt",
    ] {
        if !w.contains(t) {
            return Err(format!("missing {t}"));
        }
    }
    let rel = w.split("\n  release:").nth(1).ok_or("no release job")?;
    let cond = rel
        .lines()
        .find(|l| l.trim_start().starts_with("if:"))
        .ok_or("no release if")?;
    if !cond.contains("github.event_name == 'push'") || !cond.contains("refs/tags/") {
        return Err("release not gated on tag push".into());
    }
    Ok(())
}

#[test]
fn workflow_is_valid() {
    assert_eq!(
        check_workflow(&read(".github/workflows/c-release.yml")),
        Ok(())
    );
}

#[test]
fn check_fails_without_push_gate() {
    let w = read(".github/workflows/c-release.yml").replace("github.event_name == 'push'", "true");
    assert!(check_workflow(&w).is_err());
}

#[test]
fn check_fails_on_unpinned_action() {
    let w = read(".github/workflows/c-release.yml").replace(
        "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        "actions/checkout@v4",
    );
    assert!(check_workflow(&w).is_err());
}

#[test]
fn docs_have_prebuilt_section() {
    let d = read("docs/c-api.md");
    assert!(d.contains("## Prebuilt archives"));
    assert!(d.contains("https://github.com/ricemath/ricemath-sampling/releases"));
}

#[test]
fn platform_templates_are_local_and_portable() {
    for entry in fs::read_dir(format!("{}/../.github/workflows", env!("CARGO_MANIFEST_DIR")))
        .expect("workflows")
    {
        let path = entry.expect("workflow entry").path();
        if !matches!(path.extension().and_then(|s| s.to_str()), Some("yml" | "yaml")) {
            continue;
        }
        let text = fs::read_to_string(&path).expect("workflow text");
        for forbidden in ["macos-13", "macos-14", "-march=native", "target-cpu=native"] {
            assert!(!text.contains(forbidden), "{}: {forbidden}", path.display());
        }
        for line in text.lines().filter(|line| line.contains("uses:")) {
            assert!(!line.contains("/.github/workflows/"), "{line}");
        }
    }
    for name in ["release-ci", "wheels", "c-release"] {
        let workflow = read(&format!(".github/workflows/{name}.yml"));
        assert!(workflow.contains("LIB_CAPI_PACKAGE: ricemath-sampling-capi"));
        assert!(workflow.contains("GIT_CONFIG_KEY_1: core.eol"));
        assert!(!workflow.contains("ricemath-roots"));
        assert!(!workflow.contains("pyrmathroots"));
        assert_eq!(
            read(&format!("docs/sources/ci-template/{name}.yml")),
            fs::read_to_string(format!(
                "{}/../.skybuild-sources/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/.github/workflows/{name}.yml",
                env!("CARGO_MANIFEST_DIR")
            ))
            .expect("pinned template"),
        );
    }
}

#[test]
fn wheel_template_keeps_sampling_replay_and_platforms() {
    let wheels = read(".github/workflows/wheels.yml");
    for text in [
        "manylinux2014_x86_64", "manylinux2014_aarch64", "manylinux2014_i686",
        "musllinux_1_2_x86_64", "musllinux_1_2_aarch64", "windows-11-arm",
        "macos-15-intel", "macos-15", "RUSTUP_TOOLCHAIN=stable",
        "python/tests/test_replay.py", "RICEMATH_SAMPLING_PYO3=1",
        "RICEMATH_SAMPLING_RESULTS=", "fixture_results.tsv",
        "LIB_REPLAY_EXAMPLE: fixture_results", "https://pypi.org/p/pyrmathsampling",
    ] {
        assert!(wheels.contains(text), "missing {text}");
    }
    for text in ["--features catalog", "wheel_replay.py", "catalog_results"] {
        assert!(!wheels.contains(text), "pilot replay remains: {text}");
    }
    let release = read(".github/workflows/release-ci.yml");
    for job in ["\n  native:", "\n  musl:", "\n  emulated:"] {
        assert!(release.contains(job), "missing {job}");
    }
}
