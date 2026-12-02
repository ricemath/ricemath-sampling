This attempt addresses the sphere generator Pyright findings.
I will inspect the generator annotations and preserve its numerical methods and generated values.
I will run the focused sphere tests and the declared project gate after the fix.
Reproduced all five Pyright failures. Added TYPE_CHECKING imports, following the multivariate generator pattern; numerical code is unchanged.
Pyright reports zero errors and Ruff passes. Both sphere tests passed (5.38 seconds); the full project gate is running.
Complete: all five reported type errors are fixed; Pyright and Ruff pass, both focused sphere tests pass, and tools/gate.sh ended GATE GREEN. Only the generator and this required work note changed.
