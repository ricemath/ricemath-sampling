"""Check of lint standard v1 (standard library only): python3 -I tools/lint/check_lints.py.

The rules R1 to R6 of the ricemath lint standard v1 (plan file 29, section 1.9):

R1 the root Cargo.toml holds the two [workspace.lints.*] tables exactly; every Cargo.toml of
   the workspace has `[lints]` `workspace = true` and no `[lints.*]` table; src/lib.rs has
   the feature-guarded unsafe policy and one exception on `mod simd`.
R2 tools/lint/clippy.toml, ruff.toml, clang-tidy.yaml and .cargo/config.toml equal the texts
   below (blank and `#` lines ignored); the compilerOptions of tsconfig.lint.json are equal.
R3 no `allow(` lint attribute (also in cfg_attr) in .rs files; each `expect(` attribute has
   `reason = "`; no noqa comment in .py files.
R4 per file, the lint names of `#[expect(..)]` / `#![expect(..)]` plus each NOLINT,
   NOLINTNEXTLINE, cppcheck-suppress and `//nolint:` marker, counted, equal
   tools/lint/baseline.txt (`<path> <count>` lines; the baseline only shrinks).
R5 tools/lint/ruff-baseline.toml holds only `extend = "ruff.toml"` and
   `[lint.extend-per-file-ignores]`; when ruff is on PATH, the (file, code) pairs of
   `ruff check --config tools/lint/ruff.toml` over the .py files of tools/ and tests/ equal its
   pairs.
R6 `--self-test`: a copy of the repository (no target/) passes, and fails after each of:
   `#[allow(dead_code)]` in src/lib.rs; pedantic set to "warn"; an unlisted
   `#[expect(clippy::unwrap_used, reason = "x")]` in src/.

Prints `check_lints: <path>: <fault>` for each fault and exits 1; else prints
`lint standard v1: ok, <N> baseline exceptions`.
"""

from __future__ import annotations

import asyncio
import json
import pathlib
import re
import shutil
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
SKIP = {"target", ".git", "node_modules"}

RUST_TABLE = """
[workspace.lints.rust]
rust_2018_idioms = { level = "deny", priority = -1 }
missing_docs = "deny"
missing_debug_implementations = "deny"
unreachable_pub = "deny"
trivial_casts = "deny"
trivial_numeric_casts = "deny"
unused_qualifications = "deny"
unsafe_op_in_unsafe_fn = "deny"
"""

CLIPPY_TABLE = """
[workspace.lints.clippy]
all = { level = "deny", priority = -1 }
pedantic = { level = "deny", priority = -1 }
many_single_char_names = "allow"
allow_attributes = "deny"
allow_attributes_without_reason = "deny"
cognitive_complexity = "deny"
dbg_macro = "deny"
expect_used = "deny"
float_cmp_const = "deny"
indexing_slicing = "deny"
lossy_float_literal = "deny"
multiple_unsafe_ops_per_block = "deny"
panic = "deny"
print_stderr = "deny"
print_stdout = "deny"
std_instead_of_core = "deny"
todo = "deny"
undocumented_unsafe_blocks = "deny"
unimplemented = "deny"
unreachable = "deny"
unwrap_used = "deny"
"""

CLANG_TIDY_CHECKS = (
    "-*", "bugprone-*", "cert-*", "clang-analyzer-*", "performance-*", "portability-*",
    "readability-*", "-bugprone-easily-swappable-parameters", "-readability-identifier-length",
    "-readability-magic-numbers", "-readability-math-missing-parentheses",
    "-readability-uppercase-literal-suffix", "-cert-err33-c",
    "-clang-analyzer-security.insecureAPI.DeprecatedOrUnsafeBufferHandling",
)

TEXTS = {
    "tools/lint/clippy.toml": """
cognitive-complexity-threshold = 20
too-many-lines-threshold = 80
too-many-arguments-threshold = 8
allow-unwrap-in-tests = true
allow-expect-in-tests = true
allow-panic-in-tests = true
allow-indexing-slicing-in-tests = true
allow-print-in-tests = true
""",
    "tools/lint/ruff.toml": """
line-length = 100
[lint]
select = ["ALL"]
"""
     'ignore = ["D203", "D213", "COM812", "ISC001", "N802", "N803", "N806", "PLR2004", '
     '"CPY001", "INP001", "S101", "T201"]\n',
    "tools/lint/clang-tidy.yaml": "\nChecks: '"
    + ",".join(CLANG_TIDY_CHECKS)
    + """'
WarningsAsErrors: '*'
HeaderFilterRegex: 'capi/'
CheckOptions:
  readability-function-cognitive-complexity.Threshold: 20
  readability-function-size.LineThreshold: 80
""",
    ".cargo/config.toml": """
[env]
CLIPPY_CONF_DIR = { value = "tools/lint", relative = true }
""",
}

TSCONFIG_OPTIONS = {
    "strict": True, "allowJs": True, "checkJs": True, "noEmit": True, "noUnusedLocals": True,
    "noUnusedParameters": True, "noImplicitReturns": True, "noFallthroughCasesInSwitch": True,
    "exactOptionalPropertyTypes": True, "noImplicitOverride": True, "target": "es2022",
    "lib": ["es2022", "dom"], "module": "nodenext", "moduleResolution": "nodenext", "types": [],
}

ALLOW_RE = re.compile(r"#!?\[\s*(?:cfg_attr\s*\([^\]]*?,\s*)?allow\s*\(")
EXPECT_RE = re.compile(r"#!?\[\s*(?:cfg_attr\s*\([^\]]*?,\s*)?expect\s*\(([^\]]*)\]", re.DOTALL)
MARKER_RE = re.compile(r"NOLINTNEXTLINE|NOLINT(?!NEXTLINE)|cppcheck-suppress|//nolint:")
NOQA_RE = re.compile(r"#\s*noqa", re.IGNORECASE)


def meaningful(text: str) -> list[str]:
    """Return the lines of a text that are not blank and not `#` comments, stripped."""
    out = []
    for line in text.splitlines():
        s = line.strip()
        if s and not s.startswith("#"):
            out.append(s)
    return out


def files(root: pathlib.Path, suffix: str) -> list[pathlib.Path]:
    """Return the files with a suffix below root, without target/, .git/, node_modules/."""
    found = []
    for path in sorted(root.rglob(f"*{suffix}")):
        rel = path.relative_to(root)
        if path.is_file() and not SKIP.intersection(rel.parts):
            found.append(path)
    return found


def table(text: str, header: str) -> list[str]:
    """Return the meaningful lines of a TOML table, the header line included."""
    lines = text.splitlines()
    out: list[str] = []
    inside = False
    for line in lines:
        s = line.strip()
        if s.startswith("["):
            inside = s == header
        if inside and s and not s.startswith("#"):
            out.append(s)
    return out


def rule_1(root: pathlib.Path, faults: list[str]) -> None:
    """R1: the lint tables, the [lints] tables and forbid(unsafe_code)."""
    cargo = root / "Cargo.toml"
    text = cargo.read_text(encoding="utf-8")
    for want in (RUST_TABLE, CLIPPY_TABLE):
        lines = meaningful(want)
        if table(text, lines[0]) != lines:
            faults.append(f"Cargo.toml: the table {lines[0]} differs from lint standard v1")
    for path in files(root, "Cargo.toml"):
        if path.name != "Cargo.toml":
            continue
        t = path.read_text(encoding="utf-8")
        rel = path.relative_to(root)
        if table(t, "[lints]") != ["[lints]", "workspace = true"]:
            faults.append(f"{rel}: needs [lints] with workspace = true and nothing else")
        if re.search(r"^\s*\[lints\.", t, re.MULTILINE):
            faults.append(f"{rel}: has its own [lints.*] table")
    lib = root / "src" / "lib.rs"
    text = lib.read_text(encoding="utf-8")
    policy = ('#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]\n'
              '#![cfg_attr(feature = "simd", deny(unsafe_code))]')
    exception = ('#[cfg(feature = "simd")]'
                 '#[cfg_attr(any(target_arch = "x86_64", target_arch = "aarch64"), '
                 'expect(unsafe_code, reason = "SIMD kernels: std::arch intrinsics, '
                 'scalar kernels are the reference"))]mod simd;')
    compact = lambda value: re.sub(r"\s+", "", value)
    if policy not in text or compact(exception) not in compact(text):
        faults.append("src/lib.rs: needs the guarded SIMD unsafe policy and module exception")
    exceptions = [(path, match) for path in files(root / "src", ".rs")
                  for match in EXPECT_RE.finditer(path.read_text(encoding="utf-8"))
                  if "unsafe_code" in match.group(1)]
    if len(exceptions) != 1 or exceptions[0][0] != lib:
        faults.append("src/: unsafe_code expect is permitted only once, on mod simd")



def rule_2(root: pathlib.Path, faults: list[str]) -> None:
    """R2: the lint configuration texts."""
    for rel, want in TEXTS.items():
        path = root / rel
        if not path.is_file():
            faults.append(f"{rel}: missing")
        elif meaningful(path.read_text(encoding="utf-8")) != meaningful(want):
            faults.append(f"{rel}: differs from lint standard v1")
    ts = root / "tools" / "lint" / "tsconfig.lint.json"
    if not ts.is_file():
        faults.append("tools/lint/tsconfig.lint.json: missing")
    elif json.loads(ts.read_text(encoding="utf-8")).get("compilerOptions") != TSCONFIG_OPTIONS:
        faults.append("tools/lint/tsconfig.lint.json: compilerOptions differ from lint standard v1")


def rule_3(root: pathlib.Path, faults: list[str]) -> None:
    """R3: no allow attribute, a reason on each expect, no noqa."""
    for path in files(root, ".rs"):
        text = path.read_text(encoding="utf-8")
        rel = path.relative_to(root)
        if ALLOW_RE.search(text):
            faults.append(f'{rel}: an allow attribute (use #[expect(lint, reason = "...")])')
        faults.extend(f"{rel}: an expect attribute without reason"
                      for m in EXPECT_RE.finditer(text) if 'reason = "' not in m.group(1))
    faults.extend(f"{path.relative_to(root)}: a noqa comment (use tools/lint/ruff-baseline.toml)"
                  for path in files(root, ".py")
                  if NOQA_RE.search(path.read_text(encoding="utf-8")))


def counts(root: pathlib.Path) -> dict[str, int]:
    """Return the exception count of each file (R4)."""
    out: dict[str, int] = {}
    for suffix in (".rs", ".c", ".h", ".go"):
        for path in files(root, suffix):
            text = path.read_text(encoding="utf-8")
            n = 0
            for m in EXPECT_RE.finditer(text):
                names = m.group(1).split("reason")[0]
                n += len([w for w in re.split(r"[\s,()]+", names) if w])
            n += len(MARKER_RE.findall(text))
            if n:
                out[str(path.relative_to(root))] = n
    return out


def baseline(root: pathlib.Path) -> dict[str, int]:
    """Return the lines of tools/lint/baseline.txt as a dict."""
    out = {}
    for line in (root / "tools" / "lint" / "baseline.txt").read_text(encoding="utf-8").splitlines():
        s = line.strip()
        if s and not s.startswith("#"):
            path, n = s.rsplit(None, 1)
            out[path] = int(n)
    return out


def rule_4(root: pathlib.Path, faults: list[str]) -> int:
    """R4: the exceptions equal the baseline; return their number."""
    have, want = counts(root), baseline(root)
    faults.extend(f"{path}: {have.get(path, 0)} exceptions, tools/lint/baseline.txt says "
                  f"{want.get(path, 0)}" for path in sorted(set(have) | set(want))
                  if have.get(path, 0) != want.get(path, 0))
    return sum(have.values())


def ruff_pairs_of_baseline(text: str) -> set[tuple[str, str]]:
    """Return the (file, code) pairs of the per-file-ignores table of ruff-baseline.toml."""
    pairs = set()
    for m in re.finditer(r'^"([^"]+)"\s*=\s*\[([^\]]*)\]', text, re.MULTILINE):
        for code in re.findall(r'"([A-Z]+[0-9]+)"', m.group(2)):
            pairs.add((m.group(1), code))
    return pairs


async def run_ruff_async(ruff: str, root: pathlib.Path, py: list[str]) -> str:
    """Run ruff (no shell) on the Python files `py` under `root`; return its standard output."""
    process = await asyncio.create_subprocess_exec(
        ruff, "check", "--config", "tools/lint/ruff.toml", "--output-format", "json", *py,
        cwd=root, stdout=asyncio.subprocess.PIPE, stderr=asyncio.subprocess.PIPE)
    out, _err = await process.communicate()
    return out.decode("utf-8")


def rule_5(root: pathlib.Path, faults: list[str]) -> None:
    """R5: the shape of ruff-baseline.toml, and its pairs when ruff is installed."""
    path = root / "tools" / "lint" / "ruff-baseline.toml"
    text = path.read_text(encoding="utf-8")
    keys = [s for s in meaningful(text) if not s.startswith('"')]
    if keys != ['extend = "ruff.toml"', "[lint.extend-per-file-ignores]"]:
        faults.append(
            "tools/lint/ruff-baseline.toml: only extend and [lint.extend-per-file-ignores]")
    ruff = shutil.which("ruff")
    if ruff is None:
        return
    py = [str(p.relative_to(root)) for d in ("tools", "tests") for p in files(root / d, ".py")
          if (root / d).is_dir()]
    if not py:
        return
    stdout = asyncio.run(run_ruff_async(ruff, root, py))
    found = {(str(pathlib.Path(r["filename"]).resolve().relative_to(root.resolve())), r["code"])
             for r in json.loads(stdout or "[]") if r.get("code")}
    want = ruff_pairs_of_baseline(text)
    faults.extend(f"{f}: ruff {c} fires, not in tools/lint/ruff-baseline.toml"
                  for f, c in sorted(found - want))
    faults.extend(f"{f}: ruff {c} is in tools/lint/ruff-baseline.toml but no longer fires"
                  for f, c in sorted(want - found))


def check(root: pathlib.Path) -> tuple[list[str], int]:
    """Run R1 to R5 on a repository; return the faults and the exception count."""
    faults: list[str] = []
    rule_1(root, faults)
    rule_2(root, faults)
    rule_3(root, faults)
    n = rule_4(root, faults)
    rule_5(root, faults)
    return faults, n


def self_test() -> list[str]:
    """R6: the copy passes, and each policy change makes it fail."""
    faults = []
    changes = [
        ("src/lib.rs", lambda t: t + "\n#[allow(dead_code)]\nfn self_test_a() {}\n"),
        ("Cargo.toml", lambda t: t.replace('pedantic = { level = "deny", priority = -1 }',
                                           'pedantic = { level = "warn", priority = -1 }')),
        ("src/lib.rs", lambda t: t + '\n#[expect(clippy::unwrap_used, reason = "x")]\nfn b() {}\n'),
        ("src/batch.rs", lambda t: t + '\n#[expect(unsafe_code, reason = "x")]\nfn b() {}\n'),
        ("src/lib.rs", lambda t: t.replace(
            '#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]', '#![deny(unsafe_code)]')),
        ("src/lib.rs", lambda t: t.replace('#[cfg(feature = "simd")]\n', '')),
        ("src/lib.rs", lambda t: t.replace(
            '#![cfg_attr(feature = "simd", deny(unsafe_code))]\n', '')),
    ]
    with tempfile.TemporaryDirectory() as tmp:
        base = pathlib.Path(tmp) / "copy"
        shutil.copytree(ROOT, base, ignore=shutil.ignore_patterns(*SKIP))
        if check(base)[0]:
            faults.append("self-test: the unchanged copy fails")
        for k, (rel, change) in enumerate(changes):
            work = pathlib.Path(tmp) / f"case{k}"
            shutil.copytree(base, work)
            path = work / rel
            path.write_text(change(path.read_text(encoding="utf-8")), encoding="utf-8")
            if not check(work)[0]:
                faults.append(f"self-test: change {k + 1} ({rel}) is not found")
    return faults


def main() -> None:
    """Run the check (or the self-test) and report."""
    if "--self-test" in sys.argv[1:]:
        faults = self_test()
        for f in faults:
            print(f"check_lints: {f}")
        if faults:
            sys.exit(1)
        print("lint standard v1: self-test ok (7 changes found)")
        return
    faults, n = check(ROOT)
    for f in faults:
        print(f"check_lints: {f}")
    if faults:
        sys.exit(1)
    print(f"lint standard v1: ok, {n} baseline exceptions")


if __name__ == "__main__":
    main()
