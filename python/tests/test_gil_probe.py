"""Given a fresh process, the import of the package leaves the GIL as it was."""

import json
import os
import subprocess
import sys
import sysconfig
from pathlib import Path

from gil_probe import compare

PROBE = Path(__file__).with_name("gil_probe.py")


def test_import_keeps_the_gil_state() -> None:
    """Given a fresh process, when the package is imported, then the GIL state is as the build says."""
    done = subprocess.run(
        [sys.executable, str(PROBE)],
        capture_output=True,
        text=True,
        check=True,
        env=os.environ,
        timeout=30,
    )
    seen = json.loads(done.stdout.strip().splitlines()[-1])
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    assert compare(seen["before"], seen["after"], free) == ""
    if free:
        assert seen == {"before": False, "after": False}


def test_compare_finds_a_wrong_pair() -> None:
    """Given a wrong pair, when compared, then the fault is named."""
    assert compare(False, True, False) != ""
    assert compare(True, False, False) != ""
    assert compare(True, True, True) != ""
    assert compare(False, False, True) == ""
    assert compare(True, True, False) == ""
