//! Each function with a section in `docs/pages/functions.md` is in `docs/validation-report.json`
//! or in `NOT_IN_REPORT` with a reason.
#![cfg(test)]

const PAGE: &str = include_str!("../docs/pages/functions.md");
const REPORT: &str = include_str!("../docs/validation-report.json");

/// Functions with no row-wise reference data in the report, and why. A page must not call
/// them "checked against reference values".
const NOT_IN_REPORT: &[(&str, &str)] = &[
    (
        "von_mises",
        "checked by the mean of cos against I1(k)/I0(k) (tests/fixtures/von_mises.tsv) and by a chi-square test: statistical, no per-row value or error rows",
    ),
    (
        "uniform_open_batch",
        "batch form of uniform_open (Rust only); checked as equal to the scalar calls, which are in the report",
    ),
    (
        "stratified_batch",
        "batch form of stratified (Rust only); checked as equal to the scalar calls, which are in the report",
    ),
    (
        "batch_kernel",
        "helper that runs a batch of draws; it has no reference rows of its own",
    ),
];

/// The names of the `### \`name\`` sections of the functions page.
fn documented() -> Vec<&'static str> {
    PAGE.lines()
        .filter_map(|l| l.strip_prefix("### `")?.strip_suffix('`'))
        .collect()
}

/// The names in the `"function"` keys of the report.
fn reported() -> Vec<&'static str> {
    REPORT
        .split("\"function\":\"")
        .skip(1)
        .filter_map(|s| s.split('"').next())
        .collect()
}

// Given the page and the report, when each documented function is looked up, then it is in the report or in the list.
#[test]
fn every_documented_function_is_in_the_report_or_listed() {
    let (report, docs) = (reported(), documented());
    assert!(docs.len() > 20, "page sections not found");
    let missing: Vec<_> = docs
        .iter()
        .filter(|d| !report.contains(d) && !NOT_IN_REPORT.iter().any(|(n, _)| n == *d))
        .collect();
    assert!(
        missing.is_empty(),
        "neither in the report nor in NOT_IN_REPORT: {missing:?}"
    );
}

// Given the list, when a name is also in the report, then it is an error; a reason is never empty.
#[test]
fn the_list_has_reasons_and_no_reported_name() {
    let (report, docs) = (reported(), documented());
    for (name, reason) in NOT_IN_REPORT {
        assert!(!reason.trim().is_empty(), "{name}: no reason");
        assert!(
            !report.contains(name),
            "{name} is in the report and in NOT_IN_REPORT"
        );
        assert!(docs.contains(name), "{name} has no section on the page");
    }
}
