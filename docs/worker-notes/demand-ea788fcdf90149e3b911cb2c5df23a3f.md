# demand-ea788fcdf90149e3b911cb2c5df23a3f: SAMPLING-PYTHON-PYO3-PYRMSAMPLING-1

Plan: new Cargo package python/pyo3 (cdylib, pinned pyo3 with abi3-py311), exception classes equal to
python/pyrmsampling/_errors.py, root workspace exclude, plain pytest tests (no pytest-bdd in this project).
First check: is pyo3 in the local cargo registry? The gate runs cargo --offline --locked.
