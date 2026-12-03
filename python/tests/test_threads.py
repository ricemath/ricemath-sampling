"""Given private call state, concurrent fixture calls equal serial bits and errors."""

from concurrent.futures import ThreadPoolExecutor
from time import monotonic

import ricemath_sampling as sampling
from test_replay import FUNCTIONS, Row, fixture_rows, parameters, result_bits


def outcome(row: Row) -> tuple:
    """Run with fresh arguments; preserve bits and the complete error identity."""
    function = FUNCTIONS[row.name][0]
    if row.precision == "f32":
        function = getattr(sampling, function.__name__ + "_f32")
    params = parameters(row)
    try:
        result = function(**params)
    except sampling.SamplingError as error:
        return type(error), error.status, error.name
    return result_bits(row, params, result), 0, ""


def test_threads_equal_serial() -> None:
    """Given eight threads, when every R call runs four times, then serial bits agree."""
    start = monotonic()
    rows, count = fixture_rows()
    assert rows
    assert len(rows) == count
    assert {row.name for row in rows} == FUNCTIONS.keys()
    serial = [outcome(row) for row in rows]
    # The C library has no state. Each call owns its detail struct and buffers.
    # ctypes releases the GIL during C calls; Python callbacks reacquire it.
    with ThreadPoolExecutor(max_workers=8) as pool:
        for index, actual in enumerate(pool.map(outcome, rows * 4)):
            row = rows[index % count]
            assert actual == serial[index % count], (row.precision, row.name, row.case)
    assert monotonic() - start < 20, "thread replay must finish within 20 seconds"
