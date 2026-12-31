"""Given the installed package, check the assistant description file that it carries."""

import json
from importlib.resources import files
from pathlib import Path

import pyrmathsampling as sampling

ROOT = Path(__file__).resolve().parents[2]


def test_package_has_assistant_json() -> None:
    """Given the package, when its resource is opened, then it equals docs/assistant/functions.json."""
    text = files("pyrmathsampling").joinpath("assistant.json").read_text(encoding="utf-8")
    assert text == (ROOT / "docs/assistant/functions.json").read_text(encoding="utf-8")
    data = json.loads(text)
    assert data["library"] == "pyrmathsampling"
    names = {entry["function"] for entry in data["functions"]}
    assert names <= set(vars(sampling)["__all__"])
    assert "normal" in names
