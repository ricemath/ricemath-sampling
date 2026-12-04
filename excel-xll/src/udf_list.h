/* function, Excel id, shape, dimensionless argument names and help */
UDF(uniform_open, UNIFORM_OPEN, OPEN, "bits", "Return a uniform value on the open unit grid; dimensionless u64 bits.")
UDF(uniform_fine, UNIFORM_FINE, FINE, "rng", "Return a uniform value with full precision near zero; dimensionless u64 words, row by row.")
UDF(uniform_below, UNIFORM_BELOW, BELOW, "n,rng", "Return an unbiased dimensionless integer below n; dimensionless u64 words, row by row.")
UDF(alias_build, ALIAS_BUILD, ALIAS, "weights,threshold,alias,work", "Dimensionless integer weights and buffers; row result: total, thresholds, aliases, work.")
