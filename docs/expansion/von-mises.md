# Von Mises directions: new signatures, accuracy, and what was left out

Task SAMPLING-VON-MISES-RS. This page is for the later tasks that port the function to other
languages. It names the new signatures, the measured accuracy, and the items left out with the reason.

## New names (Rust crate `ricemath-sampling`, module `directional`)

```text
pub fn von_mises<T: Float, R: RandomSource>(location: T, concentration: T, rng: &mut R) -> Result<T, Error>
pub const SMALL_CONCENTRATION: f64 = 1e-3;
pub const MAX_CONCENTRATION: f64 = 1e15;
```

- `location`: finite (`InvalidInput`, name `location`). Units: radians.
- `concentration` (`k`): finite, `>= 0`, at most `1e15` (`InvalidInput`, name `concentration`). Units: none.
- Result: an angle in radians in `(-pi, pi]`.
- Each try draws exactly two words, both through `uniform_open`, so the word stream is the same on every platform.

## Method

- `k >= 1e-3`: rejection from a wrapped Cauchy proposal; the steps are in the module doc of `src/directional.rs`.
- `k < 1e-3` (including 0): uniform proposal on `(-pi, pi)` with acceptance `exp(k (cos x - 1))`. The acceptance is at least `exp(-2e-3)`.
- The try limit is 10 000; a source that never accepts ends with `NoConvergence`.

## Measured accuracy

Measured in the tests of `tests/directional.rs` (fixed seeds, 200 000 draws) and in one run of the same
seed for the acceptance rate:

| k | acceptance rate | variance times k |
|---|---|---|
| 0 | 1.000 | (uniform) |
| 0.001 | 1.000 | 0.0033 |
| 0.3 | 0.980 | 0.813 |
| 1 | 0.868 | 1.607 |
| 5 | 0.693 | 1.138 |
| 20 | 0.666 | 1.029 |
| 1000 | 0.657 | 1.001 |
| 1e15 | 0.657 | 1.001 |

- Mean of cos: within 5 standard errors of the quadrature value of `I1(k)/I0(k)` for k = 0, 0.3, 1, 5, 20.
- Chi-square with 20 equal-probability bins: below the 0.001 critical value (43.82, 19 degrees of freedom) for k = 0.1, 1, 10, 1000.
- Variance times k is within 3 % of 1 for k = 100 and 1000.
- Each new function agrees with the reference within the stated tolerance (see the tests).

## Reference values

The mean of cos x is checked against `I1(k)/I0(k)` from `tests/fixtures/von_mises.tsv`, written at 50
digits by the mpmath generator `tools/oracle/gen_von_mises.py` (route O; it shares no code with the
crate). The table is `tests/fixtures/von_mises.tsv`, listed in `tests/fixtures/MANIFEST` with its own
generator header; `tools/check_fixtures.py` accepts that header for this file only. The chi-square bin
edges come from a trapezoid quadrature of `exp(k (cos t - 1))` in the test file.

Route X (scipy float64) is not done: no scipy reference was written, so `spec/directional.yaml` says so.

## Left out, with the reason

- Uncertainty versions (`_u`, `_propagate`): the function is a random sampler; a first-order
  propagation rule for an angle drawn at random is not defined here.
- `_f32` versions: not needed. `von_mises` is generic over `f32` and `f64`, as the other samplers are.
- A `concentration` above `1e15`: rejected, because `2k` and the proposal lose their meaning.
- A closed-form inverse for the von Mises distribution: none exists in elementary functions, so the
  rejection method is used.
- Circular mean and circular variance helpers: not in the work list.

## Languages that have `von_mises` now

The C library has `rm_sampling_von_mises` and `rm_sampling_von_mises_f32`. These languages call them: C#, Java, Python, Perl, MATLAB and Octave (part 2), and R, Fortran, COBOL and the Excel XLL (part 3). The Excel XLL has the `f64` form only, as for every other function. Each language replays the mean of cos from `tests/fixtures/von_mises.tsv` within 5 standard errors and tests one invalid input.

Task SAMPLING-VON-MISES-NATIVE-PORTS: Go (`VonMises`), Ada (`Ricemath_Sampling.Directional.Von_Mises`), WebAssembly and JavaScript (`vonMises`, function 45) and the Excel add-in (`SAMPLING.VON_MISES`) have the function now. Each replays the mean of cos from `tests/fixtures/von_mises.tsv` within 5 standard errors and tests invalid input. Every language of the work list has the one Rust function; none is left out.
