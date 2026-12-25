//! Checks that every language page describes `stratified` with the order of its points.
//! It reads the Markdown pages under `docs/` (standard library only) and looks only inside the
//! `stratified` section of each page. The Result and Method text must not say that the points
//! come in random order or that the method mixes or shuffles the order.
#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};

/// Returns the lines of the section whose heading is `stratified`, ignoring case and backticks.
fn stratified_section(text: &str) -> Option<String> {
    let mut inside = false;
    let mut found = false;
    let mut out = String::new();
    for line in text.lines() {
        if let Some(heading) = line.strip_prefix("### ") {
            if inside {
                break;
            }
            let name = heading.trim().trim_matches('`');
            inside = name.eq_ignore_ascii_case("stratified");
            found |= inside;
        }
        if inside {
            out.push_str(line);
            out.push('\n');
        }
    }
    if found { Some(out) } else { None }
}

fn markdown_files(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("read docs directory") {
        let path = entry.expect("directory entry").path();
        if path.is_dir() {
            markdown_files(&path, found);
        } else if path.extension().is_some_and(|e| e == "md") {
            found.push(path);
        }
    }
}

/// Language READMEs outside `docs/` that also describe `stratified`. Each must have a section.
const README_PAGES: [&str; 6] = [
    "README.md",
    "cobol/README.md",
    "go/README.md",
    "java/README.md",
    "python/README.md",
    "wasm/js/README.md",
];

#[test]
fn stratified_text_on_every_language_page_says_points_are_in_order() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = manifest.join("docs");
    let mut files = Vec::new();
    markdown_files(&root, &mut files);
    files.sort();
    for readme in README_PAGES {
        files.push(manifest.join(readme));
    }

    let mut pages_with_section = 0;
    let mut problems = Vec::new();
    for path in &files {
        let text = fs::read_to_string(path).expect("read page");
        let Some(section) = stratified_section(&text) else {
            assert!(
                !README_PAGES.iter().any(|r| *path == manifest.join(r)),
                "{} has no stratified section",
                path.display()
            );
            continue;
        };
        pages_with_section += 1;
        let lower = section.to_ascii_lowercase();
        for banned in ["random order", "mixes the order", "shuffl"] {
            if lower.contains(banned) {
                problems.push(format!("{} contains {banned}", path.display()));
            }
        }
    }
    assert!(
        pages_with_section >= 5,
        "expected stratified sections on the language pages, found {pages_with_section}"
    );
    assert!(
        problems.is_empty(),
        "stratified text says the order is random: {problems:?}"
    );
}
