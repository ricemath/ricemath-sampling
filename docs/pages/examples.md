# Worked examples

These examples use repeatable bits to show how sampling functions fit into daily work.

## Roll a six-sided die

A game needs one integer from 0 through 5. `uniform_below` gives each face the same chance.

```rust
use ricemath_sampling::{RandomSource, uniform_below};
struct Four;
impl RandomSource for Four {
    fn next_u64(&mut self) -> u64 { 3 << 62 }
}
let face = uniform_below(6, &mut Four).unwrap();
println!("face={face}");
```

```python
import pyrmathsampling as sampling

face = sampling.uniform_below(6, iter([3 << 62]))
print(f"face={face}")
```

```text
face=4
```

The result is face 4, the fifth face when counted from 1.

## Model a one-in-four event

A reliability check needs a yes-or-no event with probability 1/4. `bernoulli_ratio` takes that probability as whole-number counts.

```rust
use ricemath_sampling::{RandomSource, bernoulli_ratio};
struct Zero;
impl RandomSource for Zero {
    fn next_u64(&mut self) -> u64 { 0 }
}
let failed = bernoulli_ratio(1, 4, &mut Zero).unwrap();
println!("event={failed}");
```

```python
from itertools import repeat
import pyrmathsampling as sampling

event = bool(sampling.bernoulli_ratio(1, 4, repeat(0)))
print(f"event={str(event).lower()}")
```

```text
event=true
```

The repeatable zero word falls inside the event's one-quarter share.

## Pick a weighted part

A work queue has three job types with weights 1, 3, and 6. `alias_sample` picks an index using those integer weights.

```rust
use ricemath_sampling::{RandomSource, alias_build, alias_sample};
struct Words(u8);
impl RandomSource for Words {
    fn next_u64(&mut self) -> u64 {
        self.0 += 1;
        3 << 62
    }
}
let weights = [1_u64, 3, 6];
let mut threshold = [0_u64; 3];
let mut alias = [0_u32; 3];
let mut work = [0_u32; 3];
let total = alias_build(&weights, &mut threshold, &mut alias, &mut work).unwrap();
let job = alias_sample(&threshold, &alias, total, &mut Words(0)).unwrap();
println!("job={job}");
```

```python
import pyrmathsampling as sampling

weights = [1, 3, 6]
threshold, alias, work = [0] * 3, [0] * 3, [0] * 3
total = sampling.alias_build(weights, threshold, alias, work)
job = sampling.alias_sample(threshold, alias, total, iter([3 << 62, 3 << 62]))
print(f"job={job}")
```

```text
job=2
```

The result selects job type 2, the third job type when counted from 1.
