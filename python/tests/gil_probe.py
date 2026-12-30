"""Print whether the GIL is on before and after the import of the package, as JSON.

Run it in a fresh process: `python gil_probe.py`. It prints `{"before": b, "after": a}`.
"""

import json
import sys


def gil_enabled() -> bool:
    """Return True when the interpreter holds a GIL (Python before 3.13 always does)."""
    probe = getattr(sys, "_is_gil_enabled", None)
    return True if probe is None else bool(probe())


def compare(before: bool, after: bool, free_threaded: bool) -> str:
    """Return an empty text when the pair is right, else the fault."""
    if free_threaded and (before or after):
        return f"free-threaded Python: the GIL is on (before {before}, after {after})"
    if before != after:
        return f"the import changed the GIL (before {before}, after {after})"
    return ""


def main() -> None:
    """Read the flag, import the package, read the flag again."""
    before = gil_enabled()
    import pyrmathsampling  # noqa: F401, PLC0415

    print(json.dumps({"before": before, "after": gil_enabled()}))


if __name__ == "__main__":
    main()
