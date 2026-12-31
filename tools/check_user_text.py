"""Check that user-facing text names no plan row, no task and no private file.

Standard library only. Run `python3 -I tools/check_user_text.py` in the repository root,
or add `--self-test`. The check reads README.md, CHANGELOG.md, */README.md, docs/*.md,
docs/pages/, docs/guide/, docs/validation/, the citation fields of spec/ and the doc
comments of src/. It does not read cobol/, code blocks, PROVENANCE.md, PLAN.md,
docs/planning/, docs/expansion/ or docs/sources/: names such as RM-...-OK are real COBOL
names there.
"""

import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Work notes in docs/ that no page links to. Each entry: folder and the reason it is not checked.
WORK_NOTES: dict[str, str] = {
    "worker-notes/": "run notes of an automated worker; no page links to them",
    "sverif/": "verification report of the factory; no page links to it",
    "mutants/": "raw mutation output; no page links to it",
}

PLAN_ROW = re.compile(r"plan rows?\b")
TASK_NAME = re.compile(r"SAMPLING-(?:[A-Z0-9]+-){2,}[A-Z0-9]+")
TASK_BEFORE = re.compile(r"\b(?:Row|task) SAMPLING-[A-Z0-9-]*")
REGISTRY_ABSENCE = re.compile(
    r"\bnot\s+(?:yet\s+)?(?:on|in)\s+(?:NuGet|Maven Central|npm|CPAN|PyPI|crates\.io)\b",
    re.IGNORECASE,
)
CODE_FENCE = re.compile(r"^\s*(```|~~~)")
DOC_COMMENT = re.compile(r"^\s*(//[/!]|#\s)")
SPEC_FIELDS = re.compile(r"^\s*(?:-\s+)?(source|via|read|locator|note):")
SKIPPED_PREFIXES = ("cobol/", "docs/planning/", "docs/expansion/", "docs/sources/")
SKIPPED_FILES = ("PROVENANCE.md", "PLAN.md")


def skipped(path: Path) -> bool:
    """Return True for the files and folders that the check does not read."""
    rel = path.relative_to(ROOT).as_posix()
    if rel.startswith(SKIPPED_PREFIXES) or rel in SKIPPED_FILES:
        return True
    return any(rel.startswith("docs/" + note) for note in WORK_NOTES)


def user_files() -> list[Path]:
    """Return the files that the check reads, in a fixed order."""
    files = [ROOT / "README.md", ROOT / "CHANGELOG.md"]
    files += sorted(ROOT.glob("*/README.md"))
    files += sorted((ROOT / "docs").glob("*.md"))
    for folder in ("docs/pages", "docs/guide", "docs/validation"):
        files += sorted((ROOT / folder).rglob("*.md"))
    files += sorted((ROOT / "spec").glob("*.yaml"))
    files += sorted((ROOT / "src").rglob("*.rs"))
    return [path for path in files if path.is_file() and not skipped(path)]


def checked_lines(path: Path) -> list[tuple[int, str]]:
    """Return (line number, text) of the lines of one file that the check reads."""
    lines: list[tuple[int, str]] = []
    in_fence = False
    text = path.read_text(encoding="utf-8").splitlines()
    for number, line in enumerate(text, 1):
        if path.suffix == ".yaml":
            if SPEC_FIELDS.match(line):
                lines.append((number, line))
        elif path.suffix == ".rs":
            if DOC_COMMENT.match(line):
                lines.append((number, line))
        elif CODE_FENCE.match(line):
            in_fence = not in_fence
        elif not in_fence:
            lines.append((number, line))
    return lines


def line_problems(text: str, *, check_registry: bool = True) -> list[str]:
    """Return the kinds of problem that one line of text has."""
    kinds: list[str] = []
    if PLAN_ROW.search(text):
        kinds.append("'plan row' is internal work-plan text")
    if TASK_NAME.search(text):
        kinds.append("a task name is internal work-plan text")
    if TASK_BEFORE.search(text):
        kinds.append("'Row' or 'task' before a task name is internal work-plan text")
    if check_registry and not text.lstrip().startswith("|") and REGISTRY_ABSENCE.search(text):
        kinds.append("a package is described as absent from its registry")
    return kinds


def problems(path: Path) -> list[str]:
    """Return one message per problem found in one file, with file and line."""
    rel = path.relative_to(ROOT).as_posix()
    return [
        f"{rel}:{number}: {kind}"
        for number, line in checked_lines(path)
        for kind in line_problems(line, check_registry=path.name != "CHANGELOG.md")
    ]


def self_test() -> None:
    """Check that the rules fail on the forbidden words and pass on a COBOL name."""
    cases = [
        ("plan row X in a page", True),
        ("the plan rows of the library", True),
        ("task SAMPLING-VON-MISES-RS was read", True),
        ("see SAMPLING-ALIAS-FROM-FLOAT-WEIGHTS here", True),
        ("the COBOL name RM-ADD-OK is real", False),
        ("the source is not read", False),
        ("The package is not on NuGet yet", True),
        ("| Other platforms | source package | not on PyPI yet |", False),
    ]
    failed = [text for text, expect in cases if bool(line_problems(text)) != expect]
    if failed:
        message = f"check_user_text self-test failed: {failed}"
        raise SystemExit(message)
    with tempfile.TemporaryDirectory(prefix="check-user-text-", dir=ROOT) as folder:
        page = Path(folder) / "README.md"
        page.write_text("The package is not on NuGet yet.\n", encoding="utf-8")
        found = problems(page)
        expected = "README.md:1: a package is described as absent from its registry"
        if len(found) != 1 or expected not in found[0]:
            message = "check_user_text self-test did not name the page"
            raise SystemExit(message)
    print(f"check_user_text self-test: {len(cases)} cases passed")


def main() -> None:
    """Run the self-test, then the check of the user files."""
    self_test()
    if "--self-test" in sys.argv:
        return
    files = user_files()
    found: list[str] = []
    for path in files:
        found += problems(path)
    if found:
        raise SystemExit("\n".join(found))
    print(f"check_user_text: {len(files)} files, no plan row or task name")


if __name__ == "__main__":
    main()
