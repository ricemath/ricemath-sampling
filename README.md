# ricemath-sampling

Exact random sampling in Rust for `f32` and `f64`, from a random source that the caller gives: exact
uniform values (also with the full precision of the type near 0), unbiased integers and shuffles;
inversion samplers with two deep tails (exponential, Weibull, Gumbel, logistic, Cauchy, Pareto); normal
samples by a ziggurat with an exact tail; gamma, beta, chi-squared and Student t samples; exact Bernoulli
trials of any float probability and geometric samples; an exact alias table from integer weights; uniform
subsets, reservoirs and weighted reservoirs; stratified and Latin hypercube samples. `no_std`, no
allocation, no unsafe code, samples bit-identical on every platform (all transcendental math through
`libm`).

## Status: started, nothing published

The repository is seeded: the shared API, the exact uniform values, the ziggurat table, the oracle
fixtures of every planned function and the gate. The SkyBuild factory writes the other functions row by
row (`PLAN.md`). Nothing is on crates.io; the crate has `publish = false`.

Every sample replays bit for bit, or within a bound stated in its row, from a SplitMix64 seed against an
mpmath oracle at 60 digits (with an independent check of each method), against scipy or a numpy float64
mirror, and by properties. The fixtures include tail probabilities near `2^-64` on both sides, so a sampler
with a 53-bit uniform value or a `1 - u` form fails them.

```rust
use ricemath_sampling::{RandomSource, uniform_below, uniform_open};

/// The caller's generator (here a plain counter, for the example only).
struct Counter(u64);
impl RandomSource for Counter {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        self.0
    }
}

let mut rng = Counter(1);
let die = uniform_below(6, &mut rng).unwrap() + 1; // 1 to 6, unbiased
let u: f64 = uniform_open(rng.next_u64()); // in (0, 1), exact
assert!((1..=6).contains(&die) && u > 0.0 && u < 1.0);
```

Units: the crate is unit-neutral. A location, a scale and a sample have the unit of the quantity; a rate
has its inverse unit.

The crate overlaps the Rust crate `rand_distr`; `PLAN.md` states the gap that this crate fills (stated
tails and error, exact discrete methods, no allocation, fixtures, bindings). It does not depend on another
ricemath crate.

## Functions

The release row fills this table (function, what it gives, stated range, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
