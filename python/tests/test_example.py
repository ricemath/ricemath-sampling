"""Given the Python document, check its executable example and public API table."""

import re
import subprocess
import sys
from pathlib import Path

import ricemath_sampling as sampling

ROOT = Path(__file__).resolve().parents[2]


def output_block(document: str, example: str) -> str:
    """Require one marked, nonempty text block with a terminal newline."""
    marker = f"<!-- expected output of {example} -->"
    assert document.count(marker) == 1
    after = document.split(marker, 1)[1]
    match = re.match(r"\s*```text\n([^`]+)```", after)
    assert match is not None, "missing nonempty expected-output block"
    output = match.group(1)
    assert output.strip()
    assert output.endswith("\n")
    return output


def test_example_matches_documents() -> None:
    """Given the example, when run, then stdout equals both Python and C documents."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    expected = output_block(document, "python/examples/example.py")
    native = output_block(
        (ROOT / "docs/c-api.md").read_text(encoding="utf-8"), "capi/examples/example.c"
    )
    assert expected == native
    completed = subprocess.run(
        [sys.executable, "python/examples/example.py"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
        timeout=10,
    )
    assert completed.stdout == expected
    assert not completed.stderr


def test_document_covers_public_api() -> None:
    """Given the document, when read, then required sections and every export exist."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    for section in ("Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example"):
        assert f"## {section}\n" in document
    table = document.split("## API\n", 1)[1].split("## Threads\n", 1)[0]
    names = set(
        re.findall(
            r"`([A-Za-z_][A-Za-z_0-9]*)`",
            "\n".join(line for line in table.splitlines() if line.startswith("|")),
        )
    )
    exports = set(vars(sampling)["__all__"])
    assert exports <= names, exports - names
