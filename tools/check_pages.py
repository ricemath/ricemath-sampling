"""Check the user pages of ricemath-sampling (standard library only).

Run `python3 -I tools/check_pages.py` in the repository root, or add `--self-test`.
"""

import re
import sys
from pathlib import Path

BASE = "https://github.com/ricemath/ricemath-sampling/blob/main/"
LINKS = (
    ("Rust", "README.md"),
    ("Go", "go/README.md"),
    ("Python", "python/README.md"),
    ("JavaScript and TypeScript", "wasm/js/README.md"),
    ("C", "docs/c-api.md"),
    ("R", "r/README.md"),
    ("Perl", "docs/perl.md"),
    ("Java", "java/README.md"),
    ("Ada", "docs/ada.md"),
    ("Kotlin", "kotlin/README.md"),
    ("Fortran", "fortran/README.md"),
    ("MATLAB and Octave", "docs/matlab.md"),
    ("C# and .NET", "csharp/README.md"),
    ("Excel", "docs/excel.md"),
    ("PHP", "php/README.md"),
    ("Swift", "swift/README.md"),
    ("Visual Basic", "vb/README.md"),
    ("COBOL", "cobol/README.md"),
)
LANGUAGES = "**Languages:** " + " | ".join(f"[{a}]({BASE}{b})" for a, b in LINKS)
MARK = "<!-- user-page -->"
FOOTER = (
    "---\n**[justanyone.com](https://justanyone.com)** is the home page of "
    "Kevin J. Rice, who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({BASE}LICENSE-MIT) or the "
    f"[Apache Licence 2.0]({BASE}LICENSE-APACHE), at your option.\n\n{MARK}"
)
BANNED = (
    "factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
    "route O", "route X",
    "not yet published", "names no overlap",
)
PAGES = (
    "README.md", "python/README.md", "wasm/js/README.md", "go/README.md",
    "cobol/README.md", "fortran/README.md",
    "r/README.md", "java/README.md", "csharp/README.md",
    "kotlin/README.md", "php/README.md", "swift/README.md", "vb/README.md",
)
# Pages that must cover every function of docs/pages/functions.md,
# also the ones that the crate root does not re-export.
STRICT = ("fortran/README.md",)
SPECIAL = ("functions.md", "under-construction.md")
PREP = "<!-- package: in preparation -->"
PLAIN = re.compile(r"\*\*In plain words:\*\*(.*?)(?:\n\n|\Z)", re.DOTALL)


def norm(name: str) -> str:
    """Fold case and drop underscores."""
    return name.lower().replace("_", "")


def ws(text: str) -> str:
    """Collapse white space."""
    return " ".join(text.split())


def root_functions(lib: str) -> list[str]:
    """Return the snake_case names that the crate root re-exports."""
    names: list[str] = []
    for m in re.finditer(r"pub use \w+::(?:\{([^}]*)\}|(\w+));", lib):
        names += [n.strip() for n in (m.group(1) or m.group(2)).split(",")]
    return [n for n in names if re.fullmatch(r"[a-z][a-z0-9_]*", n)]


def plain_words(text: str) -> dict[str, str | None]:
    """Map each normalised ### name to its In plain words paragraph."""
    out: dict[str, str | None] = {}
    for block in re.split(r"\n(?=#{1,6} )", text):
        head = block.partition("\n")[0]
        if head.startswith("### "):
            cur = norm(re.sub(r"[`()]", "", head[4:]).split()[0])
            m = PLAIN.search(block)
            out[cur] = ws(m.group(1)) if m and ws(m.group(1)) else None
    return out


def check_functions(
    text: str, lib: str, name: str = "docs/pages/functions.md"
) -> list[str]:
    """Check that each root function has a header and a paragraph."""
    errs: list[str] = []
    have = plain_words(text)
    for fn in root_functions(lib):
        if norm(fn) not in have:
            errs.append(f"{name}: no ### header for function {fn}")
        elif have[norm(fn)] is None:
            errs.append(f"{name}: no In plain words paragraph for {fn}")
    return errs


def documented(text: str, names: set[str]) -> set[str]:
    """Return the function names that a page has a header for."""
    found: set[str] = set()
    for m in re.finditer(r"^#{1,6} (.*)$", text, re.MULTILINE):
        words = re.sub(r"[`()]", " ", m.group(1)).split()
        n = norm(words[0]) if words else ""
        if n not in names and n.startswith("new") and n[3:] in names:
            n = n[3:]
        if n in names:
            found.add(n)
    return found


def layout_errors(name: str, text: str) -> list[str]:
    """Check the Languages line, footer, release notes and banned text."""
    errs: list[str] = []
    if LANGUAGES not in text:
        errs.append(f"{name}: the Languages line is missing or changed")
    if FOOTER not in text:
        errs.append(f"{name}: the footer text is missing or changed")
    if Path(name).name not in SPECIAL and "## Release notes" not in text:
        errs.append(f"{name}: the ## Release notes section is missing")
    body = text.partition("\n## Technical notes")[0]
    errs += [
        f"{name}: banned text '{w}' outside ## Technical notes"
        for w in BANNED
        if w in body
    ]
    return errs


def function_errors(name: str, text: str, plain: dict[str, str | None]) -> list[str]:
    """Check the function sections and the exact plain words of a page."""
    names = set(plain)
    skip: set[str] = set()
    for m in re.finditer(r"^Not in this language: (.*)$", text, re.MULTILINE):
        skip |= {norm(n) for n in re.findall(r"[A-Za-z_]\w*", m.group(1))}
    seen = documented(text, names)
    flat = ws(text)
    errs = [
        f"{name}: no section for function {n} and no 'Not in this language' line"
        for n in sorted(names - seen - skip)
    ]
    for n in sorted(seen):
        want = plain[n] or ""
        if want not in flat:
            errs.append(f"{name}: plain words of {n} differ from functions.md")
    return errs


def check_page(name: str, text: str, plain: dict[str, str | None]) -> list[str]:
    """Check one page; a page without the user-page line is skipped."""
    if MARK not in text:
        return []
    errs = layout_errors(name, text)
    if Path(name).name not in SPECIAL and PREP not in text:
        errs += function_errors(name, text, plain)
    return errs


def run(root: Path) -> list[str]:
    """Check functions.md and every user page under root."""
    lib = (root / "src/lib.rs").read_text(encoding="utf-8")
    fn_text = (root / "docs/pages/functions.md").read_text(encoding="utf-8")
    errs = check_functions(fn_text, lib)
    keep = {norm(n) for n in root_functions(lib)}
    plain: dict[str, str | None] = {
        k: v for k, v in plain_words(fn_text).items() if k in keep
    }
    docs = [*root.glob("docs/*.md"), *root.glob("docs/pages/*.md")]
    every: dict[str, str | None] = {
        k: v for k, v in plain_words(fn_text).items() if v
    }
    for p in [*PAGES, *sorted(d.relative_to(root).as_posix() for d in docs)]:
        if (root / p).exists():
            want = every if p in STRICT else plain
            errs += check_page(p, (root / p).read_text(encoding="utf-8"), want)
    return errs


def self_test() -> None:
    """Check each fault and a good page."""
    lib = "pub use a::{foo_bar, baz, Thing};\npub use b::qux;\n"
    pw = "**In plain words:** Tells you "
    good = f"### `foo_bar`\n\n{pw}x.\n\n### baz\n\n{pw}y.\n\n### qux\n\n{pw}z.\n"
    assert not check_functions(good, lib)
    assert any("qux" in e for e in check_functions(good.partition("### qux")[0], lib))
    assert any("baz" in e for e in check_functions(good.replace(pw + "y.", ""), lib))
    plain = plain_words(good)
    page = (
        f"# T\n\n### FooBar\n\n{pw}x.\n\n### newBaz\n\n{pw}y.\n\n"
        f"Not in this language: qux\n\n## Release notes\n\n{LANGUAGES}\n\n{FOOTER}\n"
    )
    for ok in (page, page.replace(MARK, "")):
        assert not check_page("p.md", ok, plain)
    bad = {
        "no-languages": page.replace(LANGUAGES, "x"),
        "no-footer": page.replace("Copyright", "Copy"),
        "no-release": page.replace("## Release notes", "## Other"),
        "banned": page.replace("# T", "# T\n\nSee PLAN.md"),
        "changed": page.replace("you x.", "you w."),
        "missing": page.replace("Not in this language: qux", ""),
    }
    for case, text in bad.items():
        assert check_page("p.md", text, plain), case
    full = plain_words(good + f"\n### extra\n\n{pw}w.\n")
    assert not check_page("p.md", page.replace("qux", "qux, extra"), full)
    assert check_page("p.md", page, full), "strict set needs every function"
    prep = page.replace("Not in this language: qux", "").replace("### FooBar", "### Other")
    assert check_page("p.md", prep, plain), "a page with no function text is a fault"
    assert not check_page("p.md", prep.replace("# T\n", f"# T\n\n{PREP}\n"), plain)
    tn = page + "\n## Technical notes\n\nSee PLAN.md\n"
    assert not any("banned" in e for e in check_page("p.md", tn, plain))
    sys.stdout.write("self-test ok\n")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        self_test()
        sys.exit(0)
    problems = run(Path.cwd())
    sys.stdout.write("\n".join(problems or ["check_pages: ok"]) + "\n")
    sys.exit(1 if problems else 0)
