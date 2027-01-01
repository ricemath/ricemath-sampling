# pyrmathsampling

**Languages:** [Rust](https://github.com/ricemath/ricemath-sampling/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sampling/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sampling/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sampling/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sampling/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sampling/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sampling/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sampling/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sampling/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sampling/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sampling/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sampling/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sampling/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sampling/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sampling/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sampling/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sampling/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-sampling/blob/main/cobol/README.md)

This library makes random numbers for you. A computer cannot roll a die, so it needs a method to make numbers that look random. Many jobs need random numbers in a special pattern, for example the waiting time for a bus or the height of a random person. This library gives you each of those patterns. People use it for games, simulations, tests and experiments. For example, you can make 1,000 random heights of adults to test a program. The numbers are exact, and the library never fails without telling you.

This page is for people who write Python. You need no knowledge of Rust.

## Install

```sh
pip install pyrmathsampling
```

The package needs Python 3.11 or later. Wheels exist for Linux (x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (x86_64). A wheel has no runtime dependency.

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows (Python 3.11 and later) | wheel | on PyPI |
| Other systems that have Rust (for example FreeBSD, riscv64 or ppc64le) | source package | install from source |
| Free-threaded Python (3.14t) | wheel without abi3 | built in the workflow |

Import the package in your program:

```python
import pyrmathsampling as sampling
```

Read the [install guide](https://github.com/ricemath/ricemath-sampling/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-sampling/blob/main/docs/python-wheels.md) and the [notes for Python users](https://github.com/ricemath/ricemath-sampling/blob/main/docs/python-notes.md). The [technical Python guide](https://github.com/ricemath/ricemath-sampling/blob/main/docs/python.md) tells how the package loads its native library.

## Quick start

The library has no random generator of its own. You give it a random source: a function that returns a random 64-bit whole number, or an iterator of such numbers. The examples use the generator of the standard `random` module.

This program gets two results:

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

print(sampling.uniform_open(1 << 63))
print(sampling.normal(10.0, 2.0, rng))
```

```text
0.5000000000000001
13.987620388210956
```

This program shows an error. The input `rate` must be above 0, so the call fails:

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

try:
    sampling.exponential(-1.0, rng)
except sampling.InvalidInputError as error:
    print(type(error).__name__, error.kind_name)
    print(error.name, error.position)
    print(error.reason)
    print(isinstance(error, ValueError))
    print(error)
```

```text
InvalidInputError invalid_input
rate 0
must be finite and positive
True
invalid_input: rate: must be finite and positive
```

## Functions

Each name in this table links to its section. Each function also has a twin with the suffix `_f32` that works in single precision. The twin is named in the section of the function.

| Group | Functions |
| --- | --- |
| Random numbers and shuffling | [`uniform_open`](#uniform_open), [`uniform_fine`](#uniform_fine), [`uniform_below`](#uniform_below), [`shuffle`](#shuffle) |
| Waiting times, lifetimes and heavy tails | [`exponential`](#exponential), [`weibull`](#weibull), [`gumbel`](#gumbel), [`logistic`](#logistic), [`cauchy`](#cauchy), [`pareto`](#pareto) |
| Normal (bell curve) numbers | [`standard_normal`](#standard_normal), [`normal`](#normal), [`normal_tail`](#normal_tail), [`normal_truncated`](#normal_truncated), [`normal_between`](#normal_between) |
| Several linked numbers and directions | [`cholesky_lower`](#cholesky_lower), [`multivariate_normal`](#multivariate_normal), [`dirichlet`](#dirichlet), [`unit_sphere`](#unit_sphere), [`unit_ball`](#unit_ball), [`von_mises`](#von_mises) |
| Gamma family | [`gamma`](#gamma), [`beta`](#beta), [`chi_squared`](#chi_squared), [`student_t`](#student_t), [`fisher_f`](#fisher_f) |
| Yes or no trials and counts | [`bernoulli`](#bernoulli), [`bernoulli_ratio`](#bernoulli_ratio), [`geometric`](#geometric), [`poisson`](#poisson), [`binomial`](#binomial), [`hypergeometric`](#hypergeometric), [`multinomial`](#multinomial) |
| Weighted choice, subsets and streams | [`alias_build`](#alias_build), [`alias_sample`](#alias_sample), [`alias_weights_from_float`](#alias_weights_from_float), [`alias_build_float`](#alias_build_float), [`choose_sorted`](#choose_sorted), [`reservoir_offer`](#reservoir_offer), [`reservoir_skip_start`](#reservoir_skip_start), [`reservoir_skip_next`](#reservoir_skip_next), [`weighted_reservoir_offer`](#weighted_reservoir_offer) |
| Space-filling sample points | [`stratified`](#stratified), [`latin_hypercube`](#latin_hypercube), [`latin_hypercube_centered`](#latin_hypercube_centered), [`jittered_grid`](#jittered_grid) |

Words to know: a *random source* gives raw random bits. A *distribution* is the pattern of how often each value comes. A *list that you own* is a Python list that you make before the call. The function writes its result into it, in place.

### `uniform_open`

- **In plain words:** Gives you one random number between 0 and 1, never 0 and never 1. Use it when you need a plain random fraction.
- **Call:** `uniform_open(bits: int) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `bits` | `int` | 64 random bits, any value | The random bits to turn into a number. | none |

- **Result:** `float`. A number strictly between 0 and 1.
- **Errors:** None. This function does not raise a sampling error for any input.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

print(sampling.uniform_open(1 << 63))
```

```text
0.5000000000000001
```

- **Method:** Turns the bits into a fraction with exact spacing.
- **Single precision:** `uniform_open_f32` does the same in single precision. It rounds float inputs to 32 bits. It returns the 32-bit result as a Python `float`.

### `uniform_fine`

- **In plain words:** Gives you one random number between 0 and 1, with fine detail near 0. Use it when very small values must also occur.
- **Call:** `uniform_fine(rng: Callable[[], int] | Iterator[int]) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rng` | `Callable[[], int] \| Iterator[int]` | random source | Gives 64 random bits each time you ask. You choose it. The library does not check its quality. A callable returns the next word. An iterator yields the words. | words are whole numbers from 0 to 2^64 - 1 |

- **Result:** `float`. A number above 0 and below 1. Very small values occur with the right chance.
- **Errors:** None. This function does not raise a sampling error for any input.
  - An exception from your random source passes through unchanged. A word outside 0 to 2^64 - 1 gives `OverflowError`.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

print(sampling.uniform_fine(rng))
```

```text
0.6974117474340424
```

- **Method:** Draws bits again to add detail, so tiny values keep their true chance.
- **Single precision:** `uniform_fine_f32` does the same in single precision. It rounds float inputs to 32 bits. It returns the 32-bit result as a Python `float`.

### `uniform_below`

- **In plain words:** Gives you a random whole number from 0 up to, but not including, n. Use it to roll a die or to pick a random position in a list.
- **Call:** `uniform_below(n: int, rng: Callable[[], int] | Iterator[int]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `int` | a count, whole number | How many values to pick from. | 1 or more |
| `rng` | `Callable[[], int] \| Iterator[int]` | random source | Gives 64 random bits each time you ask. You choose it. The library does not check its quality. A callable returns the next word. An iterator yields the words. | words are whole numbers from 0 to 2^64 - 1 |

- **Result:** `int`. A whole number from 0 to n minus 1. Each value has the same chance.
- **Errors:** `InvalidInputError` (a `ValueError`): `n` is 0. It also fails if the random source keeps giving bad bits (a source that repeats one value). Read `error.name` to see which input is wrong. Correct that input.
  - `NoConvergenceError` (an `ArithmeticError`): the random source keeps giving words that the method rejects. Use a better random source.
  - An exception from your random source passes through unchanged. A word outside 0 to 2^64 - 1 gives `OverflowError`.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

print(sampling.uniform_below(6, rng))
```

```text
5
```

- **Method:** Throws away bits that would favour some values, so the result has no bias.
- **Single precision:** `uniform_below_f32` has the same arguments and gives the same result. It exists so that every function has a pair.

### `shuffle`

- **In plain words:** Puts the items of a list in a random order. Use it to deal cards or to mix test data.
- **Call:** `shuffle(items: MutableSequence[int], rng: Callable[[], int] | Iterator[int]) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `items` | `MutableSequence[int]` | a list that you own | The list to mix. Any length that fits in a 64-bit count. | none |
| `rng` | `Callable[[], int] \| Iterator[int]` | random source | Gives 64 random bits each time you ask. You choose it. The library does not check its quality. A callable returns the next word. An iterator yields the words. | words are whole numbers from 0 to 2^64 - 1 |

- **Result:** `None`. Nothing. The list is changed in place. Each order has the same chance.
- **Errors:** `InvalidInputError` (a `ValueError`): The list length does not fit in a 64-bit count, or the random source is bad. Read `error.name` to see which input is wrong. Correct that input.
  - `NoConvergenceError` (an `ArithmeticError`): the random source keeps giving words that the method rejects. Use a better random source.
  - An exception from your random source passes through unchanged. A word outside 0 to 2^64 - 1 gives `OverflowError`.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

items = list(range(8))
sampling.shuffle(items, rng)
print(items)
```

```text
[3, 6, 1, 5, 4, 0, 2, 7]
```

- **Method:** Fisher and Yates method: go through the list and swap each item with a random earlier place.
- **Single precision:** `shuffle_f32` has the same arguments and gives the same result. It exists so that every function has a pair.

### `exponential`

- **In plain words:** Gives you a random waiting time between events that arrive at a steady average rate. Use it for the time until the next phone call or the next failure.
- **Call:** `exponential(rate: float, rng: Callable[[], int] | Iterator[int]) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rate` | `float` | events per unit of time | How often events come. | finite and above 0 |
| `rng` | `Callable[[], int] \| Iterator[int]` | random source | Gives 64 random bits each time you ask. You choose it. The library does not check its quality. A callable returns the next word. An iterator yields the words. | words are whole numbers from 0 to 2^64 - 1 |

- **Result:** `float`. A time above 0. Its average is 1 divided by the rate.
- **Errors:** `InvalidInputError` (a `ValueError`): An input is outside its range, or the result is too large for the number type, or the random source is bad. Read `error.name` to see which input is wrong. Correct that input.
  - `NoValueError` (an `ArithmeticError`): the result does not fit the number type. Use smaller inputs.
  - `NoConvergenceError` (an `ArithmeticError`): the random source keeps giving words that the method rejects. Use a better random source.
  - An exception from your random source passes through unchanged. A word outside 0 to 2^64 - 1 gives `OverflowError`.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

print(sampling.exponential(0.5, rng))
```

```text
4.06456936990227
```

- **Method:** Turns a uniform number into a time with the inverse of the cumulative chance.
- **Single precision:** `exponential_f32` does the same in single precision. It rounds float inputs to 32 bits. It returns the 32-bit result as a Python `float`.

### `weibull`

- **In plain words:** Gives you a random lifetime of a part that wears out or fails early. Use it to model how long a machine part lasts.
- **Call:** `weibull(shape: float, scale: float, rng: Callable[[], int] | Iterator[int]) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `shape` | `float` | no unit | Below 1 means early failures, above 1 means wear out. | finite and above 0 |
| `scale` | `float` | same unit as the result | A typical lifetime. | finite and above 0 |
| `rng` | `Callable[[], int] \| Iterator[int]` | random source | Gives 64 random bits each time you ask. You choose it. The library does not check its quality. A callable returns the next word. An iterator yields the words. | words are whole numbers from 0 to 2^64 - 1 |

- **Result:** `float`. A lifetime above 0.
- **Errors:** `InvalidInputError` (a `ValueError`): An input is outside its range, or the result is too large for the number type, or the random source is bad. Read `error.name` to see which input is wrong. Correct that input.
  - `NoValueError` (an `ArithmeticError`): the result does not fit the number type. Use smaller inputs.
  - `NoConvergenceError` (an `ArithmeticError`): the random source keeps giving words that the method rejects. Use a better random source.
  - An exception from your random source passes through unchanged. A word outside 0 to 2^64 - 1 gives `OverflowError`.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

print(sampling.weibull(1.5, 100.0, rng))
```

```text
160.44383332043296
```

- **Method:** Turns a uniform number into a lifetime with the inverse of the cumulative chance.
- **Single precision:** `weibull_f32` does the same in single precision. It rounds float inputs to 32 bits. It returns the 32-bit result as a Python `float`.

### `gumbel`

- **In plain words:** Gives you a random value for the largest of many things, such as the highest flood in a year. Use it to model extremes.
- **Call:** `gumbel(location: float, scale: float, rng: Callable[[], int] | Iterator[int]) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `location` | `float` | any unit | The most likely value. | any finite number |
| `scale` | `float` | same unit | The spread. | finite and above 0 |
| `rng` | `Callable[[], int] \| Iterator[int]` | random source | Gives 64 random bits each time you ask. You choose it. The library does not check its quality. A callable returns the next word. An iterator yields the words. | words are whole numbers from 0 to 2^64 - 1 |

- **Result:** `float`. Any finite number.
- **Errors:** `InvalidInputError` (a `ValueError`): An input is outside its range, or the result is too large for the number type, or the random source is bad. Read `error.name` to see which input is wrong. Correct that input.
  - `NoValueError` (an `ArithmeticError`): the result does not fit the number type. Use smaller inputs.
  - `NoConvergenceError` (an `ArithmeticError`): the random source keeps giving words that the method rejects. Use a better random source.
  - An exception from your random source passes through unchanged. A word outside 0 to 2^64 - 1 gives `OverflowError`.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

print(sampling.gumbel(0.0, 1.0, rng))
```

```text
1.9628798366320517
```

- **Method:** Turns a uniform number into a value with the inverse of the cumulative chance.
- **Single precision:** `gumbel_f32` does the same in single precision. It rounds float inputs to 32 bits. It returns the 32-bit result as a Python `float`.

### `logistic`

- **In plain words:** Gives you a random value with a bell shape that has longer tails than the normal bell. Use it for noise with some far values.
- **Call:** `logistic(location: float, scale: float, rng: Callable[[], int] | Iterator[int]) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `location` | `float` | any unit | The centre. | any finite number |
| `scale` | `float` | same unit | The spread. | finite and above 0 |
| `rng` | `Callable[[], int] \| Iterator[int]` | random source | Gives 64 random bits each time you ask. You choose it. The library does not check its quality. A callable returns the next word. An iterator yields the words. | words are whole numbers from 0 to 2^64 - 1 |

- **Result:** `float`. Any finite number.
- **Errors:** `InvalidInputError` (a `ValueError`): An input is outside its range, or the result is too large for the number type, or the random source is bad. Read `error.name` to see which input is wrong. Correct that input.
  - `NoValueError` (an `ArithmeticError`): the result does not fit the number type. Use smaller inputs.
  - `NoConvergenceError` (an `ArithmeticError`): the random source keeps giving words that the method rejects. Use a better random source.
  - An exception from your random source passes through unchanged. A word outside 0 to 2^64 - 1 gives `OverflowError`.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

print(sampling.logistic(0.0, 1.0, rng))
```

```text
1.8918313297291227
```

- **Method:** Turns a uniform number into a value with the inverse of the cumulative chance.
- **Single precision:** `logistic_f32` does the same in single precision. It rounds float inputs to 32 bits. It returns the 32-bit result as a Python `float`.

### `cauchy`

- **In plain words:** Gives you random values that are often near the centre but sometimes very far from it. Use it to test code against wild outliers.
- **Call:** `cauchy(location: float, scale: float, rng: Callable[[], int] | Iterator[int]) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `location` | `float` | any unit | The centre. | any finite number |
| `scale` | `float` | same unit | The spread. | finite and above 0 |
| `rng` | `Callable[[], int] \| Iterator[int]` | random source | Gives 64 random bits each time you ask. You choose it. The library does not check its quality. A callable returns the next word. An iterator yields the words. | words are whole numbers from 0 to 2^64 - 1 |

- **Result:** `float`. Any finite number. The average of many results does not settle.
- **Errors:** `InvalidInputError` (a `ValueError`): An input is outside its range, or the result is too large for the number type, or the random source is bad. Read `error.name` to see which input is wrong. Correct that input.
  - `NoValueError` (an `ArithmeticError`): the result does not fit the number type. Use smaller inputs.
  - `NoConvergenceError` (an `ArithmeticError`): the random source keeps giving words that the method rejects. Use a better random source.
  - An exception from your random source passes through unchanged. A word outside 0 to 2^64 - 1 gives `OverflowError`.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

print(sampling.cauchy(0.0, 1.0, rng))
```

```text
2.290386450702853
```

- **Method:** Turns a uniform number into a value with the inverse of the cumulative chance.
- **Single precision:** `cauchy_f32` does the same in single precision. It rounds float inputs to 32 bits. It returns the 32-bit result as a Python `float`.

### `pareto`

- **In plain words:** Gives you a random size where small sizes are common and huge sizes are rare. Use it for income, city size or file size.
- **Call:** `pareto(shape: float, scale: float, rng: Callable[[], int] | Iterator[int]) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `shape` | `float` | no unit | A higher value makes huge sizes rarer. | finite and above 0 |
| `scale` | `float` | same unit as the result | The smallest possible size. | finite and above 0 |
| `rng` | `Callable[[], int] \| Iterator[int]` | random source | Gives 64 random bits each time you ask. You choose it. The library does not check its quality. A callable returns the next word. An iterator yields the words. | words are whole numbers from 0 to 2^64 - 1 |

- **Result:** `float`. A number at or above the scale.
- **Errors:** `InvalidInputError` (a `ValueError`): An input is outside its range, or the result is too large for the number type, or the random source is bad. Read `error.name` to see which input is wrong. Correct that input.
  - `NoValueError` (an `ArithmeticError`): the result does not fit the number type. Use smaller inputs.
  - `NoConvergenceError` (an `ArithmeticError`): the random source keeps giving words that the method rejects. Use a better random source.
  - An exception from your random source passes through unchanged. A word outside 0 to 2^64 - 1 gives `OverflowError`.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

print(sampling.pareto(2.0, 1.0, rng))
```

```text
2.76251733648696
```

- **Method:** Turns a uniform number into a size with the inverse of the cumulative chance.
- **Single precision:** `pareto_f32` does the same in single precision. It rounds float inputs to 32 bits. It returns the 32-bit result as a Python `float`.

### `standard_normal`

- **In plain words:** Gives you a random number from the bell curve with centre 0 and spread 1. Use it as noise or as a building block.
- **Call:** `standard_normal(rng: Callable[[], int] | Iterator[int]) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rng` | `Callable[[], int] \| Iterator[int]` | random source | Gives 64 random bits each time you ask. You choose it. The library does not check its quality. A callable returns the next word. An iterator yields the words. | words are whole numbers from 0 to 2^64 - 1 |

- **Result:** `float`. A finite number. Most results are between -3 and 3.
- **Errors:** `InvalidInputError` (a `ValueError`): The random source is bad. Read `error.name` to see which input is wrong. Correct that input.
  - `NoConvergenceError` (an `ArithmeticError`): the random source keeps giving words that the method rejects. Use a better random source.
  - An exception from your random source passes through unchanged. A word outside 0 to 2^64 - 1 gives `OverflowError`.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

print(sampling.standard_normal(rng))
```

```text
1.9938101941054784
```

- **Method:** Ziggurat method: cut the bell into 256 layers and pick a layer. A short exact step handles the far tail.
- **Single precision:** `standard_normal_f32` does the same in single precision. It rounds float inputs to 32 bits. It returns the 32-bit result as a Python `float`.

### `normal`

- **In plain words:** Gives you a random number from a bell curve with the centre and spread that you choose. Use it for heights, measurement errors or noise.
- **Call:** `normal(mean: float, standard_deviation: float, rng: Callable[[], int] | Iterator[int]) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mean` | `float` | any unit | The centre. | any finite number |
| `standard_deviation` | `float` | same unit | The spread. | finite and 0 or more |
| `rng` | `Callable[[], int] \| Iterator[int]` | random source | Gives 64 random bits each time you ask. You choose it. The library does not check its quality. A callable returns the next word. An iterator yields the words. | words are whole numbers from 0 to 2^64 - 1 |

- **Result:** `float`. A finite number.
- **Errors:** `InvalidInputError` (a `ValueError`): An input is outside its range, the result is too large, or the random source is bad. Read `error.name` to see which input is wrong. Correct that input.
  - `NoValueError` (an `ArithmeticError`): the result does not fit the number type. Use smaller inputs.
  - `NoConvergenceError` (an `ArithmeticError`): the random source keeps giving words that the method rejects. Use a better random source.
  - An exception from your random source passes through unchanged. A word outside 0 to 2^64 - 1 gives `OverflowError`.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

print(sampling.normal(170.0, 8.0, rng))
```

```text
185.95048155284383
```

- **Method:** Draws a standard normal number, then multiplies by the spread and adds the centre.
- **Single precision:** `normal_f32` does the same in single precision. It rounds float inputs to 32 bits. It returns the 32-bit result as a Python `float`.

### `normal_tail`

- **In plain words:** Gives you a random number from the bell curve that is known to be above a limit. Use it to study rare, large values.
- **Call:** `normal_tail(a: float, rng: Callable[[], int] | Iterator[int]) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `float` | same unit as the result, in standard deviations | The limit. | finite, from 0 to 2^32 |
| `rng` | `Callable[[], int] \| Iterator[int]` | random source | Gives 64 random bits each time you ask. You choose it. The library does not check its quality. A callable returns the next word. An iterator yields the words. | words are whole numbers from 0 to 2^64 - 1 |

- **Result:** `float`. A number at or above `a`.
- **Errors:** `InvalidInputError` (a `ValueError`): `a` is not finite, is below 0 or is above 2^32. Or the random source is bad. Read `error.name` to see which input is wrong. Correct that input.
  - `NoConvergenceError` (an `ArithmeticError`): the random source keeps giving words that the method rejects. Use a better random source.
  - An exception from your random source passes through unchanged. A word outside 0 to 2^64 - 1 gives `OverflowError`.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

print(sampling.normal_tail(3.0, rng))
```

```text
3.109114072464088
```

- **Method:** Rejection method: draw candidates from a simple shape and keep one with the right chance.
- **Single precision:** `normal_tail_f32` does the same in single precision. It rounds float inputs to 32 bits. It returns the 32-bit result as a Python `float`.

### `von_mises`

- **In plain words:** Gives you a random direction on a circle, as an angle in radians. Most angles fall near `location`. A larger `concentration` keeps them closer.
- **Call:** `von_mises(location: float, concentration: float, rng: Callable[[], int] | Iterator[int]) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `location` | `float` | radians | The mean direction. | finite |
| `concentration` | `float` | none | How tight the angles are. 0 gives a uniform angle. | finite, from 0 to 1e15 |
| `rng` | `Callable[[], int] \| Iterator[int]` | random source | Gives 64 random bits each time you ask. You choose it. The library does not check its quality. A callable returns the next word. An iterator yields the words. | words are whole numbers from 0 to 2^64 - 1 |

- **Result:** `float`. An angle in radians, above -pi and at most pi.
- **Errors:** `InvalidInputError` (a `ValueError`): `location` is not finite, or `concentration` is below 0, not finite or above 1e15. Read `error.name` to see which input is wrong. Correct that input.
  - `NoConvergenceError` (an `ArithmeticError`): the random source keeps giving words that the method rejects. Use a better random source.
  - An exception from your random source passes through unchanged. A word outside 0 to 2^64 - 1 gives `OverflowError`.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

print(sampling.von_mises(0.0, 2.0, rng))
```

```text
1.7549838436887708
```

- **Method:** Rejection method with a wrapped Cauchy curve. See `docs/expansion/von-mises.md`.
- **Single precision:** `von_mises_f32` does the same in single precision. It rounds float inputs to 32 bits. It returns the 32-bit result as a Python `float`.

### `normal_truncated`

- **In plain words:** Gives you a random bell-curve number that is kept between a lower and an upper limit. Use it when a value cannot be outside a range, for example a measured height.
- **Call:** `normal_truncated(lower: float, upper: float, rng: Callable[[], int] | Iterator[int]) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lower` | `float` | same unit as the result | The lowest allowed value of a standard normal number. | any finite number, below `upper` |
| `upper` | `float` | same unit as the result | The highest allowed value. | any finite number, above `lower` |
| `rng` | `Callable[[], int] \| Iterator[int]` | random source | Gives 64 random bits each time you ask. You choose it. The library does not check its quality. A callable returns the next word. An iterator yields the words. | words are whole numbers from 0 to 2^64 - 1 |

- **Result:** `float`. A finite number from `lower` to `upper`. It comes from the standard normal pattern (mean 0, standard deviation 1).
- **Errors:** `InvalidInputError` (a `ValueError`): `upper` is not above `lower`. Read `error.name` to see which input is wrong. Correct that input.
  - An exception from your random source passes through unchanged. A word outside 0 to 2^64 - 1 gives `OverflowError`.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

print(sampling.normal_truncated(-1.0, 2.0, rng))
```

```text
1.9938101941054784
```

- **Method:** Draws from the bell curve and keeps the part between the two limits.
- **Single precision:** `normal_truncated_f32` does the same in single precision. It rounds float inputs to 32 bits. It returns the 32-bit result as a Python `float`.

### `normal_between`

- **In plain words:** Gives you a random bell-curve number with your own centre and spread, kept between a lower and an upper limit.
- **Call:** `normal_between(mean: float, std_dev: float, lower: float, upper: float, rng: Callable[[], int] | Iterator[int]) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mean` | `float` | any unit | The centre of the bell curve. | any finite number |
| `std_dev` | `float` | same unit as `mean` | The spread. | finite and above 0 |
| `lower` | `float` | same unit as `mean` | The lowest allowed value. | any finite number, below `upper` |
| `upper` | `float` | same unit as `mean` | The highest allowed value. | any finite number, above `lower` |
| `rng` | `Callable[[], int] \| Iterator[int]` | random source | Gives 64 random bits each time you ask. You choose it. The library does not check its quality. A callable returns the next word. An iterator yields the words. | words are whole numbers from 0 to 2^64 - 1 |

- **Result:** `float`. A finite number from `lower` to `upper`.
- **Errors:** `InvalidInputError` (a `ValueError`): `std_dev` is not finite and above 0, or `upper` is not above `lower`. Read `error.name` to see which input is wrong. Correct that input.
  - An exception from your random source passes through unchanged. A word outside 0 to 2^64 - 1 gives `OverflowError`.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

print(sampling.normal_between(10.0, 2.0, 8.0, 13.0, rng))
```

```text
12.73932680245935
```

- **Method:** Draws from the bell curve and keeps the part between the two limits.
- **Single precision:** `normal_between_f32` does the same in single precision. It rounds float inputs to 32 bits. It returns the 32-bit result as a Python `float`.

### `cholesky_lower`

- **In plain words:** Splits a covariance table (how much several numbers vary together) into a lower-triangle table. You give this table to `multivariate_normal`.
- **Call:** `cholesky_lower(covariance: Sequence[float], n: int, lower: MutableSequence[float]) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `covariance` | `Sequence[float]` | same unit as the squared values | The covariance table, row by row. It has `n * n` numbers and must be symmetric. | finite, positive definite |
| `n` | `int` | a count | The number of values in one sample. | 1 or more |
| `lower` | `MutableSequence[float]` | a list that you own | Space for the answer. The function writes the lower triangle here, row by row. | length `n * n` |

- **Result:** `None`. Nothing. The list `lower` changes in place.
- **Errors:** `InvalidInputError` (a `ValueError`): `lower` does not have `n * n` places, or `covariance` is not a positive definite table. Read `error.name` to see which input is wrong. Correct that input.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

lower = [0.0] * 4
sampling.cholesky_lower([4.0, 2.0, 2.0, 3.0], 2, lower)
print(lower)
```

```text
[2.0, 0.0, 1.0, 1.4142135623730951]
```

- **Method:** Cholesky factorisation of the covariance table.
- **Single precision:** `cholesky_lower_f32` does the same in single precision. It rounds float inputs to 32 bits. It returns the 32-bit result as a Python `float`.

### `multivariate_normal`

- **In plain words:** Gives you one random point of several linked bell-curve numbers, for example height and weight of one random person.
- **Call:** `multivariate_normal(mean: Sequence[float], lower: Sequence[float], out: MutableSequence[float], rng: Callable[[], int] | Iterator[int]) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mean` | `Sequence[float]` | any unit | The centre of each value. | finite numbers; its length is `n` |
| `lower` | `Sequence[float]` | a list from `cholesky_lower` | The lower-triangle table of the covariance. | `n * n` finite numbers with a diagonal above 0 |
| `out` | `MutableSequence[float]` | a list that you own | Space for the point. | length `n`, the length of `mean` |
| `rng` | `Callable[[], int] \| Iterator[int]` | random source | Gives 64 random bits each time you ask. You choose it. The library does not check its quality. A callable returns the next word. An iterator yields the words. | words are whole numbers from 0 to 2^64 - 1 |

- **Result:** `None`. Nothing. The list `out` holds the point.
- **Errors:** `InvalidInputError` (a `ValueError`): `out` has a different length than `mean`, or `lower` is not a valid table. Read `error.name` to see which input is wrong. Correct that input.
  - An exception from your random source passes through unchanged. A word outside 0 to 2^64 - 1 gives `OverflowError`.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

lower = [0.0] * 4
sampling.cholesky_lower([4.0, 2.0, 2.0, 3.0], 2, lower)
point = [0.0, 0.0]
sampling.multivariate_normal([1.0, 2.0], lower, point, rng)
print(point)
```

```text
[4.987620388210956, 2.813601815264173]
```

- **Method:** Draws independent standard normal numbers, multiplies them with the lower-triangle table and adds the mean.
- **Single precision:** `multivariate_normal_f32` does the same in single precision. It rounds float inputs to 32 bits. It returns the 32-bit result as a Python `float`.

### `dirichlet`

- **In plain words:** Gives you random shares that add up to 1, for example a random split of a budget in three parts. You set how even the split is.
- **Call:** `dirichlet(alpha: Sequence[float], out: MutableSequence[float], rng: Callable[[], int] | Iterator[int]) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `alpha` | `Sequence[float]` | no unit | One shape number for each share. A higher number gives a larger average share. | finite and above 0 for each place |
| `out` | `MutableSequence[float]` | a list that you own | Space for the shares. | same length as `alpha` |
| `rng` | `Callable[[], int] \| Iterator[int]` | random source | Gives 64 random bits each time you ask. You choose it. The library does not check its quality. A callable returns the next word. An iterator yields the words. | words are whole numbers from 0 to 2^64 - 1 |

- **Result:** `None`. Nothing. The list `out` holds the shares. Each is from 0 to 1 and they add up to 1.
- **Errors:** `InvalidInputError` (a `ValueError`): A number of `alpha` is not finite and above 0, or `out` has a different length than `alpha`. Read `error.name` to see which input is wrong. Correct that input.
  - An exception from your random source passes through unchanged. A word outside 0 to 2^64 - 1 gives `OverflowError`.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

shares = [0.0] * 3
sampling.dirichlet([1.0, 2.0, 3.0], shares, rng)
print(shares)
```

```text
[0.39428272554715593, 0.02641846315860269, 0.5792988112942413]
```

- **Method:** Draws one gamma number for each share and divides each by the sum.
- **Single precision:** `dirichlet_f32` does the same in single precision. It rounds float inputs to 32 bits. It returns the 32-bit result as a Python `float`.

### `unit_sphere`

- **In plain words:** Gives you a random point on the surface of a sphere with radius 1, in as many dimensions as the length of your list. Use it for a random direction.
- **Call:** `unit_sphere(out: MutableSequence[float], rng: Callable[[], int] | Iterator[int]) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `out` | `MutableSequence[float]` | a list that you own | Space for the point. Its length is the number of dimensions. | from 1 to 2^32 - 1 places |
| `rng` | `Callable[[], int] \| Iterator[int]` | random source | Gives 64 random bits each time you ask. You choose it. The library does not check its quality. A callable returns the next word. An iterator yields the words. | words are whole numbers from 0 to 2^64 - 1 |

- **Result:** `None`. Nothing. The list `out` holds the point. Its distance from the centre is 1.
- **Errors:** `InvalidInputError` (a `ValueError`): `out` is empty or too long. Read `error.name` to see which input is wrong. Correct that input.
  - An exception from your random source passes through unchanged. A word outside 0 to 2^64 - 1 gives `OverflowError`.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

point = [0.0] * 3
sampling.unit_sphere(point, rng)
print(point)
```

```text
[0.9216369788609649, -0.38576229361434344, 0.04210382430889823]
```

- **Method:** Draws normal numbers for each dimension and divides them by their length.
- **Single precision:** `unit_sphere_f32` does the same in single precision. It rounds float inputs to 32 bits. It returns the 32-bit result as a Python `float`.

### `unit_ball`

- **In plain words:** Gives you a random point inside a ball with radius 1, in as many dimensions as the length of your list. Each place in the ball has the same chance.
- **Call:** `unit_ball(out: MutableSequence[float], rng: Callable[[], int] | Iterator[int]) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `out` | `MutableSequence[float]` | a list that you own | Space for the point. Its length is the number of dimensions. | from 1 to 2^32 - 1 places |
| `rng` | `Callable[[], int] \| Iterator[int]` | random source | Gives 64 random bits each time you ask. You choose it. The library does not check its quality. A callable returns the next word. An iterator yields the words. | words are whole numbers from 0 to 2^64 - 1 |

- **Result:** `None`. Nothing. The list `out` holds the point. Its distance from the centre is at most 1.
- **Errors:** `InvalidInputError` (a `ValueError`): `out` is empty or too long. Read `error.name` to see which input is wrong. Correct that input.
  - An exception from your random source passes through unchanged. A word outside 0 to 2^64 - 1 gives `OverflowError`.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

point = [0.0] * 3
sampling.unit_ball(point, rng)
print(point)
```

```text
[0.863089766454003, -0.36125665043719085, 0.03942916866736246]
```

- **Method:** Takes a random direction and scales it by a random radius.
- **Single precision:** `unit_ball_f32` does the same in single precision. It rounds float inputs to 32 bits. It returns the 32-bit result as a Python `float`.

### `gamma`

- **In plain words:** Gives you a random waiting time until several events have happened. Use it for the total time of a few steps.
- **Call:** `gamma(shape: float, scale: float, rng: Callable[[], int] | Iterator[int]) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `shape` | `float` | no unit | How many events, can be a fraction. | finite and above 0 |
| `scale` | `float` | unit of the result | The time for one event. | finite and above 0 |
| `rng` | `Callable[[], int] \| Iterator[int]` | random source | Gives 64 random bits each time you ask. You choose it. The library does not check its quality. A callable returns the next word. An iterator yields the words. | words are whole numbers from 0 to 2^64 - 1 |

- **Result:** `float`. A number above 0.
- **Errors:** `InvalidInputError` (a `ValueError`): An input is outside its range, the result is too large for the number type, or the random source is bad. Read `error.name` to see which input is wrong. Correct that input.
  - `NoValueError` (an `ArithmeticError`): the result does not fit the number type. Use smaller inputs.
  - `NoConvergenceError` (an `ArithmeticError`): the random source keeps giving words that the method rejects. Use a better random source.
  - An exception from your random source passes through unchanged. A word outside 0 to 2^64 - 1 gives `OverflowError`.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

print(sampling.gamma(2.5, 2.0, rng))
```

```text
13.251998715551403
```

- **Method:** Marsaglia and Tsang style rejection from a normal number and a uniform number.
- **Single precision:** `gamma_f32` does the same in single precision. It rounds float inputs to 32 bits. It returns the 32-bit result as a Python `float`.

### `beta`

- **In plain words:** Gives you a random fraction between 0 and 1. Use it to model a unknown rate, such as a click rate, with a prior belief.
- **Call:** `beta(a: float, b: float, rng: Callable[[], int] | Iterator[int]) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `float` | no unit | The first shape. | finite and above 0 |
| `b` | `float` | no unit | The second shape. | finite and above 0 |
| `rng` | `Callable[[], int] \| Iterator[int]` | random source | Gives 64 random bits each time you ask. You choose it. The library does not check its quality. A callable returns the next word. An iterator yields the words. | words are whole numbers from 0 to 2^64 - 1 |

- **Result:** `float`. A number from 0 to 1.
- **Errors:** `InvalidInputError` (a `ValueError`): An input is outside its range, the result is too large for the number type, or the random source is bad. Read `error.name` to see which input is wrong. Correct that input.
  - `NoValueError` (an `ArithmeticError`): the result does not fit the number type. Use smaller inputs.
  - `NoConvergenceError` (an `ArithmeticError`): the random source keeps giving words that the method rejects. Use a better random source.
  - An exception from your random source passes through unchanged. A word outside 0 to 2^64 - 1 gives `OverflowError`.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

print(sampling.beta(2.0, 5.0, rng))
```

```text
0.7637822522258176
```

- **Method:** Draws two gamma numbers and divides the first by their sum.
- **Single precision:** `beta_f32` does the same in single precision. It rounds float inputs to 32 bits. It returns the 32-bit result as a Python `float`.

### `chi_squared`

- **In plain words:** Gives you a random number that behaves like a sum of squared bell-curve numbers. Use it to test how large a spread is.
- **Call:** `chi_squared(degrees_of_freedom: float, rng: Callable[[], int] | Iterator[int]) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `degrees_of_freedom` | `float` | a count, may be a fraction | How many squares. | finite and above 0 |
| `rng` | `Callable[[], int] \| Iterator[int]` | random source | Gives 64 random bits each time you ask. You choose it. The library does not check its quality. A callable returns the next word. An iterator yields the words. | words are whole numbers from 0 to 2^64 - 1 |

- **Result:** `float`. A number above 0.
- **Errors:** `InvalidInputError` (a `ValueError`): An input is outside its range, the result is too large for the number type, or the random source is bad. Read `error.name` to see which input is wrong. Correct that input.
  - `NoValueError` (an `ArithmeticError`): the result does not fit the number type. Use smaller inputs.
  - `NoConvergenceError` (an `ArithmeticError`): the random source keeps giving words that the method rejects. Use a better random source.
  - An exception from your random source passes through unchanged. A word outside 0 to 2^64 - 1 gives `OverflowError`.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

print(sampling.chi_squared(4.0, rng))
```

```text
11.586286733803547
```

- **Method:** Draws a gamma number and doubles it.
- **Single precision:** `chi_squared_f32` does the same in single precision. It rounds float inputs to 32 bits. It returns the 32-bit result as a Python `float`.

### `student_t`

- **In plain words:** Gives you a random number from the t shape, a bell curve with heavy tails. Use it for small samples or for noise with outliers.
- **Call:** `student_t(degrees_of_freedom: float, rng: Callable[[], int] | Iterator[int]) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `degrees_of_freedom` | `float` | a count, may be a fraction | A low value gives heavier tails. | finite and above 0 |
| `rng` | `Callable[[], int] \| Iterator[int]` | random source | Gives 64 random bits each time you ask. You choose it. The library does not check its quality. A callable returns the next word. An iterator yields the words. | words are whole numbers from 0 to 2^64 - 1 |

- **Result:** `float`. A finite number.
- **Errors:** `InvalidInputError` (a `ValueError`): An input is outside its range, the result is too large for the number type, or the random source is bad. Read `error.name` to see which input is wrong. Correct that input.
  - `NoValueError` (an `ArithmeticError`): the result does not fit the number type. Use smaller inputs.
  - `NoConvergenceError` (an `ArithmeticError`): the random source keeps giving words that the method rejects. Use a better random source.
  - An exception from your random source passes through unchanged. A word outside 0 to 2^64 - 1 gives `OverflowError`.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

print(sampling.student_t(5.0, rng))
```

```text
2.9323385183859876
```

- **Method:** Divides a normal number by the square root of a scaled chi-squared number.
- **Single precision:** `student_t_f32` does the same in single precision. It rounds float inputs to 32 bits. It returns the 32-bit result as a Python `float`.

### `fisher_f`

- **In plain words:** Gives you a random number of the F pattern. It is the ratio of two spreads. Statisticians use it to compare variances.
- **Call:** `fisher_f(d1: float, d2: float, rng: Callable[[], int] | Iterator[int]) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d1` | `float` | a count, may be a fraction | Degrees of freedom of the top spread. | finite and above 0 |
| `d2` | `float` | a count, may be a fraction | Degrees of freedom of the bottom spread. | finite and above 0 |
| `rng` | `Callable[[], int] \| Iterator[int]` | random source | Gives 64 random bits each time you ask. You choose it. The library does not check its quality. A callable returns the next word. An iterator yields the words. | words are whole numbers from 0 to 2^64 - 1 |

- **Result:** `float`. A number above 0.
- **Errors:** `InvalidInputError` (a `ValueError`): `d1` or `d2` is not finite and above 0, or the result is too large. Read `error.name` to see which input is wrong. Correct that input.
  - `NoValueError` (an `ArithmeticError`): the result does not fit the number type. Use smaller inputs.
  - An exception from your random source passes through unchanged. A word outside 0 to 2^64 - 1 gives `OverflowError`.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

print(sampling.fisher_f(5.0, 10.0, rng))
```

```text
7.396463984499533
```

- **Method:** Divides two chi-squared numbers, each divided by its degrees of freedom.
- **Single precision:** `fisher_f_f32` does the same in single precision. It rounds float inputs to 32 bits. It returns the 32-bit result as a Python `float`.

### `bernoulli`

- **In plain words:** Gives you true or false, where true has the chance that you set. Use it for a coin flip or for a yes or no event.
- **Call:** `bernoulli(p: float, rng: Callable[[], int] | Iterator[int]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `float` | chance, no unit | The chance of true. | finite, from 0 to 1 |
| `rng` | `Callable[[], int] \| Iterator[int]` | random source | Gives 64 random bits each time you ask. You choose it. The library does not check its quality. A callable returns the next word. An iterator yields the words. | words are whole numbers from 0 to 2^64 - 1 |

- **Result:** `int`. `1` for true or `0` for false.
- **Errors:** `InvalidInputError` (a `ValueError`): `p` is not finite or is outside 0 to 1. Read `error.name` to see which input is wrong. Correct that input.
  - An exception from your random source passes through unchanged. A word outside 0 to 2^64 - 1 gives `OverflowError`.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

print(sampling.bernoulli(0.3, rng))
```

```text
0
```

- **Method:** Compares random bits with the exact binary value of `p`.
- **Single precision:** `bernoulli_f32` rounds the float input to 32 bits first. It returns a Python `int`.

### `bernoulli_ratio`

- **In plain words:** Gives you true or false, where the chance is a fraction of two whole numbers. Use it when the chance is exact, such as 3 in 7.
- **Call:** `bernoulli_ratio(numerator: int, denominator: int, rng: Callable[[], int] | Iterator[int]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `numerator` | `int` | whole number | The top of the fraction. | 0 up to the denominator |
| `denominator` | `int` | whole number | The bottom. | 1 or more |
| `rng` | `Callable[[], int] \| Iterator[int]` | random source | Gives 64 random bits each time you ask. You choose it. The library does not check its quality. A callable returns the next word. An iterator yields the words. | words are whole numbers from 0 to 2^64 - 1 |

- **Result:** `int`. `1` for true or `0` for false. The chance of true is exactly numerator divided by denominator.
- **Errors:** `InvalidInputError` (a `ValueError`): The denominator is 0, or the numerator is above the denominator. Read `error.name` to see which input is wrong. Correct that input.
  - An exception from your random source passes through unchanged. A word outside 0 to 2^64 - 1 gives `OverflowError`.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

print(sampling.bernoulli_ratio(1, 3, rng))
```

```text
0
```

- **Method:** Picks a whole number below the denominator and tests if it is below the numerator.
- **Single precision:** `bernoulli_ratio_f32` has the same arguments and gives the same result. It exists so that every function has a pair.

### `geometric`

- **In plain words:** Gives you the number of failures before the first success. Use it to count how many tries you need.
- **Call:** `geometric(p: float, rng: Callable[[], int] | Iterator[int]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `float` | chance, no unit | The chance of success in one try. | finite, above 0, up to 1 |
| `rng` | `Callable[[], int] \| Iterator[int]` | random source | Gives 64 random bits each time you ask. You choose it. The library does not check its quality. A callable returns the next word. An iterator yields the words. | words are whole numbers from 0 to 2^64 - 1 |

- **Result:** `int`. A whole number, 0 or more.
- **Errors:** `InvalidInputError` (a `ValueError`): `p` is not finite, is 0 or is above 1. Or the random source is bad. Read `error.name` to see which input is wrong. Correct that input.
  - `NoConvergenceError` (an `ArithmeticError`): the random source keeps giving words that the method rejects. Use a better random source.
  - An exception from your random source passes through unchanged. A word outside 0 to 2^64 - 1 gives `OverflowError`.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

print(sampling.geometric(0.2, rng))
```

```text
1
```

- **Method:** Turns a uniform number into a count with the inverse of the cumulative chance.
- **Single precision:** `geometric_f32` rounds the float input to 32 bits first. It returns a Python `int`.

### `poisson`

- **In plain words:** Gives you a random count of events in a fixed time when events come at a steady average rate. Use it for the number of calls in one hour.
- **Call:** `poisson(mean: float, rng: Callable[[], int] | Iterator[int]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mean` | `float` | events per period | The average count. | finite and 0 or more, below a large bound |
| `rng` | `Callable[[], int] \| Iterator[int]` | random source | Gives 64 random bits each time you ask. You choose it. The library does not check its quality. A callable returns the next word. An iterator yields the words. | words are whole numbers from 0 to 2^64 - 1 |

- **Result:** `int`. A whole number, 0 or more.
- **Errors:** `InvalidInputError` (a `ValueError`): `mean` is not finite, is below 0, or is too large. Read `error.name` to see which input is wrong. Correct that input.
  - `NoValueError` (an `ArithmeticError`): the result does not fit the number type. Use smaller inputs.
  - An exception from your random source passes through unchanged. A word outside 0 to 2^64 - 1 gives `OverflowError`.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

print(sampling.poisson(4.5, rng))
```

```text
2
```

- **Method:** Uses a method for the Poisson pattern that needs only whole-number draws and exact steps.
- **Single precision:** `poisson_f32` rounds the float input to 32 bits first. It returns a Python `int`.

### `binomial`

- **In plain words:** Gives you the number of successes in `n` tries, when each try has the same chance of success. Use it to count heads in 20 coin flips.
- **Call:** `binomial(n: int, p: float, rng: Callable[[], int] | Iterator[int]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `int` | a count | The number of tries. | 0 or more, up to 2^64 - 1 |
| `p` | `float` | chance, no unit | The chance of success in one try. | finite, from 0 to 1 |
| `rng` | `Callable[[], int] \| Iterator[int]` | random source | Gives 64 random bits each time you ask. You choose it. The library does not check its quality. A callable returns the next word. An iterator yields the words. | words are whole numbers from 0 to 2^64 - 1 |

- **Result:** `int`. A whole number from 0 to `n`.
- **Errors:** `InvalidInputError` (a `ValueError`): `p` is not finite or is outside 0 to 1. Read `error.name` to see which input is wrong. Correct that input.
  - An exception from your random source passes through unchanged. A word outside 0 to 2^64 - 1 gives `OverflowError`.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

print(sampling.binomial(20, 0.3, rng))
```

```text
4
```

- **Method:** Uses a method for the binomial pattern that needs only whole-number draws and exact steps.
- **Single precision:** `binomial_f32` rounds the float input to 32 bits first. It returns a Python `int`.

### `hypergeometric`

- **In plain words:** Gives you the number of marked items in a random draw without putting items back. Use it to count red balls in a handful from a bag.
- **Call:** `hypergeometric(population: int, successes: int, draws: int, rng: Callable[[], int] | Iterator[int]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `population` | `int` | a count | How many items are in the bag. | 0 or more |
| `successes` | `int` | a count | How many of them are marked. | at most `population` |
| `draws` | `int` | a count | How many items you take out. | at most `population` |
| `rng` | `Callable[[], int] \| Iterator[int]` | random source | Gives 64 random bits each time you ask. You choose it. The library does not check its quality. A callable returns the next word. An iterator yields the words. | words are whole numbers from 0 to 2^64 - 1 |

- **Result:** `int`. A whole number from 0 to the smaller of `successes` and `draws`.
- **Errors:** `InvalidInputError` (a `ValueError`): `successes` or `draws` is above `population`. Read `error.name` to see which input is wrong. Correct that input.
  - An exception from your random source passes through unchanged. A word outside 0 to 2^64 - 1 gives `OverflowError`.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

print(sampling.hypergeometric(50, 10, 5, rng))
```

```text
2
```

- **Method:** Draws the items one at a time with exact whole-number chances.
- **Single precision:** `hypergeometric_f32` has the same arguments and gives the same result. It exists so that every function has a pair.

### `multinomial`

- **In plain words:** Gives you the counts of `n` tries that fall in each of several groups. Use it to split 10 people among three rooms with unequal chances.
- **Call:** `multinomial(n: int, weights: Sequence[float], out: MutableSequence[int], rng: Callable[[], int] | Iterator[int]) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `int` | a count | The number of tries. | 0 or more |
| `weights` | `Sequence[float]` | no unit | The relative chance of each group. They need not add up to 1. | finite, 0 or more, with a sum above 0 |
| `out` | `MutableSequence[int]` | a list that you own | Space for the counts. | same length as `weights` |
| `rng` | `Callable[[], int] \| Iterator[int]` | random source | Gives 64 random bits each time you ask. You choose it. The library does not check its quality. A callable returns the next word. An iterator yields the words. | words are whole numbers from 0 to 2^64 - 1 |

- **Result:** `None`. Nothing. The list `out` holds one count for each group. The counts add up to `n`.
- **Errors:** `InvalidInputError` (a `ValueError`): A weight is not finite or is below 0, the sum is not above 0, or `out` has a different length than `weights`. Read `error.name` to see which input is wrong. Correct that input.
  - An exception from your random source passes through unchanged. A word outside 0 to 2^64 - 1 gives `OverflowError`.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

counts = [0] * 3
sampling.multinomial(10, [1.0, 2.0, 3.0], counts, rng)
print(counts)
```

```text
[3, 2, 5]
```

- **Method:** Draws the count of each group in turn from a binomial pattern.
- **Single precision:** `multinomial_f32` does the same in single precision. It rounds float inputs to 32 bits. It returns the 32-bit result as a Python `float`.

### `alias_build`

- **In plain words:** Prepares a table so that you can pick items with unequal chances very fast. Use it once, then pick many times.
- **Call:** `alias_build(weights: Sequence[int], threshold: MutableSequence[int], alias: MutableSequence[int], work: MutableSequence[int]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `weights` | `Sequence[int]` | whole numbers, no unit | The weight of each item. | not empty, fewer than 2^32 items, sum from 1 to below 2^64 |
| `threshold` | `MutableSequence[int]` | lists that you own | Space for the table. Each must have one place for each weight. | none |
| `alias` | `MutableSequence[int]` | lists that you own | Space for the table. Each must have one place for each weight. | none |
| `work` | `MutableSequence[int]` | lists that you own | Space for the table. Each must have one place for each weight. | none |

- **Result:** `int`. The sum of the weights. The table is in `threshold` and `alias`.
- **Errors:** `InvalidInputError` (a `ValueError`): The weights are empty, too many, or have a sum of 0 or too large. Or a list has the wrong length. Read `error.name` to see which input is wrong. Correct that input.
  - `NoValueError` (an `ArithmeticError`): the result does not fit the number type. Use smaller inputs.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

weights = [1, 2, 3]
threshold, alias, work = [0] * 3, [0] * 3, [0] * 3
print(sampling.alias_build(weights, threshold, alias, work))
print(threshold, alias)
```

```text
6
[3, 6, 6] [2, 1, 2]
```

- **Method:** Walker and Vose alias method with whole numbers, so there is no rounding.
- **Single precision:** `alias_build_f32` has the same arguments and gives the same result. It exists so that every function has a pair.

### `alias_sample`

- **In plain words:** Picks one item from a prepared table. An item with a higher weight comes more often. Use it for a loaded die or a lottery.
- **Call:** `alias_sample(threshold: Sequence[int], alias: Sequence[int], total: int, rng: Callable[[], int] | Iterator[int]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `threshold` | `Sequence[int]` | the table from `alias_build` | Not empty, same length. | none |
| `alias` | `Sequence[int]` | the table from `alias_build` | Not empty, same length. | none |
| `total` | `int` | whole number | The sum from `alias_build`. | 1 or more |
| `rng` | `Callable[[], int] \| Iterator[int]` | random source | Gives 64 random bits each time you ask. You choose it. The library does not check its quality. A callable returns the next word. An iterator yields the words. | words are whole numbers from 0 to 2^64 - 1 |

- **Result:** `int`. The number of the chosen item, from 0.
- **Errors:** `InvalidInputError` (a `ValueError`): The table is empty, the lists differ in length, `total` is 0, or the table has a bad index. Or the random source is bad. Read `error.name` to see which input is wrong. Correct that input.
  - `NoConvergenceError` (an `ArithmeticError`): the random source keeps giving words that the method rejects. Use a better random source.
  - An exception from your random source passes through unchanged. A word outside 0 to 2^64 - 1 gives `OverflowError`.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

weights = [1, 2, 3]
threshold, alias, work = [0] * 3, [0] * 3, [0] * 3
total = sampling.alias_build(weights, threshold, alias, work)
print(sampling.alias_sample(threshold, alias, total, rng))
```

```text
2
```

- **Method:** Picks a random table place, then keeps it or takes its alias, with exact whole-number tests.
- **Single precision:** `alias_sample_f32` has the same arguments and gives the same result. It exists so that every function has a pair.

### `alias_weights_from_float`

- **In plain words:** Turns weights that are fractions into whole-number weights with a fixed sum. You give them to `alias_build`, or use `alias_build_float` to do both steps.
- **Call:** `alias_weights_from_float(weights: Sequence[float], scaled: MutableSequence[int]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `weights` | `Sequence[float]` | no unit | The weight of each item. | finite, 0 or more, with a sum above 0 |
| `scaled` | `MutableSequence[int]` | a list that you own | Space for the whole-number weights. | same length as `weights` |

- **Result:** `int`. The sum of the whole-number weights. The list `scaled` changes in place.
- **Errors:** `InvalidInputError` (a `ValueError`): `weights` is empty, has a bad number or a sum of 0, or `scaled` has a different length. Read `error.name` to see which input is wrong. Correct that input.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

scaled = [0] * 3
print(sampling.alias_weights_from_float([1.0, 2.0, 3.0], scaled))
print(scaled)
```

```text
0
[2305843009213693952, 4611686018427387904, 6917529027641081856]
```

- **Method:** Scales each weight to a whole number so that the sum is exact.
- **Single precision:** `alias_weights_from_float_f32` does the same in single precision. It rounds float inputs to 32 bits. It returns the 32-bit result as a Python `float`.

### `alias_build_float`

- **In plain words:** Builds the alias table from weights that are fractions, in one call. Then use `alias_sample` to pick items.
- **Call:** `alias_build_float(weights: Sequence[float], scaled: MutableSequence[int], threshold: MutableSequence[int], alias: MutableSequence[int], work: MutableSequence[int]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `weights` | `Sequence[float]` | no unit | The weight of each item. | finite, 0 or more, with a sum above 0 |
| `scaled` | `MutableSequence[int]` | a list that you own | Work space for the whole-number weights. | same length as `weights` |
| `threshold` | `MutableSequence[int]` | a list that you own | Space for the table. | same length as `weights` |
| `alias` | `MutableSequence[int]` | a list that you own | Space for the table. | same length as `weights` |
| `work` | `MutableSequence[int]` | a list that you own | Work space. | same length as `weights` |

- **Result:** `int`. The total to give to `alias_sample`. The table is in `threshold` and `alias`.
- **Errors:** `InvalidInputError` (a `ValueError`): `weights` is empty, has a bad number or a sum of 0, or a list has the wrong length. Read `error.name` to see which input is wrong. Correct that input.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

weights = [1.0, 2.0, 3.0]
scaled, threshold, alias, work = [0] * 3, [0] * 3, [0] * 3, [0] * 3
total = sampling.alias_build_float(weights, scaled, threshold, alias, work)
print(total)
print(sampling.alias_sample(threshold, alias, total, rng))
```

```text
13835058055282163712
2
```

- **Method:** Scales the weights to whole numbers, then builds the alias table.
- **Single precision:** `alias_build_float_f32` does the same in single precision. It rounds float inputs to 32 bits. It returns the 32-bit result as a Python `float`.

### `choose_sorted`

- **In plain words:** Picks k different numbers from 0 up to n minus 1, in increasing order. Use it to choose a random sample without repeats.
- **Call:** `choose_sorted(n: int, out: MutableSequence[int], rng: Callable[[], int] | Iterator[int]) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `int` | a count | The size of the population. | at least the length of `out` |
| `out` | `MutableSequence[int]` | a list that you own | Its length is k, the count to pick. | none |
| `rng` | `Callable[[], int] \| Iterator[int]` | random source | Gives 64 random bits each time you ask. You choose it. The library does not check its quality. A callable returns the next word. An iterator yields the words. | words are whole numbers from 0 to 2^64 - 1 |

- **Result:** `None`. The list `out` holds k different numbers in increasing order.
- **Errors:** `InvalidInputError` (a `ValueError`): The length of `out` is above `n`, or the random source is bad. Read `error.name` to see which input is wrong. Correct that input.
  - `NoConvergenceError` (an `ArithmeticError`): the random source keeps giving words that the method rejects. Use a better random source.
  - An exception from your random source passes through unchanged. A word outside 0 to 2^64 - 1 gives `OverflowError`.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

picked = [0] * 3
sampling.choose_sorted(10, picked, rng)
print(picked)
```

```text
[0, 3, 7]
```

- **Method:** Floyd method: it gives each group of k the same chance.
- **Single precision:** `choose_sorted_f32` has the same arguments and gives the same result. It exists so that every function has a pair.

### `reservoir_offer`

- **In plain words:** Keeps a fair random sample of a stream when you do not know how long the stream is. Call it once for each item.
- **Call:** `reservoir_offer(items: MutableSequence[int], seen: MutableSequence[int], item: int, rng: Callable[[], int] | Iterator[int]) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `items` | `MutableSequence[int]` | a list that you own | The sample. | not empty |
| `seen` | `MutableSequence[int]` | a count | How many items you offered before. Start at 0. | below the largest 64-bit number |
| `item` | `int` | a whole number | The new item. | none |
| `rng` | `Callable[[], int] \| Iterator[int]` | random source | Gives 64 random bits each time you ask. You choose it. The library does not check its quality. A callable returns the next word. An iterator yields the words. | words are whole numbers from 0 to 2^64 - 1 |

- **Result:** `None`. Nothing. `items` and `seen` change in place.
- **Errors:** `InvalidInputError` (a `ValueError`): `items` is empty, or `seen` is at the largest 64-bit number. Or the random source is bad. Read `error.name` to see which input is wrong. Correct that input.
  - `NoConvergenceError` (an `ArithmeticError`): the random source keeps giving words that the method rejects. Use a better random source.
  - An exception from your random source passes through unchanged. A word outside 0 to 2^64 - 1 gives `OverflowError`.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

items, seen = [0] * 3, [0]
for item in range(20):
    sampling.reservoir_offer(items, seen, item, rng)
print(items, seen)
```

```text
[15, 11, 10] [20]
```

- **Method:** Algorithm R: fill the places first, then replace a random place with a falling chance.
- **Single precision:** `reservoir_offer_f32` has the same arguments and gives the same result. It exists so that every function has a pair.

### `reservoir_skip_start`

- **In plain words:** Starts the fast way to sample a stream: it gives the start value for `reservoir_skip_next`, for a reservoir of `k` places.
- **Call:** `reservoir_skip_start(k: int, rng: Callable[[], int] | Iterator[int]) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `k` | `int` | a count | The size of the reservoir. | 1 or more |
| `rng` | `Callable[[], int] \| Iterator[int]` | random source | Gives 64 random bits each time you ask. You choose it. The library does not check its quality. A callable returns the next word. An iterator yields the words. | words are whole numbers from 0 to 2^64 - 1 |

- **Result:** `float`. A number above 0. This is the start value `w` for `reservoir_skip_next`.
- **Errors:** `InvalidInputError` (a `ValueError`): `k` is 0. Read `error.name` to see which input is wrong. Correct that input.
  - An exception from your random source passes through unchanged. A word outside 0 to 2^64 - 1 gives `OverflowError`.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

print(sampling.reservoir_skip_start(3, rng))
```

```text
0.8868083074192719
```

- **Method:** Draws the start value of a skip method for reservoir sampling.
- **Single precision:** `reservoir_skip_start_f32` does the same in single precision. It rounds float inputs to 32 bits. It returns the 32-bit result as a Python `float`.

### `reservoir_skip_next`

- **In plain words:** Tells you how many items of a stream to skip, and which place of the reservoir the next item takes. It lets you read a long stream without a draw for each item.
- **Call:** `reservoir_skip_next(k: int, w: MutableSequence[float], rng: Callable[[], int] | Iterator[int]) -> tuple[int, int]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `k` | `int` | a count | The size of the reservoir. | 1 or more |
| `w` | `MutableSequence[float]` | a list with one place | The running value. Start it with the result of `reservoir_skip_start`. The function updates it. | one place, a number above 0 |
| `rng` | `Callable[[], int] \| Iterator[int]` | random source | Gives 64 random bits each time you ask. You choose it. The library does not check its quality. A callable returns the next word. An iterator yields the words. | words are whole numbers from 0 to 2^64 - 1 |

- **Result:** `tuple[int, int]`. A pair `(skip, slot)`. Skip `skip` items, then put the next item in place `slot`. The list `w` changes in place.
- **Errors:** `InvalidInputError` (a `ValueError`): `k` is 0. Read `error.name` to see which input is wrong. Correct that input.
  - An exception from your random source passes through unchanged. A word outside 0 to 2^64 - 1 gives `OverflowError`.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

w = [sampling.reservoir_skip_start(3, rng)]
print(sampling.reservoir_skip_next(3, w, rng))
print(w)
```

```text
(1, 0)
[0.8732564023473829]
```

- **Method:** Draws the skip length and the place with a skip method for reservoir sampling.
- **Single precision:** `reservoir_skip_next_f32` does the same in single precision. It rounds float inputs to 32 bits. It returns the 32-bit result as a Python `float`.

### `weighted_reservoir_offer`

- **In plain words:** Keeps a random sample of a stream where some items count more than others. Call it once for each item with its weight.
- **Call:** `weighted_reservoir_offer(items: MutableSequence[int], keys: MutableSequence[float], len: MutableSequence[int], item: int, weight: float, rng: Callable[[], int] | Iterator[int]) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `items` | `MutableSequence[int]` | a list that you own | The sample. | not empty |
| `keys` | `MutableSequence[float]` | a list that you own | Same length as `items`. | none |
| `len` | `MutableSequence[int]` | a count | How many places are in use. Start at 0. | not above the length of `items` |
| `item` | `int` | a whole number | The new item. | none |
| `weight` | `float` | no unit | How much the item counts. | finite and 0 or more |
| `rng` | `Callable[[], int] \| Iterator[int]` | random source | Gives 64 random bits each time you ask. You choose it. The library does not check its quality. A callable returns the next word. An iterator yields the words. | words are whole numbers from 0 to 2^64 - 1 |

- **Result:** `None`. Nothing. The lists and `len` change in place.
- **Errors:** `InvalidInputError` (a `ValueError`): `items` is empty, `keys` has a different length, `len` is too large, or `weight` is not finite or is below 0. Read `error.name` to see which input is wrong. Correct that input.
  - `NoValueError` (an `ArithmeticError`): the result does not fit the number type. Use smaller inputs.
  - An exception from your random source passes through unchanged. A word outside 0 to 2^64 - 1 gives `OverflowError`.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

items, keys, length = [0] * 3, [0.0] * 3, [0]
for item in range(20):
    sampling.weighted_reservoir_offer(items, keys, length, item, 1.0 + item, rng)
print(items, length)
```

```text
[16, 13, 18] [3]
```

- **Method:** Gives each item a random key from its weight and keeps the items with the best keys.
- **Single precision:** `weighted_reservoir_offer_f32` does the same in single precision. It rounds float inputs to 32 bits. It returns the 32-bit result as a Python `float`.

### `stratified`

- **In plain words:** Splits the range 0 to 1 into equal parts and puts one random point in each part. Use it to cover a range evenly.
- **Call:** `stratified(out: MutableSequence[float], rng: Callable[[], int] | Iterator[int]) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `out` | `MutableSequence[float]` | a list that you own | Its length is the number of parts. | from 1 to below 2^32 |
| `rng` | `Callable[[], int] \| Iterator[int]` | random source | Gives 64 random bits each time you ask. You choose it. The library does not check its quality. A callable returns the next word. An iterator yields the words. | words are whole numbers from 0 to 2^64 - 1 |

- **Result:** `None`. The list `out` holds one point in each part, in order: part 0 first.
- **Errors:** `InvalidInputError` (a `ValueError`): The length of `out` is 0 or 2^32 or more. Read `error.name` to see which input is wrong. Correct that input.
  - An exception from your random source passes through unchanged. A word outside 0 to 2^64 - 1 gives `OverflowError`.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

points = [0.0] * 4
sampling.stratified(points, rng)
print(points)
```

```text
[0.23696634012296755, 0.3487058737170212, 0.512071606740992, 0.955318572236716]
```

- **Method:** Draws one random point in each part: point i is (i + U) / n for a random fraction U.
- **Single precision:** `stratified_f32` does the same in single precision. It rounds float inputs to 32 bits. It returns the 32-bit result as a Python `float`.

### `latin_hypercube`

- **In plain words:** Makes random points in several dimensions so that each dimension is covered evenly. Use it to plan computer experiments.
- **Call:** `latin_hypercube(n: int, out: MutableSequence[float], perm: MutableSequence[int], rng: Callable[[], int] | Iterator[int]) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `int` | a count | The number of points. | from 1 to below 2^32 |
| `out` | `MutableSequence[float]` | a list that you own | The points. Its length is a multiple of `n`, at least `n`. | none |
| `perm` | `MutableSequence[int]` | a list that you own | Work space with `n` places. | none |
| `rng` | `Callable[[], int] \| Iterator[int]` | random source | Gives 64 random bits each time you ask. You choose it. The library does not check its quality. A callable returns the next word. An iterator yields the words. | words are whole numbers from 0 to 2^64 - 1 |

- **Result:** `None`. The list `out` holds the points. Each dimension has one point in each of `n` equal parts.
- **Errors:** `InvalidInputError` (a `ValueError`): `n` is outside its range, `out` has the wrong length, or `perm` is not of length `n`. Read `error.name` to see which input is wrong. Correct that input.
  - An exception from your random source passes through unchanged. A word outside 0 to 2^64 - 1 gives `OverflowError`.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

points = [0.0] * 6
sampling.latin_hypercube(3, points, [0] * 3, rng)
print(points)
```

```text
[0.3494288089879893, 0.07156606115613717, 0.27375809631562137, 0.6953157455068623, 0.698043347765993, 0.4727240524125631]
```

- **Method:** Mixes the order of the parts in each dimension and draws a random point inside each part.
- **Single precision:** `latin_hypercube_f32` does the same in single precision. It rounds float inputs to 32 bits. It returns the 32-bit result as a Python `float`.

### `latin_hypercube_centered`

- **In plain words:** Gives you evenly spread points like `latin_hypercube`, but each point is at the middle of its part. The result has no random offset inside the part. The old spelling `latin_hypercube_centred` still works and gives a `DeprecationWarning`.
- **Call:** `latin_hypercube_centered(n: int, out: MutableSequence[float], perm: MutableSequence[int], rng: Callable[[], int] | Iterator[int]) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `int` | a count | The number of points. | from 1 to below 2^32 |
| `out` | `MutableSequence[float]` | a list that you own | The points, one after the other. Its length is the number of dimensions times `n`. | length a multiple of `n`, at least `n` |
| `perm` | `MutableSequence[int]` | a list that you own | Work space with `n` places. | length `n` |
| `rng` | `Callable[[], int] \| Iterator[int]` | random source | Gives 64 random bits each time you ask. You choose it. The library does not check its quality. A callable returns the next word. An iterator yields the words. | words are whole numbers from 0 to 2^64 - 1 |

- **Result:** `None`. Nothing. The list `out` holds the points. Each dimension has one point in each of `n` equal parts, at its middle.
- **Errors:** `InvalidInputError` (a `ValueError`): `n` is outside its range, `out` has the wrong length, or `perm` is not of length `n`. Read `error.name` to see which input is wrong. Correct that input.
  - An exception from your random source passes through unchanged. A word outside 0 to 2^64 - 1 gives `OverflowError`.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

points = [0.0] * 6
sampling.latin_hypercube_centered(3, points, [0] * 3, rng)
print(points)
```

```text
[0.5, 0.8333333333333334, 0.16666666666666666, 0.5, 0.8333333333333334, 0.16666666666666666]
```

- **Method:** Mixes the order of the parts in each dimension and takes the middle of each part.
- **Single precision:** `latin_hypercube_centered_f32` (and the old spelling `latin_hypercube_centred_f32`) does the same in single precision. It rounds float inputs to 32 bits. It returns the 32-bit result as a Python `float`.

### `jittered_grid`

- **In plain words:** Gives you points on a regular grid. Each point is moved by a random amount inside its own cell. Use it to cover a square or a cube evenly without a visible pattern.
- **Call:** `jittered_grid(k: int, d: int, out: MutableSequence[float], rng: Callable[[], int] | Iterator[int]) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `k` | `int` | a count | The number of cells along each dimension. | 1 or more |
| `d` | `int` | a count | The number of dimensions. | 1 or more |
| `out` | `MutableSequence[float]` | a list that you own | Space for the points, one after the other. | length `k ** d * d` |
| `rng` | `Callable[[], int] \| Iterator[int]` | random source | Gives 64 random bits each time you ask. You choose it. The library does not check its quality. A callable returns the next word. An iterator yields the words. | words are whole numbers from 0 to 2^64 - 1 |

- **Result:** `None`. Nothing. The list `out` holds `k ** d` points of `d` numbers each, one in each cell.
- **Errors:** `InvalidInputError` (a `ValueError`): `k` or `d` is 0, or `out` does not have `k ** d * d` places. Read `error.name` to see which input is wrong. Correct that input.
  - An exception from your random source passes through unchanged. A word outside 0 to 2^64 - 1 gives `OverflowError`.
- **Example:**

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

points = [0.0] * 8
sampling.jittered_grid(2, 2, points, rng)
print(points)
```

```text
[0.4739326802459351, 0.1974117474340425, 0.02414321348198395, 0.910637144473432, 0.5470650216489894, 0.2913940061542309, 0.9548520320162641, 0.6073490917342057]
```

- **Method:** Puts one random point in each cell of a regular grid.
- **Single precision:** `jittered_grid_f32` does the same in single precision. It rounds float inputs to 32 bits. It returns the 32-bit result as a Python `float`.

## Errors

All errors of the package derive from `SamplingError`. Each class below also has a built-in base class.

| Class | Built-in base class | Meaning |
| --- | --- | --- |
| `InvalidInputError` | `ValueError` | An input is outside its limits. Correct the input. |
| `NoValueError` | `ArithmeticError` | The result does not fit the number type. |
| `NoConvergenceError` | `ArithmeticError` | The method gave up after too many rejected draws. |
| `NullPointerError` | `ValueError` | An internal check failed. Report it as an issue. |
| `PanicError` | `ArithmeticError` | An internal error stopped the call. Report it as an issue. |
| `UnknownError` | `ArithmeticError` | The cause is not known. Report it as an issue. |
| `LibraryNotFoundError` | `OSError` | The native library did not load. Install a wheel for your platform. |

A `SamplingError` has these attributes. They do not change after the call:

- `status`: the whole status code.
- `kind` and `kind_name`: the class of the error as an `ErrorKind` value and as text.
- `position`: the zero-based place of the wrong argument, or `None`.
- `name`: the name of the wrong input, or an empty text.
- `reason`: a short text that tells what is wrong.

```python
import random
from functools import partial
import pyrmathsampling as sampling

rng = partial(random.Random(7).getrandbits, 64)

try:
    sampling.exponential(-1.0, rng)
except sampling.SamplingError as error:
    print(error.status, error.kind, error.kind_name)
    print(repr(error.name), error.position)
    print(repr(error.reason))
```

```text
257 1 invalid_input
'rate' 0
'must be finite and positive'
```

Your random source can raise errors too. An exception that it raises passes through unchanged. An iterator that has no more words raises `StopIteration`. A word that is not an unsigned 64-bit whole number raises `OverflowError` or `TypeError`.

## Number types

The function name stays the same. With Python `float` inputs it uses double precision
and gives the same bits as before. With `numpy.float32` in every real input it uses
single precision and returns a Python `float`. The package does not import numpy.
The existing `_f32` names remain available; they reject finite inputs above the f32 range.
Mixed float32 and Python float inputs use double precision. Booleans are refused as real inputs.

For `alias_weights_from_float` and `alias_build_float`, a list of `int` or
`fractions.Fraction` values selects the C integer or rounded ratio form. The binding
supplies the private scratch buffer; the C library allocates nothing. Each numerator
and denominator must fit a signed 64-bit integer. A denominator of zero is invalid
(`Fraction` rejects it when constructed). A list with a Python float uses the plain form.
Every integral input must be exactly representable as a double, including integral
Fractions, so `2**53 + 1` raises `ValueError` before buffers change. These two functions
return integer metadata, rather than an exact real result. No exact real result form
is available in this package's current number-form table; such a result would be a `Fraction`.

```python
from fractions import Fraction
import pyrmathsampling as sampling

for weights in ([1.0, 3.0], [1, 3], [Fraction(1, 2), Fraction(3, 2)]):
    scaled = [0, 0]
    sampling.alias_weights_from_float(weights, scaled)
    print(Fraction(scaled[0], sum(scaled)))
```
```text
1/4
1/4
1/4
```

For single precision, with numpy already imported, `sampling.uniform_open_f32(0)`
gives `5.960464477539063e-08`. A type-selected example is
`sampling.normal(numpy.float32(0), numpy.float32(1), iter([2**63] * 100))`,
which gives `1.9553790092468262`. Without numpy, the `_f32` name selects the same form.
For a plain double example, `sampling.uniform_open(0)` gives `1.1102230246251565e-16`.

Other samplers and real list functions have no ratio or integer form in the current
table: their random-source or mutable-output interfaces have no generated ratio
conversion. Exactly representable integer inputs to their plain forms remain accepted;
convert a Fraction explicitly to a float when no ratio form exists. Input arrays keep
the forms their existing binding can carry; output-only arrays use the explicit `_f32`
name because they have no real input from which to select a precision. Integer-only
functions keep their existing integer arguments. There are no uncertain-number forms
in the current table.

`batch_kernel`, `uniform_open_batch`, `stratified_batch` and `with_scalar_kernel`
are Rust kernel interfaces; Python has no callable kernel type for these forms.

A random source is a callable or iterator of unsigned 64-bit integers. A caller-owned
output list must have the right length and is changed in place. True or false results
are the integers `1` and `0`.

## Accuracy

The test suite replays 2685 reference cases. It compares the results with independent references: mpmath at 60 digits, Python integers and scipy. The largest difference of a float sampler from the reference is 4.847e-1 in units of `eps * scale`. Here `eps` is the gap between two neighbour floats and `scale` is the size of the result. Whole-number results agree exactly.

This measures agreement with the stated method. It does not measure the statistical quality of your random source. See the [validation report](https://github.com/ricemath/ricemath-sampling/blob/main/docs/validation-report.json).

The batch functions are in the Rust library only.
Not in this language: uniform_open_batch, stratified_batch, batch_kernel

## Release notes

Newest first. The [full change list](https://github.com/ricemath/ricemath-sampling/blob/main/CHANGELOG.md) covers all languages.

### Python 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

### Python 0.1.1 (2026-12-10)

- First release of the PyPI package `pyrmathsampling`.
- It gives Python programs the samplers of the library, with checked inputs and the same results as the Rust crate.
- Install it with `pip install pyrmathsampling`.

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-sampling/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sampling/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sampling/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
