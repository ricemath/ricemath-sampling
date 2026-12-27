//! On Linux the shared library has the SONAME libricemath_sampling_capi.so, and a program linked
//! with the full path of the file needs only that short name at run time.
#![cfg(all(test, target_os = "linux"))]
use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT: &str = "libricemath_sampling_capi.so";

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn find_shared_library() -> PathBuf {
    if let Some(path) = locate_shared_library() {
        return path;
    }
    // cargo test builds the rlib and the tests, not the cdylib: build it here, offline and locked.
    let status = Command::new(env!("CARGO"))
        .args([
            "build",
            "--offline",
            "--locked",
            "-p",
            "ricemath-sampling-capi",
            "--lib",
        ])
        .current_dir(repo_root())
        .status()
        .expect("cargo must run");
    assert!(status.success(), "building the shared library failed");
    locate_shared_library().unwrap_or_else(|| panic!("no {SHORT} after the build"))
}

fn locate_shared_library() -> Option<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(t) = std::env::var_os("CARGO_TARGET_DIR") {
        dirs.push(PathBuf::from(t));
    }
    dirs.push(repo_root().join("target"));
    for dir in dirs {
        for profile in ["debug", "release"] {
            let path = dir.join(profile).join(SHORT);
            if path.is_file() {
                return Some(path);
            }
        }
    }
    None
}

fn readelf_dynamic(path: &Path) -> String {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .expect("readelf must run");
    assert!(
        out.status.success(),
        "readelf -d failed on {}",
        path.display()
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn soname_of(dynamic: &str) -> Option<String> {
    dynamic
        .lines()
        .find(|l| l.contains("Library soname:"))
        .and_then(|l| l.split('[').nth(1))
        .and_then(|s| s.split(']').next())
        .map(str::to_owned)
}

fn needed_of(dynamic: &str) -> Vec<String> {
    dynamic
        .lines()
        .filter(|l| l.contains("(NEEDED)"))
        .filter_map(|l| l.split('[').nth(1)?.split(']').next().map(str::to_owned))
        .collect()
}

#[test]
fn shared_library_has_short_soname() {
    let lib = find_shared_library();
    let dynamic = readelf_dynamic(&lib);
    assert_eq!(soname_of(&dynamic).as_deref(), Some(SHORT), "{dynamic}");
}

#[test]
fn program_linked_by_full_path_needs_only_short_name() {
    let lib = find_shared_library();
    let dir = std::env::temp_dir().join(format!("ricemath-soname-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let exe = dir.join("smoke");
    let status = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(repo_root().join("capi/include"))
        .arg(repo_root().join("capi/tests/smoke.c"))
        .arg(&lib)
        .arg("-lm")
        .arg("-o")
        .arg(&exe)
        .status()
        .expect("cc must run");
    assert!(status.success(), "linking with the full path failed");
    let needed = needed_of(&readelf_dynamic(&exe));
    let _ = std::fs::remove_dir_all(&dir);
    assert!(needed.iter().any(|n| n == SHORT), "NEEDED is {needed:?}");
    assert!(
        needed.iter().all(|n| !n.contains('/')),
        "NEEDED has a path: {needed:?}"
    );
}
