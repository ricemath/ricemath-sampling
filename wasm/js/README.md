# @ricemath/sampling

This package calculates random numbers from random words that you supply. It gives normal, exponential, gamma, beta and other distributions, alias tables, reservoir sampling and Latin hypercube sampling. Every number comes from the packaged `.wasm` file. The JavaScript code computes nothing.

## Install

```sh
npm install @ricemath/sampling
```

Use Node 22 or later. The package is an ES module only.

## Example (Node)

```js
import { load } from '@ricemath/sampling';

// Without an argument, load() reads the sampling.wasm file of the package.
const m = await load();
// Random words come from your own generator. Here they are three fixed words.
const words = [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn];
console.log(m.version);
// Output: 0.1.1
console.log(m.f64.normal(0, 1, words));
// Output: 1.6004459762362668
console.log(m.f64.exponential(2, words));
// Output: 0.46402251474585177
console.log(m.f64.uniformBelow(10n, words));
// Output: 6n
```

## Example (browser)

`load()` with no argument looks for `sampling.wasm` next to `sampling.js`. A browser fetches that file. When a bundler moves the file, read the bytes yourself. Then pass them to `load()`. You can pass an `ArrayBuffer`, a typed array or a `WebAssembly.Module`.

```js
import { load } from '@ricemath/sampling';

const bytes = await (await fetch('/assets/sampling.wasm')).arrayBuffer();
const m = await load(bytes);
```

## Functions

Each function is a member of `m.f64` (f64 computation) or `m.f32` (arguments rounded to f32). Each random word is a `BigInt`. Pass the words as an array.

| Function or group | What it does |
|---|---|
| `call(name, args)` | Calls a function by its name with a flat list of slots. |
| `standardNormal`, `normal`, `normalTail`, `normalTruncated`, `normalBetween` | Normal samples, also in a tail or between two limits. |
| `exponential`, `weibull`, `gumbel`, `logistic`, `cauchy`, `pareto` | Samples of these distributions. |
| `gamma`, `beta`, `chiSquared`, `studentT`, `fisherF` | Samples of these distributions. |
| `uniformFine`, `uniformOpen`, `uniformBelow` | Uniform numbers and uniform integers. |
| `bernoulli`, `bernoulliRatio`, `geometric` | Bernoulli and geometric samples. |
| `poisson`, `binomial`, `hypergeometric`, `multinomial` | Integer count samples. |
| `dirichlet` | A Dirichlet sample. |
| `shuffle`, `chooseSorted` | Shuffle a list, or choose sorted indices. |
| `reservoirOffer`, `weightedReservoirOffer`, `reservoirSkipStart`, `reservoirSkipNext` | Reservoir sampling. |
| `aliasBuild`, `aliasBuildFloat`, `aliasWeightsFromFloat`, `aliasSample` | Alias tables. |
| `stratified`, `latinHypercube`, `latinHypercubeCentered`, `jitteredGrid` | Stratified, Latin hypercube and grid points. |
| `choleskyLower`, `multivariateNormal` | Multivariate normal samples. |
| `unitSphere`, `unitBall` | Points on a sphere or in a ball. |

`load()` also gives `version`, `functionNames` and `exports`. The member `latinHypercubeCentred` is deprecated: use `latinHypercubeCentered`.

## Errors

A failed call throws `SamplingError`. It has these fields:

- `status`: the full status code of the call.
- `code`: the name of the status kind.
- `input`: the name of the argument in error, or an empty string.
- `reason`: the text of the reason.

The names of `STATUS` are `OK` 0, `INVALID_INPUT` 1, `NO_VALUE` 2, `NO_CONVERGENCE` 3, `NULL_POINTER` 4, `PANIC` 5, `UNKNOWN_ERROR` 6 and `BAD_CALL` 100. `BAD_CALL` means a wrong argument type or count, or an unknown function name. No call is made then.

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
try {
  m.f64.exponential(-1, [1n]);
} catch (e) {
  if (e instanceof SamplingError) console.log(e.status, e.code, e.input);
  // Output: 257 invalid_input rate
}
```

A panic in the module is a `WebAssembly.RuntimeError`. Do not use the instance after it.

## Numbers and accuracy

- Floating-point values are JavaScript numbers (f64). The `f32` members round each float argument to f32 and widen the result to f64.
- Integer results and random words are `BigInt` values (u64).
- Lists are arrays. A list can have at most 16777216 slots.
- Every number comes from the module, so the same words give the same bits on every platform.
- Use one instance for each thread. An instance is not safe for concurrent calls.

## Documentation

All functions, the module interface and the error codes are in
[docs/wasm.md](https://github.com/ricemath/ricemath-sampling/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See LICENSE-MIT, LICENSE-APACHE and NOTICE.
