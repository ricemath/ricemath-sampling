//! The platform workflow installs python3 where the tests start it.
//! Alpine (job musl) and every emulated target (job emulated) need it.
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

/// Checks that every target has a table with python3 in `cross.toml`.
fn check_cross(workflow: &str, cross: &str) -> Result<(), String> {
    if !cross.contains("python3") {
        return Err("cross.toml has no python3".into());
    }
    for t in emulated_targets(workflow) {
        let header = format!("[target.{t}]");
        let Some(body) = cross.split(&header).nth(1) else {
            return Err(format!("no table {header}"));
        };
        let body = body.split("\n[").next().unwrap_or("");
        if !body.contains("pre-build") || !body.contains("python3") {
            return Err(format!("table {header} has no python3 pre-build"));
        }
    }
    Ok(())
}

fn workflow() -> String {
    read(".github/workflows/release-ci.yml")
}

#[test]
fn alpine_job_installs_python3() {
    let Some(line) = workflow()
        .lines()
        .find(|l| l.contains("apk add"))
        .map(str::to_owned)
    else {
        panic!("apk line");
    };
    assert!(line.contains("python3"), "{line}");
}

#[test]
fn emulated_job_points_cross_at_config() {
    let w = workflow();
    assert!(w.contains("CROSS_CONFIG: .github/cross.toml"));
    assert_eq!(emulated_targets(&w).len(), 5);
}

#[test]
fn every_emulated_target_has_python_table() {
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
fn check_fails_when_python_is_missing_from_the_table() {
    let cross = read(".github/cross.toml");
    let (head, tail) = cross
        .split_once("[target.s390x-unknown-linux-gnu]")
        .unwrap_or(("", ""));
    let cross = format!(
        "{head}[target.s390x-unknown-linux-gnu]{}",
        tail.replacen("apt-get install --assume-yes python3", "true", 1)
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
