"""Check that every handwritten public function in src/ keeps its rustdoc sections.

Required: `# Usage`, `# Examples`, `# See also`, and `# Errors` when the function returns Result.
Prints file:line and the missing sections; exit 1 when any is missing. Standard library only.
Run: python3 -I tools/lint/check_fn_docs.py [--self-test]
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
FN_RE = re.compile(r"^(\s*)pub\s+(?:const\s+)?(?:unsafe\s+)?fn\s+\w+")
SECTION_RE = re.compile(r"^\s*///\s*#\s+(.+?)\s*$")


def signature(lines: list[str], start: int) -> str:
    """Return the text of the signature from `start` up to the body or the semicolon."""
    parts = []
    for line in lines[start:]:
        parts.append(line)
        if "{" in line or line.rstrip().endswith(";"):
            break
    return " ".join(parts)


def check_text(text: str, name: str) -> list[str]:
    """Return a list of problem strings for one source text."""
    # Generated number forms inherit their documentation from the plain function.
    if Path(name).parts[:2] == ("src", "generated"):
        return []
    lines = text.splitlines()
    problems = []
    for i, line in enumerate(lines):
        if not FN_RE.match(line):
            continue
        sections = set()
        j = i - 1
        while j >= 0:
            s = lines[j].strip()
            if s.startswith("///"):
                m = SECTION_RE.match(lines[j])
                if m:
                    sections.add(m.group(1))
            elif s.startswith("#["):
                pass
            else:
                break
            j -= 1
        sig = signature(lines, i)
        head = sig.split("{")[0]
        need = ["Usage", "Examples", "See also"]
        if re.search(r"->\s*Result\b", head):
            need.insert(1, "Errors")
        missing = [n for n in need if n not in sections]
        if missing:
            names = ", ".join(f"# {m}" for m in missing)
            problems.append(f"{name}:{i + 1}: missing rustdoc section(s): {names}")
    return problems


def self_test() -> int:
    """Check required sections and the generated number-form exemption."""
    secs = "/// # Usage\n/// # Errors\n/// # Examples\n/// # See also\n"
    good = secs + "pub fn a() -> Result<(), E> {\n"
    bad = "/// # Usage\npub fn b() -> Result<(), E> {\n"
    ok = (
        check_text(good, "g") == []
        and len(check_text(bad, "b")) == 1
        and check_text(bad, "src/generated/alias.rs") == []
        and len(check_text(bad, "src/alias.rs")) == 1
        and len(check_text(bad.replace("fn b", "fn b_f32"), "src/alias.rs")) == 1
        and len(check_text(bad.replace("fn b", "fn b_ratio"), "src/alias.rs")) == 1
        and len(check_text(bad, "src/generated_other/alias.rs")) == 1
    )
    print("self-test ok" if ok else "self-test FAILED")
    return 0 if ok else 1


def main() -> int:
    """Scan src/ and report."""
    if "--self-test" in sys.argv:
        return self_test()
    problems = []
    for path in sorted((ROOT / "src").rglob("*.rs")):
        problems += check_text(path.read_text(encoding="utf-8"), str(path.relative_to(ROOT)))
    for p in problems:
        print(p)
    if problems:
        print(f"{len(problems)} public function(s) lack rustdoc sections")
        return 1
    print("function docs ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
