# demand-5fd3e161 notes
Task: rename python/ricemath_sampling to python/pyrmsampling, add wheel packaging (pyproject.toml, setup.py), _lib loading in _native.py,
gate wheel step, wheels.yml workflow, docs Install section.
Why: owner wants the package on PyPI as platform wheels named pyrmsampling.
- renamed package and imports; next: _native load, pyproject, setup.py
- added pyproject.toml, setup.py, _lib load; next: build wheel locally
- wheel builds locally (py3-none-linux_x86_64); added gate step; next: run step body, workflow, docs
- added wheels.yml and docs; next: full gate
- gate-prerequisites.mjs forbids new SKIPPED paths; made setuptools+wheel a required prerequisite; rerun gate
- check_lints rejects noqa; setup.py now uses Command.spawn; rerun gate
- 2026-12-07T19:12:20Z launcher: no commit for 60 s; 302 s elapsed. Files changed so far: .github/workflows/wheels.yml, README.md, docs/python.md, docs/worker-notes/demand-5fd3e161b0fa4476afe04f6e1da10ad9.md, python/.gitignore, python/README.md, python/examples/example.py, python/pyproject.toml, python/pyrmsampling/__init__.py, python/pyrmsampling/__init__.pyi, python/pyrmsampling/_errors.py, python/pyrmsampling/_functions.py.
- stratified_grid failed: target/CACHEDIR.TAG missing because I made target/ before cargo; restored tag, rerun gate
