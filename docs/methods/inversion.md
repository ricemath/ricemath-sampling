# Methods of src/inversion.rs

Common steps of the six functions (the private helpers `tail` and `energy`). Notation: `U(0,1)` is a uniform
number in the open interval (0, 1); `ln1p(x) = ln(1 + x)`.

1. The inputs are checked before any draw: `rate`, `shape` and `scale` must be finite and above 0; `location`
   must be finite (`InvalidInput` with the argument name).
2. One word `w` gives the side: `upper = (w >> 63) = 1`. Then `v = uniform_fine(rng)` and `p = v / 2`, so `p` is in
   (0, 1/2) with the full relative precision of the type near 0.
3. The energy is `e = -ln(p)` on the upper side and `e = -ln1p(-p)` on the lower side.
4. A result that is not finite is `Error::NoValue`.

The two sides together make a uniform number `u` in (0, 1): `u = p` on the lower side and `u = 1 - p` on the
upper side, each side with probability 1/2 and `p` uniform on (0, 1/2). So `u` is uniform on (0, 1), and the
quantile function is applied to `u` without computing `1 - u`. On the lower side `-ln(1 - u) = -ln1p(-p)`;
on the upper side `-ln(1 - u) = -ln(p)`. Each function gives the exact map.

## exponential

Calculates a waiting time `x = e / rate` with density `rate * exp(-rate * x)` for `x > 0` (`rate` in 1/unit, `x` in
units).

**Derivation.** The distribution function is `F(x) = 1 - exp(-rate x)`. Solving `u = F(x)` gives
`x = -ln(1 - u) / rate`. With the steps above, `-ln(1 - u)` is `e`: on the lower side `u = p` so
`-ln(1 - p) = -ln1p(-p)`; on the upper side `1 - u = p` so it is `-ln(p)`. If `u` is uniform on (0, 1), then
`P(x <= t) = P(u <= F(t)) = F(t)`, which is the distribution function. Range: `rate` finite and above 0.
Errors: `InvalidInput` named `rate`; `NoValue` when the result is not finite.

## weibull

Calculates `x = scale * e^(1/shape)` with `F(x) = 1 - exp(-(x/scale)^shape)`, `x > 0` (`scale` and `x` in the same
unit, `shape` without unit).

**Derivation.** Solve `u = 1 - exp(-(x/scale)^shape)`: `(x/scale)^shape = -ln(1 - u) = e`, so
`x = scale * e^(1/shape)`. The step is the same as for `exponential`. Code: `scale * e.powf(1 / shape)`.
Range: `shape` and `scale` finite and above 0. Errors: `InvalidInput` named `shape` or `scale` (in this order);
`NoValue` for a result that is not finite.

## gumbel

Calculates `x = location - scale * ln(g)` with `F(x) = exp(-exp(-(x - location)/scale))` (the maximum type).

**Derivation.** Solve `u = exp(-exp(-z))` with `z = (x - location)/scale`: `-ln(u) = exp(-z)`, so
`z = -ln(-ln(u))` and `x = location - scale * ln(-ln(u))`. Here `g = -ln(u)`. On the lower side `u = p` and
`g = -ln(p)`; on the upper side `u = 1 - p` and `g = -ln(1 - p) = -ln1p(-p)`. In the code this is
`energy(!upper, p)`, which gives exactly these two values. Range: `location` finite, `scale` finite and above 0.
Errors: `InvalidInput` named `location`, then `scale`; `NoValue` for a result that is not finite.

## logistic

Calculates `x = location + scale * ln(u / (1 - u))` with `F(x) = 1 / (1 + exp(-(x - location)/scale))`.

**Derivation.** Solve `u = 1/(1 + exp(-z))`: `exp(-z) = (1 - u)/u`, so `z = ln(u/(1 - u))`. On the lower side
`u = p` and `z = ln(p) - ln1p(-p) = d`. On the upper side `u = 1 - p` and `z = ln(1 - p) - ln(p) = -d`.
So `x = location + scale * d` (lower) and `x = location - scale * d` (upper), as in the code.
Range and errors as for `gumbel`.

## cauchy

Calculates `x = location + scale * tan(pi (u - 1/2))` with `F(x) = 1/2 + atan((x - location)/scale)/pi`.

**Derivation.** Solve `u = 1/2 + atan(z)/pi`: `z = tan(pi (u - 1/2))`. On the lower side `u = p` and
`tan(pi (p - 1/2)) = -1/tan(pi p)`, so `x = location - scale / tan(pi p)`. On the upper side `u = 1 - p` and
`tan(pi (1/2 - p)) = 1/tan(pi p)`, so `x = location + scale / tan(pi p)`. The code computes
`c = scale / tan(pi p)` and subtracts it (lower) or adds it (upper). Range and errors as for `gumbel`.

## pareto

Calculates `x = scale * exp(e / shape)` with `F(x) = 1 - (scale/x)^shape` for `x >= scale`.

**Derivation.** Solve `u = 1 - (scale/x)^shape`: `(scale/x)^shape = 1 - u`, so
`x = scale * (1 - u)^(-1/shape) = scale * exp(-ln(1 - u)/shape) = scale * exp(e/shape)`. Range: `shape` and
`scale` finite and above 0. Errors: `InvalidInput` named `shape` or `scale`; `NoValue` when the result
overflows (a small `shape`).
