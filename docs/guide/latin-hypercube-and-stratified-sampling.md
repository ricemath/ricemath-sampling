# Make a Latin hypercube or stratified sample

Fill a slice with stratified random values in [0, 1), or with n points of a Latin hypercube design in [0, 1)^d (space-filling design of experiments, Monte Carlo input sampling); values have no unit.
`stratified` puts one value in each of n equal strata. `latin_hypercube` does this in every coordinate (McKay, Beckman and Conover). See [citations](../../README.md#citations).

## Fill a stratified sample and a Latin hypercube

The counter is only for repeatability, not random generation. Supply independent uniform 64-bit words. `unwrap()` stops on errors; use `Result` handling in your application. Scale the output to your own units after the draw.

```rust
use ricemath_sampling::{RandomSource, latin_hypercube, stratified};
struct Counter(u64); // example only: use your own generator
impl RandomSource for Counter {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        self.0
    }
}
let mut rng = Counter(1);
let mut line = [0.0_f64; 4]; // n = 4 strata
stratified(&mut line, &mut rng).unwrap();
let mut points = [0.0_f64; 8]; // n = 4 points, d = 2 coordinates, point by point
let mut perm = [0_u32; 4]; // scratch, length n
latin_hypercube(4, &mut points, &mut perm, &mut rng).unwrap();
let edges = [0.0, 0.25, 0.5, 0.75, 1.0]; // strata edges for n = 4
for k in 0..4 {
    assert!((edges[k]..edges[k + 1]).contains(&line[k])); // one value per stratum
    let in_stratum = points
        .chunks(2)
        .filter(|p| (edges[k]..edges[k + 1]).contains(&p[0]))
        .count();
    assert_eq!(in_stratum, 1); // one point per stratum of coordinate 0
}
println!("line={line:?}, points={points:?}");
```

## Choose inputs and units

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `out` for `stratified` | none | Length n from 1 to below 2^32 | `InvalidInput` named `out` |
| `n` for `latin_hypercube` | points | 1 to below 2^32 | `InvalidInput` named `n` |
| `out` for `latin_hypercube` | none | Length at least n and a multiple of n; d is length / n | `InvalidInput` named `out` |
| `perm` | none | Length exactly n | `InvalidInput` named `perm` |
| `rng` | none | Independent uniform 64-bit words | Quality is not checked |

The output is point by point: point 0 is `out[0..d]`, point 1 is `out[d..2d]`, and so on.

## Handle errors and edge inputs

On `InvalidInput`, correct the named argument; inputs are checked in argument order, before any draw. `latin_hypercube` can return `NoConvergence` from its shuffle if an integer draw reaches its limit. A value can fall on a stratum boundary because of floating point rounding. Match errors with a wildcard arm because `Error` is non-exhaustive.

## Check accuracy

[Reported](../validation-report.json) worst route O differences, in units of `eps * scale`:

| Function | `f64` | `f32` |
|---|---|---|
| `stratified` | 3.398e-1 | 3.256e-1 |
| `latin_hypercube` | 4.327e-1 | 2.689e-1 |

Here `scale` is the fixture error scale. These measure fixture agreement, not the quality of your source. See the [stratified spec](../../spec/stratified.yaml) and the [grid spec](../../spec/stratified_grid.yaml).

## Related

See [random subsets](random-subsets-and-reservoir-sampling.md) for discrete designs, [uniform numbers and shuffle](uniform-random-numbers-integers-and-shuffle.md) for plain random permutations, and the [function index](../../README.md#function-index).
