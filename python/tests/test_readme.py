"""Check that python/README.md is correct, runs and is fit for the PyPI page."""

import contextlib
import io
import re
import runpy
import sys
from pathlib import Path

PYTHON_DIR = Path(__file__).resolve().parents[1]
README = (PYTHON_DIR / "README.md").read_text(encoding="utf-8")
PYPROJECT = (PYTHON_DIR / "pyproject.toml").read_text(encoding="utf-8")


def _blocks() -> list[tuple[str, str | None]]:
    """Return each python block with the text block right after it, or None."""
    found = []
    pattern = r"```python\n(.*?)```(\n+```text\n(.*?)```)?"
    for match in re.finditer(pattern, README, re.DOTALL):
        found.append((match.group(1), match.group(3)))
    return found


def test_example_output_matches(tmp_path: Path) -> None:
    """Run every python block and compare its output with the block after it."""
    if str(PYTHON_DIR) not in sys.path:
        sys.path.insert(0, str(PYTHON_DIR))
    blocks = _blocks()
    assert len(blocks) > 40
    for index, (code, expected) in enumerate(blocks):
        script = tmp_path / f"readme_example_{index}.py"
        script.write_text(code, encoding="utf-8")
        buffer = io.StringIO()
        with contextlib.redirect_stdout(buffer):
            runpy.run_path(str(script))
        if expected is not None:
            assert buffer.getvalue() == expected, code


def test_section_order() -> None:
    """Keep the top sections in the agreed order."""
    heads = re.findall(r"^## (.+)$", README, re.MULTILINE)
    order = ["Install", "Quick start", "Functions", "Errors", "Number types",
             "Accuracy", "Release notes", "Help"]
    assert [h for h in heads if h in order] == order


def test_every_function_has_a_section() -> None:
    """Each public function has its own section with the fixed bullets."""
    init = (PYTHON_DIR / "pyrmathsampling" / "__init__.py").read_text(encoding="utf-8")
    names = re.findall(r"^def (\w+)\(", (PYTHON_DIR / "pyrmathsampling" / "_functions.py").read_text(encoding="utf-8"), re.MULTILINE)
    assert init and names
    for name in names:
        if name.startswith("_") or name.endswith("_f32"):
            continue
        assert f"### `{name}`" in README, name
    for label in ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"):
        assert README.count(f"- **{label}:**") >= 30


def test_pyproject_uses_readme_file() -> None:
    """Point the package metadata at the readme file."""
    assert 'readme = "README.md"' in PYPROJECT


def test_links_are_absolute() -> None:
    """PyPI does not resolve relative links."""
    targets = re.findall(r"\]\(([^)]*)\)", README)
    targets += re.findall(r"^\[[^\]]+\]:\s*(\S+)", README, re.MULTILINE)
    assert targets
    assert all(target.startswith(("https://", "#")) for target in targets)


def test_no_repository_text() -> None:
    """Keep work-tracking words and placeholders off the package page."""
    for text in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert text not in README
