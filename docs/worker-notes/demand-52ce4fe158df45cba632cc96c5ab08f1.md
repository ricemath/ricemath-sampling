Continue existing WebAssembly gate implementation; preserve packet scope and fixture sources.
Investigate native fixture replay failure for latin_hypercube and formatting gate findings.
Fix allowed implementation files, prove focused checks and negative checks, then run tools/gate.sh.
Baseline example reproduced; inspecting packed-call word handling and fixture dimensions before the minimal fix.
Baseline failed with 216 rows: Latin hypercube dimensions and error-row stream positions are incorrect. Fixed both mappings; rerunning native replay.
Focused run still finds invalid special-case rows. Preserving fixture error conventions and malformed-output cases; no fixture changes.
Fixed Latin hypercube length, sequential overflow rows, deterministic error calls, zero-source sphere rows, and short error-field names. Checking remaining native replay failures.
Native replay now supports large grids through exponential/binary word-count search. Added optional Cholesky output length to exercise the fixture badlower row; default ABI calls stay unchanged.
Focused checks now cover optional Cholesky output length and all existing wasm tests. Next: restore-and-fail mutation checks, then the full declared gate.
