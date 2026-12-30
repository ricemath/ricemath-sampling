//! Reads the release workflows in `.github/workflows/` and checks that each job installs the
//! programs it calls: every `LIB_` name that is used is defined, `cpanm` and `pytest` are installed
//! in an earlier step, and each job with `javac`, `java` or `mvn` has the setup-java step. The test
//! passes with a message when the folder is not there, because the crate package has no `.github/`.

use std::fs;
use std::path::Path;

const WORKFLOWS: [&str; 6] = [
    "cpan.yml",
    "maven.yml",
    "release.yml",
    "npm.yml",
    "wheels.yml",
    "nuget.yml",
];

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// Names that start with `LIB_` in a line.
fn lib_names(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = line;
    while let Some(i) = rest.find("LIB_") {
        let before_ok = rest[..i].chars().last().is_none_or(|c| !is_word(c));
        let tail = &rest[i..];
        let len = tail.find(|c: char| !is_word(c)).unwrap_or(tail.len());
        if before_ok && len > 4 {
            out.push(tail[..len].to_string());
        }
        rest = &tail[len.max(4)..];
    }
    out
}

fn defines(line: &str, name: &str) -> bool {
    line.trim_start()
        .strip_prefix(name)
        .is_some_and(|r| r.starts_with(':'))
}

fn calls(line: &str, program: &str) -> bool {
    let t = line.trim_start();
    if t.starts_with('#') {
        return false;
    }
    let mut rest = t;
    let mut idx = 0;
    while let Some(i) = rest.find(program) {
        let at = idx + i;
        let before = if at == 0 {
            ' '
        } else {
            t[..at].chars().last().unwrap_or(' ')
        };
        let after = t[at + program.len()..].chars().next().unwrap_or(' ');
        if matches!(before, ' ' | ';' | '&' | '|' | '(' | '"') && (after == ' ' || after == '\n') {
            return true;
        }
        idx = at + program.len();
        rest = &t[idx..];
    }
    false
}

/// Splits the text into jobs: (name, lines).
fn jobs(text: &str) -> Vec<(String, Vec<&str>)> {
    let mut out: Vec<(String, Vec<&str>)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line.starts_with("jobs:") {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        if line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':') {
            out.push((line.trim().trim_end_matches(':').to_string(), Vec::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push(line);
        }
    }
    out
}

fn check(file: &str, text: &str) -> Vec<String> {
    let mut errs = Vec::new();
    let all: Vec<&str> = text.lines().collect();
    for name in all.iter().flat_map(|l| lib_names(l)) {
        let defined = all.iter().any(|l| defines(l, &name));
        if !defined {
            let msg = format!("{file}: {name} is used and not defined");
            if !errs.contains(&msg) {
                errs.push(msg);
            }
        }
    }
    for (job, lines) in jobs(text) {
        let first = |pred: &dyn Fn(&str) -> bool| lines.iter().position(|l| pred(l));
        if let Some(c) =
            first(&|l| calls(l, "cpanm") && !l.contains("apt-get") && !l.contains("name:"))
        {
            let inst = first(&|l| l.contains("install -y cpanminus"));
            let env = first(&|l| l.contains("PERL5LIB=") && l.contains("GITHUB_ENV"));
            if inst.is_none_or(|i| i >= c) || env.is_none_or(|i| i >= c) {
                errs.push(format!(
                    "{file}: job {job} calls cpanm without an earlier install with PERL5LIB"
                ));
            }
        }
        if let Some(c) = first(&|l| calls(l, "-m pytest") || calls(l, "pytest")) {
            let inst = first(&|l| l.contains("pip install") && l.contains("pytest"));
            if inst.is_none_or(|i| i > c) {
                errs.push(format!(
                    "{file}: job {job} calls pytest without an earlier install"
                ));
            }
        }
        let java_use = first(&|l| {
            calls(l, "javac")
                || calls(l, "java")
                || calls(l, "mvn")
                || l.contains("java/test-jar.sh")
        });
        if let Some(c) = java_use {
            let setup = first(&|l| l.contains("actions/setup-java@"));
            if setup.is_none_or(|i| i >= c) {
                errs.push(format!(
                    "{file}: job {job} uses java or mvn without an earlier setup-java step"
                ));
            }
        }
        if lines.iter().any(|l| l.contains("JAVA_HOME_")) {
            errs.push(format!(
                "{file}: job {job} looks for a Java of the machine image"
            ));
        }
    }
    errs
}

#[test]
fn undefined_lib_name_fails_and_is_named() {
    let bad = "env:\n  LIB_A: 1\njobs:\n  j:\n    steps:\n      - run: echo \"$LIB_A $LIB_B\"\n";
    let errs = check("x.yml", bad);
    assert_eq!(
        errs,
        vec!["x.yml: LIB_B is used and not defined".to_string()]
    );
}

#[test]
fn missing_installs_fail() {
    let bad = "jobs:\n  j:\n    steps:\n      - run: cpanm --notest X\n      - run: python -m pytest -q\n      - run: mvn package\n";
    let errs = check("x.yml", bad);
    assert_eq!(errs.len(), 3, "{errs:?}");
    let good = "jobs:\n  j:\n    steps:\n      - run: |\n          sudo apt-get install -y cpanminus\n          echo \"PERL5LIB=x\" >> \"$GITHUB_ENV\"\n      - run: cpanm X\n      - run: pip install pytest\n      - run: python -m pytest\n      - uses: actions/setup-java@abc\n      - run: mvn package\n";
    assert_eq!(check("x.yml", good), Vec::<String>::new());
}

#[test]
fn release_workflows_install_what_they_call() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if !dir.is_dir() {
        println!("workflows check skipped: .github/workflows is not in this package");
        return;
    }
    let mut errs = Vec::new();
    for name in WORKFLOWS {
        let text = fs::read_to_string(dir.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"));
        errs.extend(check(name, &text));
    }
    assert!(errs.is_empty(), "{}", errs.join("\n"));
}
