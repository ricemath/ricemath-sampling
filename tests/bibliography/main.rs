//! `tools/bibliography.py --check` fails, with the name, on each fault. Each test builds a small sample
//! tree in a temporary folder, writes the generated files, makes one fault and runs the check.
#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const WORKS: &str = "[smith2000]\nkind = \"paper\"\nauthors = [\"Smith, A.\"]\ntitle = \"A title\"\nyear = 2000\nchecked = \"no\"\n";
const FUNCS: &str = "[\"alpha\"]\nkind = \"derived\"\nmethod = \"docs/methods/demo.md#alpha\"\n";
const METHODS: &str =
    "# Methods\n\n## alpha\n\n**Derivation.** Written out here.\n\n## beta\n\nNo proof.\n";
const SRC: &str = "/// Alpha.\npub fn alpha() {}\n\n/// Beta.\npub fn beta() {}\n";

/// True when the tool is not in the tree (a packaged crate has no `tools/`).
fn skip() -> bool {
    !Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tools/bibliography.py")
        .exists()
}

fn put(root: &Path, path: &str, text: &str) {
    let target = root.join(path);
    fs::create_dir_all(target.parent().unwrap()).unwrap();
    fs::write(target, text).unwrap();
}

fn run(root: &Path, flag: &str) -> (bool, String) {
    let tool = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/bibliography.py");
    let out = Command::new("python3")
        .arg("-I")
        .arg(tool)
        .arg(flag)
        .arg("--root")
        .arg(root)
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    (out.status.success(), text)
}

/// A sample that passes: `alpha` is complete, `beta` is a gap.
fn sample(name: &str) -> PathBuf {
    let root: PathBuf =
        std::env::temp_dir().join(format!("bibliography_{name}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    put(&root, "src/demo.rs", SRC);
    put(&root, "docs/bibliography/works.toml", WORKS);
    put(&root, "docs/bibliography/functions.toml", FUNCS);
    put(&root, "docs/methods/demo.md", METHODS);
    put(&root, "docs/missing-citations.txt", "beta\tnext part\n");
    put(
        &root,
        "docs/bibliography/first-gaps.txt",
        "alpha\tstart\nbeta\tstart\n",
    );
    assert!(run(&root, "--write").0);
    root
}

fn append(root: &Path, path: &str, extra: &str) {
    let old = fs::read_to_string(root.join(path)).unwrap();
    put(root, path, &format!("{old}{extra}"));
}

fn fails_with(root: &Path, word: &str) {
    let (ok, text) = run(root, "--check");
    assert!(!ok, "the check must fail: {text}");
    assert!(text.contains(word), "the message must name {word}: {text}");
    let _ = fs::remove_dir_all(root);
}

#[test]
fn good_sample_passes() {
    if skip() {
        return;
    }
    let root = sample("good");
    assert_eq!(
        run(&root, "--check"),
        (true, "bibliography: ok\n".to_owned())
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn new_function_without_entry_fails_and_is_named() {
    if skip() {
        return;
    }
    let root = sample("noentry");
    append(
        &root,
        "src/demo.rs",
        "\n/// Gamma.\npub fn gamma_new() {}\n",
    );
    fails_with(&root, "gamma_new");
}

#[test]
fn incomplete_function_must_be_in_the_gap_list() {
    if skip() {
        return;
    }
    let root = sample("notcomplete");
    append(
        &root,
        "docs/bibliography/functions.toml",
        "\n[\"beta\"]\nkind = \"algorithm\"\nmethod = \"docs/methods/demo.md#beta\"\nrefs = [{ work = \"smith2000\", locator = \"missing\", read = \"none\", role = \"algorithm\" }]\n",
    );
    put(&root, "docs/missing-citations.txt", "");
    fails_with(&root, "beta: not complete");
}

#[test]
fn complete_function_in_the_gap_list_fails() {
    if skip() {
        return;
    }
    let root = sample("complete");
    append(&root, "docs/missing-citations.txt", "alpha\tstill open\n");
    fails_with(&root, "alpha: complete");
}

#[test]
fn gap_name_not_in_first_gaps_fails() {
    if skip() {
        return;
    }
    let root = sample("firstgaps");
    append(
        &root,
        "src/demo.rs",
        "\n/// Gamma.\npub fn gamma_new() {}\n",
    );
    append(
        &root,
        "docs/missing-citations.txt",
        "gamma_new\tnext part\n",
    );
    fails_with(&root, "gamma_new: gap name is not in first-gaps.txt");
}

#[test]
fn name_not_in_src_fails() {
    if skip() {
        return;
    }
    let root = sample("ghost");
    append(
        &root,
        "docs/bibliography/functions.toml",
        "\n[\"ghost\"]\nkind = \"same-as\"\nof = \"alpha\"\n",
    );
    fails_with(&root, "ghost: no such function in src/");
}

#[test]
fn ref_naming_no_work_fails() {
    if skip() {
        return;
    }
    let root = sample("nowork");
    append(
        &root,
        "docs/bibliography/functions.toml",
        "refs = [{ work = \"nobody1999\", locator = \"missing\", read = \"none\", role = \"see-also\" }]\n",
    );
    fails_with(&root, "nobody1999");
}

#[test]
fn via_without_a_work_key_fails() {
    if skip() {
        return;
    }
    let root = sample("via");
    append(
        &root,
        "docs/bibliography/functions.toml",
        "refs = [{ work = \"smith2000\", locator = \"p. 1\", read = \"via\", role = \"formula\" }]\n",
    );
    fails_with(&root, "needs `via`");
}

#[test]
fn missing_heading_fails() {
    if skip() {
        return;
    }
    let root = sample("heading");
    put(
        &root,
        "docs/methods/demo.md",
        "# Methods\n\n## beta\n\nNo proof.\n",
    );
    fails_with(&root, "alpha: method heading missing");
}

#[test]
fn direct_ref_without_locator_fails() {
    if skip() {
        return;
    }
    let root = sample("locator");
    append(
        &root,
        "docs/bibliography/functions.toml",
        "refs = [{ work = \"smith2000\", locator = \"missing\", read = \"direct\", role = \"formula\" }]\n",
    );
    fails_with(&root, "needs a locator");
}

#[test]
fn written_source_file_that_differs_fails() {
    if skip() {
        return;
    }
    let root = sample("written");
    let path = root.join("src/demo.rs");
    let text = fs::read_to_string(&path).unwrap();
    fs::write(&path, text.replace("/// # References", "/// # Other")).unwrap();
    fails_with(&root, "demo.rs: differs");
}

#[test]
fn check_writes_the_files_that_are_not_in_git() {
    if skip() {
        return;
    }
    let root = sample("made");
    append(&root, "docs/bibliography/works.bib", "% edited by hand\n");
    fs::remove_file(root.join("docs/pages/bibliography.md")).unwrap();
    let (ok, text) = run(&root, "--check");
    assert!(ok, "{text}");
    let bib = fs::read_to_string(root.join("docs/bibliography/works.bib")).unwrap();
    assert!(!bib.contains("edited by hand"));
    assert!(root.join("docs/pages/bibliography.md").is_file());
}

#[test]
fn spec_citation_may_not_say_more_than_the_register() {
    if skip() {
        return;
    }
    let root = sample("spec");
    put(
        &root,
        "spec/demo.yaml",
        "citations:\n  - source: \"Smith (2000)\"\n    work: smith2000\n    locator: \"p. 1\"\n    read: direct\n",
    );
    fails_with(&root, "says more than the register");
}
