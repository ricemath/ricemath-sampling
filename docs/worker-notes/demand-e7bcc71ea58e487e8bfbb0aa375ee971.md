I will inspect the repository rules and the merged hypergeometric implementation.
I will fix the generator's reported import and annotation errors within the task scope.
I will run focused hypergeometric tests and the configured project gate, recording results here.
Reproduced all four Pyright findings before editing; matched existing generators' dynamic imports and TYPE_CHECKING annotation pattern. Next: Pyright, strict Ruff and focused Rust replay tests.
Pyright reports zero errors and strict Ruff passes. All three focused hypergeometric tests pass; the full gate has passed fixture/spec/lint checks and is proceeding through all Rust modes.
Complete: all four reported findings fixed; Pyright and strict Ruff pass, all three focused tests pass, and tools/gate.sh ends GATE GREEN (including no_std tests and microcontroller build). Only the task generator and these required notes were edited; no fixture values or protected implementation files changed.
