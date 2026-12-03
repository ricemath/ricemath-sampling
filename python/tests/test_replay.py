"""Given the native fixture stream, replay every call with identical bits and errors."""

import os
import struct
from pathlib import Path


def test_fixture_rows_replay() -> None:
    """When every fixture is replayed, then results and error details match Rust."""
    assert False, "fixture replay is not implemented"
