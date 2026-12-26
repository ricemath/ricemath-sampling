# Methods of src/directional.rs

## von_mises

Calculates an angle `x` in (-pi, pi] (radians) with density `exp(k cos(x - m)) / (2 pi I0(k))`, `m = location`,
`k = concentration`, `I0` the modified Bessel function of order 0.

Steps the code does (rejection; each try draws exactly two words `a` and `b`, both through `uniform_open`):

1. Check `location` finite and `0 <= concentration <= 1e15` and finite (`InvalidInput` with the name).
2. If `k < 1e-3`: propose `x = pi (2a - 1)` and accept when `b < exp(k (cos x - 1))`.
3. Else: with `q = 1/(4 k^2)`, `r1 = sqrt(1 + q)`, `s - 1 = 1/(2k) + q/(r1 + 1)`, propose
   `x = 2 atan(sqrt((s-1)/(s+1)) tan(pi (a - 1/2)))` (a wrapped Cauchy curve), set
   `y = k ((s - 1) + 2 sin(x/2)^2)` and accept when `b < y exp(1 - y)`.
4. After at most 10000 tries without acceptance the result is `Error::NoConvergence`.
5. The result is `location + x` brought into (-pi, pi] with a floor.

**Source.** The idea of a wrapped Cauchy proposal is the idea of Best and Fisher (1979), who are named in the
spec. Nobody read the paper for this register, so the work has `read: none` and the locator is missing. The
steps were derived for this crate; the full derivation is not written yet. This function stays in the gap
list.
