//! The platform workflow finds the one `.crate` file where cargo wrote it.
//! Alpine sets `CARGO_TARGET_DIR=/tmp/target`, so the package is under that folder.
//! On Windows the bash `tar` cannot read a path with a drive letter, so the path goes through `cygpath -u`.
use std::fs;

fn workflow() -> String {
    fs::read_to_string(format!(
        "{}/../.github/workflows/release-ci.yml",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap_or_default()
}

/// The lines of the workflow that run `tar -xzf`.
fn tar_lines(w: &str) -> Vec<&str> {
    w.lines().filter(|l| l.contains("tar -xzf")).collect()
}

#[test]
fn workflow_is_read() {
    let w = workflow();
    assert!(!w.is_empty(), "workflow not read");
    assert!(tar_lines(&w).len() >= 3);
}

#[test]
fn alpine_reads_the_package_from_cargo_target_dir() {
    let w = workflow();
    assert!(
        w.contains("set -- \"$CARGO_TARGET_DIR\"/package/\"$LIB_CRATE\"-*.crate"),
        "alpine step does not read $CARGO_TARGET_DIR/package"
    );
    assert!(w.contains("export CARGO_TARGET_DIR=/tmp/target"));
}

#[test]
fn native_windows_path_goes_through_cygpath() {
    let w = workflow();
    assert!(
        w.contains(
            "if [ \"$RUNNER_OS\" = Windows ]; then pkg_dir=\"$(cygpath -u \"$pkg_dir\")\"; fi"
        ),
        "native step does not convert RUNNER_TEMP on Windows"
    );
    for l in tar_lines(&w) {
        assert!(!l.contains("RUNNER_TEMP"), "{l}");
    }
}

#[test]
fn every_package_step_requires_exactly_one_crate() {
    let w = workflow();
    assert_eq!(
        w.matches("expected exactly one .crate file").count(),
        2,
        "native and Alpine steps must both check the count"
    );
}

#[test]
fn ci_template_copy_has_the_same_package_rules() {
    let t = fs::read_to_string(format!(
        "{}/../docs/sources/ci-template/release-ci.yml",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap_or_default();
    assert!(t.contains("set -- \"$CARGO_TARGET_DIR\"/package/\"$LIB_CRATE\"-*.crate"));
    assert!(t.contains("cygpath -u"));
    assert_eq!(t.matches("expected exactly one .crate file").count(), 2);
}
