//! The reader of `tests/fixtures/integers.tsv` and its replay helper, for the samplers with
//! integer values (exact: every row must give exactly its list of integers).
//!
//! Declare it as `#[path = "common/ints.rs"] mod ints;` in a test file that starts with
//! `#![cfg(test)]`. A function under test is a closure `|variant, args|` that returns the
//! integers of one call (`Vec<u64>`; a `bool` is 0 or 1) or the error; `args` holds the fields
//! of the column `args` as text (integers or floats, in the order of the signature; empty for
//! `-`). A typed sampler has a variant that starts with `f64/` or `f32/`: the closure calls
//! the sampler for that type. Only [`replay_ints`] is visible to the test files.

use std::fs;
use std::path::PathBuf;

use ricemath_sampling::Error;

/// Replays every row of `function` in `tests/fixtures/integers.tsv`; returns
/// `(rows, error_rows)`.
///
/// Column `error`: `InvalidInput:<name>` must give `Error::InvalidInput` with that name (and
/// `NoConvergence` the error `NoConvergence`); else the result must equal the list `o`.
/// Panics with the list of failed rows, and when the function has no row.
pub(crate) fn replay_ints<F: Fn(&str, &[&str]) -> Result<Vec<u64>, Error>>(
    function: &str,
    f: F,
) -> (usize, usize) {
    // Read at run time: a compile-time env! value stays in the cached test binary and points at a
    // folder of an earlier package test run.
    let root =
        PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR"));
    let path: PathBuf = root.join("tests").join("fixtures").join("integers.tsv");
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns: Vec<&str> = lines.next().expect("no column line").split('\t').collect();
    assert_eq!(columns, ["function", "variant", "args", "error", "o"]);
    let (mut rows, mut error_rows) = (0, 0);
    let mut failures = Vec::new();
    for line in lines {
        let r: Vec<&str> = line.split('\t').collect();
        assert_eq!(r.len(), 5, "bad row {line:?}");
        if r[0] != function {
            continue;
        }
        rows += 1;
        let args: Vec<&str> = if r[2] == "-" {
            Vec::new()
        } else {
            r[2].split(',').collect()
        };
        let got = f(r[1], &args);
        let at = format!("integers.tsv {function} variant={} args={}", r[1], r[2]);
        if r[3] == "-" {
            let want: Vec<u64> = if r[4] == "-" {
                Vec::new()
            } else {
                r[4].split(',')
                    .map(|v| v.parse().expect("bad integer"))
                    .collect()
            };
            if got.as_ref() != Ok(&want) {
                failures.push(format!("{at}: expected {want:?}, got {got:?}"));
            }
        } else {
            error_rows += 1;
            let ok = match r[3].strip_prefix("InvalidInput:") {
                Some(name) => {
                    matches!(&got, Err(Error::InvalidInput { name: n, .. }) if *n == name)
                }
                None => matches!(&got, Err(Error::NoConvergence { .. })),
            };
            if !ok {
                failures.push(format!("{at}: expected {}, got {got:?}", r[3]));
            }
        }
    }
    assert!(rows > 0, "integers.tsv: no rows of {function}");
    assert!(
        failures.is_empty(),
        "integers.tsv: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
    (rows, error_rows)
}
