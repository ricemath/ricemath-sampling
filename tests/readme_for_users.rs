//! The README is the crate page on crates.io. These tests check that it starts with the crate name,
//! has the user sections in order and holds no text about the work on the repository.
#![cfg(test)]

const README: &str = include_str!("../README.md");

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

// Given the README, when its first line is read, then it is the crate name only.
#[test]
fn first_line_is_the_crate_name() {
    assert_eq!(README.lines().next(), Some("# ricemath-sampling"));
}

// Given the README, when the first paragraph is read, then it describes what the crate calculates.
#[test]
fn introduction_comes_first() {
    let intro = README
        .lines()
        .skip(1)
        .find(|line| !line.trim().is_empty())
        .unwrap_or("");
    assert!(!intro.starts_with('#'), "an introduction follows the title");
    assert!(intro.contains("random samples"), "intro: {intro}");
}

// Given the README, when its headings are read, then Install, Example and Citations come in order.
#[test]
fn user_sections_are_in_order() {
    let install = heading_at("## Install").expect("## Install");
    let example = heading_at("## Example").expect("## Example");
    let citations = heading_at("## Citations and licence").expect("## Citations and licence");
    assert!(install < example, "Install before Example");
    assert!(example < citations, "Example before Citations and licence");
    let add = README
        .find("cargo add ricemath-sampling")
        .expect("cargo add line");
    assert!(install < add && add < example, "cargo add is in Install");
    assert!(README.contains("ricemath-sampling = \"0.1\""));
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
    ] {
        assert!(!README.contains(banned), "README contains {banned:?}");
    }
}

// Given the README, when Other languages exists, then it comes after Example and has each language.
#[test]
fn other_languages_follow_the_example() {
    let Some(other) = heading_at("## Other languages") else {
        return;
    };
    let example = heading_at("## Example").expect("## Example");
    assert!(example < other, "Other languages after Example");
    let mut last = other;
    for (heading, doc) in [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ] {
        let at = heading_at(heading).unwrap_or_else(|| panic!("missing {heading}"));
        assert!(at > last, "{heading} is in order");
        let body = README[at..].split("\n#").next().unwrap_or("");
        let body = body.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(body.contains(&format!("]({doc})")), "{heading} links {doc}");
        assert!(
            body.contains("Status: complete, not yet published.")
                || body.contains("Status: partial."),
            "{heading} has a status"
        );
        last = at;
    }
}
