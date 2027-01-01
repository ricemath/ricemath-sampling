# @ricemath/sampling, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-sampling/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sampling/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sampling/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sampling/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sampling/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sampling/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sampling/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sampling/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sampling/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sampling/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sampling/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sampling/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sampling/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sampling/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sampling/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sampling/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sampling/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-sampling/blob/main/cobol/README.md)

This library makes random numbers for you. A computer cannot roll a die, so it needs a method to make numbers that look random. Many jobs need random numbers in a special pattern, for example the waiting time for a bus or the height of a random person. This library gives you each of those patterns. People use it for games, simulations, tests and experiments. For example, you can make 1,000 random heights of adults to test a program. The numbers are exact, and the library never fails without telling you.

## Install

```sh
npm install @ricemath/sampling
```

Use Node 22 or later, or a browser with WebAssembly and BigInt support.
The package is an ES module. It includes TypeScript declarations.
The import line is `import { load } from '@ricemath/sampling';`.

## Quick start

Node: save this as `example.mjs`, then run `node example.mjs`.
The fixed words make this example repeatable. Supply your own random source in an application.

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
console.log(m.version);
console.log(m.f64.normal(0, 1, words));
console.log(m.f64.exponential(2, words));
console.log(m.f64.uniformBelow(10n, words));
```

```text
0.1.2
1.6004459762362668
0.46402251474585177
6n
```

This program shows an input error:

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
try {
  m.f64.exponential(-1, [1n]);
} catch (e) {
  if (e instanceof SamplingError) console.log(e.status, e.code, e.input);
}
```

```text
257 invalid_input rate
```

Browser: `load()` fetches `sampling.wasm` next to `sampling.js`. If your bundler moves it,
pass its bytes to `load`. This complete module script shows that path.
The document test replays the fetch with the packaged bytes.

```js
import { load } from '@ricemath/sampling';

const bytes = await (await fetch('/assets/sampling.wasm')).arrayBuffer();
const m = await load(bytes);
console.log(m.f64.uniformOpen(0x8000000000000000n));
```

```text
0.5000000000000001
```

- **Random source:** the part that gives raw random bits. You supply it. The library turns the bits into useful numbers.
- **Bit:** one yes or no value. A computer stores numbers as bits.
- **Distribution:** the pattern of how often each value comes. For example, most people are of middle height.
- **Normal distribution (bell curve):** a pattern where values near the centre are common and far values are rare.
- **Mean:** the centre value of a pattern.
- **Standard deviation:** how far values are from the centre, on average.
- **Tail:** the far ends of a pattern, where rare values are.
- **Inversion:** a method that turns a plain random fraction into a value of a chosen pattern.
- **Rejection method:** a method that makes candidates and throws away the wrong ones.
- **Ziggurat:** a fast method for bell-curve numbers. It cuts the bell into layers.
- **Alias table:** a prepared table for fast picks with unequal chances.
- **Reservoir:** a small list that keeps a fair sample of a stream.
- **Stream:** items that come one at a time, with unknown total.
- **Latin hypercube:** a set of points that covers each dimension evenly.
- **In place:** the function changes your list and does not make a new one.
- **Covariance:** how two measurements change together. A covariance matrix stores these values in rows and columns.
- **Row-major:** matrix entries are listed one row at a time.
- **Positive definite:** a symmetric matrix with positive spread in every nonzero direction.
- **Point-major:** all coordinates of one point come before those of the next point.
- **NaN:** a floating-point marker that is not a number.
- **Degrees of freedom:** a number that sets the shape of a chi-squared or t pattern.


## Functions

Use `m.f64` for double precision or `m.f32` for single precision.
Both return JavaScript `number` values for floats. Single precision rounds each float input
to 32 bits and widens each result to a JavaScript number. Integer-only calls have the same results.
A `Words` input is a `readonly bigint[]` of unsigned 64-bit random words.
The words are replayed from the start on each call. The wrapper does not update your source.
If it needs more words than you supply, it throws `bad_call`.
Array results are new arrays. Inputs are not changed.

[standardNormal](#standardnormal) | [normal](#normal) | [normalTail](#normaltail) | [exponential](#exponential) | [weibull](#weibull) | [gumbel](#gumbel) | [logistic](#logistic) | [cauchy](#cauchy) | [pareto](#pareto) | [gamma](#gamma) | [beta](#beta) | [chiSquared](#chisquared) | [studentT](#studentt) | [uniformFine](#uniformfine) | [uniformOpen](#uniformopen) | [bernoulli](#bernoulli) | [geometric](#geometric) | [bernoulliRatio](#bernoulliratio) | [uniformBelow](#uniformbelow) | [shuffle](#shuffle) | [chooseSorted](#choosesorted) | [reservoirOffer](#reservoiroffer) | [weightedReservoirOffer](#weightedreservoiroffer) | [aliasBuild](#aliasbuild) | [aliasSample](#aliassample) | [stratified](#stratified) | [latinHypercube](#latinhypercube) | [aliasWeightsFromFloat](#aliasweightsfromfloat) | [aliasBuildFloat](#aliasbuildfloat) | [poisson](#poisson) | [binomial](#binomial) | [hypergeometric](#hypergeometric) | [multinomial](#multinomial) | [dirichlet](#dirichlet) | [fisherF](#fisherf) | [normalTruncated](#normaltruncated) | [normalBetween](#normalbetween) | [choleskyLower](#choleskylower) | [multivariateNormal](#multivariatenormal) | [unitSphere](#unitsphere) | [unitBall](#unitball) | [latinHypercubeCentered](#latinhypercubecentered) | [jitteredGrid](#jitteredgrid) | [reservoirSkipStart](#reservoirskipstart) | [reservoirSkipNext](#reservoirskipnext)

[load](#load) | [call](#call) | [latinHypercubeCentred](#latinhypercubecentred)

### `standardNormal`

**In plain words:** Gives you a random number from the bell curve with centre 0 and spread 1. Use it as noise or as a building block.

**Call:** TypeScript signature: `m.f64.standardNormal(words: Words): number`. Use `m.f32.standardNormal` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `words` | `Words` | none | Raw random words; each from 0n through 18446744073709551615n. | See the stated range and function limits. |

**Result:** `number`. Unit: none. A finite number. Most results are between -3 and 3.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `no_convergence`: a retry limit was reached. Check the random source.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.standardNormal(words);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
1.6004459762362668
```

**Method:** Uses a 256-layer ziggurat with an exact rejection step for the far tail.

### `normal`

**In plain words:** Gives you a random number from a bell curve with the centre and spread that you choose. Use it for heights, measurement errors or noise.

**Call:** TypeScript signature: `m.f64.normal(mean: number, standardDeviation: number, words: Words): number`. Use `m.f32.normal` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean` | `number` | result unit | (any unit): the centre. | any finite number. |
| `standardDeviation` | `number` | result unit | (same unit): the spread. | finite and 0 or more. |
| `words` | `Words` | none | Raw random words; each from 0n through 18446744073709551615n. | See the stated range and function limits. |

**Result:** `number`. Unit: the unit of the location or scale input. A finite number.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `invalid_input`: a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence`: a retry limit was reached. Check the random source. `no_value`: a result is outside the number range or a required sum is zero. Use less extreme inputs or double precision.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.normal(12, 2, words);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
15.200891952472533
```

**Method:** Draws a standard normal number, then multiplies by the spread and adds the centre.

### `normalTail`

**In plain words:** Gives you a random number from the bell curve that is known to be above a limit. Use it to study rare, large values.

**Call:** TypeScript signature: `m.f64.normalTail(a: number, words: Words): number`. Use `m.f32.normalTail` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `number` | none | (same unit as the result, in standard deviations): the limit. | finite, from 0 to 2^32. |
| `words` | `Words` | none | Raw random words; each from 0n through 18446744073709551615n. | See the stated range and function limits. |

**Result:** `number`. Unit: none. A number at or above `a`.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `invalid_input`: a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence`: a retry limit was reached. Check the random source.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.normalTail(2, words);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
2.0559167076527474
```

**Method:** Rejection method: draw candidates from a simple shape and keep one with the right chance.

### `exponential`

**In plain words:** Gives you a random waiting time between events that arrive at a steady average rate. Use it for the time until the next phone call or the next failure.

**Call:** TypeScript signature: `m.f64.exponential(rate: number, words: Words): number`. Use `m.f32.exponential` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `number` | inverse time | (events per unit of time): how often events come. | finite and above 0. |
| `words` | `Words` | none | Raw random words; each from 0n through 18446744073709551615n. | See the stated range and function limits. |

**Result:** `number`. Unit: the unit of the location or scale input. A nonnegative time. Its average is 1 divided by the rate.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `invalid_input`: a parameter or buffer length is outside the stated limits. Correct the named input. `no_value`: a result is outside the number range or a required sum is zero. Use less extreme inputs or double precision.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.exponential(2, words);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
0.46402251474585177
```

**Method:** Turns a uniform number into a time with the inverse of the cumulative chance.

### `weibull`

**In plain words:** Gives you a random lifetime of a part that wears out or fails early. Use it to model how long a machine part lasts.

**Call:** TypeScript signature: `m.f64.weibull(shape: number, scale: number, words: Words): number`. Use `m.f32.weibull` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `shape` | `number` | none | (no unit): below 1 means early failures, above 1 means wear out. | finite and above 0. |
| `scale` | `number` | result unit | (same unit as the result): a typical lifetime. | finite and above 0. |
| `words` | `Words` | none | Raw random words; each from 0n through 18446744073709551615n. | See the stated range and function limits. |

**Result:** `number`. Unit: the unit of the location or scale input. A nonnegative lifetime.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `invalid_input`: a parameter or buffer length is outside the stated limits. Correct the named input. `no_value`: a result is outside the number range or a required sum is zero. Use less extreme inputs or double precision.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.weibull(2, 3, words);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
2.890052813604854
```

**Method:** Turns a uniform number into a lifetime with the inverse of the cumulative chance.

### `gumbel`

**In plain words:** Gives you a random value for the largest of many things, such as the highest flood in a year. Use it to model extremes.

**Call:** TypeScript signature: `m.f64.gumbel(location: number, scale: number, words: Words): number`. Use `m.f32.gumbel` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `location` | `number` | result unit | (any unit): the most likely value. | any finite number. |
| `scale` | `number` | result unit | (same unit): the spread. | finite and above 0. |
| `words` | `Words` | none | Raw random words; each from 0n through 18446744073709551615n. | See the stated range and function limits. |

**Result:** `number`. Unit: the unit of the location or scale input. Any finite number.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `invalid_input`: a parameter or buffer length is outside the stated limits. Correct the named input. `no_value`: a result is outside the number range or a required sum is zero. Use less extreme inputs or double precision.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.gumbel(10, 2, words);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
11.374069845715711
```

**Method:** Turns a uniform number into a value with the inverse of the cumulative chance.

### `logistic`

**In plain words:** Gives you a random value with a bell shape that has longer tails than the normal bell. Use it for noise with some far values.

**Call:** TypeScript signature: `m.f64.logistic(location: number, scale: number, words: Words): number`. Use `m.f32.logistic` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `location` | `number` | result unit | (any unit): the centre. | any finite number. |
| `scale` | `number` | result unit | (same unit): the spread. | finite and above 0. |
| `words` | `Words` | none | Raw random words; each from 0n through 18446744073709551615n. | See the stated range and function limits. |

**Result:** `number`. Unit: the unit of the location or scale input. Any finite number.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `invalid_input`: a parameter or buffer length is outside the stated limits. Correct the named input. `no_value`: a result is outside the number range or a required sum is zero. Use less extreme inputs or double precision.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.logistic(10, 2, words);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
10.849959083317302
```

**Method:** Turns a uniform number into a value with the inverse of the cumulative chance.

### `cauchy`

**In plain words:** Gives you random values that are often near the centre but sometimes very far from it. Use it to test code against wild outliers.

**Call:** TypeScript signature: `m.f64.cauchy(location: number, scale: number, words: Words): number`. Use `m.f32.cauchy` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `location` | `number` | result unit | (any unit): the centre. | any finite number. |
| `scale` | `number` | result unit | (same unit): the spread. | finite and above 0. |
| `words` | `Words` | none | Raw random words; each from 0n through 18446744073709551615n. | See the stated range and function limits. |

**Result:** `number`. Unit: the unit of the location or scale input. Any finite number. The average of many results does not settle.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `invalid_input`: a parameter or buffer length is outside the stated limits. Correct the named input. `no_value`: a result is outside the number range or a required sum is zero. Use less extreme inputs or double precision.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.cauchy(10, 2, words);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
10.682466790001213
```

**Method:** Turns a uniform number into a value with the inverse of the cumulative chance.

### `pareto`

**In plain words:** Gives you a random size where small sizes are common and huge sizes are rare. Use it for income, city size or file size.

**Call:** TypeScript signature: `m.f64.pareto(shape: number, scale: number, words: Words): number`. Use `m.f32.pareto` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `shape` | `number` | none | (no unit): a higher value makes huge sizes rarer. | finite and above 0. |
| `scale` | `number` | result unit | (same unit as the result): the smallest possible size. | finite and above 0. |
| `words` | `Words` | none | Raw random words; each from 0n through 18446744073709551615n. | See the stated range and function limits. |

**Result:** `number`. Unit: the unit of the location or scale input. A number at or above the scale.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `invalid_input`: a parameter or buffer length is outside the stated limits. Correct the named input. `no_value`: a result is outside the number range or a required sum is zero. Use less extreme inputs or double precision.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.pareto(3, 1, words);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
1.36253691826693
```

**Method:** Turns a uniform number into a size with the inverse of the cumulative chance.

### `gamma`

**In plain words:** Gives you a random waiting time until several events have happened. Use it for the total time of a few steps.

**Call:** TypeScript signature: `m.f64.gamma(shape: number, scale: number, words: Words): number`. Use `m.f32.gamma` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `shape` | `number` | none | (no unit): how many events, can be a fraction. | finite and above 0. |
| `scale` | `number` | result unit | (unit of the result): the time for one event. | finite and above 0. |
| `words` | `Words` | none | Raw random words; each from 0n through 18446744073709551615n. | See the stated range and function limits. |

**Result:** `number`. Unit: the unit of the location or scale input. A nonnegative number.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `invalid_input`: a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence`: a retry limit was reached. Check the random source. `no_value`: a result is outside the number range or a required sum is zero. Use less extreme inputs or double precision.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.gamma(2, 1, words);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
4.704250117917177
```

**Method:** Marsaglia and Tsang style rejection from a normal number and a uniform number.

### `beta`

**In plain words:** Gives you a random fraction between 0 and 1. Use it to model a unknown rate, such as a click rate, with a prior belief.

**Call:** TypeScript signature: `m.f64.beta(a: number, b: number, words: Words): number`. Use `m.f32.beta` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `number` | none | (no unit): the first shape. | finite and above 0. |
| `b` | `number` | none | (no unit): the second shape. | finite and above 0. |
| `words` | `Words` | none | Raw random words; each from 0n through 18446744073709551615n. | See the stated range and function limits. |

**Result:** `number`. Unit: none. A number from 0 to 1.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `invalid_input`: a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence`: a retry limit was reached. Check the random source. `no_value`: a result is outside the number range or a required sum is zero. Use less extreme inputs or double precision.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.beta(2, 3, words);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
0.430349958706754
```

**Method:** Draws two gamma numbers and divides the first by their sum.

### `chiSquared`

**In plain words:** Gives you a random number that behaves like a sum of squared bell-curve numbers. Use it to test how large a spread is.

**Call:** TypeScript signature: `m.f64.chiSquared(degreesOfFreedom: number, words: Words): number`. Use `m.f32.chiSquared` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `degreesOfFreedom` | `number` | none | See the limits below; keep this value with the state from the previous call. | See the stated range and function limits. |
| `words` | `Words` | none | Raw random words; each from 0n through 18446744073709551615n. | See the stated range and function limits. |

**Result:** `number`. Unit: none. A nonnegative number.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `invalid_input`: a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence`: a retry limit was reached. Check the random source. `no_value`: a result is outside the number range or a required sum is zero. Use less extreme inputs or double precision.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.chiSquared(4, words);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
9.408500235834355
```

**Method:** Draws a gamma number and doubles it.

### `studentT`

**In plain words:** Gives you a random number from the t shape, a bell curve with heavy tails. Use it for small samples or for noise with outliers.

**Call:** TypeScript signature: `m.f64.studentT(degreesOfFreedom: number, words: Words): number`. Use `m.f32.studentT` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `degreesOfFreedom` | `number` | none | See the limits below; keep this value with the state from the previous call. | See the stated range and function limits. |
| `words` | `Words` | none | Raw random words; each from 0n through 18446744073709551615n. | See the stated range and function limits. |

**Result:** `number`. Unit: none. A finite number.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `invalid_input`: a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence`: a retry limit was reached. Check the random source. `no_value`: a result is outside the number range or a required sum is zero. Use less extreme inputs or double precision.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.studentT(8, words);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
2.130408500136617
```

**Method:** Divides a normal number by the square root of a scaled chi-squared number.

### `uniformFine`

**In plain words:** Gives you one random number between 0 and 1, with fine detail near 0. Use it when very small values must also occur.

**Call:** TypeScript signature: `m.f64.uniformFine(words: Words): number`. Use `m.f32.uniformFine` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `words` | `Words` | none | Raw random words; each from 0n through 18446744073709551615n. | See the stated range and function limits. |

**Result:** `number`. Unit: none. A number above 0 and below 1. Very small values occur with the right chance.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.uniformFine(words);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
0.8737203903860491
```

**Method:** Draws bits again to add detail, so tiny values keep their true chance.

### `uniformOpen`

**In plain words:** Gives you one random number between 0 and 1, never 0 and never 1. Use it when you need a plain random fraction.

**Call:** TypeScript signature: `m.f64.uniformOpen(bits: bigint): number`. Use `m.f32.uniformOpen` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `bits` | `bigint` | none | (64 random bits, any value): the random bits to turn into a number. | See the stated range and function limits. |

**Result:** `number`. Unit: none. A number strictly between 0 and 1.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.uniformOpen(0x8000000000000000n);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
0.5000000000000001
```

**Method:** Turns the bits into a fraction with exact spacing.

### `bernoulli`

**In plain words:** Gives you true or false, where true has the chance that you set. Use it for a coin flip or for a yes or no event.

**Call:** TypeScript signature: `m.f64.bernoulli(p: number, words: Words): number`. Use `m.f32.bernoulli` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `number` | none | (chance, no unit): the chance of true. | finite, from 0 to 1. |
| `words` | `Words` | none | Raw random words; each from 0n through 18446744073709551615n. | See the stated range and function limits. |

**Result:** `number`. Unit: none. 1 means true; 0 means false. true or false.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `invalid_input`: a parameter or buffer length is outside the stated limits. Correct the named input.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.bernoulli(0.4, words);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
0
```

**Method:** Compares random bits with the exact binary value of `p`.

### `geometric`

**In plain words:** Gives you the number of failures before the first success. Use it to count how many tries you need.

**Call:** TypeScript signature: `m.f64.geometric(p: number, words: Words): bigint`. Use `m.f32.geometric` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `number` | none | (chance, no unit): the chance of success in one try. | finite, above 0, up to 1. |
| `words` | `Words` | none | Raw random words; each from 0n through 18446744073709551615n. | See the stated range and function limits. |

**Result:** `bigint`. Unit: none. A whole number, 0 or more.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `invalid_input`: a parameter or buffer length is outside the stated limits. Correct the named input. `no_value`: a result is outside the number range or a required sum is zero. Use less extreme inputs or double precision.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.geometric(0.4, words);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
"0n"
```

**Method:** Turns a uniform number into a count with the inverse of the cumulative chance.

### `bernoulliRatio`

**In plain words:** Gives you true or false, where the chance is a fraction of two whole numbers. Use it when the chance is exact, such as 3 in 7.

**Call:** TypeScript signature: `m.f64.bernoulliRatio(numerator: bigint, denominator: bigint, words: Words): number`. Use `m.f32.bernoulliRatio` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `numerator` | `bigint` | none | (whole number): the top of the fraction. | 0 up to the denominator. |
| `denominator` | `bigint` | none | (whole number): the bottom. | 1 or more. |
| `words` | `Words` | none | Raw random words; each from 0n through 18446744073709551615n. | See the stated range and function limits. |

**Result:** `number`. Unit: none. 1 means true; 0 means false. true or false. The chance of true is exactly numerator divided by denominator.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `invalid_input`: a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence`: a retry limit was reached. Check the random source.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.bernoulliRatio(3n, 7n, words);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
0
```

**Method:** Picks a whole number below the denominator and tests if it is below the numerator.

### `uniformBelow`

**In plain words:** Gives you a random whole number from 0 up to, but not including, n. Use it to roll a die or to pick a random position in a list.

**Call:** TypeScript signature: `m.f64.uniformBelow(n: bigint, words: Words): bigint`. Use `m.f32.uniformBelow` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `bigint` | none | (a count, whole number): how many values to pick from. | 1 or more. |
| `words` | `Words` | none | Raw random words; each from 0n through 18446744073709551615n. | See the stated range and function limits. |

**Result:** `bigint`. Unit: none. A whole number from 0 to n minus 1. Each value has the same chance.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `invalid_input`: a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence`: a retry limit was reached. Check the random source.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.uniformBelow(10n, words);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
"6n"
```

**Method:** Throws away bits that would favour some values, so the result has no bias.

### `shuffle`

**In plain words:** Puts the items of a list in a random order. Use it to deal cards or to mix test data.

**Call:** TypeScript signature: `m.f64.shuffle(items: Words, words: Words): readonly bigint[]`. Use `m.f32.shuffle` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `items` | `Words` | none | (a list that you own): the list to mix. Any length that fits in a 64-bit count. | See the stated range and function limits. |
| `words` | `Words` | none | Raw random words; each from 0n through 18446744073709551615n. | See the stated range and function limits. |

**Result:** `readonly bigint[]`, no unit. A new array with the input items in random order. The input array is unchanged.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `invalid_input`: a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence`: a retry limit was reached. Check the random source.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.shuffle([1n, 2n, 3n], words);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
["1n","3n","2n"]
```

**Method:** Fisher and Yates method: go through the list and swap each item with a random earlier place.

### `chooseSorted`

**In plain words:** Picks k different numbers from 0 up to n minus 1, in increasing order. Use it to choose a random sample without repeats.

**Call:** TypeScript signature: `m.f64.chooseSorted(n: bigint, count: number, words: Words): readonly bigint[]`. Use `m.f32.chooseSorted` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `bigint` | none | (a count): the size of the population. | at least the length of `out`. |
| `count` | `number` | none | (a list that you own): its length is k, the count to pick. | See the stated range and function limits. |
| `words` | `Words` | none | Raw random words; each from 0n through 18446744073709551615n. | See the stated range and function limits. |

Limits: count is a whole number from 0 through n, capped by the module list capacity. n is an unsigned 64-bit bigint.

**Result:** `readonly bigint[]`, no unit. A new array of `count` different indices in increasing order, each below `n`.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `invalid_input`: a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence`: a retry limit was reached. Check the random source.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.chooseSorted(10n, 3, words);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
["4n","5n","6n"]
```

**Method:** Floyd method: it gives each group of k the same chance.

### `reservoirOffer`

**In plain words:** Keeps a fair random sample of a stream when you do not know how long the stream is. Call it once for each item.

**Call:** TypeScript signature: `m.f64.reservoirOffer(items: Words, seen: bigint, item: bigint, words: Words): ReservoirState`. Use `m.f32.reservoirOffer` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `items` | `Words` | none | (a list that you own): the sample. | not empty. |
| `seen` | `bigint` | none | (a count): how many items you offered before. Start at 0. | below the largest 64-bit number. |
| `item` | `bigint` | none | (a whole number): the new item. | See the stated range and function limits. |
| `words` | `Words` | none | Raw random words; each from 0n through 18446744073709551615n. | See the stated range and function limits. |

Limits: items is nonempty. seen is from 0n through 18446744073709551614n. Start seen at 0n for a new stream.

**Result:** `ReservoirState`, no unit. `items: readonly bigint[]` is the new sample. `seen: bigint` is the previous count plus one. Pass both fields to the next call.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `invalid_input`: a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence`: a retry limit was reached. Check the random source.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.reservoirOffer([1n, 2n], 2n, 3n, words);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
{"items":["1n","3n"],"seen":"3n"}
```

**Method:** Algorithm R: fill the places first, then replace a random place with a falling chance.

### `weightedReservoirOffer`

**In plain words:** Keeps a random sample of a stream where some items count more than others. Call it once for each item with its weight.

**Call:** TypeScript signature: `m.f64.weightedReservoirOffer(items: Words, keys: readonly number[], len: number, item: bigint, weight: number, words: Words): WeightedReservoirState`. Use `m.f32.weightedReservoirOffer` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `items` | `Words` | none | (a list that you own): the sample. | not empty. |
| `keys` | `readonly number[]` | none | (a list that you own): same length as `items`. | See the stated range and function limits. |
| `len` | `number` | none | (a count): how many places are in use. Start at 0. | not above the length of `items`. |
| `item` | `bigint` | none | (a whole number): the new item. | See the stated range and function limits. |
| `weight` | `number` | none | (no unit): how much the item counts. | finite and 0 or more. |
| `words` | `Words` | none | Raw random words; each from 0n through 18446744073709551615n. | See the stated range and function limits. |

Limits: items is nonempty; keys has the same length; len is a whole number from 0 through items.length. Start len at 0. Weight is finite and nonnegative. Zero weight is ignored.

**Result:** `WeightedReservoirState`, no unit. `items: readonly bigint[]` is the new sample. `keys: readonly number[]` holds its selection keys. `len: number` counts used slots. Pass all fields to the next call.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `invalid_input`: a parameter or buffer length is outside the stated limits. Correct the named input.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.weightedReservoirOffer([0n, 0n], [0, 0], 0, 7n, 2, words);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
{"items":["7n","0n"],"keys":[-0.06749743698925714,0],"len":1}
```

**Method:** Gives each item a random key from its weight and keeps the items with the best keys.

### `aliasBuild`

**In plain words:** Prepares a table so that you can pick items with unequal chances very fast. Use it once, then pick many times.

**Call:** TypeScript signature: `m.f64.aliasBuild(weights: Words): AliasTable`. Use `m.f32.aliasBuild` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `weights` | `Words` | none | (whole numbers, no unit): the weight of each item. | not empty, fewer than 2^32 items, sum from 1 to below 2^64. |

Limits: Weights are nonempty with fewer than 2^32 entries; their sum is from 1 through 2^64 - 1.

**Result:** `AliasTable`, no unit. `total: bigint` is the weight sum. `threshold: readonly bigint[]` and `alias: readonly number[]` form the table. `work: readonly number[]` is scratch space. Each array has one entry per weight.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `invalid_input`: a parameter or buffer length is outside the stated limits. Correct the named input.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.aliasBuild([1n, 2n, 3n]);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
{"total":"6n","threshold":["3n","6n","6n"],"alias":[2,1,2],"work":[0,2,1]}
```

**Method:** Walker and Vose alias method with whole numbers, so there is no rounding.

### `aliasSample`

**In plain words:** Picks one item from a prepared table. An item with a higher weight comes more often. Use it for a loaded die or a lottery.

**Call:** TypeScript signature: `m.f64.aliasSample(threshold: Words, alias: readonly number[], total: bigint, words: Words): number`. Use `m.f32.aliasSample` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `threshold` | `Words` | none | and `alias` (the table from `alias_build`): not empty, same length. | See the stated range and function limits. |
| `alias` | `readonly number[]` | none | Built alias indices; each below table length. | See the stated range and function limits. |
| `total` | `bigint` | none | (whole number): the sum from `alias_build`. | 1 or more. |
| `words` | `Words` | none | Raw random words; each from 0n through 18446744073709551615n. | See the stated range and function limits. |

Limits: threshold and alias have the same positive length below 2^32. Each alias index is below that length. Keep the table and total from the same successful build.

**Result:** `number`. Unit: none. The number of the chosen item, from 0.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `invalid_input`: a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence`: a retry limit was reached. Check the random source.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const table = m.f64.aliasBuild([1n, 2n, 3n]);
const value = m.f64.aliasSample(table.threshold, table.alias, table.total, words);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
1
```

**Method:** Picks a random table place, then keeps it or takes its alias, with exact whole-number tests.

### `stratified`

**In plain words:** Splits the range 0 to 1 into equal parts and puts one random point in each part. Use it to cover a range evenly.

**Call:** TypeScript signature: `m.f64.stratified(count: number, words: Words): readonly number[]`. Use `m.f32.stratified` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `count` | `number` | none | (a list that you own): its length is the number of parts. | from 1 to below 2^32. |
| `words` | `Words` | none | Raw random words; each from 0n through 18446744073709551615n. | See the stated range and function limits. |

Limits: count is a positive whole number below 2^32 and within the module list capacity.

**Result:** `readonly number[]`, no unit. A new array of `count` coordinates in stratum order. Rounding can reach a boundary.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `invalid_input`: a parameter or buffer length is outside the stated limits. Correct the named input.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.stratified(3, words);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
[0.20601132958329826,0.5824802602573661,0.8604344076069513]
```

**Method:** Draws one random point in each part: point i is (i + U) / n for a random fraction U.

### `latinHypercube`

**In plain words:** Makes random points in several dimensions so that each dimension is covered evenly. Use it to plan computer experiments.

**Call:** TypeScript signature: `m.f64.latinHypercube(n: number, count: number, words: Words): readonly number[]`. Use `m.f32.latinHypercube` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | (a count): the number of points. | from 1 to below 2^32. |
| `count` | `number` | none | (a list that you own): the points. Its length is a multiple of `n`, at least `n`. | See the stated range and function limits. |
| `words` | `Words` | none | Raw random words; each from 0n through 18446744073709551615n. | See the stated range and function limits. |

Limits: n is a whole number in [1, 2^32). count is a positive multiple of n within the module list capacity.

**Result:** `readonly number[]`, no unit. A new array of `count` coordinates in point-major order: all dimensions of the first point, then the next point. There are `n` points and `count / n` dimensions.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `invalid_input`: a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence`: a retry limit was reached. Check the random source.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.latinHypercube(2, 4, words);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
[0.37372039038604915,0.37372039038604915,0.790651611410427,0.790651611410427]
```

**Method:** Mixes the order of the parts in each dimension and draws a random point inside each part.

### `aliasWeightsFromFloat`

**In plain words:** Converts weights with fractions into whole-number weights. Use it before you make an alias table.

**Call:** TypeScript signature: `m.f64.aliasWeightsFromFloat(weights: readonly number[]): AliasWeights`. Use `m.f32.aliasWeightsFromFloat` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `weights` | `readonly number[]` | none | weights: finite, nonnegative, not empty, not all zero; scaled: same length as weights | See the stated range and function limits. |

Limits: weights: finite, nonnegative, not empty, not all zero; scaled: same length as weights.

**Result:** `AliasWeights`, no unit. `lost: number` counts positive input weights that became zero. `scaled: readonly bigint[]` holds the whole-number weights, one per input.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `invalid_input`: a parameter or buffer length is outside the stated limits. Correct the named input.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.aliasWeightsFromFloat([0.5, 1, 1.5]);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
{"lost":0,"scaled":["2305843009213693952n","4611686018427387904n","6917529027641081856n"]}
```

**Method:** Splits binary weights into integer parts and chooses a common power of two.

### `aliasBuildFloat`

**In plain words:** Prepares an alias table from weights that can have fractions. Use it once, then pick many times.

**Call:** TypeScript signature: `m.f64.aliasBuildFloat(weights: readonly number[]): AliasTableFloat`. Use `m.f32.aliasBuildFloat` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `weights` | `readonly number[]` | none | weights: finite, nonnegative, not empty, not all zero; all buffers: same length as weights | See the stated range and function limits. |

Limits: weights: finite, nonnegative, not empty, not all zero; all buffers: same length as weights.

**Result:** `AliasTableFloat`, no unit. `total: bigint` is the scaled weight sum. `scaled: readonly bigint[]` holds the scaled weights. `threshold: readonly bigint[]` and `alias: readonly number[]` form the table. `work: readonly number[]` is scratch space. Each array has one entry per weight. Very small weights can become zero.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `invalid_input`: a parameter or buffer length is outside the stated limits. Correct the named input.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.aliasBuildFloat([0.5, 1, 1.5]);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
{"total":"13835058055282163712n","scaled":["2305843009213693952n","4611686018427387904n","6917529027641081856n"],"threshold":["6917529027641081856n","13835058055282163712n","13835058055282163712n"],"alias":[2,1,2],"work":[0,2,1]}
```

**Method:** Scales weights to whole numbers, then uses the Walker and Vose alias method.

### `poisson`

**In plain words:** Gives you a random count of events in a fixed time. Use it when events arrive at a steady average rate.

**Call:** TypeScript signature: `m.f64.poisson(mean: number, words: Words): bigint`. Use `m.f32.poisson` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean` | `number` | none | mean: finite, at least 0 and below 2^53 (2^24 for f32) | See the stated range and function limits. |
| `words` | `Words` | none | Raw random words; each from 0n through 18446744073709551615n. | See the stated range and function limits. |

Limits: mean: finite, at least 0 and below 2^53 (2^24 for f32).

**Result:** `bigint`. Unit: none. A whole-number event count, 0 or more.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `invalid_input`: a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence`: a retry limit was reached. Check the random source. `no_value`: a result is outside the number range or a required sum is zero. Use less extreme inputs or double precision.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.poisson(4, words);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
"20n"
```

**Method:** Splits the count with gamma samples, then counts exponential arrivals.

### `binomial`

**In plain words:** Gives you the number of successes in a fixed number of tries. Each try has the same chance of success.

**Call:** TypeScript signature: `m.f64.binomial(n: bigint, p: number, words: Words): bigint`. Use `m.f32.binomial` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `bigint` | none | n: below 2^53 (2^24 for f32); p: finite, from 0 to 1 | See the stated range and function limits. |
| `p` | `number` | none | n: below 2^53 (2^24 for f32); p: finite, from 0 to 1 | See the stated range and function limits. |
| `words` | `Words` | none | Raw random words; each from 0n through 18446744073709551615n. | See the stated range and function limits. |

Limits: n: below 2^53 (2^24 for f32); p: finite, from 0 to 1.

**Result:** `bigint`. Unit: none. A whole-number count from 0 through n.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `invalid_input`: a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence`: a retry limit was reached. Check the random source. `no_value`: a result is outside the number range or a required sum is zero. Use less extreme inputs or double precision.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.binomial(10n, 0.4, words);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
"0n"
```

**Method:** Splits with beta samples, then uses Bernoulli trials.

### `hypergeometric`

**In plain words:** Gives you the number of marked items in a sample without replacement. Use it when an item cannot be picked twice.

**Call:** TypeScript signature: `m.f64.hypergeometric(population: bigint, successes: bigint, draws: bigint, words: Words): bigint`. Use `m.f32.hypergeometric` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `population` | `bigint` | none | population: below 2^32; successes and draws: at most population | See the stated range and function limits. |
| `successes` | `bigint` | none | population: below 2^32; successes and draws: at most population | See the stated range and function limits. |
| `draws` | `bigint` | none | population: below 2^32; successes and draws: at most population | See the stated range and function limits. |
| `words` | `Words` | none | Raw random words; each from 0n through 18446744073709551615n. | See the stated range and function limits. |

Limits: population: below 2^32; successes and draws: at most population.

**Result:** `bigint`. Unit: none. A count from max(0, draws + successes - population) through min(draws, successes).

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `invalid_input`: a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence`: a retry limit was reached. Check the random source.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.hypergeometric(20n, 8n, 5n, words);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
"0n"
```

**Method:** Uses exact whole-number trials without replacement.

### `multinomial`

**In plain words:** Splits a fixed number of events among groups with the chances that you choose. The group counts add up to the total.

**Call:** TypeScript signature: `m.f64.multinomial(n: bigint, weights: readonly number[], count: number, words: Words): readonly bigint[]`. Use `m.f32.multinomial` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `bigint` | none | n: below 2^53 (2^24 for f32); weights: nonempty, finite, nonnegative, finite positive sum; output count: equals weights length | See the stated range and function limits. |
| `weights` | `readonly number[]` | none | n: below 2^53 (2^24 for f32); weights: nonempty, finite, nonnegative, finite positive sum; output count: equals weights length | See the stated range and function limits. |
| `count` | `number` | none | n: below 2^53 (2^24 for f32); weights: nonempty, finite, nonnegative, finite positive sum; output count: equals weights length | See the stated range and function limits. |
| `words` | `Words` | none | Raw random words; each from 0n through 18446744073709551615n. | See the stated range and function limits. |

Limits: n: below 2^53 (2^24 for f32); weights: nonempty, finite, nonnegative, finite positive sum; output count: equals weights length.

**Result:** `readonly bigint[]`. Unit: none. Whole-number counts with sum n, one for each weight.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `invalid_input`: a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence`: a retry limit was reached. Check the random source. `no_value`: a result is outside the number range or a required sum is zero. Use less extreme inputs or double precision.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.multinomial(10n, [1, 2, 3], 3, words);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
["0n","0n","10n"]
```

**Method:** Draws successive conditional binomial counts.

### `dirichlet`

**In plain words:** Gives you a random set of fractions that add up to 1. Use it for the shares of several groups.

**Call:** TypeScript signature: `m.f64.dirichlet(alpha: readonly number[], words: Words): readonly number[]`. Use `m.f32.dirichlet` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `readonly number[]` | none | alpha: nonempty, each finite and positive; output: same length as alpha | See the stated range and function limits. |
| `words` | `Words` | none | Raw random words; each from 0n through 18446744073709551615n. | See the stated range and function limits. |

Limits: alpha: nonempty, each finite and positive; output: same length as alpha.

**Result:** `readonly number[]`. Unit: none. Fractions in [0, 1] with sum 1 within rounding error.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `invalid_input`: a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence`: a retry limit was reached. Check the random source. `no_value`: a result is outside the number range or a required sum is zero. Use less extreme inputs or double precision.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.dirichlet([2, 3, 4], words);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
[0.25297641435395035,0.33486241131753475,0.4121611743285149]
```

**Method:** Draws one gamma value per shape and divides each by their sum.

### `fisherF`

**In plain words:** Gives you a random ratio of two measures of spread. Use it for an F test.

**Call:** TypeScript signature: `m.f64.fisherF(d1: number, d2: number, words: Words): number`. Use `m.f32.fisherF` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | `number` | none | d1 and d2: finite and positive | See the stated range and function limits. |
| `d2` | `number` | none | d1 and d2: finite and positive | See the stated range and function limits. |
| `words` | `Words` | none | Raw random words; each from 0n through 18446744073709551615n. | See the stated range and function limits. |

Limits: d1 and d2: finite and positive.

**Result:** `number`. Unit: none. A nonnegative ratio with no unit.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `invalid_input`: a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence`: a retry limit was reached. Check the random source. `no_value`: a result is outside the number range or a required sum is zero. Use less extreme inputs or double precision.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.fisherF(4, 8, words);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
1.2275606248749398
```

**Method:** Divides two chi-squared samples after scaling by their degrees of freedom.

### `normalTruncated`

**In plain words:** Gives you a bell-curve number inside two limits. The centre is 0 and the spread is 1.

**Call:** TypeScript signature: `m.f64.normalTruncated(lower: number, upper: number, words: Words): number`. Use `m.f32.normalTruncated` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lower` | `number` | none | lower and upper: not NaN, may be infinite, lower < upper | See the stated range and function limits. |
| `upper` | `number` | none | lower and upper: not NaN, may be infinite, lower < upper | See the stated range and function limits. |
| `words` | `Words` | none | Raw random words; each from 0n through 18446744073709551615n. | See the stated range and function limits. |

Limits: lower and upper: not NaN, may be infinite, lower < upper.

**Result:** `number`. Unit: none. A finite standard normal value between lower and upper.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `invalid_input`: a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence`: a retry limit was reached. Check the random source. `invalid_input` can name `a` if a standardised tail limit, after mirroring, exceeds 2^32. Use a less extreme interval.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.normalTruncated(-1, 1, words);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
0.23606797749978958
```

**Method:** Uses rejection from a uniform interval, a normal sample or a normal tail.

### `normalBetween`

**In plain words:** Gives you a bell-curve number inside two limits, with the centre and spread that you choose.

**Call:** TypeScript signature: `m.f64.normalBetween(mean: number, stdDev: number, lower: number, upper: number, words: Words): number`. Use `m.f32.normalBetween` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean` | `number` | result unit | mean: finite; std_dev: finite and positive; lower and upper: not NaN, may be infinite, lower < upper | See the stated range and function limits. |
| `stdDev` | `number` | result unit | mean: finite; std_dev: finite and positive; lower and upper: not NaN, may be infinite, lower < upper | See the stated range and function limits. |
| `lower` | `number` | result unit | mean: finite; std_dev: finite and positive; lower and upper: not NaN, may be infinite, lower < upper | See the stated range and function limits. |
| `upper` | `number` | result unit | mean: finite; std_dev: finite and positive; lower and upper: not NaN, may be infinite, lower < upper | See the stated range and function limits. |
| `words` | `Words` | none | Raw random words; each from 0n through 18446744073709551615n. | See the stated range and function limits. |

Limits: mean: finite; std_dev: finite and positive; lower and upper: not NaN, may be infinite, lower < upper.

**Result:** `number`. Unit: the unit of the location or scale input. A finite value between lower and upper, in the unit of mean.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `invalid_input`: a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence`: a retry limit was reached. Check the random source. `no_value`: a result is outside the number range or a required sum is zero. Use less extreme inputs or double precision. `invalid_input` can name `a` if a standardised tail limit, after mirroring, exceeds 2^32. Use a less extreme interval.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.normalBetween(12, 2, 10, 14, words);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
12.47213595499958
```

**Method:** Scales a standard normal sample restricted to the transformed limits.

### `choleskyLower`

**In plain words:** Prepares a matrix that describes how several measurements vary together. Use it before multivariate normal sampling.

**Call:** TypeScript signature: `m.f64.choleskyLower(covariance: readonly number[], n: number): readonly number[]`. Use `m.f32.choleskyLower` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `covariance` | `readonly number[]` | none | n: positive; covariance: n*n finite entries, exactly symmetric, positive definite; lower: n*n entries | See the stated range and function limits. |
| `n` | `number` | none | n: positive; covariance: n*n finite entries, exactly symmetric, positive definite; lower: n*n entries | See the stated range and function limits. |

Limits: n: positive; covariance: n*n finite entries, exactly symmetric, positive definite; lower: n*n entries.

**Result:** `readonly number[]`. Unit: none. A row-major lower triangular matrix L such that L times its transpose is the covariance matrix.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `invalid_input`: a parameter or buffer length is outside the stated limits. Correct the named input.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.choleskyLower([4, 2, 2, 3], 2);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
[2,0,1,1.4142135623730951]
```

**Method:** Uses Cholesky factorisation to obtain a lower triangular matrix.

### `multivariateNormal`

**In plain words:** Gives you several bell-curve numbers that can vary together. Use it for measurements that have shared noise.

**Call:** TypeScript signature: `m.f64.multivariateNormal(mean: readonly number[], lower: readonly number[], count: number, words: Words): readonly number[]`. Use `m.f32.multivariateNormal` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean` | `readonly number[]` | result unit | mean: finite nonempty vector; lower: n*n finite entries with positive diagonal; output: n entries, n = mean length | See the stated range and function limits. |
| `lower` | `readonly number[]` | none | mean: finite nonempty vector; lower: n*n finite entries with positive diagonal; output: n entries, n = mean length | See the stated range and function limits. |
| `count` | `number` | none | mean: finite nonempty vector; lower: n*n finite entries with positive diagonal; output: n entries, n = mean length | See the stated range and function limits. |
| `words` | `Words` | none | Raw random words; each from 0n through 18446744073709551615n. | See the stated range and function limits. |

Limits: mean: finite nonempty vector; lower: n*n finite entries with positive diagonal; output: n entries, n = mean length.

**Result:** `readonly number[]`. Unit: the unit of the location or scale input. One value per mean entry, in the unit of that entry.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `invalid_input`: a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence`: a retry limit was reached. Check the random source. `no_value`: a result is outside the number range or a required sum is zero. Use less extreme inputs or double precision.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.multivariateNormal([10, 20], [2, 0, 1, 1], 2, words);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
[13.200891952472533,20.742841015895575]
```

**Method:** Computes mean + L z from independent standard normal values z.

### `unitSphere`

**In plain words:** Gives you a random direction on a sphere with radius 1. All directions have the same chance.

**Call:** TypeScript signature: `m.f64.unitSphere(count: number, words: Words): readonly number[]`. Use `m.f32.unitSphere` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `count` | `number` | none | output length: 1 through 2^32 - 1 | See the stated range and function limits. |
| `words` | `Words` | none | Raw random words; each from 0n through 18446744073709551615n. | See the stated range and function limits. |

Limits: output length: 1 through 2^32 - 1.

**Result:** `readonly number[]`. Unit: none. Coordinates with length 1, within rounding error; no unit.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `invalid_input`: a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence`: a retry limit was reached. Check the random source.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.unitSphere(3, words);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
[0.8600566079576208,-0.46086454907576146,-0.21887553201220683]
```

**Method:** Divides a vector of independent normal values by its length.

### `unitBall`

**In plain words:** Gives you a random point inside a ball with radius 1. Equal volumes have equal chances.

**Call:** TypeScript signature: `m.f64.unitBall(count: number, words: Words): readonly number[]`. Use `m.f32.unitBall` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `count` | `number` | none | output length: 1 through 2^32 - 1 | See the stated range and function limits. |
| `words` | `Words` | none | Raw random words; each from 0n through 18446744073709551615n. | See the stated range and function limits. |

Limits: output length: 1 through 2^32 - 1.

**Result:** `readonly number[]`. Unit: none. Coordinates with length at most 1, within rounding error; no unit.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `invalid_input`: a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence`: a retry limit was reached. Check the random source.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.unitBall(3, words);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
[0.7325959108261891,-0.39256425794974525,-0.18643809982790163]
```

**Method:** Scales a random unit direction by U^(1/d).

### `latinHypercubeCentered`

**In plain words:** Makes points at the centres of equal parts in each dimension. Use it to cover each dimension evenly without random offsets.

**Call:** TypeScript signature: `m.f64.latinHypercubeCentered(n: number, count: number, words: Words): readonly number[]`. Use `m.f32.latinHypercubeCentered` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | n: 1 through 2^32 - 1; output length: positive multiple of n; perm: n entries | See the stated range and function limits. |
| `count` | `number` | none | n: 1 through 2^32 - 1; output length: positive multiple of n; perm: n entries | See the stated range and function limits. |
| `words` | `Words` | none | Raw random words; each from 0n through 18446744073709551615n. | See the stated range and function limits. |

Limits: n: 1 through 2^32 - 1; output length: positive multiple of n; perm: n entries.

**Result:** `readonly number[]`. Unit: none. Point-major coordinates in the unit cube; no unit.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `invalid_input`: a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence`: a retry limit was reached. Check the random source.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.latinHypercubeCentered(2, 4, words);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
[0.25,0.25,0.75,0.75]
```

**Method:** Permutes the midpoint values (2*j + 1)/(2*n) in each dimension.

### `jitteredGrid`

**In plain words:** Splits a cube into equal cells and puts one random point in each cell. Use it to cover the whole cube evenly.

**Call:** TypeScript signature: `m.f64.jitteredGrid(k: number, d: number, words: Words): readonly number[]`. Use `m.f32.jitteredGrid` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `number` | none | k and d: positive; k^d: below 2^32; output length: k^d*d | See the stated range and function limits. |
| `d` | `number` | none | k and d: positive; k^d: below 2^32; output length: k^d*d | See the stated range and function limits. |
| `words` | `Words` | none | Raw random words; each from 0n through 18446744073709551615n. | See the stated range and function limits. |

Limits: k and d: positive; k^d: below 2^32; output length: k^d*d.

**Result:** `readonly number[]`. Unit: none. Point-major coordinates in the unit cube; no unit.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `invalid_input`: a parameter or buffer length is outside the stated limits. Correct the named input.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.jitteredGrid(2, 2, words);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
[0.3090169943749474,0.37372039038604915,0.2906516114104269,0.8090169943749475,0.8737203903860491,0.2906516114104269,0.8090169943749475,0.8737203903860491]
```

**Method:** Adds a uniform offset to each cell coordinate and divides by k.

### `reservoirSkipStart`

**In plain words:** Starts a stream sample that can skip items. First fill the reservoir with the first k items.

**Call:** TypeScript signature: `m.f64.reservoirSkipStart(k: bigint, words: Words): number`. Use `m.f32.reservoirSkipStart` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `bigint` | none | k: positive 64-bit count | See the stated range and function limits. |
| `words` | `Words` | none | Raw random words; each from 0n through 18446744073709551615n. | See the stated range and function limits. |

Limits: k: positive 64-bit count.

**Result:** `number`. Unit: none. The initial weight w, with no unit; rounding can reach an endpoint.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `invalid_input`: a parameter or buffer length is outside the stated limits. Correct the named input.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.reservoirSkipStart(3n, words);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
0.9559991153223728
```

**Method:** Initialises Algorithm L with W = exp(ln(U)/k).

### `reservoirSkipNext`

**In plain words:** Tells you how many stream items to skip and which sample place to replace. Use the returned weight for the next call.

**Call:** TypeScript signature: `m.f64.reservoirSkipNext(k: bigint, w: number, words: Words): ReservoirSkip`. Use `m.f32.reservoirSkipNext` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `bigint` | none | k: positive 64-bit count; w: finite, strictly between 0 and 1 | See the stated range and function limits. |
| `w` | `number` | none | k: positive 64-bit count; w: finite, strictly between 0 and 1 | See the stated range and function limits. |
| `words` | `Words` | none | Raw random words; each from 0n through 18446744073709551615n. | See the stated range and function limits. |

Limits: k: positive 64-bit count; w: finite, strictly between 0 and 1.

**Result:** `ReservoirSkip`. Unit: none. Updated w, a skipped-item count, and a slot in [0, k).

Fields: `w: number`; `skip: bigint`; `slot: bigint`.
`w` is the updated weight; `skip` counts items to skip; `slot` is the index to replace. All have no unit.

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `invalid_input`: a parameter or buffer length is outside the stated limits. Correct the named input. `no_convergence`: a retry limit was reached. Check the random source. `no_value`: a result is outside the number range or a required sum is zero. Use less extreme inputs or double precision.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.reservoirSkipNext(3n, 0.5, words);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
{"w":0.4779995576611864,"skip":"0n","slot":"1n"}
```

**Method:** Uses Algorithm L: a geometric skip, a uniform slot and a multiplicative weight update.

### `vonMises`

**In plain words:** Gives you a random direction on a circle from the von Mises distribution. Large concentration keeps the angle close to the location.

**Call:** TypeScript signature: `m.f64.vonMises(location: number, concentration: number, words: Words): number`. Use `m.f32.vonMises` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `location` | `number` | radians | Centre of the distribution. | Finite. |
| `concentration` | `number` | none | Concentration k; 0 gives a uniform angle. | Finite, from 0 through 1e15. |
| `words` | `Words` | none | Raw random words; each from 0n through 18446744073709551615n. | See the stated range and function limits. |

Limits: location finite; concentration from 0 through 1e15.

**Result:** `number`. Unit: radians. An angle in (-pi, pi].

**Errors:** `bad_call`: the name, type, argument count or list size is wrong, or random words ran out. Correct the call or supply more words. `invalid_input`: location or concentration is outside the stated limits. Correct the named input. `no_convergence`: a retry limit was reached. Check the random source.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const value = m.f64.vonMises(0.5, 2, words);
console.log(JSON.stringify(value, (_, v) => typeof v === 'bigint' ? `${v}n` : v));
```

```text
0.771158683302342
```

**Method:** Rejection from a wrapped Cauchy proposal; a uniform proposal for k below 0.001.

### `load`

**In plain words:** Loads the sampling module so that you can call its functions.

**Call:** `await load(source?): Promise<Sampling>`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| source | `ArrayBuffer` or `ArrayBufferView` or `WebAssembly.Module`, optional | none | Valid sampling module; omit it to use the packaged file. | See the stated range and function limits. |

**Result:** A `Sampling` object. `version` is a string. `functionNames` is a readonly list of names.
`exports` gives the raw WebAssembly exports. `f64` and `f32` hold the functions above. No field has a unit.

**Errors:** A file or network read can fail. WebAssembly can reject an invalid module. Correct the path or module bytes.

**Example:**

```js
import { load } from '@ricemath/sampling';
const m = await load();
console.log(m.version);
```

```text
0.1.2
```

**Method:** Instantiates the supplied WebAssembly module.

### `call`

**In plain words:** Calls a sampler by its registered name.

**Call:** TypeScript signature: `m.f64.call(name: string, args: readonly (number | bigint)[]): unknown`.
Use `m.f32.call` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| name | `string` | none | Registered snake_case name from `functionNames`. | See the stated range and function limits. |
| args | <code>readonly (number &#124; bigint)[]</code> | per argument | Arguments in the order of the named wrapper, with lists kept as arrays. | See the stated range and function limits. |

**Result:** The same type, fields and units as the named function.

**Errors:** The errors of the named function apply. `bad_call` means the name or arguments are wrong.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
console.log(m.f64.call('exponential', [2, words]));
```

```text
0.46402251474585177
```

**Method:** Finds the registered sampler and sends its arguments to the module.

### `latinHypercubeCentred`

**In plain words:** Makes the same points as `latinHypercubeCentered`.

**Call:** TypeScript signature: `m.f64.latinHypercubeCentred(n, count, words)`; also on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | n: 1 through 2^32 - 1; output length: positive multiple of n; perm: n entries | See the stated range and function limits. |
| `count` | `number` | none | n: 1 through 2^32 - 1; output length: positive multiple of n; perm: n entries | See the stated range and function limits. |
| `words` | `Words` | none | Raw random words; each from 0n through 18446744073709551615n. | See the stated range and function limits. |

Limits: n: 1 through 2^32 - 1; output length: positive multiple of n; perm: n entries.

**Result:** `readonly number[]`, with no unit, in point-major order.

**Errors:** The same errors as `latinHypercubeCentered`.
This spelling is deprecated. Use `latinHypercubeCentered` in new code.

**Example:**

```js
import { load, SamplingError } from '@ricemath/sampling';

const m = await load();
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
console.log(JSON.stringify(m.f64.latinHypercubeCentred(2, 4, words)));
```

```text
[0.25,0.25,0.75,0.75]
```

**Method:** Forwards to `latinHypercubeCentered`.

## Errors

A failed call throws `SamplingError`. It has these fields:

- `status`: the full status code of the call.
- `code`: the name of the status kind.
- `input`: the name of the argument in error, or an empty string.
- `reason`: the text of the reason.

The exported `STATUS` constants are `OK` 0, `INVALID_INPUT` 1, `NO_VALUE` 2, `NO_CONVERGENCE` 3, `NULL_POINTER` 4, `PANIC` 5, `UNKNOWN_ERROR` 6 and `BAD_CALL` 100. `BAD_CALL` means a wrong argument type or count, or an unknown function name. No call is made then.

A module panic throws `WebAssembly.RuntimeError`. Do not reuse that instance.
Correct invalid inputs before retrying. Use a source with independent, uniform words.
`SamplingError` is also exported for `instanceof` checks. `STATUS` exports the numeric constants above.

## Number types

Plain calls use JavaScript numbers. `nameF32` rounds each real input with `Math.fround`
and calls the native single precision function. Its real results are single precision
numbers. Integer results remain BigInts. The form works on both `m.f64` and `m.f32`.

`aliasWeightsFromFloatRatio` and `aliasBuildFloatRatio` take a list of BigInts or
`{ num, den }` objects, mixed in the same list. Each part must be a signed 64-bit
integer, and the denominator must be nonzero. Fractions round once to double precision.
An integer that a JavaScript number cannot hold exactly, such as `2n ** 53n + 1n`,
is an error. Their `I64` forms take BigInts only. Both forms use double precision,
also when accessed through `m.f32`. Their results keep the plain function's structure
and exact BigInt fields. No inventory row for this package has an exact ratio result.

```js
import { load } from '@ricemath/sampling';

const m = await load();
const words = [0x9e3779b97f4a7c15n];
console.log(m.f64.normalF32(1 + 2 ** -30, 0, words));
console.log(m.f64.aliasWeightsFromFloatRatio([1n, { num: 3n, den: 1n }]).lost);
console.log(m.f64.aliasWeightsFromFloatI64([1n, 3n]).lost);
```

```text
1
0
0
```

The inventory's `-` means there is no such form. The batch functions
`uniformOpenBatch` and `stratifiedBatch` have no forms here: their Rust API takes
caller output slices and the current wasm binding has no batch dispatch. Use the
existing uniform and stratified calls. Other list and structure inputs keep their
native f32 forms; the alias ratio forms reuse the binding's existing weight buffers.

## Accuracy

The core results were compared with independent calculations at 60 decimal digits.
The checks also used NumPy and SciPy values and exact integer calculations.
For the original 27 functions, the largest reported float error is 0.4847 times
machine epsilon times the scale used for the comparison. Machine epsilon is the
spacing above 1. The scale includes the sizes of terms in the calculation.
This is a measured error for the tested inputs, not a bound for every possible input.
Integer checks are exact. The bindings also replay the same input words to check the result bits.
See the [validation report](https://github.com/ricemath/ricemath-sampling/blob/main/docs/validation-report.json).

The batch functions are in the Rust library only.
Not in this language: uniform_open_batch, stratified_batch, batch_kernel

## Release notes

### 0.1.1 — 2026-12-12

First npm release. It runs the samplers in Node and browsers through WebAssembly.
See the [full release notes](https://github.com/ricemath/ricemath-sampling/blob/main/CHANGELOG.md).

## Help

Report a problem on the [issues page](https://github.com/ricemath/ricemath-sampling/issues).

## Technical notes

The wrapper has no sampling formula. Each result comes from the packaged module.
The [module reference](https://github.com/ricemath/ricemath-sampling/blob/main/docs/wasm.md) describes the raw exports and slot format.
The TypeScript `call` declaration cannot express nested arrays; use named functions for typed array arguments.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sampling/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sampling/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
