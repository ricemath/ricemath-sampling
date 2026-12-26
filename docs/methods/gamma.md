# Methods of src/gamma.rs

Notation: `G(a)` is a gamma number of shape `a` and scale 1 (density `x^(a-1) exp(-x) / Gamma(a)`, `x > 0`). All
functions check their arguments first (`InvalidInput` with the argument name: finite and above 0) and give
`Error::NoValue` when the result is not finite.

## gamma

Calculates `x = scale * G(shape)` (`scale` and `x` in the same unit).

Steps of the private `unit_gamma(alpha)`:

1. If `alpha < 1`: `g = unit_gamma(alpha + 1)`, `lu = ln(U)` with `U = uniform_fine`, result `g * exp(lu / alpha)`
   (that is `g * U^(1/alpha)`).
2. Else `d = alpha - 1/3`, `c = 1/sqrt(9 d)`. Repeat at most 1000 rounds: `z = standard_normal`,
   `w = 1 + c z`; when `w > 0`: `v = w^3`, `u = uniform_fine`; accept when
   `ln(u) < z^2/2 + d - d v + d ln(v)` and return `d v`.
3. After 1000 rounds without acceptance: `Error::NoConvergence`.

**Source.** The steps are those of Marsaglia and Tsang (2000), who are named in the spec. Nobody read the paper
for this register: the work has `read: none` and the locator is missing. The function stays in the gap list.

## beta

Calculates `x / (x + y)` with `x = G(a)` drawn first and `y = G(b)`. The result is in [0, 1]. A zero sum is
`NoValue`.

**Derivation.** The joint density of `x` and `y` is `x^(a-1) e^-x y^(b-1) e^-y / (Gamma(a) Gamma(b))`. Put
`s = x + y` and `t = x / s`, so `x = s t`, `y = s (1 - t)` with Jacobian `s`. The density becomes
`s^(a+b-1) e^-s / Gamma(a+b) * t^(a-1) (1-t)^(b-1) / B(a, b)` after the constants are collected, with
`B(a, b) = Gamma(a) Gamma(b) / Gamma(a+b)`. It factors, so `t` has the beta density and is independent of `s`.

## chi_squared

Calculates `2 G(k/2)` with `k = degrees_of_freedom`.

**Derivation.** The chi-squared density with `k` degrees of freedom is `x^(k/2-1) e^(-x/2) / (2^(k/2) Gamma(k/2))`.
The gamma density with shape `k/2` and scale 2 is `x^(k/2-1) e^(-x/2) / (Gamma(k/2) 2^(k/2))`. They are equal,
so `2 G(k/2)` has the chi-squared law.

## student_t

Calculates `z / sqrt(v / nu)` with `nu = degrees_of_freedom`, `z = standard_normal` drawn first and `v = 2 G(nu/2)`
(a chi-squared number).

**Definition.** The Student t number with `nu` degrees of freedom is defined as a standard normal number divided
by the square root of an independent chi-squared number over its degrees of freedom. The function draws exactly
these two numbers.

## dirichlet

Calculates `g_i / sum(g)` with `g_i = gamma(alpha_i, 1)` drawn in index order. `alpha` is not empty and each entry
finite and above 0 (`InvalidInput` named `alpha`; `out` has the length of `alpha`); a zero or not finite sum is
`NoValue`.

**Derivation.** The same change of variables as for `beta`: with `s = sum(x_i)` and `t_i = x_i / s`, the joint
density `prod x_i^(alpha_i - 1) e^-x_i / Gamma(alpha_i)` has Jacobian `s^(k-1)` and becomes
`s^(sum(alpha) - 1) e^-s / Gamma(sum(alpha))` times the Dirichlet density
`prod t_i^(alpha_i - 1) Gamma(sum(alpha)) / prod Gamma(alpha_i)` on the simplex. It factors, so `t` has the
Dirichlet law.

## fisher_f

Calculates `(x / d1) / (y / d2)` with `x = chi_squared(d1)` drawn first and `y = chi_squared(d2)`.

**Definition.** The F number with `d1` and `d2` degrees of freedom is defined as the ratio of two independent
chi-squared numbers, each divided by its degrees of freedom. The function draws exactly these.
