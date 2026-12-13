#!/usr/bin/env python3
"""Check the user pages of ricemath-sampling (standard library only).

Run `python3 -I tools/check_pages.py` in the repository root, or add `--self-test`.
"""
import glob
import os
import re
import sys

LANGUAGES = (
    "**Languages:** " + " | ".join(
        "[%s](https://github.com/ricemath/ricemath-sampling/blob/main/%s)" % (a, b) for a, b in [
            ("Rust", "README.md"), ("Go", "go/README.md"), ("Python", "python/README.md"),
            ("JavaScript and TypeScript", "wasm/js/README.md"), ("C", "docs/c-api.md"),
            ("R (under construction)", "docs/pages/under-construction.md#r"), ("Perl", "docs/perl.md"),
            ("Java (under construction)", "docs/pages/under-construction.md#java"),
            ("Ada (under construction)", "docs/pages/under-construction.md#ada"),
            ("Kotlin (under construction)", "docs/pages/under-construction.md#kotlin"),
            ("Fortran (under construction)", "docs/pages/under-construction.md#fortran"),
            ("MATLAB and Octave", "docs/matlab.md"),
            ("C# and .NET (under construction)", "docs/pages/under-construction.md#csharp"),
            ("Excel", "docs/excel.md"), ("PHP (under construction)", "docs/pages/under-construction.md#php"),
            ("Swift (under construction)", "docs/pages/under-construction.md#swift"),
            ("Visual Basic (under construction)", "docs/pages/under-construction.md#vb")]))
BASE = "https://github.com/ricemath/ricemath-sampling/blob/main/"
FOOTER = (
    "---\n**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](%sLICENSE-MIT) or the "
    "[Apache Licence 2.0](%sLICENSE-APACHE), at your option.\n\n<!-- user-page -->" % (BASE, BASE))
MARK = "<!-- user-page -->"
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture", "route O",
          "route X", "not yet published", "names no overlap"]
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md"]
SPECIAL = ("functions.md", "under-construction.md")


def norm(name):
    return name.lower().replace("_", "")


def ws(text):
    return " ".join(text.split())


def root_functions(lib):
    names = []
    for m in re.finditer(r"pub use \w+::(?:\{([^}]*)\}|(\w+));", lib):
        names += [n.strip() for n in (m.group(1) or m.group(2)).split(",")]
    return [n for n in names if re.fullmatch(r"[a-z][a-z0-9_]*", n)]


def plain_words(text):
    """Map normalised function name to its In plain words paragraph."""
    out, cur = {}, None
    for block in re.split(r"\n(?=#{1,6} )", text):
        head = block.split("\n", 1)[0]
        if head.startswith("### "):
            cur = norm(re.sub(r"[`()]", "", head[4:]).split()[0])
            m = re.search(r"\*\*In plain words:\*\*(.*?)(?:\n\n|\Z)", block, re.S)
            out[cur] = ws(m.group(1)) if m and ws(m.group(1)) else None
    return out


def check_functions(text, lib, name="docs/pages/functions.md"):
    errs, have = [], plain_words(text)
    for fn in root_functions(lib):
        if norm(fn) not in have:
            errs.append("%s: no ### header for function %s" % (name, fn))
        elif have[norm(fn)] is None:
            errs.append("%s: no In plain words paragraph for %s" % (name, fn))
    return errs


def documented(text, names):
    found = set()
    for m in re.finditer(r"^#{1,6} (.*)$", text, re.M):
        words = re.sub(r"[`()]", " ", m.group(1)).split()
        for w in words[:1]:
            n = norm(w)
            if n not in names and n.startswith("new") and n[3:] in names:
                n = n[3:]
            if n in names:
                found.add(n)
    return found


def check_page(name, text, plain):
    if MARK not in text:
        return []
    errs, base = [], os.path.basename(name)
    if LANGUAGES not in text:
        errs.append("%s: the Languages line is missing or changed" % name)
    if FOOTER not in text:
        errs.append("%s: the footer text is missing or changed" % name)
    if base not in SPECIAL and "## Release notes" not in text:
        errs.append("%s: the ## Release notes section is missing" % name)
    body = text.split("\n## Technical notes")[0] if "\n## Technical notes" in text else text
    for word in BANNED:
        if word in body:
            errs.append("%s: banned text '%s' outside ## Technical notes" % (name, word))
    if base in SPECIAL:
        return errs
    names = set(plain)
    skip = set()
    for m in re.finditer(r"^Not in this language: (.*)$", text, re.M):
        skip |= {norm(n) for n in re.findall(r"[A-Za-z_][A-Za-z0-9_]*", re.sub(r"[`]", "", m.group(1)))}
    seen = documented(text, names)
    flat = ws(text)
    for n in sorted(names):
        if n in seen:
            if plain[n] and plain[n] not in flat:
                errs.append("%s: the In plain words paragraph of %s differs from functions.md" % (name, n))
        elif n not in skip:
            errs.append("%s: no section for function %s and no 'Not in this language' line" % (name, n))
    return errs


def run(root):
    def read(p):
        with open(os.path.join(root, p), encoding="utf-8") as f:
            return f.read()
    fn_text = read("docs/pages/functions.md")
    errs = check_functions(fn_text, read("src/lib.rs"))
    plain = {k: v for k, v in plain_words(fn_text).items() if k in {norm(n) for n in root_functions(read("src/lib.rs"))}}
    files = PAGES + sorted(os.path.relpath(p, root) for p in glob.glob(os.path.join(root, "docs", "*.md")) +
                           glob.glob(os.path.join(root, "docs", "pages", "*.md")))
    for p in files:
        if os.path.exists(os.path.join(root, p)):
            errs += check_page(p, read(p), plain)
    return errs


def self_test():
    lib = "pub use a::{foo_bar, baz, Thing};\npub use b::qux;\n"
    good = "### `foo_bar`\n\n**In plain words:** Tells you x.\n\n### baz\n\n**In plain words:** Tells you y.\n\n### qux\n\n**In plain words:** Tells you z.\n"
    assert check_functions(good, lib) == []
    assert any("qux" in e for e in check_functions(good.split("### qux")[0], lib))
    assert any("baz" in e for e in check_functions(good.replace("**In plain words:** Tells you y.", ""), lib))
    plain = plain_words(good)
    page = "# T\n\n### FooBar\n\n**In plain words:** Tells you x.\n\n### newBaz\n\n**In plain words:** Tells you y.\n\nNot in this language: qux\n\n## Release notes\n\n%s\n\n%s\n" % (LANGUAGES, FOOTER)
    assert check_page("p.md", page, plain) == [], check_page("p.md", page, plain)
    assert check_page("p.md", page.replace(MARK, ""), plain) == []
    bad = {
        "no-languages": page.replace(LANGUAGES, "x"), "no-footer": page.replace("Copyright", "Copy"),
        "no-release": page.replace("## Release notes", "## Other"),
        "banned": page.replace("# T", "# T\n\nSee PLAN.md"),
        "changed": page.replace("Tells you x.", "Tells you w."),
        "missing": page.replace("Not in this language: qux", ""),
    }
    for case, text in bad.items():
        errs = check_page("p.md", text, plain)
        assert errs and all(e.startswith("p.md:") for e in errs), case
    tn = page.replace(FOOTER, "") + "\n" + FOOTER + "\n\n## Technical notes\n\nSee PLAN.md\n"
    assert not any("banned" in e for e in check_page("p.md", tn, plain))
    print("check_pages self-test: ok")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        self_test()
        sys.exit(0)
    problems = run(os.getcwd())
    for e in problems:
        print(e)
    if problems:
        sys.exit(1)
    print("check_pages: ok")
