//! The C release workflow keeps its pins, targets and tag gate.
use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/../{path}", env!("CARGO_MANIFEST_DIR"))).unwrap_or_default()
}

fn check_workflow(w: &str) -> Result<(), String> {
    for t in ["'v*'", "'c-v*'", "workflow_dispatch:"] {
        if !w.contains(t) {
            return Err(format!("missing trigger {t}"));
        }
    }
    for line in w
        .lines()
        .filter(|l| l.trim_start().trim_start_matches("- ").starts_with("uses:"))
    {
        let spec = line.split("uses:").nth(1).unwrap_or("").trim();
        let sha = spec
            .split('@')
            .nth(1)
            .unwrap_or("")
            .split_whitespace()
            .next()
            .unwrap_or("");
        if sha.len() != 40 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(format!("unpinned: {line}"));
        }
    }
    for t in [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
        "SHA256SUMS.txt",
    ] {
        if !w.contains(t) {
            return Err(format!("missing {t}"));
        }
    }
    let rel = w.split("\n  release:").nth(1).ok_or("no release job")?;
    let cond = rel
        .lines()
        .find(|l| l.trim_start().starts_with("if:"))
        .ok_or("no release if")?;
    if !cond.contains("github.event_name == 'push'") || !cond.contains("refs/tags/") {
        return Err("release not gated on tag push".into());
    }
    Ok(())
}

#[test]
fn workflow_is_valid() {
    assert_eq!(
        check_workflow(&read(".github/workflows/c-release.yml")),
        Ok(())
    );
}

#[test]
fn check_fails_without_push_gate() {
    let w = read(".github/workflows/c-release.yml").replace("github.event_name == 'push'", "true");
    assert!(check_workflow(&w).is_err());
}

#[test]
fn check_fails_on_unpinned_action() {
    let w = read(".github/workflows/c-release.yml").replace(
        "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        "actions/checkout@v4",
    );
    assert!(check_workflow(&w).is_err());
}

#[test]
fn docs_have_prebuilt_section() {
    let d = read("docs/c-api.md");
    assert!(d.contains("## Prebuilt archives"));
    assert!(d.contains("https://github.com/ricemath/ricemath-sampling/releases"));
}

#[test]
fn platform_templates_are_local_and_portable() {
    for entry in fs::read_dir(format!(
        "{}/../.github/workflows",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("workflows")
    {
        let path = entry.expect("workflow entry").path();
        if !matches!(
            path.extension().and_then(|s| s.to_str()),
            Some("yml" | "yaml")
        ) {
            continue;
        }
        let text = fs::read_to_string(&path).expect("workflow text");
        for forbidden in ["macos-13", "macos-14", "-march=native", "target-cpu=native"] {
            assert!(!text.contains(forbidden), "{}: {forbidden}", path.display());
        }
        for line in text.lines().filter(|line| line.contains("uses:")) {
            assert!(!line.contains("/.github/workflows/"), "{line}");
        }
    }
    for name in ["release-ci", "wheels", "c-release"] {
        let workflow = read(&format!(".github/workflows/{name}.yml"));
        assert!(workflow.contains("LIB_CAPI_PACKAGE: ricemath-sampling-capi"));
        assert!(workflow.contains("GIT_CONFIG_KEY_1: core.eol"));
        assert!(!workflow.contains("ricemath-roots"));
        assert!(!workflow.contains("pyrmathroots"));
        let source = read(&format!("docs/sources/ci-template/{name}.yml"));
        assert!(source.contains("ricemath-roots"));
        if name == "wheels" {
            let matrix = |text: &str| {
                text.split("        include:\n")
                    .nth(1)
                    .expect("matrix")
                    .split("    steps:\n")
                    .next()
                    .expect("steps")
                    .to_owned()
            };
            assert_eq!(matrix(&workflow), matrix(&source));
        } else {
            assert_eq!(
                workflow,
                source
                    .replace("ricemath-roots", "ricemath-sampling")
                    .replace("ricemath_roots", "ricemath_sampling")
                    .replace("pyrmathroots", "pyrmathsampling")
                    .replace(
                        "LIB_REPLAY_EXAMPLE: catalog_results",
                        "LIB_REPLAY_EXAMPLE: fixture_results"
                    )
            );
        }
    }
}

#[test]
fn wheel_template_keeps_sampling_replay_and_platforms() {
    let wheels = read(".github/workflows/wheels.yml");
    for text in [
        "manylinux2014_x86_64",
        "manylinux2014_aarch64",
        "manylinux2014_i686",
        "musllinux_1_2_x86_64",
        "musllinux_1_2_aarch64",
        "windows-11-arm",
        "macos-15-intel",
        "macos-15",
        "RUSTUP_TOOLCHAIN=stable",
        "python/tests/test_replay.py",
        "RICEMATH_SAMPLING_PYO3=1",
        "RICEMATH_SAMPLING_RESULTS=",
        "fixture_results.tsv",
        "LIB_REPLAY_EXAMPLE: fixture_results",
        "https://pypi.org/p/pyrmathsampling",
    ] {
        assert!(wheels.contains(text), "missing {text}");
    }
    for text in ["--features catalog", "wheel_replay.py", "catalog_results"] {
        assert!(!wheels.contains(text), "pilot replay remains: {text}");
    }
    let release = read(".github/workflows/release-ci.yml");
    for job in ["\n  native:", "\n  musl:", "\n  emulated:"] {
        assert!(release.contains(job), "missing {job}");
    }
}

#[test]
fn wheel_publish_job_is_preserved() {
    let wheels = read(".github/workflows/wheels.yml");
    assert_eq!(
        wheels.split_once("  publish:\n").expect("publish job").1,
        r#"    name: publish to PyPI
    needs: wheels
    runs-on: ubuntu-24.04
    if: startsWith(github.ref, 'refs/tags/py-v')
    environment:
      name: pypi
      url: https://pypi.org/p/pyrmathsampling
    permissions:
      id-token: write
      contents: read
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
      - uses: actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2
        with:
          pattern: wheels-*
          merge-multiple: true
          path: dist
      - name: version check
        shell: bash
        env:
          TAG: ${{ github.ref_name }}
        run: |
          version=$(sed -n 's/^version = "\(.*\)"$/\1/p' python/pyproject.toml)
          if [ "$version" != "${TAG#py-v}" ]; then
            echo "python/pyproject.toml version '$version' differs from tag '$TAG'" >&2
            exit 1
          fi
      - name: check the file names in dist
        shell: bash
        run: |
          ls dist
          for file in dist/*; do
            case "$(basename "$file")" in
              pyrmathsampling-*) ;;
              *) echo "unexpected file in dist: $file" >&2; exit 1 ;;
            esac
          done
      - uses: pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3
        with:
          packages-dir: dist
"#
    );
}

#[test]
fn nuget_workflow_publishes_only_on_v_tags_with_pinned_actions() {
    let w = read(".github/workflows/nuget.yml");
    assert!(w.contains("tags: ['v*']"));
    assert!(!w.contains("c-v*") && !w.contains("py-v"));
    let publish = w.split_once("  publish:\n").expect("publish job").1;
    assert!(publish.contains("startsWith(github.ref, 'refs/tags/v')"));
    assert!(publish.contains("environment: nuget"));
    assert!(publish.contains("NUGET_API_KEY is not set"));
    assert!(publish.contains("already on NuGet"));
    assert_eq!(w.matches("environment:").count(), 1);
    for rid in [
        "linux-x64",
        "linux-arm64",
        "osx-x64",
        "osx-arm64",
        "win-x64",
    ] {
        assert!(w.contains(rid), "missing {rid}");
    }
    let mut uses = 0;
    for line in w.lines().filter(|l| l.trim_start().contains("uses:")) {
        uses += 1;
        assert!(!line.contains("ricemath/") && !line.contains("/.github/workflows/"));
        let sha = line
            .split('@')
            .nth(1)
            .expect("pin")
            .split_whitespace()
            .next()
            .expect("sha");
        assert!(
            sha.len() == 40 && sha.chars().all(|c| c.is_ascii_hexdigit()),
            "{line}"
        );
    }
    assert!(uses >= 4);
}

#[test]
fn nuget_package_metadata_matches_cargo_version() {
    let cargo = read("Cargo.toml");
    let version = cargo
        .lines()
        .find_map(|l| {
            l.strip_prefix("version = \"")
                .and_then(|v| v.strip_suffix('"'))
        })
        .expect("version");
    let proj = read("csharp/src/RiceMath.Sampling.csproj");
    assert!(proj.contains(&format!("<Version>{version}</Version>")));
    for t in [
        "<PackageId>RiceMath.Sampling</PackageId>",
        "<PackageLicenseExpression>MIT OR Apache-2.0</PackageLicenseExpression>",
        "<PackageReadmeFile>README.md</PackageReadmeFile>",
        "<RepositoryUrl>https://github.com/ricemath/ricemath-sampling</RepositoryUrl>",
        "<PackageProjectUrl>https://ricemath.com</PackageProjectUrl>",
        "<GenerateDocumentationFile>true</GenerateDocumentationFile>",
    ] {
        assert!(proj.contains(t), "missing {t}");
    }
    assert!(!proj.contains("PackageReference"));
}

#[test]
fn c_release_has_ten_archives_with_levels() {
    let w = read(".github/workflows/c-release.yml");
    let matrix = w
        .split("        include:\n")
        .nth(1)
        .and_then(|t| t.split("    runs-on:").next())
        .expect("matrix");
    assert_eq!(matrix.matches("- target:").count(), 10);
    assert_eq!(matrix.matches("level: baseline").count(), 6);
    for level in ["x86-64-v3", "x86-64-v4"] {
        assert_eq!(matrix.matches(&format!("level: {level}")).count(), 2);
    }
    assert!(matrix.contains("target: aarch64-pc-windows-msvc\n            os: windows-11-arm"));
    assert!(w.contains("-C target-cpu=$LEVEL -C target-feature=-fma"));
    assert!(w.contains("built and not run"));
    assert!(w.contains("-arch=$arch -host_arch=$arch"));
    assert!(w.contains("Microsoft.VisualStudio.Component.VC.Tools.ARM64"));
    assert!(w.contains("-eq 10"));
    assert!(!w.contains("-eq 5"));
    assert!(w.contains("RICEMATH_SAMPLING_LIB="));
    assert!(w.contains("test_replay.py"));
}

#[test]
fn docs_list_archives_normal_first() {
    let d = read("docs/c-api.md");
    let normal = d
        .find("-x86_64-unknown-linux-gnu` | `x86_64-unknown-linux-gnu` | baseline")
        .expect("normal row");
    let v3 = d
        .find("x86-64-v3` | `x86_64-unknown-linux-gnu`")
        .expect("v3 row");
    assert!(normal < v3);
    assert!(d.contains("/lib64/ld-linux-x86-64.so.2 --help"));
    assert!(d.contains("aarch64-pc-windows-msvc"));
}
