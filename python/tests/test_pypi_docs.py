"""Given the PyPI page documents, when they are read, then links, URLs and examples are right."""

import re
import runpy
import sys
import tomllib
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
NAMES = ("python-install.md", "python-wheels.md", "python-notes.md")
DOCS = [ROOT / "docs" / name for name in NAMES]
BASE = "https://github.com/ricemath/ricemath-sampling/blob/main/"
URLS = {
    "Install": BASE + "docs/python-install.md",
    "Wheels": BASE + "docs/python-wheels.md",
    "Python notes": BASE + "docs/python-notes.md",
}
FORBIDDEN = ("factory-progress", "dev-0", "owner", "path/to/")
FENCE = re.compile(r"^```python\n(.*?)^```", re.DOTALL | re.MULTILINE)


@pytest.mark.parametrize("path", DOCS, ids=NAMES)
def test_file_exists_and_starts_with_heading(path: Path) -> None:
    """Given a document, then it exists and its first line starts with a heading."""
    assert path.read_text(encoding="utf-8").startswith("# ")


@pytest.mark.parametrize("path", DOCS, ids=NAMES)
def test_relative_links_exist(path: Path) -> None:
    """Given a relative link, then it points to an existing file."""
    text = path.read_text(encoding="utf-8")
    for target in re.findall(r"\]\(([^)]+)\)", text):
        if target.startswith(("http://", "https://", "#")):
            continue
        assert (path.parent / target.split("#")[0]).exists(), target


def test_pyproject_urls() -> None:
    """Given pyproject.toml, then project.urls has the keys with absolute https URLs."""
    data = tomllib.loads((ROOT / "python" / "pyproject.toml").read_text(encoding="utf-8"))
    urls = data["project"]["urls"]
    for key, value in URLS.items():
        assert urls[key] == value
    if (ROOT / "CHANGELOG.md").is_file():
        assert urls["Changelog"] == BASE + "CHANGELOG.md"
    assert all(value.startswith("https://") for value in urls.values())


def test_readme_links_the_documents() -> None:
    """Given python/README.md, then it links the three documents."""
    text = (ROOT / "python" / "README.md").read_text(encoding="utf-8")
    for url in URLS.values():
        assert url in text


@pytest.mark.parametrize("path", DOCS, ids=NAMES)
def test_forbidden_strings_are_absent(path: Path) -> None:
    """Given a document, then no forbidden string occurs in it."""
    text = path.read_text(encoding="utf-8")
    for word in FORBIDDEN:
        assert word not in text, word


@pytest.mark.parametrize("name", ["python-install.md", "python-notes.md"])
def test_python_blocks_run(name: str, tmp_path: Path) -> None:
    """Given a python block, then it runs without an error, unless it starts with # not run."""
    text = (ROOT / "docs" / name).read_text(encoding="utf-8")
    blocks = FENCE.findall(text)
    assert blocks
    if str(ROOT / "python") not in sys.path:
        sys.path.insert(0, str(ROOT / "python"))
    for block in blocks:
        if block.startswith("# not run"):
            continue
        script = tmp_path / "block.py"
        script.write_text(block, encoding="utf-8")
        runpy.run_path(str(script))
