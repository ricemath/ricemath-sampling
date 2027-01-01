# Exact numbers: in the files of tools/exact_scope.txt a decimal literal passes only when
# its value is an integer or has a power of two as denominator (2.0, 0.125, 1e3), or when
# a mark allows it. Marks are `//` comments that start with one of:
#   cited: <source>            a measured or fitted number (rule g), on its line
#   cited-begin: <source>      ... until `// cited-end`
#   exact-ok: <reason>         a tolerance or limit of an algorithm, on its line
#   exact-ok-begin: <reason>   a table of constants (rule e) ... until `// exact-ok-end`
# A mark with no text after the colon stops the check. Code after `#[cfg(test)]` is not read.
"""Check that the scoped Rust files hold no rounded decimal text."""

from __future__ import annotations

import re
import sys
from fractions import Fraction
from pathlib import Path

SCOPE = "tools/exact_scope.txt"
NUMBER = re.compile(
    r"[A-Za-z_][A-Za-z0-9_]*"
    r"|0[xob][0-9A-Za-z_]+"
    r"|\d[\d_]*(?:\.\d[\d_]*)?(?:[eE][+-]?[\d_]*\d[\d_]*)?(?:_?f(?:32|64)|_?[iu](?:8|16|32|64|128|size))?"
)
SUFFIX = re.compile(r"_?(?:f32|f64)$")
MARKS = ("cited", "exact-ok")


def blank_raw(text: str, i: int) -> int:
    """Return the end of a raw string that starts at i, or -1 when there is none."""
    m = re.compile(r'b?r(#*)"').match(text, i)
    if not m:
        return -1
    end = text.find('"' + m.group(1), m.end())
    return len(text) if end < 0 else end + 1 + len(m.group(1))


def char_end(text: str, i: int) -> int:
    """Return the end of a character literal that starts at i, or -1 for a lifetime."""
    if text.startswith("'\\", i):
        j = text.find("'", i + 3)
        return -1 if j < 0 else j + 1
    if text.startswith("'", i + 2):
        return i + 3
    return -1


def string_end(text: str, i: int) -> int:
    """Return the end of a string that starts at the quote at i."""
    j = i + 1
    while j < len(text) and text[j] != '"':
        j += 2 if text[j] == "\\" else 1
    return min(j + 1, len(text))


def block_end(text: str, i: int) -> int:
    """Return the end of a nested block comment that starts at i."""
    depth, j = 0, i
    while j < len(text):
        if text.startswith("/*", j):
            depth, j = depth + 1, j + 2
        elif text.startswith("*/", j):
            depth, j = depth - 1, j + 2
            if depth == 0:
                return j
        else:
            j += 1
    return j


def skip_item(text: str, i: int) -> int:
    """Return the end of the string, char or block comment at i, or i when none starts."""
    c = text[i]
    prev_ident = i > 0 and (text[i - 1].isalnum() or text[i - 1] == "_")
    if c in "rb" and not prev_ident:
        end = blank_raw(text, i)
        if end > 0:
            return end
        if text.startswith('b"', i):
            return string_end(text, i + 1)
    if c == '"':
        return string_end(text, i)
    if c == "'":
        return max(char_end(text, i), i)
    if text.startswith("/*", i):
        return block_end(text, i)
    return i


def split_code(text: str) -> tuple[list[str], dict[int, str]]:
    """Return the code lines (literals blanked) and the `//` comment of each line."""
    out: list[str] = []
    comments: dict[int, str] = {}
    i, line = 0, 1
    while i < len(text):
        end = skip_item(text, i)
        if end > i:
            seg = text[i:end]
            out.append(re.sub(r"[^\n]", " ", seg))
            line += seg.count("\n")
            i = end
        elif text.startswith("//", i):
            end = text.find("\n", i)
            end = len(text) if end < 0 else end
            comments[line] = text[i + 2 : end]
            i = end
        else:
            out.append(text[i])
            line += text[i] == "\n"
            i += 1
    return "".join(out).split("\n"), comments


def is_decimal(tok: str) -> bool:
    """Tell whether a number token is a decimal literal."""
    if tok[0].isalpha() or tok[0] == "_" or re.match(r"0[xob]", tok):
        return False
    body = SUFFIX.sub("", tok)
    if body != tok:
        return True
    return bool(re.search(r"[.eE]", tok))


def is_exact(tok: str) -> bool:
    """Tell whether the value of a decimal literal is an integer or a binary fraction."""
    body = SUFFIX.sub("", tok).replace("_", "")
    den = Fraction(body).denominator
    return den & (den - 1) == 0


def parse_mark(comment: str) -> tuple[str, str] | None:
    """Return (mark, text) when the comment starts with a mark, else None."""
    c = comment.strip()
    for name in MARKS:
        for suffix in ("", "-begin"):
            if c.startswith(name + suffix + ":"):
                return name + suffix, c[len(name + suffix) + 1 :].strip()
        if c == name + "-end" or c.startswith(name + "-end "):
            return name + "-end", "x"
    return None


def line_tokens(code: str) -> list[str]:
    """Return the decimal literals of a code line."""
    found = []
    for m in NUMBER.finditer(code):
        tok, start = m.group(0), m.start()
        after_dot = start > 0 and code[start - 1] == "." and code[start - 2 : start] != ".."
        if after_dot:
            continue
        if is_decimal(tok) and not is_exact(tok):
            found.append(tok)
    return found


def ranges_state(mark: tuple[str, str] | None, state: dict[str, bool]) -> str | None:
    """Update the begin/end state; return an error text for an empty mark."""
    if mark is None:
        return None
    kind, text = mark
    if not text:
        return f"mark {kind} has no text"
    base = kind.removesuffix("-begin").removesuffix("-end")
    if kind.endswith("-begin"):
        state[base] = True
    elif kind.endswith("-end"):
        state[base] = False
    return None


def check_text(name: str, text: str) -> list[str]:
    """Return the error messages of one file text."""
    text = ("\n" + text).split("\n#[cfg(test)]\n", maxsplit=1)[0][1:]
    lines, comments = split_code(text)
    errors: list[str] = []
    state = {"cited": False, "exact-ok": False}
    for no, code in enumerate(lines, 1):
        mark = parse_mark(comments.get(no, ""))
        bad = ranges_state(mark, state)
        if bad:
            errors.append(f"{name}:{no}: {bad}")
        allowed = any(state.values()) or (mark is not None and mark[0] in MARKS)
        if allowed:
            continue
        errors += [
            f"{name}:{no}: literal {t} is not exact; use a fraction or mark"
            for t in line_tokens(code)
        ]
    return errors


def read_scope() -> list[str]:
    """Return the paths of the scope file; stop when a path is not a file."""
    paths = [p.strip() for p in Path(SCOPE).read_text().splitlines() if p.strip()]
    for p in paths:
        if not Path(p).is_file():
            print(f"{SCOPE}: {p} is not a file")
            sys.exit(1)
    return paths


CASES_PASS = [
    "1.0 / 3.0",
    "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
    "0.1; // cited: Smith 1990",
    "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
    "1e-18; // exact-ok: stop limit",
    "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
    "7 0xFF 0b1 0o7 1_000",
    "pair.0 + pair.1.0, 1..2, 1.max(2), 3u8",
    '"0.1" // 0.1\n/* a /* 0.1 */ 0.1 */ r#"0.3"# 1',
    "3f64 + 2_f32 + 1_000.5",
    "x\n#[cfg(test)]\n0.3",
    "fn f<'a>(x: &'a f64) {}",
]
CASES_FAIL = [
    "0.3333333333333333",
    "0.1_f64",
    "0.1f32",
    "1e-7",
    "2.5e-3",
    "3.1_41",
    "1_000.1",
    "1.1e0",
    "0.1; // cited:",
    "0.1; // exact-ok:",
    "// cited-begin:\n1",
    "// cited-end\n0.1",
    "0.1; // note: cited: x",
]


def self_test() -> int:
    """Run the in-memory cases; return the exit code."""
    ok = True
    for case in CASES_PASS:
        if check_text("t.rs", case):
            print(f"self-test: should pass: {case!r}")
            ok = False
    for case in CASES_FAIL:
        if not check_text("t.rs", case):
            print(f"self-test: should fail: {case!r}")
            ok = False
    msg = check_text("t.rs", "a\n0.3333333333333333")
    if msg != ["t.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"]:
        print(f"self-test: bad message {msg}")
        ok = False
    if ok:
        print("check_exact_numbers self-test: ok")
    return 0 if ok else 1


def main(argv: list[str]) -> int:
    """Run the self-test or the check of the scope."""
    if argv == ["--self-test"]:
        return self_test()
    errors: list[str] = []
    for path in read_scope():
        errors += check_text(path, Path(path).read_text())
    if errors:
        print("\n".join(errors))
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
