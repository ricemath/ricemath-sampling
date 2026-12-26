//! The platform workflow tests the core crate from the unpacked package.
//! No test of the package starts python3, so Alpine and the cross images do not install it.
use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/../{path}", env!("CARGO_MANIFEST_DIR"))).unwrap_or_default()
}

/// The targets listed under `emulated:` in `matrix.target`.
fn emulated_targets(workflow: &str) -> Vec<String> {
    let Some(job) = workflow
        .split(
            "
  emulated:",
        )
        .nth(1)
    else {
        return Vec::new();
    };
    let Some(matrix) = job
        .split(
            "        target:
",
        )
        .nth(1)
    else {
        return Vec::new();
    };
    matrix
        .lines()
        .take_while(|l| l.trim_start().starts_with("- "))
        .map(|l| l.trim_start().trim_start_matches("- ").trim().to_owned())
        .collect()
}

/// Checks that every target has a table in `cross.toml` and that no table installs python3.
fn check_cross(workflow: &str, cross: &str) -> Result<(), String> {
    if cross.contains("python3") {
        return Err("cross.toml installs python3".into());
    }
    for t in emulated_targets(workflow) {
        let header = format!("[target.{t}]");
        if !cross.contains(&header) {
            return Err(format!("no table {header}"));
        }
    }
    Ok(())
}

fn workflow() -> String {
    read(".github/workflows/release-ci.yml")
}

#[test]
fn alpine_job_does_not_install_python3() {
    let Some(line) = workflow()
        .lines()
        .find(|l| l.contains("apk add"))
        .map(str::to_owned)
    else {
        panic!("apk line");
    };
    assert!(!line.contains("python3"), "{line}");
}

#[test]
fn every_job_tests_the_unpacked_package() {
    let w = workflow();
    assert_eq!(
        w.matches("cargo package --no-verify --allow-dirty --locked")
            .count(),
        3
    );
    assert_eq!(
        w.matches("Test the core crate from the unpacked package")
            .count(),
        2
    );
    assert!(w.contains("cargo test --release)"));
    assert!(!w.contains("cargo test --release --locked --workspace\n"));
}

#[test]
fn emulated_job_points_cross_at_config() {
    let w = workflow();
    assert!(w.contains("CROSS_CONFIG: ${{ github.workspace }}/.github/cross.toml"));
    assert_eq!(emulated_targets(&w).len(), 5);
}

#[test]
fn every_emulated_target_has_table_and_no_python() {
    assert_eq!(
        check_cross(&workflow(), &read(".github/cross.toml")),
        Ok(())
    );
}

#[test]
fn check_fails_when_a_target_has_no_table() {
    let cross =
        read(".github/cross.toml").replace("[target.s390x-unknown-linux-gnu]", "[target.other]");
    assert!(check_cross(&workflow(), &cross).is_err());
}

#[test]
fn check_fails_when_a_table_installs_python() {
    let cross = format!(
        "{}\n# pre-build = [\"apt-get install python3\"]\n",
        read(".github/cross.toml")
    );
    assert!(check_cross(&workflow(), &cross).is_err());
}

/// Returns the body of the `[target.s390x-unknown-linux-gnu]` table of `cross.toml`.
fn s390x_table(cross: &str) -> &str {
    let body = cross
        .split("[target.s390x-unknown-linux-gnu]")
        .nth(1)
        .unwrap_or("");
    body.split("\n[").next().unwrap_or("")
}

#[test]
fn s390x_table_runs_native_runner() {
    let cross = read(".github/cross.toml");
    assert!(
        s390x_table(&cross)
            .lines()
            .any(|l| l.trim() == "runner = \"native\""),
        "s390x table has no runner = \"native\""
    );
}

#[test]
fn s390x_check_step_fails_below_emulator_version_8() {
    let w = workflow();
    assert!(w.contains("if: matrix.target == 's390x-unknown-linux-gnu'"));
    assert!(w.contains("tonistiigi/binfmt --version"));
    assert!(w.contains("-lt 8"));
    assert!(w.contains("emulator version unknown"));
}

/// Returns the body of the `[target.powerpc64le-unknown-linux-gnu]` table of `cross.toml`.
fn ppc64le_table(cross: &str) -> &str {
    let body = cross
        .split("[target.powerpc64le-unknown-linux-gnu]")
        .nth(1)
        .unwrap_or("");
    body.split("\n[").next().unwrap_or("")
}

#[test]
fn powerpc64le_table_runs_native_runner() {
    let cross = read(".github/cross.toml");
    assert!(
        ppc64le_table(&cross)
            .lines()
            .any(|l| l.trim() == "runner = \"native\""),
        "powerpc64le table has no runner = \"native\""
    );
}

#[test]
fn emulator_check_step_covers_s390x_and_powerpc64le() {
    for w in [
        read(".github/workflows/release-ci.yml"),
        read("docs/sources/ci-template/release-ci.yml"),
    ] {
        assert!(w.contains(
            "if: matrix.target == 's390x-unknown-linux-gnu' || matrix.target == 'powerpc64le-unknown-linux-gnu'"
        ));
        assert!(w.contains("tonistiigi/binfmt --version"));
        assert!(w.contains("-lt 8"));
        assert!(w.contains("emulator version unknown"));
    }
}

#[test]
fn ci_template_doc_names_both_systems() {
    for d in [
        read("docs/ci-template.md"),
        read("docs/sources/ci-template/ci-template.md"),
    ] {
        assert!(d.contains("## s390x and powerpc64le runners"));
        assert!(d.contains("powerpc64le"));
        assert!(d.contains("QEMU 8 or later"));
    }
}
