//! The README is the crate page on crates.io. These tests check that it starts with the crate name,
//! has the user sections in order, has a section for each root function and holds no text about the
//! work on the repository.
#![cfg(test)]

const README: &str = include_str!("../README.md");
const LIB: &str = include_str!("../src/lib.rs");

/// The byte offset of a line that is exactly `heading`, or `None`.
fn heading_at(heading: &str) -> Option<usize> {
    let mut offset = 0;
    for line in README.split_inclusive('\n') {
        if line.trim_end() == heading {
            return Some(offset);
        }
        offset += line.len();
    }
    None
}

/// The names of the functions that the crate root re-exports.
fn root_functions() -> Vec<&'static str> {
    let mut names = Vec::new();
    for statement in LIB.split("pub use ").skip(1) {
        let statement = statement.split(';').next().unwrap_or("");
        let list = statement.split(['{', '}']).nth(1).unwrap_or(statement);
        for name in list.split(',') {
            let name = name.trim().rsplit("::").next().unwrap_or("");
            let is_function = name.starts_with(|c: char| c.is_ascii_lowercase());
            if is_function && !name.contains(' ') {
                names.push(name);
            }
        }
    }
    names
}

// Given the README, when its first line is read, then it is the crate name only.
#[test]
fn first_line_is_the_crate_name() {
    assert_eq!(README.lines().next(), Some("# ricemath-sampling"));
}

// Given the README, when its start is read, then the Languages line and a plain description come
// before Install.
#[test]
fn languages_and_description_come_first() {
    let install = heading_at("## Install").expect("## Install");
    let languages = README.find("**Languages:**").expect("Languages line");
    let intro = README
        .find("This library makes random numbers")
        .expect("description");
    assert!(
        languages < intro && intro < install,
        "Languages, description, Install"
    );
    let before = &README[..install];
    assert!(
        before.contains("random samples"),
        "the description says what the crate makes"
    );
}

// Given the README, when its headings are read, then the user sections come in order.
#[test]
fn user_sections_are_in_order() {
    let order = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ];
    let mut last = 0;
    for heading in order {
        let at = heading_at(heading).unwrap_or_else(|| panic!("missing {heading}"));
        assert!(at > last, "{heading} is out of order");
        last = at;
    }
    let install = heading_at("## Install").expect("## Install");
    let quick = heading_at("## Quick start").expect("## Quick start");
    let add = README
        .find("cargo add ricemath-sampling")
        .expect("cargo add line");
    assert!(install < add && add < quick, "cargo add is in Install");
    assert!(README.contains("ricemath-sampling = \"0.1\""));
    assert!(README.contains("use ricemath_sampling::{RandomSource, normal};"));
    assert!(
        heading_at("## Other languages").is_none(),
        "the Languages line replaces it"
    );
}

// Given the README, when each root function is looked up, then it has a section with all the parts.
#[test]
fn each_function_has_a_full_section() {
    let names = root_functions();
    assert_eq!(names.len(), 27, "27 root functions: {names:?}");
    let functions = heading_at("## Functions").expect("## Functions");
    let errors = heading_at("## Errors").expect("## Errors");
    for name in names {
        let heading = format!("### `{name}`");
        let at = heading_at(&heading).unwrap_or_else(|| panic!("no section for {name}"));
        assert!(functions < at && at < errors, "{name} is in Functions");
        let section = README[at + heading.len()..]
            .split("\n#")
            .next()
            .unwrap_or("");
        for part in [
            "- **In plain words:** ",
            "- **Call:**",
            "- **Inputs:**",
            "| Name | Type | Unit | Meaning | Limits |",
            "- **Result:**",
            "- **Errors:**",
            "- **Example:**",
            "- **Method:**",
        ] {
            assert!(section.contains(part), "section of {name} has no {part:?}");
        }
        assert!(
            section.contains(&format!("pub fn {name}")),
            "{name} has its signature"
        );
        assert!(
            README.contains(&format!("[`{name}`](#{name})")),
            "the index links {name}"
        );
    }
}

// Given the README, when it is searched, then it has release notes, the footer and no status table.
#[test]
fn release_notes_and_footer() {
    assert!(README.contains("### Rust 0.1.1 (2026-12-09)"));
    assert!(README.contains("### Rust 0.1.0 (2026-12-08)"));
    let newest = README.find("### Rust 0.1.1").expect("0.1.1");
    let oldest = README.find("### Rust 0.1.0").expect("0.1.0");
    assert!(newest < oldest, "newest release first");
    assert!(README.contains(
        "[CHANGELOG.md](https://github.com/ricemath/ricemath-sampling/blob/main/CHANGELOG.md)"
    ));
    assert!(README.contains("https://github.com/ricemath/ricemath-sampling/issues"));
    assert!(README.contains("[justanyone.com](https://justanyone.com)"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice."));
    assert!(README.contains("MIT licence"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
    assert!(!README.contains("Status:"), "no progress table");
}

// Given the README, when its links are read, then each is absolute or inside the page.
#[test]
fn links_are_absolute_or_in_page() {
    for part in README.split("](").skip(1) {
        let target = part.split(')').next().unwrap_or("");
        assert!(
            target.starts_with("https://github.com/ricemath/ricemath-sampling/")
                || target.starts_with("https://justanyone.com")
                || target.starts_with('#'),
            "link {target}"
        );
    }
}

// Given the README, when it is searched, then no text about the work on the repository is left.
#[test]
fn no_repository_work_text() {
    for banned in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
        "not yet published",
    ] {
        assert!(!README.contains(banned), "README contains {banned:?}");
    }
}
