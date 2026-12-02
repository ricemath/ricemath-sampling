This attempt addresses the sphere generator Pyright findings.
I will inspect the generator annotations and preserve its numerical methods and generated values.
I will run the focused sphere tests and the declared project gate after the fix.
Reproduced all five Pyright failures. Added TYPE_CHECKING imports, following the multivariate generator pattern; numerical code is unchanged.
Pyright reports zero errors and Ruff passes. Both sphere tests passed (5.38 seconds); the full project gate is running.
