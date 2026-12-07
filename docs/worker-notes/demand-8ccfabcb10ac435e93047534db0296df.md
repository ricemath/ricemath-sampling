# Worker notes: SAMPLING-PYTHON-PYO3-PYRMSAMPLING-2

Plan: export every public function of the ctypes package pyrmsampling from python/pyo3 (pyo3 0.30.1, abi3),
grouped by source module, same names/params/defaults, buffer-protocol slices, allow_threads for pure math,
errors via part (a) classes. Add plain pytest parity test (no pytest-bdd: owner rule 0) and update .pyi stubs.
If time runs out, stop at a full source module and record the remaining modules.

- start: reading python/ layout and ctypes package.
