"""Check that user-facing text names no plan row, no task and no private file (standard library only).

Run `python3 -I tools/check_user_text.py` in the repository root, or add `--self-test`.
The check reads README.md, CHANGELOG.md, */README.md, docs/*.md, docs/pages/, docs/guide/,
docs/validation/, the citation fields of spec/ and the doc comments of src/.
It does not read cobol/, code blocks, PROVENANCE.md, PLAN.md, docs/planning/, docs/expansion/
or docs/sources/: names such as RM-...-OK are real COBOL names there.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Work notes in docs/ that no page links to. Each entry: file name and the reason it is not checked.
WORK_NOTES = {
    "worker-notes/": "run notes of an automated worker; no page links to them",
    "sverif/": "verification report of the factory; no page links to it",
    "mutants/": "raw mutation output; no page links to it",
}

PLAN_ROW = re.compile(r"plan rows?\b")
TASK_NAME = re.compile(r"SAMPLING-(?:[A-Z0-9]+-){2,}[A-Z0-9]+")
TASK_BEFORE = re.compile(r"\b(?:Row|task) SAMPLING-[A-Z0-9-]*")
CODE_FENCE = re.compile(r"^\s*(```|~~~)")
DOC_COMMENT = re.compile(r"^\s*(//[/!]|///|#\s)")
SPEC_FIELDS = re.compile(r"^\s*(?:-\s+)?(source|via|read|locator|note):")


def user_files():
    files = [ROOT / "README.md", ROOT / "CHANGELOG.md"]
    files += sorted(ROOT.glob("*/README.md"))
    files += sorted((ROOT / "docs").glob("*.md"))
    for folder in ("docs/pages", "docs/guide", "docs/validation"):
        files += sorted((ROOT / folder).rglob("*.md"))
    files += sorted((ROOT / "spec").glob("*.yaml"))
    files += sorted((ROOT / "src").rglob("*.rs"))
    return [path for path in files if path.is_file() and not skipped(path)]


def skipped(path):
    rel = path.relative_to(ROOT).as_posix()
    if rel.startswith(("cobol/", "docs/planning/", "docs/expansion/", "docs/sources/")):
        return True
    if rel in ("PROVENANCE.md", "PLAN.md"):
        return True
    return any(rel.startswith("docs/" + note) for note in WORK_NOTES)


def text_lines(path):
    """Yield (line number, text) of the lines that are checked: no code blocks, no non-citation spec lines."""
    rel = path.relative_to(ROOT).as_posix()
    in_fence = False
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if path.suffix == ".yaml":
            if SPEC_FIELDS.match(line):
                yield number, line
            continue
        if path.suffix == ".rs":
            if DOC_COMMENT.match(line):
                yield number, line
            continue
        if CODE_FENCE.match(line):
            in_fence = not in_fence
            continue
        if not in_fence:
            yield number, line


def problems(path):
    found = []
    for number, line in text_lines(path):
        rel = path.relative_to(ROOT).as_posix()
        if PLAN_ROW.search(line):
            found.append(f"{rel}:{number}: 'plan row' is internal work-plan text")
        if TASK_NAME.search(line):
            found.append(f"{rel}:{number}: a task name is internal work-plan text")
        if TASK_BEFORE.search(line):
            found.append(f"{rel}:{number}: 'Row' or 'task' before a task name is internal work-plan text")
    return found


def self_test():
    cases = [
        ("plan row X in a page", True),
        ("the plan rows of the library", True),
        ("task SAMPLING-VON-MISES-RS was read", True),
        ("see SAMPLING-ALIAS-FROM-FLOAT-WEIGHTS here", True),
        ("the COBOL name RM-ADD-OK is real", False),
        ("the source is not read", False),
    ]
    failed = []
    for text, expect in cases:
        hit = bool(PLAN_ROW.search(text) or TASK_NAME.search(text) or TASK_BEFORE.search(text))
        if hit != expect:
            failed.append(text)
    if failed:
        raise SystemExit(f"check_user_text self-test failed: {failed}")
    print(f"check_user_text self-test: {len(cases)} cases passed")


def main():
    if "--self-test" in sys.argv:
        self_test()
        return
    self_test()
    found = []
    for path in user_files():
        found += problems(path)
    if found:
        raise SystemExit("\n".join(found))
    print(f"check_user_text: {len(user_files())} files, no plan row or task name")


if __name__ == "__main__":
    main()
