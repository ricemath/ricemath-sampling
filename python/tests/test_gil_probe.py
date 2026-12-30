"""Given a fresh process, the import of the package leaves the GIL as it was."""

import multiprocessing
import sysconfig

from gil_probe import compare, values


def test_import_keeps_the_gil_state() -> None:
    """Given a fresh process, when the package is imported, then the GIL is as the build says."""
    with multiprocessing.get_context("spawn").Pool(1) as pool:
        seen = pool.apply(values)
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    assert compare(before=seen["before"], after=seen["after"], free_threaded=free) == ""
    if free:
        assert seen == {"before": False, "after": False}


def test_compare_finds_a_wrong_pair() -> None:
    """Given a wrong pair, when compared, then the fault is named."""
    assert compare(before=False, after=True, free_threaded=False) != ""
    assert compare(before=True, after=False, free_threaded=False) != ""
    assert compare(before=True, after=True, free_threaded=True) != ""
    assert compare(before=False, after=False, free_threaded=True) == ""
    assert compare(before=True, after=True, free_threaded=False) == ""
