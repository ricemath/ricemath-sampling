"""Given four threads, replay rows give the bits of one thread; the GIL stays off."""

import importlib
import sys
from concurrent.futures import ThreadPoolExecutor

from test_replay import fixture_rows
from test_threads import outcome


def test_four_threads_equal_one_thread() -> None:
    """Given four threads, when they run the replay rows, then each result has the serial bits."""
    rows, count = fixture_rows()
    assert rows
    assert len(rows) == count
    serial = [outcome(row) for row in rows]
    with ThreadPoolExecutor(max_workers=4) as pool:
        results = list(pool.map(outcome, rows * 4))
    for index, actual in enumerate(results):
        row = rows[index % count]
        assert actual == serial[index % count], (row.precision, row.name, row.case)


def test_import_keeps_the_gil_state_off() -> None:
    """Given a GIL that is off, when the module imports, then the GIL stays off."""
    checker = getattr(sys, "_is_gil_enabled", None)
    if checker is None or checker():
        return
    importlib.import_module("pyrmathsampling._native_pyo3")
    assert not checker()
