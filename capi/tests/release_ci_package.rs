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

/// Checks every C package integration test is covered by all platform jobs or named as an exception.
fn check_c_test_coverage(workflow: &str, test_files: &[String]) -> Result<(), String> {
    let exceptions = workflow
        .split("# C test exceptions:")
        .nth(1)
        .and_then(|tail| tail.lines().next())
        .ok_or("missing C test exceptions list")?;
    let native = workflow
        .split("\n  native:")
        .nth(1)
        .ok_or("no native job")?;
    let native = native.split("\n  musl:").next().ok_or("no musl job")?;
    let musl = workflow.split("\n  musl:").nth(1).ok_or("no musl job")?;
    let musl = musl
        .split("\n  # C test exceptions:")
        .next()
        .ok_or("no emulated job")?;
    let emulated = workflow
        .split("\n  emulated:")
        .nth(1)
        .ok_or("no emulated job")?;
    let native_runs_all = native.contains("cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\"");
    let musl_runs_all = musl.contains("cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\"");
    let emulated_runs_all =
        emulated.contains("cross test --release --locked -p \"$LIB_CAPI_PACKAGE\"");
    for file in test_files {
        if let Some(name) = file.strip_suffix(".rs") {
            // Cargo runs every capi/tests/*.rs file in each job of the list above.
            if native_runs_all && musl_runs_all && emulated_runs_all {
                continue;
            }
            if exceptions.contains("none") || !exceptions.contains(name) {
                return Err(format!(
                    "{file} is not covered by every platform job or excepted"
                ));
            }
        } else if file == "smoke.c" {
            // The C smoke test is compiled and run by the native job only.
            if !native.contains("capi/tests/smoke.c") {
                return Err(format!("{file} is not run by the native job"));
            }
        } else if !exceptions.contains(file.as_str()) {
            return Err(format!("{file} is in no job and in no exception"));
        }
    }
    Ok(())
}

/// Lists every file of capi/tests/ (the manifest directory of this package is capi/).
fn c_test_files() -> Result<Vec<String>, std::io::Error> {
    Ok(
        fs::read_dir(format!("{}/tests", env!("CARGO_MANIFEST_DIR")))?
            .filter_map(Result::ok)
            .filter(|entry| entry.path().is_file())
            .filter_map(|entry| entry.file_name().to_str().map(str::to_owned))
            .collect(),
    )
}

#[test]
fn every_c_test_file_runs_on_platform_jobs_or_is_excepted()
-> Result<(), Box<dyn core::error::Error>> {
    let files = c_test_files()?;
    assert!(files.iter().any(|f| f == "release_ci_package.rs"));
    check_c_test_coverage(&workflow(), &files).map_err(std::io::Error::other)?;
    Ok(())
}

#[test]
fn coverage_check_rejects_the_old_workflow() -> Result<(), Box<dyn core::error::Error>> {
    let old_workflow = workflow()
        .replace("      - name: Test the C library package\n        run: cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\"\n", "")
        .replace("              cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\"\n", "")
        .replace("      - name: Test the C library package\n        env:\n          CROSS_CONFIG: ${{ github.workspace }}/.github/cross.toml\n        run: cross test --release --locked -p \"$LIB_CAPI_PACKAGE\" --target ${{ matrix.target }}\n", "");
    let files = c_test_files()?;
    assert!(check_c_test_coverage(&old_workflow, &files).is_err());
    // A non-Rust file that no job runs and no exception names is a fault, even with the current workflow.
    let mut extra = files.clone();
    extra.push("new_unlisted_check.mjs".to_owned());
    assert!(check_c_test_coverage(&workflow(), &extra).is_err());
    Ok(())
}
